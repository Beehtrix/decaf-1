//! What reaches a sorted collection through something else: a map's views, an unmodifiable
//! wrapper, another collection's bulk call; and whether a comparison shows more than its answer.

use super::*;
use std::slice::from_ref;

const CONTAINS: &str = "(Ljava/lang/Object;)Z";
const ENTRY: &str = "java/util/Map$Entry";

impl<H: Host> Runtime<'_, H> {
    /// `marker` without the unmodifiable views around it.
    pub(crate) fn behind_unmodifiable(&self, marker: &str) -> String {
        let mut marker = marker.to_owned();
        while let Some(source) = self.host.unmodifiable_view_source(&marker) {
            marker = source;
        }
        marker
    }

    /// The sorted map whose `keySet()`, `values()` or `entrySet()` `marker` is, itself or
    /// behind unmodifiable views of the view or of the map, and which of the three.
    pub(crate) fn sorted_view(&self, marker: &str) -> Option<(Value, String)> {
        let view = self.behind_unmodifiable(marker);
        let kind = self.host.view_copy_kind(&view)?;
        let source = self.behind_unmodifiable(&self.host.view_copy_source(&view)?);
        let map = crate::runtime::jar_object::stored_value(&source);
        self.is_sorted_collection(&map).then_some((map, kind))
    }

    /// Whether `value` is a set that finds by comparing: a sorted set or a sorted map's
    /// `keySet()`, itself or behind unmodifiable views.
    pub(crate) fn finds_by_order(&self, value: &Value) -> bool {
        let Some(marker) = expect_ref(value) else {
            return false;
        };
        let inner = crate::runtime::jar_object::stored_value(&self.behind_unmodifiable(marker));
        self.tree_kind(&inner).is_some_and(|kind| !kind.map)
            || self
                .sorted_view(marker)
                .is_some_and(|(_, kind)| kind == "keySet")
    }

    fn set_contains(&mut self, set: &Value, element: &Value) -> Result<bool, NativeError> {
        let found = self.call_virtual(
            crate::runtime::jdk_call::Site::Interface,
            "java/util/Set",
            "contains",
            CONTAINS,
            set,
            from_ref(element),
        )?;
        Ok(found != Value::Int(0))
    }

    /// `contains` and `containsAll` of a sorted map's view, which ask the map and so may
    /// throw: a `null`, a key of another class. `Ok(None)`: the host answers.
    pub(crate) fn sorted_view_contains(
        &mut self,
        r: &MethodRef,
        marker: &str,
        argument: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let Some((map, kind)) = self.sorted_view(marker) else {
            return Ok(None);
        };
        // A `TreeMap`'s `values()` compares with `equals` only, as the host does.
        if kind == "values" && !self.is_skip_list(&map) {
            return Ok(None);
        }
        let wanted = match r.name.as_str() {
            "contains" => vec![argument.clone()],
            _ if *argument == Value::Ref(None) => {
                return Err(NativeError::UncaughtException {
                    class: "java/lang/NullPointerException".into(),
                    message: Some(
                        r#"Cannot invoke "java.util.Collection.iterator()" because "c" is null"#
                            .into(),
                    ),
                    frame: None,
                });
            }
            _ if self.host_collection_kind(argument).is_none() => return Ok(None),
            _ => self.collection_elements(argument)?,
        };
        // Where the answer depends on which element comes first, so must the order.
        // A `keySet()` asks the comparator only, which takes objects of one class alike.
        let mixed = wanted.windows(2).any(|pair| {
            std::mem::discriminant(&pair[0]) != std::mem::discriminant(&pair[1])
                || crate::runtime::jar_object::object_class(&pair[0])
                    != crate::runtime::jar_object::object_class(&pair[1])
                || (kind != "keySet"
                    && self.equality_of(&pair[0]) != object_methods::Equality::Platform)
        });
        if mixed && !self.iteration_order_known(argument) {
            self.host.unknown_operand_call(r)?;
        }
        for element in wanted {
            let found = match kind.as_str() {
                "keySet" => self.ask_map(&map, "containsKey", CONTAINS, &element)? != Value::Int(0),
                "values" => {
                    if element == Value::Ref(None) {
                        return Err(thrown("java/lang/NullPointerException"));
                    }
                    self.ask_map(&map, "containsValue", CONTAINS, &element)? != Value::Int(0)
                }
                _ => self.entry_set_contains(&map, &element)?,
            };
            if !found {
                return Ok(Some(Value::Int(0)));
            }
        }
        Ok(Some(Value::Int(1)))
    }

    fn ask_map(
        &mut self,
        map: &Value,
        name: &str,
        descriptor: &str,
        key: &Value,
    ) -> Result<Value, NativeError> {
        let site = crate::runtime::jdk_call::Site::Interface;
        self.call_virtual(site, "java/util/Map", name, descriptor, map, from_ref(key))
    }

    /// `entrySet().contains`: `get` of the entry's key, and the values compared.
    fn entry_set_contains(&mut self, map: &Value, element: &Value) -> Result<bool, NativeError> {
        if !self.java_instance_of(element, ENTRY)? {
            return Ok(false);
        }
        let read = |this: &mut Self, name| {
            let site = crate::runtime::jdk_call::Site::Interface;
            this.call_virtual(site, ENTRY, name, "()Ljava/lang/Object;", element, &[])
        };
        // A `TreeMap` reads the value first; a skip list only once it has found the key.
        let skip = self.is_skip_list(map);
        let early = match skip {
            true => None,
            false => Some(read(self, "getValue")?),
        };
        let key = read(self, "getKey")?;
        const GET: &str = "(Ljava/lang/Object;)Ljava/lang/Object;";
        let found = self.ask_map(map, "get", GET, &key)?;
        let value = match early {
            Some(value) => value,
            None if found == Value::Ref(None) => return Ok(false),
            None => read(self, "getValue")?,
        };
        // The stored value is asked, whatever the argument's is. Only a `TreeMap` holds
        // `null`, which a key mapped to it matches against `null`.
        Ok(match found {
            Value::Ref(None) => {
                value == Value::Ref(None)
                    && self.ask_map(map, "containsKey", CONTAINS, &key)? != Value::Int(0)
            }
            found => self.java_equals(&found, &value)?,
        })
    }

    /// `equals` of a skip list's set, `keySet()` or `entrySet()`: `containsAll(o) &&
    /// o.containsAll(this)`, with no look at the sizes. `Ok(None)`: the receiver is not one
    /// of them, or what `o` is is not known.
    pub(crate) fn skip_set_equals(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        other: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let Some(marker) = expect_ref(receiver) else {
            return Ok(None);
        };
        let set = self
            .tree_kind(receiver)
            .is_some_and(|kind| kind.concurrent && !kind.map);
        let view = self.host.view_copy_source(marker).is_some()
            && self
                .sorted_view(marker)
                .is_some_and(|(map, kind)| kind != "values" && self.is_skip_list(&map));
        if !set && !view {
            return Ok(None);
        }
        if other == receiver {
            return Ok(Some(Value::Int(1)));
        }
        match self.host_collection_kind(other) {
            Some(CollectionKind::Set) => {}
            Some(_) => return Ok(Some(Value::Int(0))),
            None => return Ok((*other == Value::Ref(None)).then_some(Value::Int(0))),
        }
        let others = self.collection_elements(other)?;
        let runs_jar = others
            .iter()
            .any(|value| self.equality_of(value) != object_methods::Equality::Platform);
        if others.len() > 1 && runs_jar && !self.iteration_order_known(other) {
            self.host.unknown_operand_call(r)?;
        }
        for (holder, walked) in [(receiver, other), (other, receiver)] {
            for element in self.collection_elements(walked)? {
                match self.set_contains(holder, &element) {
                    Ok(true) => {}
                    Ok(false) => return Ok(Some(Value::Int(0))),
                    Err(NativeError::UncaughtException { class, .. })
                        if class == "java/lang/ClassCastException"
                            || class == "java/lang/NullPointerException" =>
                    {
                        return Ok(Some(Value::Int(0)));
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(Some(Value::Int(1)))
    }

    /// What only reads, on a sorted map's view or on an unmodifiable view of a sorted
    /// collection. The wrapper asks what it wraps, which sees later writes and throws what
    /// the collection throws.
    pub(crate) fn invoke_sorted_wrapper(
        &mut self,
        r: &MethodRef,
        opcode: u8,
        receiver: Option<&Value>,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        if !matches!(opcode, 0xb6 | 0xb9)
            || !matches!(
                r.name.as_str(),
                "contains"
                    | "containsAll"
                    | "containsKey"
                    | "containsValue"
                    | "get"
                    | "getOrDefault"
                    | "forEach"
                    | "equals"
            )
        {
            return Ok(None);
        }
        let Some((receiver, marker)) = receiver.and_then(|it| Some((it, expect_ref(it)?))) else {
            return Ok(None);
        };
        if let ("contains" | "containsAll", [argument]) = (r.name.as_str(), args)
            && let Some(found) = self.sorted_view_contains(r, marker, argument)?
        {
            return Ok(Some(found));
        }
        let inner = self.behind_unmodifiable(marker);
        let wrapped = inner != *marker;
        let inner = match wrapped {
            true => crate::runtime::jar_object::stored_value(&inner),
            false => receiver.clone(),
        };
        if let ("equals", [other]) = (r.name.as_str(), args) {
            if other == receiver {
                return Ok((wrapped || self.sorted_view(marker).is_some()).then_some(Value::Int(1)));
            }
            if let Some(equal) = self.skip_set_equals(r, &inner, other)? {
                return Ok(Some(equal));
            }
        }
        if !wrapped {
            return Ok(None);
        }
        let sorted = if self.tree_kind(&inner).is_some() {
            inner.clone()
        } else {
            match self.sorted_view(marker) {
                Some((map, _)) => map,
                None => return Ok(None),
            }
        };
        // A `TreeMap`'s `forEach` through a view is another loop than its own.
        if r.name == "forEach" && !self.is_skip_list(&sorted) {
            return Ok(None);
        }
        let site = crate::runtime::jdk_call::Site::Interface;
        self.call_virtual(site, &r.owner, &r.name, &r.descriptor, &inner, args)
            .map(Some)
    }

    /// One step of a walk down `tree`: `key` against the node `at`. A skip list compares
    /// what its random levels decide, which [`Self::note_skip_order`] counts.
    pub(super) fn tree_step(
        &mut self,
        tree: &RedBlackTree,
        comparator: &Option<Value>,
        key: &Value,
        at: usize,
        walk: Walk,
    ) -> Result<i32, NativeError> {
        // With one key ever, how often Java asks shows in the answer of this one step:
        // once on a flat list, else as its levels make it.
        let one_key = tree.one_key();
        if !one_key && tree.root == Some(at) {
            self.note_skip_order(tree, comparator, key)?;
        }
        let cmp = self.tree_compare(comparator, key, &tree.node(at).key.clone())?;
        if one_key && tree.levels != Levels::Flat && !walk.asks_once(cmp.cmp(&0)) {
            self.note_skip_order(tree, comparator, key)?;
        }
        Ok(cmp)
    }

    /// A skip list asks as often as its random levels make it, so a comparison that does
    /// more than answer shows a count the tree cannot know: counted.
    pub(super) fn note_skip_order(
        &mut self,
        tree: &RedBlackTree,
        comparator: &Option<Value>,
        key: &Value,
    ) -> Result<(), NativeError> {
        if !tree.skip {
            return Ok(());
        }
        let class = self.interpreted_object_class(key);
        let read = || quiet::Quiet::new(self).order(comparator.as_ref(), key);
        // One reading serves a list: its keys are mostly of one class.
        let (read_for, verdict) = tree.quiet.get_or_init(|| (class.clone(), read()));
        let verdict = if *read_for == class { *verdict } else { read() };
        if verdict {
            return Ok(());
        }
        let (owner, name, descriptor) = match comparator {
            Some(_) => (
                "java/util/Comparator",
                "compare",
                "(Ljava/lang/Object;Ljava/lang/Object;)I",
            ),
            None => ("java/lang/Comparable", "compareTo", "(Ljava/lang/Object;)I"),
        };
        self.host.unknown_operand_call(&MethodRef {
            owner: owner.into(),
            name: name.into(),
            descriptor: descriptor.into(),
        })?;
        Ok(())
    }
}
