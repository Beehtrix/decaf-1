//! JDK 21's `SequencedCollection` members on the lists the host models:
//! `getFirst`, `getLast`, `removeFirst`, `removeLast`, `addFirst`, `addLast`
//! and `reversed`.
//!
//! These used to be answered only for a queue owner, so `List#getFirst` fell
//! through to the neutral `null` (collective's `ArrayBackedEvent#rebuildInvoker`
//! read a field of that null). What JDK 27 does, measured on OpenJDK 27 for
//! `ArrayList`, `LinkedList`, `List.of` and `Collections.unmodifiableList`:
//!
//! - `getFirst`/`getLast` on an empty list throw `NoSuchElementException` with
//!   no message, on every kind;
//! - `removeFirst`/`removeLast` on a `List.of` list throw
//!   `UnsupportedOperationException` even when it is empty (the immutable
//!   list overrides them). On an unmodifiable *view* the default method runs:
//!   empty is `NoSuchElementException`, otherwise `remove(0)` is
//!   `UnsupportedOperationException`;
//! - `addFirst`/`addLast` are `add(0, e)`/`add(e)`, so unmodifiable lists
//!   throw `UnsupportedOperationException`;
//! - `reversed()` is a live view (`ReverseOrderListView$Rand`, without
//!   `$Rand` over a list that is no `RandomAccess` `subList`, or
//!   `LinkedList$ReverseOrderLinkedListView` for a `LinkedList`; JDK 25 makes
//!   that of a synchronized list another synchronized list). It reads its list
//!   backwards, writes through to it at the mirrored position when the list is
//!   modifiable (`view.add(e)` is `list.addFirst(e)`), throws
//!   `UnsupportedOperationException` for every mutator when it is not, and
//!   `view.reversed()` is the list itself. `removeIf`, `replaceAll` and `sort`
//!   are the list's own.
//!
//! A view write this module does not map is counted, not guessed. So is
//! `reversed()` of a list kind whose view class is not listed above
//! (`CopyOnWriteArrayList`'s own view, a fastutil list).

use super::*;

const LINKED_VIEW: &str = "java/util/LinkedList$ReverseOrderLinkedListView";
const RANDOM_ACCESS_VIEW: &str = "java/util/ReverseOrderListView$Rand";
/// A reversed view's `subList`, which JDK 25 does not make `RandomAccess`.
const SUB_VIEW: &str = "java/util/ReverseOrderListView";

fn no_such_element() -> NativeError {
    NativeError::UncaughtException {
        class: "java/util/NoSuchElementException".into(),
        message: None,
        frame: None,
    }
}

pub(crate) fn unsupported() -> NativeError {
    NativeError::UncaughtException {
        class: "java/lang/UnsupportedOperationException".into(),
        message: None,
        frame: None,
    }
}

/// The supertypes `instanceof` sees for a reversed view.
pub(crate) fn supertypes(class: &str) -> &'static [&'static str] {
    match class {
        RANDOM_ACCESS_VIEW => &[
            "java/util/List",
            "java/util/SequencedCollection",
            "java/util/Collection",
            "java/lang/Iterable",
            "java/util/RandomAccess",
        ],
        SUB_VIEW => &[
            "java/util/List",
            "java/util/SequencedCollection",
            "java/util/Collection",
            "java/lang/Iterable",
        ],
        LINKED_VIEW => &[
            "java/util/LinkedList",
            "java/util/AbstractSequentialList",
            "java/util/AbstractList",
            "java/util/AbstractCollection",
            "java/util/List",
            "java/util/Deque",
            "java/util/Queue",
            "java/util/SequencedCollection",
            "java/util/Collection",
            "java/lang/Iterable",
            "java/lang/Cloneable",
            "java/io/Serializable",
            "java/io/Externalizable",
        ],
        _ => &[],
    }
}

/// Whether `class` is one of the reversed view classes.
pub(crate) fn is_view_class(class: &str) -> bool {
    matches!(class, LINKED_VIEW | RANDOM_ACCESS_VIEW | SUB_VIEW)
}

impl<H: Host> Runtime<'_, H> {
    /// What the synchronized wrapper `list` holds, with every such wrapper peeled off.
    fn synchronized_base(&self, list: &Value) -> Option<Value> {
        let mut base = self.host.synchronized_wrapped(list)?;
        for _ in 0..MAX_SUPERCLASS_WALK {
            match self.host.synchronized_wrapped(&base) {
                Some(inner) => base = inner,
                None => break,
            }
        }
        Some(base)
    }

    /// `removeIf`, `replaceAll` and `sort` of a reversed view are its list's
    /// own (JDK 25: the callback sees the list's order, `removeIf` and
    /// `modCount` behave as the list's, and `sort` takes the reverse
    /// comparator). Answers the list to call, rewriting `sort`'s comparator;
    /// over `List.of` and its like, all three throw. Over
    /// `Collections.emptyList`/`singletonList` every write is the list's own.
    pub(crate) fn redirect_reversed_view(
        &mut self,
        r: &MethodRef,
        receiver: &mut Option<Value>,
        args: &mut Vec<Value>,
    ) -> Result<(), NativeError> {
        let list_sort = r.name == "sort" && r.descriptor == "(Ljava/util/Comparator;)V";
        let static_call = receiver.is_none() && r.owner == "java/util/Collections";
        let collections_sort = static_call && r.name == "sort";
        let by_callback = list_sort
            || collections_sort
            || (r.name == "removeIf" && r.descriptor == "(Ljava/util/function/Predicate;)Z")
            || (r.name == "replaceAll" && r.descriptor == "(Ljava/util/function/UnaryOperator;)V");
        let static_write =
            static_call && matches!(r.name.as_str(), "reverse" | "swap" | "fill" | "shuffle");
        if !by_callback && !static_write {
            return Ok(());
        }
        // A synchronized wrapper makes the same call to the list it wraps. For a `subList`
        // that call is counted; the wrapper's own `reverse` and natural `sort` are exact.
        let in_natural_order = args.get(1).is_none_or(|order| *order == Value::Ref(None));
        if static_call
            && let Some(wrapped) = args.first().and_then(|list| self.synchronized_base(list))
            && expect_ref(&wrapped).is_some_and(|marker| {
                self.host.sub_list_link(marker).is_none()
                    || !(r.name == "reverse" || collections_sort && in_natural_order)
            })
            && let Some(list) = args.first_mut()
        {
            *list = wrapped;
        }
        let Some(marker) = receiver
            .as_ref()
            .or_else(|| args.first().filter(|_| static_call))
            .and_then(expect_ref)
        else {
            return Ok(());
        };
        let under = self.peel_reversed(marker);
        if under.starts_with("java/util/AbstractList$RandomAccessSubList#")
            && let Some(values) = self.host.collections_elements(&under)
        {
            return self.fixed_range_callback(r, receiver, args, &under, &values);
        }
        if under == *marker {
            return Ok(());
        }
        let fixed = self.host.collection_contents_fixed(&under);
        // Over `Collections.emptyList`/`singletonList` the call is that of a
        // list with the same elements. Its `sort`, `reverse` and `shuffle`
        // move nothing, so those of a copy are the same; a `subList` of one
        // still sorts by `set`, which throws.
        let same = if fixed {
            let moves_nothing = self.host.sub_list_link(&under).is_none()
                && self
                    .host_collection_class(&crate::runtime::jar_object::stored_value(&under))
                    .is_some_and(|class| !class.ends_with("SubList"))
                && (list_sort
                    || collections_sort
                    || matches!(r.name.as_str(), "reverse" | "shuffle"));
            self.host.collections_equivalent(&under, moves_nothing)
        } else {
            None
        };
        if let Some(same) = same {
            match receiver {
                Some(receiver) => *receiver = same,
                None => {
                    if let Some(first) = args.first_mut() {
                        *first = same;
                    }
                }
            }
            return Ok(());
        }
        if static_write {
            return Ok(());
        }
        if fixed {
            return Err(unsupported());
        }
        // `ArrayList.SubList` and `AbstractList.SubList` sort by `set`, which
        // is exact to write through, unlike a `sort` called on them directly.
        if (list_sort || collections_sort) && self.host.sub_list_link(&under).is_some() {
            self.host.note_view_sort(Some(under.clone()));
        }
        // An odd number of views reverses the order once.
        let mut at = marker.clone();
        let mut backwards = false;
        while let Some(base) = self.host.reversed_view_source(&at) {
            backwards = !backwards;
            at = base;
        }
        let list = crate::runtime::jar_object::stored_value(&under);
        let comparator = usize::from(collections_sort);
        if backwards
            && (list_sort || collections_sort)
            && let Some(given) = args.get(comparator).cloned().or_else(|| {
                // `Collections.sort(view)` sorts by natural order.
                collections_sort.then_some(Value::Ref(None))
            })
        {
            let reversed = jdk_stream::reverse_of(&given);
            match args.get_mut(comparator) {
                Some(slot) => *slot = reversed,
                None => args.push(reversed),
            }
        }
        match receiver {
            Some(receiver) => *receiver = list,
            None => {
                if let Some(first) = args.first_mut() {
                    *first = list;
                }
            }
        }
        Ok(())
    }
}

impl<H: Host> Runtime<'_, H> {
    /// `removeIf`, `replaceAll`, `sort` and the like of a `subList` of
    /// `Collections.emptyList`/`singletonList`, holding `values`: the
    /// `AbstractList` defaults, which call the jar code and throw only when
    /// they come to write. A call that ends in nothing goes on to an empty
    /// list.
    fn fixed_range_callback(
        &mut self,
        r: &MethodRef,
        receiver: &mut Option<Value>,
        args: &mut [Value],
        under: &str,
        values: &[Value],
    ) -> Result<(), NativeError> {
        let operand = args.get(usize::from(receiver.is_none())).cloned();
        let writes = match (r.name.as_str(), values.first()) {
            _ if operand == Some(Value::Ref(None))
                && matches!(r.name.as_str(), "removeIf" | "replaceAll") =>
            {
                return Ok(());
            }
            ("removeIf", Some(value)) => match &operand {
                Some(predicate) => self.predicate_holds(predicate, value)?,
                None => return Ok(()),
            },
            ("replaceAll", Some(value)) => {
                let Some(operator) = &operand else {
                    return Ok(());
                };
                self.run_functional(
                    (
                        "java/util/function/UnaryOperator",
                        "apply",
                        "(Ljava/lang/Object;)Ljava/lang/Object;",
                    ),
                    operator,
                    std::slice::from_ref(value),
                )?;
                true
            }
            // Nothing to replace: the range's own `replaceAll` answers.
            ("replaceAll", None) => {
                *receiver = Some(crate::runtime::jar_object::stored_value(under));
                return Ok(());
            }
            ("sort", Some(_)) => true,
            ("fill" | "swap", _) => return Ok(()),
            _ => false,
        };
        if writes {
            return Err(unsupported());
        }
        let Some(empty) = self.host.empty_list_copy() else {
            return Ok(());
        };
        match receiver {
            Some(receiver) => *receiver = empty,
            None => {
                if let Some(first) = args.first_mut() {
                    *first = empty;
                }
            }
        }
        Ok(())
    }
}

impl StdHost {
    /// What a write of a view over `marker` can be made on instead, for the
    /// `Collections` lists of at most one element: a list of the same class
    /// and elements, or a copy where the call moves nothing.
    pub(crate) fn collections_equivalent_of(
        &mut self,
        marker: &str,
        moves_nothing: bool,
    ) -> Option<Value> {
        let values = self.same_order_elements(marker)?;
        if moves_nothing {
            return Some(self.new_collection("java/util/ArrayList", values));
        }
        let name = if values.is_empty() {
            "emptyList"
        } else {
            "singletonList"
        };
        Some(self.factory_unmodifiable("java/util/Collections", name, "list", values))
    }

    /// The list under `marker` with every reversed view peeled off (`marker`
    /// itself for anything else).
    pub(crate) fn under_reversed_views<'a>(&'a self, mut marker: &'a str) -> &'a str {
        for _ in 0..self.reversed_views.len() {
            match self.reversed_views.get(self.synchronized_target(marker)) {
                Some((base, _)) => marker = base,
                None => break,
            }
        }
        marker
    }

    /// The elements a reversed view reads: its list's current ones, backwards.
    pub(crate) fn reversed_view_values(&self, marker: &str) -> Option<Vec<Value>> {
        let (base, _) = self.reversed_views.get(marker)?;
        let mut values =
            host_collection_values(self, &crate::runtime::jar_object::stored_value(base)).ok()?;
        values.reverse();
        Some(values)
    }

    /// `reversed.subList(from, to)`: Java's is the reversed view of the
    /// list's own `subList`, so it searches, refuses writes and rejects
    /// `null` as that sub-list does.
    pub(crate) fn reversed_sub_list(
        &mut self,
        r: &MethodRef,
        view: &str,
        base: &str,
        from: i32,
        to: i32,
    ) -> Result<Value, NativeError> {
        let size = self.reversed_view_values(view).map_or(0, |v| v.len()) as i32;
        if from < 0 || to > size || from > to {
            return Err(NativeError::UncaughtException {
                class: "java/lang/IndexOutOfBoundsException".into(),
                message: Some(format!(
                    "Range [{from}, {to}) out of bounds for length {size}"
                )),
                frame: None,
            });
        }
        let base = crate::runtime::jar_object::stored_value(base);
        let Some(marker) = expect_ref(&base).cloned() else {
            return self.unknown_host_call(r);
        };
        let range = [Value::Int(size - to), Value::Int(size - from)];
        let made = self.sub_list(r, &marker, &range)?;
        let Some(made) = expect_ref(&made).cloned() else {
            return self.unknown_host_call(r);
        };
        let modifiable = !self.unmodifiable_collections.contains_key(&made);
        if modifiable {
            // The sub-list is its list's own, linked as `list.subList` links
            // one (`mod_count.rs`): a `set` shows through, and a structural
            // change is seen.
            let link = crate::runtime::mod_count::SubListLink::new(
                &marker,
                (size - to) as usize,
                (to - from) as usize,
                Host::mod_stamp(self, &marker),
            );
            Host::store_sub_list_link(self, &made, Some(link));
        }
        let made = self.reversed_view_of(SUB_VIEW, &made, modifiable);
        self.keep_synchronized_class(view, &made);
        Ok(made)
    }

    /// A sequenced member on a list, or `None` for anything else.
    pub(crate) fn sequenced_member(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        marker: &str,
        args: &[Value],
    ) -> Option<Result<Value, NativeError>> {
        // A view's mutator goes to its list under whichever list-like owner
        // it is called (`Collection.add`, `Deque.push`): the view keeps no
        // elements of its own.
        if (is_list_like_owner(&r.owner) || r.owner == "java/util/SequencedCollection")
            && let Some((base, modifiable)) = self.reversed_views.get(marker).cloned()
            && let Some(answer) = self.reversed_member(r, &base, modifiable, args)
        {
            return Some(answer);
        }
        if !is_list_owner(&r.owner) && r.owner != "java/util/SequencedCollection" {
            return None;
        }
        let name = r.name.as_str();
        match (name, r.descriptor.as_str()) {
            ("getFirst" | "getLast", "()Ljava/lang/Object;") => {
                Some(self.end_value(receiver, name == "getFirst"))
            }
            ("removeFirst" | "removeLast", "()Ljava/lang/Object;") => {
                Some(self.remove_end(receiver, marker, name == "removeFirst"))
            }
            ("addFirst" | "addLast", "(Ljava/lang/Object;)V") => {
                let value = args.first().cloned().unwrap_or(Value::Ref(None));
                Some(
                    self.add_end(receiver, marker, value, name == "addFirst")
                        .map(|()| Value::Void),
                )
            }
            ("reversed", descriptor) if descriptor.starts_with("()L") => {
                self.reversed(marker).map(Ok)
            }
            _ => None,
        }
    }

    fn end_value(&self, receiver: &Value, first: bool) -> Result<Value, NativeError> {
        let values = host_collection_values(self, receiver)?;
        let end = if first { values.first() } else { values.last() };
        end.cloned().ok_or_else(no_such_element)
    }

    /// The mutable table behind `marker`, seeded from its current elements
    /// (a content-addressed `list/...` result is an `ArrayList`).
    fn mutable_table(
        &mut self,
        receiver: &Value,
        marker: &str,
    ) -> Result<&mut Vec<Value>, NativeError> {
        if !self.mutable_collections.contains_key(marker) {
            let values = host_collection_values(self, receiver)?;
            self.mutable_collections.insert(marker.to_owned(), values);
        }
        Ok(self
            .mutable_collections
            .entry(marker.to_owned())
            .or_default())
    }

    fn remove_end(
        &mut self,
        receiver: &Value,
        marker: &str,
        first: bool,
    ) -> Result<Value, NativeError> {
        match self.unmodifiable_collections.get(marker) {
            // `List.of`: the immutable list's own override.
            Some(None) => return Err(unsupported()),
            // A view: the default method's emptiness check, then `remove`.
            Some(Some(_)) => {
                return Err(if host_collection_values(self, receiver)?.is_empty() {
                    no_such_element()
                } else {
                    unsupported()
                });
            }
            None => {}
        }
        let values = self.mutable_table(receiver, marker)?;
        if values.is_empty() {
            return Err(no_such_element());
        }
        Ok(if first {
            values.remove(0)
        } else {
            values.pop().unwrap_or(Value::Ref(None))
        })
    }

    fn add_end(
        &mut self,
        receiver: &Value,
        marker: &str,
        value: Value,
        first: bool,
    ) -> Result<(), NativeError> {
        if self.unmodifiable_collections.contains_key(marker) {
            return Err(unsupported());
        }
        let values = self.mutable_table(receiver, marker)?;
        if first {
            values.insert(0, value);
        } else {
            values.push(value);
        }
        Ok(())
    }

    /// `list.reversed()`: a view over `marker`, or `None` for a list whose
    /// view class this module does not model.
    fn reversed(&mut self, marker: &str) -> Option<Value> {
        let class = marker.split_once('#').map_or(marker, |(class, _)| class);
        // A `subList` is stored as an `ArrayList` whatever it is in Java.
        let reported = self.sub_list_class_names.get(marker).map(String::as_str);
        let view = match class {
            "java/util/LinkedList" => LINKED_VIEW,
            // Every unmodifiable list the host makes (`java_immutable.rs`),
            // as when they all reported `ListN`.
            "java/util/ArrayList"
            | "java/util/ImmutableCollections$ListN"
            | "java/util/ImmutableCollections$List12"
            | "java/util/ImmutableCollections$SubList"
            | "java/util/Collections$EmptyList"
            | "java/util/Collections$SingletonList"
            | "com/google/common/collect/RegularImmutableList"
            | "com/google/common/collect/SingletonImmutableList" => RANDOM_ACCESS_VIEW,
            _ => return None,
        };
        let view = match reported {
            // A `LinkedList`'s is no `RandomAccess`, so nor is its view.
            Some("java/util/AbstractList$SubList") => SUB_VIEW,
            // `CopyOnWriteArrayList`'s own view, not modelled.
            Some(class) if class.starts_with("java/util/concurrent/") => return None,
            _ => view,
        };
        let made = self.new_reversed_view(marker, view);
        self.keep_synchronized_class(marker, &made);
        Some(made)
    }

    /// A view or a `subList` of a `Collections.synchronized*` list is another
    /// of the same class (`Vector.subList` answers one too).
    fn keep_synchronized_class(&mut self, of: &str, made: &Value) {
        if let Some(class) = self.sub_list_class_names.get(of)
            && class.starts_with("java/util/Collections$Synchronized")
            && let Some(key) = crate::runtime::jar_object::object_key(made)
        {
            self.sub_list_class_names
                .insert(key.to_owned(), class.clone());
        }
    }

    /// A new view, of class `view`, reading `marker` backwards.
    pub(crate) fn new_reversed_view(&mut self, marker: &str, view: &str) -> Value {
        let modifiable = !self.unmodifiable_collections.contains_key(marker);
        self.reversed_view_of(view, marker, modifiable)
    }

    fn reversed_view_of(&mut self, view: &str, marker: &str, modifiable: bool) -> Value {
        let view_marker = crate::runtime::jar_object::collection_key_for(
            view,
            crate::runtime::jar_object::CollectionFamily::Reversed,
            self.next_reversed_view,
        );
        self.next_reversed_view += 1;
        self.reversed_views
            .insert(view_marker.clone(), (marker.to_owned(), modifiable));
        // A view of its own (#156 P14c): `list.reversed() == list.reversed()`
        // is false, as each call makes a new `ReverseOrderListView`.
        crate::runtime::jar_object::collection(view_marker)
    }

    /// A mutator of a view over an immutable list (no other unmodifiable
    /// list has a view here): each throws, but `removeFirst`/`removeLast` of
    /// an empty one is `NoSuchElementException` (JDK 25).
    fn refused_view_mutator(&self, name: &str, base: &str) -> Result<Value, NativeError> {
        let values = host_collection_values(self, &crate::runtime::jar_object::stored_value(base))?;
        Err(
            if matches!(name, "removeFirst" | "removeLast") && values.is_empty() {
                no_such_element()
            } else {
                unsupported()
            },
        )
    }

    /// The elements of `marker` where it is `Collections.emptyList`,
    /// `singletonList` or a `subList` of one.
    pub(crate) fn same_order_elements(&self, marker: &str) -> Option<Vec<Value>> {
        let class = crate::runtime::jar_object::collection_class(marker);
        if self.jdk_list_of.contains(marker)
            || !matches!(self.unmodifiable_collections.get(marker), Some(None))
            || !matches!(
                class,
                "java/util/Collections$EmptyList"
                    | "java/util/Collections$SingletonList"
                    | "java/util/AbstractList$RandomAccessSubList"
            )
        {
            return None;
        }
        let list = crate::runtime::jar_object::stored_value(marker);
        let values = host_collection_values(self, &list).ok()?;
        (values.len() <= 1).then_some(values)
    }

    /// A write to such a list, or to a view or a `subList` of one: nothing
    /// happens where there is nothing to change. `None` for a call not
    /// modelled here; those that compare elements are in `list_equality.rs`.
    pub(crate) fn fixed_write(
        &mut self,
        r: &MethodRef,
        values: &[Value],
        args: &[Value],
    ) -> Option<Result<Value, NativeError>> {
        let Some(argument) = args.first() else {
            return match r.name.as_str() {
                "clear" if values.is_empty() => Some(Ok(Value::Void)),
                "removeFirst" | "removeLast" if values.is_empty() => Some(Err(no_such_element())),
                "clear" | "removeFirst" | "removeLast" => Some(Err(unsupported())),
                _ => None,
            };
        };
        let changes = match (r.name.as_str(), r.descriptor.as_str()) {
            ("addAll", "(Ljava/util/Collection;)Z") if *argument != Value::Ref(None) => {
                match host_collection_values(self, argument) {
                    Ok(added) => !added.is_empty(),
                    Err(error) => return Some(Err(error)),
                }
            }
            ("add" | "addFirst" | "addLast", "(Ljava/lang/Object;)Z" | "(Ljava/lang/Object;)V") => {
                true
            }
            (
                "set" | "remove",
                "(ILjava/lang/Object;)Ljava/lang/Object;" | "(I)Ljava/lang/Object;",
            ) if matches!(argument, Value::Int(0)) && !values.is_empty() => true,
            ("addAll", "(ILjava/util/Collection;)Z")
                if matches!(argument, Value::Int(at) if (0..=values.len() as i64).contains(&i64::from(*at)))
                    && args.get(1).is_some_and(|added| *added != Value::Ref(None)) =>
            {
                match host_collection_values(self, &args[1]) {
                    Ok(added) => !added.is_empty(),
                    Err(error) => return Some(Err(error)),
                }
            }
            ("add", "(ILjava/lang/Object;)V") if matches!(argument, Value::Int(at) if (0..=values.len() as i64).contains(&i64::from(*at))) => {
                true
            }
            _ => return None,
        };
        Some(if changes {
            Err(unsupported())
        } else {
            Ok(Value::Int(0))
        })
    }

    /// A member of a reversed view: a mutator maps onto its list, and
    /// `reversed()` is the list itself. Reads answer `None` and fall through
    /// to the list arms, which read the view backwards.
    fn reversed_member(
        &mut self,
        r: &MethodRef,
        base: &str,
        modifiable: bool,
        args: &[Value],
    ) -> Option<Result<Value, NativeError>> {
        let name = r.name.as_str();
        if name == "reversed" && r.descriptor.starts_with("()L") {
            return Some(Ok(crate::runtime::jar_object::stored_value(base)));
        }
        // The view of a `LinkedList` is a `Deque`: its reads of an end are
        // reads of the list's other end.
        if matches!(name, "peek" | "peekFirst" | "peekLast" | "element")
            && r.descriptor == "()Ljava/lang/Object;"
        {
            let list = crate::runtime::jar_object::stored_value(base);
            return Some(host_collection_values(self, &list).and_then(|values| {
                let end = if name == "peekLast" {
                    values.first()
                } else {
                    values.last()
                };
                match end {
                    Some(end) => Ok(end.clone()),
                    None if name == "element" => Err(no_such_element()),
                    None => Ok(Value::Ref(None)),
                }
            }));
        }
        // Taking from an empty one changes nothing.
        if modifiable
            && matches!(name, "poll" | "pollFirst" | "pollLast" | "pop")
            && r.descriptor == "()Ljava/lang/Object;"
        {
            let list = crate::runtime::jar_object::stored_value(base);
            match host_collection_values(self, &list) {
                Ok(values) if values.is_empty() => {
                    return Some(if name == "pop" {
                        Err(no_such_element())
                    } else {
                        Ok(Value::Ref(None))
                    });
                }
                Ok(_) => {}
                Err(error) => return Some(Err(error)),
            }
        }
        if !java_immutable::is_mutator(name) && !mod_count::may_modify(name) {
            return None;
        }
        if !modifiable {
            return Some(match self.same_order_elements(base) {
                Some(values) => self
                    .fixed_write(r, &values, args)
                    .unwrap_or_else(|| self.unknown_host_call(r)),
                None => self.refused_view_mutator(name, base),
            });
        }
        let list = crate::runtime::jar_object::stored_value(base);
        let value = || args.first().cloned().unwrap_or(Value::Ref(None));
        Some(match (name, r.descriptor.as_str()) {
            ("add", "(Ljava/lang/Object;)Z") => self
                .add_end(&list, base, value(), true)
                .map(|()| Value::Int(1)),
            ("addFirst", "(Ljava/lang/Object;)V") => self
                .add_end(&list, base, value(), false)
                .map(|()| Value::Void),
            ("addLast", "(Ljava/lang/Object;)V") => self
                .add_end(&list, base, value(), true)
                .map(|()| Value::Void),
            ("removeFirst", "()Ljava/lang/Object;") => self.remove_end(&list, base, false),
            ("removeLast", "()Ljava/lang/Object;") => self.remove_end(&list, base, true),
            ("clear", "()V") => self
                .mutable_table(&list, base)
                .map(|values| values.clear())
                .map(|()| Value::Void),
            _ => self.reversed_positional(r, &list, args),
        })
    }

    /// The indexed and bulk writes of a view, made on its list at the
    /// mirrored positions.
    fn reversed_positional(
        &mut self,
        r: &MethodRef,
        list: &Value,
        args: &[Value],
    ) -> Result<Value, NativeError> {
        let size = host_collection_values(self, list)?.len();
        // `args[at]` as an index below `limit`.
        let index = |at: usize, limit: usize| match args.get(at) {
            Some(Value::Int(index)) if (0..limit as i64).contains(&i64::from(*index)) => {
                Some(*index as usize)
            }
            _ => None,
        };
        let int = |value: usize| Value::Int(value as i32);
        let value = |at: usize| args.get(at).cloned().unwrap_or(Value::Ref(None));
        let out_of_bounds = |message: String| NativeError::UncaughtException {
            class: "java/lang/IndexOutOfBoundsException".into(),
            message: Some(message),
            frame: None,
        };
        if let Some(Value::Int(at)) = args.first() {
            let insert = matches!(
                r.descriptor.as_str(),
                "(ILjava/lang/Object;)V" | "(ILjava/util/Collection;)Z"
            );
            let inside = (0..size as i64 + i64::from(insert)).contains(&i64::from(*at));
            match r.descriptor.as_str() {
                "(ILjava/lang/Object;)V" | "(ILjava/util/Collection;)Z" if !inside => {
                    return Err(out_of_bounds(format!("Index: {at}, Size: {size}")));
                }
                "(ILjava/lang/Object;)Ljava/lang/Object;" | "(I)Ljava/lang/Object;" if !inside => {
                    return Err(out_of_bounds(format!(
                        "Index {at} out of bounds for length {size}"
                    )));
                }
                _ => {}
            }
        }
        let call = |name: &str, descriptor: &str| MethodRef {
            owner: "java/util/List".into(),
            name: name.into(),
            descriptor: descriptor.into(),
        };
        match (r.name.as_str(), r.descriptor.as_str()) {
            ("set", "(ILjava/lang/Object;)Ljava/lang/Object;") => {
                if let Some(at) = index(0, size) {
                    return self.invoke_instance(r, list, &[int(size - 1 - at), value(1)]);
                }
            }
            ("add", "(ILjava/lang/Object;)V") => {
                if let Some(at) = index(0, size + 1) {
                    return self.invoke_instance(r, list, &[int(size - at), value(1)]);
                }
            }
            ("remove", "(I)Ljava/lang/Object;") => {
                if let Some(at) = index(0, size) {
                    return self.invoke_instance(r, list, &[int(size - 1 - at)]);
                }
            }
            // The view's first equal element is the list's last. Elements
            // with a jar `equals` never get here (`list_equality.rs`).
            ("remove", "(Ljava/lang/Object;)Z") => {
                let found = self.invoke_instance(
                    &call("lastIndexOf", "(Ljava/lang/Object;)I"),
                    list,
                    args,
                )?;
                return Ok(match found {
                    Value::Int(at) if at >= 0 => {
                        self.invoke_instance(
                            &call("remove", "(I)Ljava/lang/Object;"),
                            list,
                            &[found],
                        )?;
                        Value::Int(1)
                    }
                    _ => Value::Int(0),
                });
            }
            // Which elements go does not depend on the order asked in.
            ("removeAll" | "retainAll", "(Ljava/util/Collection;)Z") => {
                return self.invoke_instance(r, list, args);
            }
            // Appending to the view, one element after another, is inserting
            // them backwards before the list's mirrored position.
            ("addAll", "(Ljava/util/Collection;)Z" | "(ILjava/util/Collection;)Z") => {
                let indexed = r.descriptor.starts_with("(I");
                let at = if indexed {
                    index(0, size + 1)
                } else {
                    Some(size)
                };
                let source = value(usize::from(indexed));
                if let Some(at) = at
                    && source != Value::Ref(None)
                {
                    let added = host_collection_values(self, &source)?;
                    let answer = Value::Int(i32::from(!added.is_empty()));
                    let add = call("add", "(ILjava/lang/Object;)V");
                    for element in added {
                        self.invoke_instance(&add, list, &[int(size - at), element])?;
                    }
                    return Ok(answer);
                }
            }
            _ => {}
        }
        self.unknown_host_call(r)
    }
}
