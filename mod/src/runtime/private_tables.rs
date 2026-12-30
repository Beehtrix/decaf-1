//! `private static final` arrays that never leave their class and that only
//! `<clinit>` writes (#712): lookup tables no opaque callee can change, so the
//! reachability walk does not mark them. Their elements are still walked, since
//! an element object that was handed out can be changed by the callee.
//!
//! A field qualifies when, over every method of its class's nest, each store of
//! it is a new array stored by `<clinit>`, and neither that array nor a value
//! read from the field is used for anything but element loads, `arraylength`,
//! identity and null tests, `clone()`, `System.arraycopy` and the
//! `java.util.Arrays` members that keep no reference. Element stores, and being
//! the destination of `arraycopy`, `fill` or `sort`, are allowed in `<clinit>`
//! only: an opaque callee may run any other method, through a callback it was
//! given or a public member, and that method then writes the table for it.
//!
//! A forward dataflow over operand stack and locals decides it; whatever it
//! does not recognise counts as an escape. A callee that uses reflection (or a
//! `VarHandle`) to reach a private field is out of scope. Mixin code can name a
//! target's private fields from outside the nest, so the caller gives no Mixin
//! and no Mixin target this exemption.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use super::*;

/// The answer for one class, computed on first use: `name` + `descriptor` of
/// each field that never escapes.
#[derive(Clone, Debug, Default)]
pub(crate) struct PrivateTables(Arc<OnceLock<BTreeSet<String>>>);

impl PrivateTables {
    pub(crate) fn get_or_init(
        &self,
        analyse: impl FnOnce() -> BTreeSet<String>,
    ) -> &BTreeSet<String> {
        self.0.get_or_init(analyse)
    }
}

const PRIVATE_STATIC_FINAL: u16 = 0x0002 | 0x0008 | 0x0010;

/// One operand stack slot or local: the arrays it may refer to.
#[derive(Clone, Debug, Default, PartialEq)]
struct Slot {
    /// Candidate fields (indices below `candidates`) and allocation sites.
    sources: BTreeSet<u32>,
    /// It may also be something that is not one of `sources`.
    other: bool,
    wide: bool,
}

impl Slot {
    fn other() -> Self {
        Self {
            other: true,
            ..Self::default()
        }
    }

    fn wide() -> Self {
        Self {
            other: true,
            wide: true,
            ..Self::default()
        }
    }

    fn of(source: u32) -> Self {
        Self {
            sources: BTreeSet::from([source]),
            ..Self::default()
        }
    }

    fn join(&mut self, from: &Self) -> bool {
        let before = (self.sources.len(), self.other, self.wide);
        self.sources.extend(&from.sources);
        self.other |= from.other;
        self.wide |= from.wide;
        before != (self.sources.len(), self.other, self.wide)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct State {
    stack: Vec<Slot>,
    locals: Vec<Slot>,
}

struct Analysis<'a> {
    /// `name` + `descriptor` of the candidate fields.
    candidates: Vec<String>,
    owner: &'a str,
    /// Allocation sites, by method and offset.
    sites: BTreeMap<(usize, usize), u32>,
    escaped: BTreeSet<u32>,
    /// `(site, field)`: the site's array was stored in the field.
    stored: BTreeSet<(u32, u32)>,
}

impl Analysis<'_> {
    fn escape(&mut self, slot: &Slot) {
        self.escaped.extend(&slot.sources);
    }

    fn site(&mut self, method: usize, at: usize) -> Slot {
        let next = (self.candidates.len() + self.sites.len()) as u32;
        Slot::of(*self.sites.entry((method, at)).or_insert(next))
    }

    fn candidate(&self, field: &MethodRef) -> Option<u32> {
        if field.owner != self.owner {
            return None;
        }
        let key = format!("{}{}", field.name, field.descriptor);
        self.candidates
            .iter()
            .position(|candidate| *candidate == key)
            .map(|index| index as u32)
    }

    fn put_static(&mut self, field: &MethodRef, value: &Slot, in_clinit: bool) {
        let Some(index) = self.candidate(field) else {
            self.escape(value);
            return;
        };
        let fields = self.candidates.len() as u32;
        if !in_clinit || value.other || value.sources.iter().any(|source| *source < fields) {
            self.escaped.insert(index);
            self.escape(value);
            return;
        }
        self.stored
            .extend(value.sources.iter().map(|site| (*site, index)));
    }

    /// The fields no use of which, nor of an array stored in them, escaped.
    fn kept(mut self) -> BTreeSet<String> {
        loop {
            let before = self.escaped.len();
            for (site, field) in &self.stored {
                if self.escaped.contains(site) || self.escaped.contains(field) {
                    self.escaped.insert(*site);
                    self.escaped.insert(*field);
                }
            }
            if self.escaped.len() == before {
                break;
            }
        }
        self.candidates
            .into_iter()
            .enumerate()
            .filter(|(index, _)| !self.escaped.contains(&(*index as u32)))
            .map(|(_, field)| field)
            .collect()
    }
}

/// The `private static final` array fields of `class` that never escape it.
/// `lookup` finds the other classes of its nest and enum classes; `jdk` says
/// whether a name is the JDK's own class rather than one the jar defines.
pub(crate) fn analyse<'a>(
    class: &'a ClassFile,
    lookup: &dyn Fn(&str) -> Option<&'a ClassFile>,
    jdk: &dyn Fn(&str) -> bool,
) -> BTreeSet<String> {
    let candidates: Vec<String> = class
        .fields
        .iter()
        .filter(|field| {
            field.access & PRIVATE_STATIC_FINAL == PRIVATE_STATIC_FINAL
                && field.descriptor.starts_with('[')
        })
        .map(|field| format!("{}{}", field.name, field.descriptor))
        .collect();
    if candidates.is_empty() {
        return BTreeSet::new();
    }
    // Every class that may name a private member of this one.
    let Ok(host) = field_access::class_attribute_classes(class, "NestHost") else {
        return BTreeSet::new();
    };
    let host = match host.first() {
        Some(name) => match lookup(name) {
            Some(host) => host,
            None => return BTreeSet::new(),
        },
        None => class,
    };
    let Ok(members) = field_access::class_attribute_classes(host, "NestMembers") else {
        return BTreeSet::new();
    };
    let mut nest = vec![host];
    for member in members {
        match lookup(&member) {
            Some(member) => nest.push(member),
            None => return BTreeSet::new(),
        }
    }
    let mut analysis = Analysis {
        candidates,
        owner: &class.name,
        sites: BTreeMap::new(),
        escaped: BTreeSet::new(),
        stored: BTreeSet::new(),
    };
    let mut method_number = 0;
    for member in nest {
        if member.has_field_handle(&class.name) {
            return BTreeSet::new();
        }
        for method in &member.methods {
            method_number += 1;
            let Some(code) = &method.code else {
                continue;
            };
            let clinit = member.name == class.name && &*method.name == "<clinit>";
            let flow = Flow {
                class: member,
                code,
                method: method_number,
                clinit,
                lookup,
                jdk,
            };
            if flow.run(method, &mut analysis).is_none() {
                return BTreeSet::new();
            }
        }
    }
    analysis.kept()
}

struct Flow<'a, 'f> {
    class: &'a ClassFile,
    code: &'f [u8],
    method: usize,
    clinit: bool,
    lookup: &'f dyn Fn(&str) -> Option<&'a ClassFile>,
    jdk: &'f dyn Fn(&str) -> bool,
}

impl Flow<'_, '_> {
    /// Iterate to a fixed point. `None`: something here is not understood.
    fn run(&self, method: &Method, analysis: &mut Analysis<'_>) -> Option<()> {
        let handlers = self
            .class
            .exception_handlers(&method.name, &method.descriptor)
            .ok()?;
        let mut states: BTreeMap<usize, State> = BTreeMap::new();
        states.insert(
            0,
            State {
                stack: Vec::new(),
                locals: vec![Slot::other(); usize::from(method.max_locals)],
            },
        );
        let mut pending = BTreeSet::from([0usize]);
        // Each slot only grows, so this ends; the bound is for a broken class.
        let mut budget = self.code.len().checked_mul(64)?.checked_add(1024)?;
        while let Some(at) = pending.pop_first() {
            budget = budget.checked_sub(1)?;
            let mut state = states.get(&at)?.clone();
            for handler in &handlers {
                if (usize::from(handler.start_pc)..usize::from(handler.end_pc)).contains(&at) {
                    let caught = State {
                        stack: vec![Slot::other()],
                        locals: state.locals.clone(),
                    };
                    merge(
                        &mut states,
                        &mut pending,
                        usize::from(handler.handler_pc),
                        caught,
                    )?;
                }
            }
            for successor in self.step(at, &mut state, analysis)? {
                merge(&mut states, &mut pending, successor, state.clone())?;
            }
        }
        Some(())
    }

    fn u1(&self, at: usize) -> Option<u8> {
        self.code.get(at).copied()
    }

    fn u2(&self, at: usize) -> Option<u16> {
        Some(u16::from_be_bytes(
            self.code.get(at..at + 2)?.try_into().ok()?,
        ))
    }

    fn i4(&self, at: usize) -> Option<i32> {
        Some(i32::from_be_bytes(
            self.code.get(at..at + 4)?.try_into().ok()?,
        ))
    }

    fn jump(at: usize, offset: i64) -> Option<usize> {
        usize::try_from(at as i64 + offset).ok()
    }

    /// Apply the instruction at `at` to `state` and answer where it goes.
    fn step(
        &self,
        at: usize,
        state: &mut State,
        analysis: &mut Analysis<'_>,
    ) -> Option<Vec<usize>> {
        let mut op = self.u1(at)?;
        let next = interface_mixins::next_instruction_pc(self.code, at)?;
        let mut local = None;
        if op == 0xc4 {
            op = self.u1(at + 1)?;
            local = Some(usize::from(self.u2(at + 2)?));
        }
        let State { stack, locals } = state;
        macro_rules! pop {
            () => {
                stack.pop()?
            };
        }
        macro_rules! drop_push {
            ($drop:expr, $push:expr) => {{
                for _ in 0..$drop {
                    pop!();
                }
                stack.push($push);
            }};
        }
        match op {
            0x00 | 0x84 => {}
            // `null` is an array no one can write.
            0x01 => stack.push(Slot::default()),
            0x02..=0x08 | 0x0b..=0x0d | 0x10 | 0x11 | 0x12 | 0x13 | 0xbb => {
                stack.push(Slot::other())
            }
            0x09 | 0x0a | 0x0e | 0x0f | 0x14 => stack.push(Slot::wide()),
            // Loads: `iload`, `lload`, `fload`, `dload`, `aload`.
            0x15 | 0x17 => stack.push(Slot::other()),
            0x16 | 0x18 => stack.push(Slot::wide()),
            0x1a..=0x1d | 0x22..=0x25 => stack.push(Slot::other()),
            0x1e..=0x21 | 0x26..=0x29 => stack.push(Slot::wide()),
            0x19 => {
                let index = local.or_else(|| self.u1(at + 1).map(usize::from))?;
                stack.push(locals.get(index)?.clone());
            }
            0x2a..=0x2d => stack.push(locals.get(usize::from(op - 0x2a))?.clone()),
            // Array loads; an element is not the table.
            0x2e | 0x30 | 0x32..=0x35 => drop_push!(2, Slot::other()),
            0x2f | 0x31 => drop_push!(2, Slot::wide()),
            // Stores.
            0x36..=0x3a => {
                let index = local.or_else(|| self.u1(at + 1).map(usize::from))?;
                *locals.get_mut(index)? = pop!();
            }
            0x3b..=0x4e => {
                let index = usize::from((op - 0x3b) % 4);
                *locals.get_mut(index)? = pop!();
            }
            // Array stores: the stored reference leaves through the element.
            0x4f..=0x56 => {
                let value = pop!();
                analysis.escape(&value);
                pop!();
                let array = pop!();
                self.written(&array, analysis);
            }
            0x57 => {
                pop!();
            }
            0x58 => {
                if !pop!().wide {
                    pop!();
                }
            }
            0x59 => {
                let top = stack.last()?.clone();
                stack.push(top);
            }
            0x5a => {
                let (first, second) = (pop!(), pop!());
                stack.extend([first.clone(), second, first]);
            }
            0x5b => {
                let (first, second) = (pop!(), pop!());
                if second.wide {
                    stack.extend([first.clone(), second, first]);
                } else {
                    let third = pop!();
                    stack.extend([first.clone(), third, second, first]);
                }
            }
            0x5c => {
                let first = pop!();
                if first.wide {
                    stack.extend([first.clone(), first]);
                } else {
                    let second = pop!();
                    stack.extend([second.clone(), first.clone(), second, first]);
                }
            }
            // `dup2_x1`, `dup2_x2`, `jsr`, `ret`: javac does not emit them.
            0x5d | 0x5e | 0xa8 | 0xa9 | 0xc9 => return None,
            0x5f => {
                let (first, second) = (pop!(), pop!());
                stack.extend([first, second]);
            }
            // Arithmetic, in `int long float double` order.
            0x60..=0x73 | 0x7e..=0x83 => {
                let wide = if op < 0x74 {
                    (op - 0x60) % 2 == 1
                } else {
                    (op - 0x7e) % 2 == 1
                };
                drop_push!(2, if wide { Slot::wide() } else { Slot::other() });
            }
            0x74..=0x77 => {}
            0x78..=0x7d => {
                pop!();
            }
            0x85 | 0x87 | 0x8c | 0x8d => drop_push!(1, Slot::wide()),
            0x86 | 0x88 | 0x89 | 0x8b | 0x8e | 0x90..=0x93 => drop_push!(1, Slot::other()),
            0x8a | 0x8f => drop_push!(1, Slot::wide()),
            0x94..=0x98 => drop_push!(2, Slot::other()),
            0x99..=0x9e | 0xc6 | 0xc7 => {
                pop!();
                let target = Self::jump(at, i64::from(self.u2(at + 1)? as i16))?;
                return Some(vec![next, target]);
            }
            0x9f..=0xa6 => {
                pop!();
                pop!();
                let target = Self::jump(at, i64::from(self.u2(at + 1)? as i16))?;
                return Some(vec![next, target]);
            }
            0xa7 => return Some(vec![Self::jump(at, i64::from(self.u2(at + 1)? as i16))?]),
            0xc8 => return Some(vec![Self::jump(at, i64::from(self.i4(at + 1)?))?]),
            0xaa | 0xab => {
                pop!();
                let base = (at + 4) & !3;
                let mut targets = vec![Self::jump(at, i64::from(self.i4(base)?))?];
                let (first, stride) = if op == 0xaa {
                    (base + 12, 4)
                } else {
                    (base + 12, 8)
                };
                let mut entry = first;
                while entry < next {
                    targets.push(Self::jump(at, i64::from(self.i4(entry)?))?);
                    entry += stride;
                }
                return Some(targets);
            }
            0xac..=0xb0 | 0xbf => {
                let value = pop!();
                analysis.escape(&value);
                return Some(Vec::new());
            }
            0xb1 => return Some(Vec::new()),
            0xb2 => {
                let field = self.class.field_ref(self.u2(at + 1)?).ok()?;
                let slot = match analysis.candidate(&field) {
                    Some(index) => Slot::of(index),
                    None if matches!(field.descriptor.as_str(), "J" | "D") => Slot::wide(),
                    None => Slot::other(),
                };
                stack.push(slot);
            }
            0xb3 => {
                let field = self.class.field_ref(self.u2(at + 1)?).ok()?;
                let value = pop!();
                analysis.put_static(&field, &value, self.clinit);
            }
            0xb4 => {
                let field = self.class.field_ref(self.u2(at + 1)?).ok()?;
                let wide = matches!(field.descriptor.as_str(), "J" | "D");
                drop_push!(1, if wide { Slot::wide() } else { Slot::other() });
            }
            0xb5 => {
                let value = pop!();
                analysis.escape(&value);
                pop!();
            }
            0xb6..=0xb9 => {
                let callee = self.class.method_ref(self.u2(at + 1)?).ok()?;
                self.invoke(at, op, &callee, stack, analysis)?;
            }
            0xba => {
                let descriptor = self
                    .class
                    .invoke_dynamic_descriptor(self.u2(at + 1)?)
                    .ok()?;
                for _ in jdk_string_builder::parameters(&descriptor) {
                    let argument = pop!();
                    analysis.escape(&argument);
                }
                push_result(&descriptor, stack);
            }
            0xbc | 0xbd => {
                pop!();
                stack.push(analysis.site(self.method, at));
            }
            0xc5 => {
                for _ in 0..self.u1(at + 3)? {
                    pop!();
                }
                stack.push(analysis.site(self.method, at));
            }
            0xbe | 0xc1 => drop_push!(1, Slot::other()),
            // `checkcast` keeps the reference.
            0xc0 => {}
            0xc2 | 0xc3 => {
                pop!();
            }
            _ => return None,
        }
        Some(vec![next])
    }

    fn invoke(
        &self,
        at: usize,
        op: u8,
        callee: &MethodRef,
        stack: &mut Vec<Slot>,
        analysis: &mut Analysis<'_>,
    ) -> Option<()> {
        let parameters: Vec<_> = jdk_string_builder::parameters(&callee.descriptor)
            .into_iter()
            .collect();
        let mut arguments = Vec::with_capacity(parameters.len());
        for _ in &parameters {
            arguments.push(stack.pop()?);
        }
        arguments.reverse();
        let receiver = if op == 0xb8 { None } else { Some(stack.pop()?) };
        let library = (self.jdk)(&callee.owner);
        let name = callee.name.as_str();
        if op == 0xb6 && callee.owner.starts_with('[') && name == "clone" {
            stack.push(analysis.site(self.method, at));
            return Some(());
        }
        if op == 0xb8 && library && callee.owner == "java/util/Arrays" {
            let reads = matches!(
                name,
                "copyOf"
                    | "copyOfRange"
                    | "toString"
                    | "deepToString"
                    | "equals"
                    | "deepEquals"
                    | "hashCode"
                    | "deepHashCode"
                    | "stream"
                    | "fill"
                    | "sort"
                    | "binarySearch"
                    | "mismatch"
                    | "compare"
            );
            for (argument, parameter) in arguments.iter().zip(&parameters) {
                // An `Object` parameter (`fill`'s value) keeps the reference.
                if !(reads && parameter.starts_with('[')) {
                    analysis.escape(argument);
                }
            }
            if matches!(name, "fill" | "sort") {
                self.written(arguments.first()?, analysis);
            }
            if matches!(name, "copyOf" | "copyOfRange") {
                stack.push(analysis.site(self.method, at));
            } else {
                push_result(&callee.descriptor, stack);
            }
            return Some(());
        }
        if op == 0xb8 && library && callee.owner == "java/lang/System" && name == "arraycopy" {
            self.written(arguments.get(2)?, analysis);
            return Some(());
        }
        for argument in receiver.iter().chain(&arguments) {
            analysis.escape(argument);
        }
        if op == 0xb8 && self.is_enum_values(callee) {
            stack.push(analysis.site(self.method, at));
        } else {
            push_result(&callee.descriptor, stack);
        }
        Some(())
    }

    /// The elements of `array` are stored to here.
    fn written(&self, array: &Slot, analysis: &mut Analysis<'_>) {
        if !self.clinit {
            analysis.escape(array);
        }
    }

    /// An enum's own `values()`: `getstatic $VALUES; invokevirtual clone;
    /// checkcast; areturn`, a new array each time.
    fn is_enum_values(&self, callee: &MethodRef) -> bool {
        callee.name == "values"
            && callee.descriptor == format!("()[L{};", callee.owner)
            && (self.lookup)(&callee.owner).is_some_and(|class| {
                class
                    .method(&callee.name, &callee.descriptor)
                    .and_then(|method| method.code.as_ref())
                    .is_some_and(|code| {
                        code.len() == 10
                            && code[0] == 0xb2
                            && code[3] == 0xb6
                            && code[6] == 0xc0
                            && code[9] == 0xb0
                            && class
                                .method_ref(u16::from_be_bytes([code[4], code[5]]))
                                .is_ok_and(|clone| {
                                    clone.name == "clone" && clone.owner.starts_with('[')
                                })
                    })
            })
    }
}

fn push_result(descriptor: &str, stack: &mut Vec<Slot>) {
    match return_desc(descriptor) {
        "V" => {}
        "J" | "D" => stack.push(Slot::wide()),
        _ => stack.push(Slot::other()),
    }
}

/// Join `from` into the state at `to`, queueing it when it changed. `None` when
/// the stacks cannot be joined.
fn merge(
    states: &mut BTreeMap<usize, State>,
    pending: &mut BTreeSet<usize>,
    to: usize,
    from: State,
) -> Option<()> {
    let Some(state) = states.get_mut(&to) else {
        states.insert(to, from);
        pending.insert(to);
        return Some(());
    };
    if state.stack.len() != from.stack.len() {
        return None;
    }
    let mut changed = false;
    for (slot, other) in state
        .stack
        .iter_mut()
        .chain(&mut state.locals)
        .zip(from.stack.iter().chain(&from.locals))
    {
        changed |= slot.join(other);
    }
    if changed {
        pending.insert(to);
    }
    Some(())
}
