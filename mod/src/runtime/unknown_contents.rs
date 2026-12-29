//! Lists a counted copy constructor built (`new ArrayList<>(unknown)`), whose
//! contents no model knows (#745).
//!
//! Such a list has no collection row: handing it around, storing it and
//! comparing it by identity are exact and are not counted. A call that needs
//! its elements refuses naming the call that produced them; `clear()` gives it
//! the exact empty row.

use super::*;

impl StdHost {
    /// The unknown list `marker` reads, through any views over it, the call
    /// that produced its contents, and whether one of those views is
    /// unmodifiable.
    pub(crate) fn unknown_contents_root(&self, marker: &str) -> Option<(String, MethodRef, bool)> {
        if self.unknown_contents.is_empty() {
            return None;
        }
        let mut marker = marker.to_owned();
        // As `collection_contents`: each hop follows one row of a view table.
        let hops_bound = self.unmodifiable_collections.len()
            + self.synchronized_views.len()
            + self.reversed_views.len()
            + 1;
        let mut unmodifiable = false;
        for _ in 0..hops_bound {
            let target = self.synchronized_target(&marker).to_owned();
            if let Some((_, call)) = self.unknown_contents.get(&target) {
                return Some((target, call.clone(), unmodifiable));
            }
            marker = if let Some(Some(source)) = self.unmodifiable_collections.get(&target) {
                unmodifiable = true;
                source.clone()
            } else if let Some((base, _)) = self.reversed_views.get(&target) {
                base.clone()
            } else {
                Host::view_copy_source(self, &target)?
            };
        }
        None
    }

    pub(crate) fn clear_unknown_contents(&mut self, marker: &str) {
        let Some((target, _, _)) = self.unknown_contents_root(marker) else {
            return;
        };
        let Some((list_class, _)) = self.unknown_contents.remove(&target) else {
            return;
        };
        let vector = list_class == "java/util/Vector";
        let sized = vector || list_class == "java/util/ArrayList";
        self.mutable_collections.entry(target.clone()).or_default();
        if sized {
            self.mutable_collections.set_capacity(target, 0, vector);
        }
    }
}

/// Why `value` could not be read as a collection.
pub(crate) fn unreadable<H: Host + ?Sized>(host: &H, value: &Value) -> NativeError {
    match jar_object::object_key(value).and_then(|key| host.unknown_contents(key)) {
        Some(call) => NativeError::UnknownValueUsed { call },
        None => not_a_collection(value),
    }
}

impl<H: Host> Runtime<'_, H> {
    pub(crate) fn unknown_contents_of(&self, value: &Value) -> Option<MethodRef> {
        if !self.host.has_unknown_contents() {
            return None;
        }
        self.host.unknown_contents(jar_object::object_key(value)?)
    }

    fn is_unmodifiable_view(&self, value: &Value) -> bool {
        jar_object::object_key(value)
            .is_some_and(|key| self.host.unknown_contents_unmodifiable(key))
    }

    fn is_list_value(&self, value: &Value) -> bool {
        is_unknown_value(value)
            || self.host_collection_kind(value) == Some(object_methods::CollectionKind::List)
            || self.value_instance_of(value, "java/util/List")
    }

    /// `a.equals(b)` where one side holds unknown contents. A list equals
    /// itself and nothing that is no `List`; against another list the answer
    /// needs the contents. `None` leaves the pair to the ordinary rules.
    pub(crate) fn unknown_contents_equals(
        &self,
        a: &Value,
        b: &Value,
    ) -> Result<Option<bool>, NativeError> {
        if !self.host.has_unknown_contents() || *a == Value::Ref(None) {
            return Ok(None);
        }
        let (call, other) = match (self.unknown_contents_of(a), self.unknown_contents_of(b)) {
            (Some(call), _) => (call, b),
            (None, Some(call)) => (call, a),
            (None, None) => return Ok(None),
        };
        if object_methods::identical(a, b) {
            return Ok(Some(true));
        }
        if self.is_list_value(other) {
            return Err(NativeError::UnknownValueUsed { call });
        }
        // A jar object's own `equals` runs; any read it makes refuses.
        Ok(match self.jar_object_class(a) {
            Some(_) => None,
            None => Some(false),
        })
    }

    /// What `value` wraps through any synchronized views, or `value` itself.
    fn synchronized_innermost(&self, value: &Value) -> Value {
        let mut value = value.clone();
        while let Some(wrapped) = self.host.synchronized_wrapped(&value) {
            value = wrapped;
        }
        value
    }

    /// Whether `receiver` is a synchronized view whose call runs a jar class's
    /// own method on the list it wraps. `getClass` and a view's `equals` with
    /// itself stay on the view.
    pub(crate) fn synchronized_runs_jar_body(
        &self,
        r: &MethodRef,
        receiver: &Value,
        args: &[Value],
    ) -> bool {
        if r.name == "getClass" || (r.name == "equals" && args.first() == Some(receiver)) {
            return false;
        }
        let target = self.synchronized_innermost(receiver);
        target != *receiver && self.resolves_to_jar_body(r, 0xb6, Some(&target))
    }

    /// Whether the JDK's own append `r` on `list` calls a method that the
    /// list's jar class overrides.
    fn append_calls_jar_body(&self, r: &MethodRef, list: &Value) -> bool {
        const ADD: (&str, &str) = ("add", "(Ljava/lang/Object;)Z");
        const ADD_AT: (&str, &str) = ("add", "(ILjava/lang/Object;)V");
        let linked = || self.value_instance_of(list, "java/util/LinkedList");
        let (name, descriptor) = match r.name.as_str() {
            "addFirst" if !linked() => ADD_AT,
            "addLast" if !linked() => {
                if self.value_instance_of(list, "java/util/concurrent/CopyOnWriteArrayList") {
                    ADD_AT
                } else {
                    ADD
                }
            }
            "offer" if linked() => ADD,
            "offerFirst" | "push" if linked() => ("addFirst", "(Ljava/lang/Object;)V"),
            "offerLast" if linked() => ("addLast", "(Ljava/lang/Object;)V"),
            "addAll" if r.descriptor == "(Ljava/util/Collection;)Z" && linked() => {
                ("addAll", "(ILjava/util/Collection;)Z")
            }
            _ => return false,
        };
        let called = MethodRef {
            owner: "java/util/List".into(),
            name: name.into(),
            descriptor: descriptor.into(),
        };
        self.resolves_to_jar_body(&called, 0xb6, Some(list))
    }

    /// A list member called on a list of unknown contents, directly, through
    /// a view or through a method reference. `Some` is the exact answer;
    /// `None` lets the ordinary dispatch run it.
    #[inline(never)]
    #[cold]
    pub(crate) fn unknown_contents_member(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some(call) = self.unknown_contents_of(receiver) else {
            return Ok(None);
        };
        let Some(key) = jar_object::object_key(receiver) else {
            return Ok(None);
        };
        let refuse = Err(NativeError::UnknownValueUsed { call });
        // An unmodifiable view throws whatever it holds.
        if self.is_unmodifiable_view(receiver)
            && matches!(
                r.name.as_str(),
                "add"
                    | "addAll"
                    | "addFirst"
                    | "addLast"
                    | "set"
                    | "remove"
                    | "removeAll"
                    | "retainAll"
                    | "removeIf"
                    | "replaceAll"
                    | "sort"
                    | "clear"
            )
        {
            return Ok(None);
        }
        // A jar class's own code would have to run, and would not here: the
        // method itself behind a synchronized view, or one the append calls.
        if (r.name.starts_with("add") || r.name.starts_with("offer") || r.name == "push")
            && (self.synchronized_runs_jar_body(r, receiver, args)
                || self.append_calls_jar_body(r, &self.synchronized_innermost(receiver)))
        {
            return refuse;
        }
        let answer = match (r.name.as_str(), r.descriptor.as_str(), args) {
            // Making a reversed view reads nothing.
            ("getClass", _, _) | ("reversed", _, _) => return Ok(None),
            ("clear", "()V", _) => {
                self.host.clear_unknown_contents_of(key);
                return Ok(None);
            }
            ("equals", "(Ljava/lang/Object;)Z", [other]) => {
                if object_methods::identical(receiver, other) {
                    Value::Int(1)
                } else if self.is_list_value(other) {
                    return refuse;
                } else {
                    Value::Int(0)
                }
            }
            // An append at an end reads nothing and leaves the contents unknown.
            ("add" | "offer" | "offerFirst" | "offerLast", "(Ljava/lang/Object;)Z", _) => {
                Value::Int(1)
            }
            (
                "add" | "addFirst" | "addLast" | "push" | "addElement",
                "(Ljava/lang/Object;)V",
                _,
            )
            | ("add", "(ILjava/lang/Object;)V", [Value::Int(0), _]) => Value::Void,
            (
                "addAll" | "removeAll" | "retainAll" | "containsAll",
                "(Ljava/util/Collection;)Z",
                [Value::Ref(None)],
            )
            | ("addAll", "(ILjava/util/Collection;)Z", [Value::Int(0), Value::Ref(None)]) => {
                return Err(NativeError::UncaughtException {
                    class: "java/lang/NullPointerException".into(),
                    message: None,
                    frame: None,
                });
            }
            // What a counted call did to the source is not known.
            ("addAll" | "removeAll" | "containsAll", "(Ljava/util/Collection;)Z", [source])
            | ("addAll", "(ILjava/util/Collection;)Z", [Value::Int(0), source])
                if self.uncertain_identity_root(source, r).is_some() =>
            {
                return refuse;
            }
            // A source the host holds no elements for is refused too.
            ("addAll", "(Ljava/util/Collection;)Z", [source])
            | ("addAll", "(ILjava/util/Collection;)Z", [Value::Int(0), source]) => {
                let Ok(elements) = runtime_collection_values(self.host, source) else {
                    return refuse;
                };
                Value::Int(i32::from(!elements.is_empty()))
            }
            ("removeAll" | "containsAll", "(Ljava/util/Collection;)Z", [source]) => {
                if !runtime_collection_values(self.host, source).is_ok_and(|v| v.is_empty()) {
                    return refuse;
                }
                Value::Int(i32::from(r.name == "containsAll"))
            }
            _ => return refuse,
        };
        if r.name.starts_with("add") || r.name.starts_with("offer") || r.name == "push" {
            self.host.note_unknown_append(key);
        }
        Ok(Some(answer))
    }

    /// The constructors and static methods given unknown list contents.
    #[inline(never)]
    #[cold]
    pub(crate) fn unknown_contents_static(
        &mut self,
        r: &MethodRef,
        receiver: Option<&Value>,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some((index, call)) = args
            .iter()
            .enumerate()
            .find_map(|(index, arg)| Some((index, self.unknown_contents_of(arg)?)))
        else {
            return Ok(None);
        };
        // Fastutil's lists copy as Java's do.
        let copies_as_list = is_list_owner(&r.owner);
        if r.name == "<init>"
            && (copies_as_list || r.owner.starts_with("java/util/"))
            && r.descriptor.contains("Ljava/util/Collection;")
        {
            if copies_as_list {
                // A copy of an unknown list holds the same unknown contents.
                let Some(key) = receiver.and_then(jar_object::object_key) else {
                    return Ok(None);
                };
                self.host.hold_unknown_contents(key, &r.owner, call);
                return Ok(Some(Value::Void));
            }
            // A hash set counts a source it cannot read. Every other
            // constructor taking the elements (a queue, say) is refused:
            // without them it would pass for empty, or the list for a
            // comparator.
            return match r.owner.as_str() {
                "java/util/HashSet" | "java/util/LinkedHashSet" => Ok(None),
                _ => Err(NativeError::UnknownValueUsed { call }),
            };
        }
        if index == 0
            && r.owner == "java/util/Collections"
            && r.name == "addAll"
            && let Some(array) = args.get(1).and_then(crate::runtime::host_array::array_key)
            && let Some(data) = self.arrays.get(array)
            && let Some(key) = jar_object::object_key(&args[0])
        {
            let added = !data.references().is_empty();
            if added {
                if self.is_unmodifiable_view(&args[0]) {
                    return Err(NativeError::UncaughtException {
                        class: "java/lang/UnsupportedOperationException".into(),
                        message: None,
                        frame: None,
                    });
                }
                // Java calls `add` once per element: a jar class's own `add`
                // would have to run for each.
                let list = self.synchronized_innermost(&args[0]);
                let add = MethodRef {
                    owner: "java/util/List".into(),
                    name: "add".into(),
                    descriptor: "(Ljava/lang/Object;)Z".into(),
                };
                if self.resolves_to_jar_body(&add, 0xb9, Some(&list)) {
                    return Err(NativeError::UnknownValueUsed { call });
                }
            }
            self.host.note_unknown_append(key);
            return Ok(Some(Value::Int(i32::from(added))));
        }
        Ok(None)
    }
}
