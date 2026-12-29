//! Whether the jar code a skip list's comparisons run only answers.
//!
//! A static reading: every method a comparison may reach is checked, and a virtual or
//! interface call may reach any method of a jar class, or any lambda, that fits it. Whatever
//! is not known to be quiet is not.

use super::*;
use std::collections::HashSet;

const OBJECT: &str = "java/lang/Object";
const COMPARABLE: &str = "java/lang/Comparable";
const COMPARATOR: &str = "java/util/Comparator";
const COMPARE: &str = "(Ljava/lang/Object;Ljava/lang/Object;)I";
const COMPARE_TO: &str = "(Ljava/lang/Object;)I";
const TO_STRING: &str = "()Ljava/lang/String;";
const EQUALS: &str = "(Ljava/lang/Object;)Z";
const APPLY: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
/// How long a chain of calls is read before it counts as not known.
const DEPTH: usize = 64;

/// What a method can get hold of that it did not make itself.
#[derive(Default)]
struct Outside {
    array: bool,
    builder: bool,
    comparator: bool,
    /// It asks for `naturalOrder` or `reverseOrder`.
    natural: bool,
}

impl Outside {
    fn note(&mut self, descriptor: &str) {
        self.array |= descriptor.contains('[');
        self.builder |= is_builder(descriptor) || descriptor.contains("java/lang/Appendable");
        self.comparator |= descriptor.contains(COMPARATOR);
    }
}

fn is_builder(name: &str) -> bool {
    name.contains("java/lang/StringBuilder") || name.contains("java/lang/StringBuffer")
}

/// The class a field descriptor names, or an empty string for a primitive or an array of
/// primitives; and whether it is a value class whose members run nothing of the jar's.
fn class_of(descriptor: &str) -> (&str, bool) {
    let element = descriptor.trim_start_matches('[');
    match element
        .strip_prefix('L')
        .and_then(|it| it.strip_suffix(';'))
    {
        Some(name) => (name, crate::runtime::pure_jdk::is_pure_value_class(name)),
        None => ("", true),
    }
}

/// The parameter and return descriptors of a method descriptor.
fn parts(descriptor: &str) -> (Vec<&str>, &str) {
    let (parameters, returned) = descriptor.split_once(')').unwrap_or((descriptor, ""));
    let mut rest = parameters.trim_start_matches('(');
    let mut types = Vec::new();
    while !rest.is_empty() {
        let dimensions = rest.len() - rest.trim_start_matches('[').len();
        let length = match rest[dimensions..].starts_with('L') {
            true => rest.find(';').map_or(rest.len(), |at| at + 1),
            false => dimensions + 1,
        };
        let (one, more) = rest.split_at(length.min(rest.len()));
        types.push(one);
        rest = more;
    }
    (types, returned)
}

pub(super) struct Quiet<'r, 'a, H: Host> {
    runtime: &'r Runtime<'a, H>,
    methods: HashSet<(String, String, String)>,
    virtuals: HashSet<(String, String, String)>,
    depth: usize,
}

impl<'r, 'a, H: Host> Quiet<'r, 'a, H> {
    pub(super) fn new(runtime: &'r Runtime<'a, H>) -> Self {
        Quiet {
            runtime,
            methods: HashSet::new(),
            virtuals: HashSet::new(),
            depth: 0,
        }
    }

    /// Whether comparing `key` with `comparator`, `None` for the natural order, only answers.
    pub(super) fn order(&mut self, comparator: Option<&Value>, key: &Value) -> bool {
        match comparator {
            Some(comparator) => self.comparator(comparator, Some(key)),
            None => self.natural(Some(key)),
        }
    }

    /// The natural order of `key`, or of values not known.
    fn natural(&mut self, key: Option<&Value>) -> bool {
        let Some(key) = key else {
            return self.virtual_call(COMPARABLE, "compareTo", COMPARE_TO);
        };
        match self.runtime.interpreted_object_class(key) {
            Some(class) => self.direct(&class, "compareTo", COMPARE_TO),
            None => true,
        }
    }

    /// A comparator value; `key` is what it compares, when known.
    fn comparator(&mut self, function: &Value, key: Option<&Value>) -> bool {
        if let Some((op, operands)) = crate::runtime::callback_marker::composite_of(function) {
            let op = op.strip_prefix("cmp.").unwrap_or_default();
            return match (op, operands.as_slice()) {
                ("case-insensitive", _) => true,
                ("natural" | "reverse-natural", _) => self.natural(key),
                ("entry-key" | "entry-value", _) => self.natural(None),
                ("key", [extractor]) => {
                    self.extractor(extractor)
                        && (answers_value(extractor) || (self.natural(key) && self.natural(None)))
                }
                ("keycmp", [extractor, order]) => {
                    self.extractor(extractor) && self.comparator(order, None)
                }
                ("then" | "reverse", _) => {
                    operands.iter().all(|operand| self.comparator(operand, key))
                }
                _ => {
                    self.natural(key)
                        && operands.iter().all(|operand| self.comparator(operand, key))
                }
            };
        }
        if let Some(lambda) = crate::runtime::callback_marker::lambda_of(function) {
            return self.handle(&lambda.target);
        }
        match self.runtime.interpreted_object_class(function) {
            Some(class) => self.direct(&class, "compare", COMPARE),
            None => self.natural(key),
        }
    }

    /// A key extractor value.
    fn extractor(&mut self, function: &Value) -> bool {
        if let Some(lambda) = crate::runtime::callback_marker::lambda_of(function) {
            return self.handle(&lambda.target);
        }
        let Some(class) = self.runtime.interpreted_object_class(function) else {
            return false;
        };
        let Some(file) = self.runtime.class(&class) else {
            return false;
        };
        let applies: Vec<(String, String)> = file
            .methods
            .iter()
            .filter(|method| method.name.starts_with("apply"))
            .map(|method| (method.name.to_string(), method.descriptor.to_string()))
            .collect();
        !applies.is_empty()
            && applies
                .iter()
                .all(|(name, descriptor)| self.direct(&class, name, descriptor))
    }

    /// The implementation a method handle names.
    fn handle(&mut self, target: &MethodRef) -> bool {
        let fixed = target.name == "<init>"
            || self
                .resolve(&target.owner, &target.name, &target.descriptor)
                .is_ok_and(|(_, method)| method.access & 8 != 0);
        if self.runtime.class(&target.owner).is_none() {
            self.jdk(&target.owner, &target.name, &target.descriptor)
        } else if fixed {
            self.direct(&target.owner, &target.name, &target.descriptor)
        } else {
            self.virtual_call(&target.owner, &target.name, &target.descriptor)
        }
    }

    /// The method `class` runs for a signature, along its superclasses and then their
    /// interfaces' defaults; `Err` names the first class the jars do not declare.
    fn resolve(
        &self,
        class: &str,
        name: &str,
        descriptor: &str,
    ) -> Result<(&'r ClassFile, &'r Method), String> {
        let runtime = self.runtime;
        let mut class = class.to_owned();
        let mut interfaces = Vec::new();
        while let Some(file) = runtime.class(&class) {
            match file.method(name, descriptor) {
                Some(method) if method.code.is_some() => return Ok((file, method)),
                _ => {}
            }
            interfaces.extend(file.interfaces().iter().cloned());
            class = file.super_name.clone();
        }
        while let Some(interface) = interfaces.pop() {
            let Some(file) = runtime.class(&interface) else {
                continue;
            };
            match file.method(name, descriptor) {
                Some(method) if method.code.is_some() => return Ok((file, method)),
                _ => interfaces.extend(file.interfaces().iter().cloned()),
            }
        }
        Err(class)
    }

    /// The call of a signature on exactly `class`.
    fn direct(&mut self, class: &str, name: &str, descriptor: &str) -> bool {
        match self.resolve(class, name, descriptor) {
            Ok((file, method)) => self.method(file, method),
            Err(end) => self.jdk(&end, name, descriptor),
        }
    }

    /// Whether every `class` object is an `of`.
    fn is_a(&self, class: &str, of: &str) -> bool {
        class == of
            || of == OBJECT
            || self.runtime.class(class).is_some_and(|file| {
                self.is_a(&file.super_name, of)
                    || file.interfaces().iter().any(|it| self.is_a(it, of))
            })
    }

    /// Every jar method and lambda a virtual call on an `owner` may reach.
    fn virtual_call(&mut self, owner: &str, name: &str, descriptor: &str) -> bool {
        let signature = (owner.to_owned(), name.to_owned(), descriptor.to_owned());
        if !self.virtuals.insert(signature) {
            return true;
        }
        let runtime = self.runtime;
        let linked = runtime.linked.classes.iter().filter(|(name, _)| {
            !runtime.classes.contains_key(*name) && !runtime.host.models_class(name)
        });
        let interface = runtime
            .class(owner)
            .is_none_or(|file| file.access_flags().is_none_or(|flags| flags & 0x200 != 0));
        for (class, file) in runtime.classes.iter().chain(linked) {
            let concrete = file.access_flags().is_none_or(|flags| flags & 0x600 == 0);
            if concrete
                && self.is_a(class, owner)
                && let Ok((file, method)) = self.resolve(class, name, descriptor)
                && !self.method(file, method)
            {
                return false;
            }
            if interface && !self.lambdas(file, owner, name) {
                return false;
            }
        }
        // What `owner` itself inherits from outside the jars.
        match runtime.class(owner) {
            Some(file) if file.access_flags().is_none_or(|flags| flags & 0x200 == 0) => {
                match self.resolve(owner, name, descriptor) {
                    Ok(_) => true,
                    // An abstract method, whose bodies were read above.
                    Err(end)
                        if end == OBJECT
                            && file.access_flags().is_some_and(|flags| flags & 0x400 != 0) =>
                    {
                        true
                    }
                    Err(end) => self.jdk(&end, name, descriptor),
                }
            }
            _ => true,
        }
    }

    /// The lambdas `file` makes that answer a call of `name` on an `owner`.
    fn lambdas(&mut self, file: &'r ClassFile, owner: &str, name: &str) -> bool {
        for method in &file.methods {
            let Some(code) = method.code.as_deref() else {
                continue;
            };
            let mut pc = 0;
            while pc < code.len() {
                if code[pc] == 0xba
                    && let Some(index) = code.get(pc + 1..pc + 3)
                {
                    let index = u16::from_be_bytes([index[0], index[1]]);
                    let made = file.invoke_dynamic_descriptor(index).unwrap_or_default();
                    let returned = parts(&made).1;
                    if file.invoke_dynamic_name(index).is_ok_and(|it| it == name)
                        // Only a lambda's bootstrap names an implementation.
                        && file.invoke_dynamic_reference_kind(index).is_some()
                        && returned.starts_with('L')
                        && self.is_a(class_of(returned).0, owner)
                        && let Ok(Some(target)) = file.invoke_dynamic_target(index)
                        && !self.handle(&target)
                    {
                        return false;
                    }
                }
                let Some(length) = crate::runtime::reference_identity::instruction_length(code, pc) else {
                    return false;
                };
                pc += length;
            }
        }
        true
    }

    /// A comparator the method did not make: any jar comparator, and whatever one made by
    /// `Comparator.comparing` may run.
    fn any_comparator(&mut self) -> bool {
        self.virtual_call(COMPARATOR, "compare", COMPARE)
            && self.natural(None)
            && self.virtual_call("java/util/function/Function", "apply", APPLY)
            && [("Int", "I"), ("Long", "J"), ("Double", "D")]
                .iter()
                .all(|(kind, returned)| {
                    self.virtual_call(
                        &format!("java/util/function/To{kind}Function"),
                        &format!("applyAs{kind}"),
                        &format!("(Ljava/lang/Object;){returned}"),
                    )
                })
    }

    /// A JDK member: what it runs of the jar's, and that it writes nothing a later read
    /// could see.
    fn jdk(&mut self, owner: &str, name: &str, descriptor: &str) -> bool {
        if crate::runtime::pure_jdk::is_pure_value_class(owner) {
            // Given a jar object, `String.valueOf` and `format` ask it for its text.
            return parts(descriptor).0.iter().all(|parameter| {
                let (class, value) = class_of(parameter);
                value
                    || (matches!(class, OBJECT | "java/lang/CharSequence")
                        && self.virtual_call(OBJECT, "toString", TO_STRING))
            });
        }
        if owner.starts_with("java/util/function/") {
            return name == "identity" || self.virtual_call(owner, name, descriptor);
        }
        match (owner, name) {
            (COMPARABLE, "compareTo") => self.natural(None),
            (COMPARATOR, "naturalOrder" | "reverseOrder") => true,
            (COMPARATOR, "compare") => self.any_comparator(),
            (OBJECT, "getClass" | "<init>") | ("java/lang/Record", "<init>") => true,
            (OBJECT | "java/lang/Record", "hashCode" | "equals" | "toString") => {
                self.virtual_call(OBJECT, name, descriptor)
            }
            ("java/lang/Enum", "ordinal" | "name" | "compareTo") => true,
            ("java/util/Objects", "equals") => self.virtual_call(OBJECT, "equals", EQUALS),
            ("java/util/Objects", "hash" | "hashCode") => {
                self.virtual_call(OBJECT, "hashCode", "()I")
            }
            ("java/util/Objects", "toString") => self.virtual_call(OBJECT, "toString", TO_STRING),
            ("java/util/Objects", "isNull" | "nonNull") => true,
            ("java/util/Objects", "requireNonNull") => !descriptor.contains("Supplier"),
            (
                "java/util/List" | "java/util/Map" | "java/util/Set" | "java/util/Collection",
                "size" | "isEmpty",
            ) => self.virtual_call(owner, name, descriptor),
            (
                "java/util/List" | "java/util/Map" | "java/util/Set" | "java/util/Collection",
                "get" | "getOrDefault" | "indexOf" | "contains" | "containsKey",
            ) => {
                self.virtual_call(owner, name, descriptor)
                    && self.virtual_call(OBJECT, "equals", EQUALS)
                    && self.virtual_call(OBJECT, "hashCode", "()I")
                    && self.natural(None)
            }
            (
                "java/util/Optional",
                "of" | "ofNullable" | "empty" | "orElse" | "orElseThrow" | "get" | "isPresent"
                | "isEmpty",
            ) => true,
            ("java/util/Optional", "map") => {
                self.virtual_call("java/util/function/Function", "apply", APPLY)
            }
            ("java/util/Optional", "filter") => {
                self.virtual_call("java/util/function/Predicate", "test", EQUALS)
            }
            // The caller has checked that the builder is the method's own.
            (
                "java/lang/StringBuilder",
                "<init>" | "append" | "insert" | "reverse" | "toString" | "length" | "charAt"
                | "isEmpty",
            ) => {
                !parts(descriptor)
                    .0
                    .iter()
                    .any(|it| matches!(class_of(it).0, OBJECT | "java/lang/CharSequence"))
                    || self.virtual_call(OBJECT, "toString", TO_STRING)
            }
            _ => name == "<init>" && owner.starts_with("java/") && owner.ends_with("Exception"),
        }
    }

    /// The `invokedynamic` sites a comparison may run: string concatenation, lambdas,
    /// switches, and a record's own `equals`, `hashCode` and `toString`.
    fn dynamic(&mut self, file: &'r ClassFile, index: u16) -> bool {
        let (Ok(Some(target)), Ok(name), Ok(descriptor)) = (
            file.invoke_dynamic_target(index),
            file.invoke_dynamic_name(index),
            file.invoke_dynamic_descriptor(index),
        ) else {
            return false;
        };
        match target.owner.as_str() {
            "java/lang/invoke/StringConcatFactory" => parts(&descriptor).0.iter().all(|it| {
                let (class, value) = class_of(it);
                value || it.starts_with('[') || self.virtual_call(class, "toString", TO_STRING)
            }),
            "java/lang/runtime/SwitchBootstraps" => true,
            "java/lang/runtime/ObjectMethods" => {
                let signature = match name.as_str() {
                    "toString" => TO_STRING,
                    "hashCode" => "()I",
                    _ => EQUALS,
                };
                file.fields
                    .iter()
                    .filter(|it| !it.is_static())
                    .all(|field| {
                        class_of(&field.descriptor).1
                            || field.descriptor.starts_with('[')
                            || self.virtual_call(OBJECT, &name, signature)
                    })
            }
            _ => self.handle(&target),
        }
    }

    /// Whether the method writes nothing that outlives it: no field store, no lock, a
    /// store only into an array or builder of its own, and no call of anything that might.
    fn method(&mut self, file: &'r ClassFile, method: &'r Method) -> bool {
        let signature = (
            file.name.clone(),
            method.name.to_string(),
            method.descriptor.to_string(),
        );
        if !self.methods.insert(signature) {
            return true;
        }
        if self.depth == DEPTH {
            return false;
        }
        self.depth += 1;
        let quiet = self.code(file, method);
        self.depth -= 1;
        quiet
    }

    fn code(&mut self, file: &'r ClassFile, method: &'r Method) -> bool {
        let Some(code) = method.code.as_deref() else {
            return false;
        };
        let mut outside = Outside::default();
        let (parameters, _) = parts(&method.descriptor);
        for parameter in &parameters {
            outside.note(parameter);
        }
        let (mut stores, mut builds, mut compares) = (false, false, false);
        let mut pc = 0;
        while pc < code.len() {
            let index = || {
                code.get(pc + 1..pc + 3)
                    .map(|it| u16::from_be_bytes([it[0], it[1]]))
            };
            match code[pc] {
                0x4f..=0x56 => stores = true,
                0xb3 | 0xb5 | 0xc2 | 0xc3 => return false,
                0xb2 | 0xb4 => {
                    let Some(Ok(field)) = index().map(|it| file.field_ref(it)) else {
                        return false;
                    };
                    if field.owner != "java/lang/String" {
                        outside.note(&field.descriptor);
                    }
                }
                0xc0 => {
                    let Some(Ok(class)) = index().map(|it| class_name(&file.pool, it)) else {
                        return false;
                    };
                    outside.note(&class);
                }
                0xb6..=0xb9 => {
                    let Some(Ok(called)) = index().map(|it| file.method_ref(it)) else {
                        return false;
                    };
                    let builder = is_builder(&called.owner);
                    builds |= builder;
                    let natural = called.owner == COMPARATOR
                        && matches!(called.name.as_str(), "naturalOrder" | "reverseOrder");
                    outside.natural |= natural;
                    if !builder && !natural {
                        outside.note(parts(&called.descriptor).1);
                    }
                    if called.owner == COMPARATOR && called.name == "compare" {
                        compares = true;
                    } else {
                        let quiet = match (self.runtime.class(&called.owner), code[pc]) {
                            (None, _) => self.jdk(&called.owner, &called.name, &called.descriptor),
                            (Some(_), 0xb7 | 0xb8) => {
                                self.direct(&called.owner, &called.name, &called.descriptor)
                            }
                            (Some(_), _) => {
                                self.virtual_call(&called.owner, &called.name, &called.descriptor)
                            }
                        };
                        if !quiet {
                            return false;
                        }
                    }
                }
                0xba => {
                    let Some(index) = index() else {
                        return false;
                    };
                    if !self.dynamic(file, index) {
                        return false;
                    }
                }
                _ => {}
            }
            let Some(length) = crate::runtime::reference_identity::instruction_length(code, pc) else {
                return false;
            };
            pc += length;
        }
        if (stores && outside.array) || (builds && outside.builder) {
            return false;
        }
        match (compares, outside.comparator) {
            (false, _) => true,
            (true, true) => self.any_comparator(),
            // `naturalOrder` on values the method was handed as strings or boxes, or
            // `String.CASE_INSENSITIVE_ORDER`.
            (true, false) => {
                !outside.natural || parameters.iter().all(|it| class_of(it).1) || self.natural(None)
            }
        }
    }
}

/// Whether a key extractor answers a primitive, a box or a string, whose order runs
/// nothing of the jar's.
fn answers_value(extractor: &Value) -> bool {
    crate::runtime::callback_marker::lambda_of(extractor).is_some_and(|lambda| {
        lambda.target.name != "<init>" && class_of(parts(&lambda.target.descriptor).1).1
    })
}
