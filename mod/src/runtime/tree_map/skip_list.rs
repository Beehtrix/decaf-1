//! What `ConcurrentSkipListMap` and `ConcurrentSkipListSet` do that `TreeMap`
//! and `TreeSet` do not: they refuse every `null`, and a walk or a `compute*`
//! meets what its own callback changed instead of throwing a
//! `ConcurrentModificationException`.
//!
//! The rules were measured on JDK 25, with random changes inside each callback
//! (1.1 million runs):
//!
//! - `ConcurrentSkipListMap.forEach` and `replaceAll`, and `removeIf` on its
//!   `values()` and `entrySet()`, look for the next key when the callback
//!   returns. An iterator already holds the next key with its value, and looks
//!   for the one after it; so do the set's `forEach` and `removeIf`, `forEach`
//!   on the map's views and `removeIf` on its `keySet()`.
//! - From a key that is still there, the next one is the next in the map. From
//!   a removed key too, unless something was inserted since: then it depends on
//!   where the removed node still points, and the call is counted.
//! - `compute`, `computeIfPresent`, `merge` and `replaceAll` store their result
//!   only if the entry still holds the value the function was given, and run
//!   the function again if not. `computeIfAbsent` keeps a value the function
//!   put itself.

use super::*;
use std::sync::Arc;

fn null_pointer() -> NativeError {
    thrown("java/lang/NullPointerException")
}

fn null_pointer_because(message: &str) -> NativeError {
    NativeError::UncaughtException {
        class: "java/lang/NullPointerException".into(),
        message: Some(message.into()),
        frame: None,
    }
}

/// What a skip list answers for a `null` argument, before it looks at its
/// keys. `None`: nothing here is refused.
pub(super) fn null_argument(
    map: bool,
    name: &str,
    args: &[Value],
) -> Option<Result<Value, NativeError>> {
    if !args.contains(&NULL) {
        return None;
    }
    let null = |at: usize| args.get(at) == Some(&NULL);
    let refused = match (map, name, args.len()) {
        // A `null` value is in no entry.
        (true, "remove", 2) if !null(0) => return Some(Ok(Value::Int(0))),
        (true, "put" | "putIfAbsent" | "replace" | "containsValue" | "merge", _) => true,
        (
            true,
            "get" | "containsKey" | "getOrDefault" | "remove" | "computeIfAbsent"
            | "computeIfPresent" | "compute" | "ceilingKey" | "floorKey" | "higherKey" | "lowerKey"
            | "ceilingEntry" | "floorEntry" | "higherEntry" | "lowerEntry" | "headMap" | "tailMap",
            _,
        )
        | (
            false,
            "add" | "contains" | "remove" | "ceiling" | "floor" | "higher" | "lower" | "headSet"
            | "tailSet",
            _,
        ) => null(0),
        (true, "subMap", 2) | (false, "subSet", 2) => true,
        (true, "subMap", 4) | (false, "subSet", 4) => null(0) || null(2),
        (true, "putAll", 1) => {
            return Some(Err(null_pointer_because(
                r#"Cannot invoke "java.util.Map.entrySet()" because "m" is null"#,
            )));
        }
        (false, "addAll" | "containsAll" | "removeAll", 1) => {
            return Some(Err(null_pointer_because(
                r#"Cannot invoke "java.util.Collection.iterator()" because "c" is null"#,
            )));
        }
        _ => false,
    };
    refused.then(|| Err(null_pointer()))
}

/// What a constructor of `descriptor` throws for a `null` source.
pub(super) fn null_source(descriptor: &str) -> NativeError {
    match descriptor {
        "(Ljava/util/SortedMap;)V" => null_pointer_because(
            r#"Cannot invoke "java.util.SortedMap.comparator()" because "m" is null"#,
        ),
        "(Ljava/util/Map;)V" => {
            null_pointer_because(r#"Cannot invoke "java.util.Map.entrySet()" because "m" is null"#)
        }
        "(Ljava/util/SortedSet;)V" => null_pointer_because(
            r#"Cannot invoke "java.util.SortedSet.comparator()" because "s" is null"#,
        ),
        "(Ljava/util/Collection;)V" => null_pointer_because(
            r#"Cannot invoke "java.util.Collection.iterator()" because "c" is null"#,
        ),
        _ => null_pointer(),
    }
}

/// The entry a walk stands on, with the tree as it was when the walk reached
/// it.
struct Held {
    key: Value,
    /// Its node, good while `mod_count` is the tree's.
    node: usize,
    mod_count: u64,
    clock: u64,
    last_insertion: u64,
}

impl Held {
    fn at(tree: &RedBlackTree, node: Option<usize>) -> Option<Self> {
        node.map(|node| Self {
            key: tree.node(node).key.clone(),
            node,
            mod_count: tree.mod_count,
            clock: tree.clock,
            last_insertion: tree.last_insertion,
        })
    }

    /// Where the entry is now; `None` once it was removed.
    fn live(&self, tree: &RedBlackTree) -> Option<usize> {
        if tree.mod_count == self.mod_count {
            return Some(self.node);
        }
        live_node(tree, &self.key, self.clock)
    }

    /// The entry after this one as the tree is now: `None` when that is not
    /// known.
    #[allow(clippy::option_option)]
    fn after(&self, tree: &RedBlackTree) -> Option<Option<Self>> {
        let next = next_node(tree, self.live(tree), &self.key, self.last_insertion)?;
        Some(Self::at(tree, next))
    }
}

/// The node after `key`, whose own node is `live`, or which was deleted: then
/// `None` when something was inserted since `last_insertion`.
#[allow(clippy::option_option)]
fn next_node(
    tree: &RedBlackTree,
    live: Option<usize>,
    key: &Value,
    last_insertion: u64,
) -> Option<Option<usize>> {
    match live {
        Some(node) => Some(tree.successor(node)),
        None if tree.last_insertion != last_insertion => None,
        None => Some(tree.after_deleted(&collection_item_marker(key))),
    }
}

/// The node of the entry that held `key` at `clock`: a key inserted since is
/// another entry.
fn live_node(tree: &RedBlackTree, key: &Value, clock: u64) -> Option<usize> {
    tree.find_marker(&collection_item_marker(key))
        .filter(|node| tree.node(*node).made <= clock)
}

/// What a walk hands out for an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View {
    /// A set's elements, or a `keySet()`.
    Keys,
    Values,
    Entries,
}

impl View {
    fn of(kind: &str) -> Option<Self> {
        Some(match kind {
            "keySet" => Self::Keys,
            "values" => Self::Values,
            "entrySet" => Self::Entries,
            _ => return None,
        })
    }
}

/// What an iterator over a skip list, or over a view of one, reads.
pub(crate) struct SkipSource {
    /// The skip list.
    pub(crate) list: String,
    /// The collection whose elements it hands out: the list, or an
    /// unmodifiable view of it (its entries refuse `setValue`, its iterator
    /// `remove()`).
    pub(crate) handed: String,
    view: View,
}

/// An iterator over a skip list: the host's snapshot iterator, whose elements
/// after the one it holds are read again once the list changed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SkipCursor {
    view: View,
    /// The keys of the host iterator's elements.
    keys: Arc<[Value]>,
    /// The tree when `keys` was read, and the host's generation of the list.
    clock: u64,
    last_insertion: u64,
    generation: Option<u64>,
    /// `lastReturned != null`.
    can_remove: bool,
}

impl SkipCursor {
    pub(crate) fn root_texts<'a>(&'a self, out: &mut Vec<&'a str>) {
        for key in self.keys.iter() {
            crate::runtime::heap::visit_value_texts(key, |text| out.push(text));
        }
    }
}

/// The method of a functional interface a walk calls.
type Target = (&'static str, &'static str, &'static str);

const CONSUMER: Target = (
    "java/util/function/Consumer",
    "accept",
    "(Ljava/lang/Object;)V",
);
const PREDICATE: Target = (
    "java/util/function/Predicate",
    "test",
    "(Ljava/lang/Object;)Z",
);

/// A `boolean` answer.
fn holds(answer: &Value) -> bool {
    matches!(answer, Value::Int(flag) if *flag != 0)
}

/// How a callback ended.
enum Called {
    Answer(Value, RedBlackTree, Values),
    /// It made a call the host does not know, or the order is unknown now.
    Counted,
}

/// A map's values by key marker; empty for a set.
type Values = BTreeMap<String, Value>;

fn value_of(values: &Values, key: &Value) -> Value {
    values
        .get(&collection_item_marker(key))
        .cloned()
        .unwrap_or(NULL)
}

/// A skip list call in progress: what every step needs.
struct SkipCall<'a> {
    receiver: &'a Value,
    marker: &'a str,
    comparator: &'a Option<Value>,
    map: bool,
    function: &'a Value,
}

/// Whether the value read before a callback is still the one stored, as the
/// compare-and-set after it sees it. `None`: an equal string or box was stored
/// again, and whether it is the same object is not known here.
fn same_value(
    tree: &RedBlackTree,
    node: usize,
    written: u64,
    old: &Value,
    now: &Value,
) -> Option<bool> {
    if tree.node(node).written == written {
        return Some(true);
    }
    if old != now {
        return Some(false);
    }
    match now {
        Value::Host(_) => Some(true),
        Value::Ref(Some(text)) if !crate::runtime::value_class::is_plain_string(text) => Some(true),
        _ => None,
    }
}

impl<H: Host> Runtime<'_, H> {
    /// The members of a skip list that call back into the jar.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn skip_callback(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        marker: &str,
        callback: TreeCallback,
        comparator: &Option<Value>,
        tree: RedBlackTree,
        args: &[Value],
        function: &Value,
    ) -> Result<Value, NativeError> {
        let call = SkipCall {
            receiver,
            marker,
            comparator,
            map: !matches!(
                callback,
                TreeCallback::SetForEach | TreeCallback::SetRemoveIf
            ),
            function,
        };
        let answer = match callback {
            TreeCallback::SetForEach | TreeCallback::SetRemoveIf => {
                let remove = callback == TreeCallback::SetRemoveIf;
                self.skip_iterator_walk(&call, View::Keys, remove, tree)?
            }
            TreeCallback::MapForEach => self.skip_for_each(&call, tree)?,
            TreeCallback::ReplaceAll => self.skip_replace_all(&call, tree)?,
            TreeCallback::ComputeIfAbsent => self.skip_compute_if_absent(&call, tree, &args[0])?,
            TreeCallback::ComputeIfPresent | TreeCallback::Compute | TreeCallback::Merge => {
                self.skip_compute(&call, callback, tree, args)?
            }
        };
        match answer {
            Some(answer) => Ok(answer),
            None => self.count_and_taint_collection(r, receiver),
        }
    }

    /// Run the callback with the tree put back, then take the tree again.
    fn skip_call(
        &mut self,
        call: &SkipCall,
        target: Target,
        tree: RedBlackTree,
        values: Values,
        args: &[Value],
    ) -> Result<Called, NativeError> {
        let synced = tree.synced;
        self.host.store_red_black_tree(call.marker, tree);
        let (interface, name, descriptor) = target;
        let answer =
            match self.run_checked_callback(interface, name, descriptor, call.function, args)? {
                crate::runtime::map_compute::CallbackOutcome::Exact(answer) => answer,
                crate::runtime::map_compute::CallbackOutcome::Counted => return Ok(Called::Counted),
            };
        let generation = self.host.collection_generation(call.marker);
        let (tree, values) = match self.host.take_red_black_tree(call.marker) {
            // Nothing changed.
            Some(tree) if synced.is_some() && generation == synced => (tree, values),
            tree => {
                if let Some(tree) = tree {
                    self.host.store_red_black_tree(call.marker, tree);
                }
                self.skip_load(call)?
            }
        };
        if tree.tainted {
            self.host.store_red_black_tree(call.marker, tree);
            return Ok(Called::Counted);
        }
        Ok(Called::Answer(answer, tree, values))
    }

    /// The tree and the values as they are now.
    fn skip_load(&mut self, call: &SkipCall) -> Result<(RedBlackTree, Values), NativeError> {
        let (tree, entries) =
            self.load_tree(call.receiver, call.marker, call.comparator, call.map)?;
        Ok((tree, tree_values(&entries, call.map)))
    }

    /// `BiFunction.apply(a, b)`.
    fn skip_apply(
        &mut self,
        call: &SkipCall,
        tree: RedBlackTree,
        values: Values,
        args: &[Value],
    ) -> Result<Called, NativeError> {
        let target = (
            "java/util/function/BiFunction",
            "apply",
            "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
        );
        self.skip_call(call, target, tree, values, args)
    }

    /// What `view` of `map` hands out for `key`, whose value is `value`.
    fn skip_element(&mut self, map: &Value, view: View, key: &Value, value: &Value) -> Value {
        match view {
            View::Keys => key.clone(),
            View::Values => value.clone(),
            View::Entries => self.host.mint_map_entry(
                Some(map),
                key,
                value,
                crate::runtime::host_map_entry::EntryMade::Node,
            ),
        }
    }

    /// Put a copy of the tree back for a jar's `equals` of `value`, which may
    /// read the list.
    fn lend_tree(&mut self, call: &SkipCall, tree: &RedBlackTree, value: &Value) {
        if self.equality_of(value) != object_methods::Equality::Platform {
            self.host.store_red_black_tree(call.marker, tree.clone());
        }
    }

    /// `a.equals(b)` with the tree lent; `None` when it wrote to the list, whose tree
    /// here is then stale.
    fn equals_unwritten(
        &mut self,
        call: &SkipCall,
        tree: &RedBlackTree,
        a: &Value,
        b: &Value,
    ) -> Result<Option<bool>, NativeError> {
        self.lend_tree(call, tree, a);
        let before = self.host.collection_generation(call.marker);
        let equal = self.java_equals(a, b)?;
        Ok((self.host.collection_generation(call.marker) == before).then_some(equal))
    }

    /// The values of the list as it is now.
    fn skip_values(&mut self, call: &SkipCall) -> Result<Values, NativeError> {
        let entries = self.collection_elements(call.receiver)?;
        Ok(tree_values(&entries, call.map))
    }

    /// `forEach` (or `removeIf`, with `remove`) as the loop of an iterator,
    /// which holds the next entry and its value while the callback runs.
    fn skip_iterator_walk(
        &mut self,
        call: &SkipCall,
        view: View,
        remove: bool,
        mut tree: RedBlackTree,
    ) -> Result<Option<Value>, NativeError> {
        let mut values = self.skip_values(call)?;
        let mut removed = false;
        let mut held = Held::at(&tree, tree.first()).map(|held| {
            let value = value_of(&values, &held.key);
            (held, value)
        });
        while let Some((current, value)) = held {
            let Some(next) = current.after(&tree) else {
                self.host.store_red_black_tree(call.marker, tree);
                return Ok(None);
            };
            let next = next.map(|next| {
                let value = value_of(&values, &next.key);
                (next, value)
            });
            let element = self.skip_element(call.receiver, view, &current.key, &value);
            let target = if remove { PREDICATE } else { CONSUMER };
            let Called::Answer(answer, live, now) =
                self.skip_call(call, target, tree, values, std::slice::from_ref(&element))?
            else {
                return Ok(None);
            };
            (tree, values) = (live, now);
            if remove && holds(&answer) {
                // The iterator's `remove()` is `remove(key)`.
                if let Some(node) = self.skip_find(call, &tree, &current.key, Walk::Find)? {
                    self.skip_delete(call, &mut tree, node, &mut values);
                }
                removed = true;
            }
            held = next;
        }
        self.host.store_red_black_tree(call.marker, tree);
        Ok(Some(if remove {
            Value::Int(i32::from(removed))
        } else {
            Value::Void
        }))
    }

    /// `removeIf` on a map's `values()` or `entrySet()`: each entry the
    /// predicate accepts goes by `remove(key, value)`.
    fn skip_remove_entries(
        &mut self,
        call: &SkipCall,
        view: View,
        mut tree: RedBlackTree,
    ) -> Result<Option<Value>, NativeError> {
        let mut values = self.skip_values(call)?;
        let mut removed = false;
        let mut held = Held::at(&tree, tree.first());
        while let Some(current) = held {
            let value = value_of(&values, &current.key);
            let element = self.skip_element(call.receiver, view, &current.key, &value);
            let Called::Answer(answer, live, now) = self.skip_call(
                call,
                PREDICATE,
                tree,
                values,
                std::slice::from_ref(&element),
            )?
            else {
                return Ok(None);
            };
            (tree, values) = (live, now);
            if holds(&answer)
                && let Some(node) = self.skip_find(call, &tree, &current.key, Walk::Find)?
            {
                let Some(equal) = self.equals_unwritten(
                    call,
                    &tree,
                    &value,
                    &value_of(&values, &tree.node(node).key),
                )?
                else {
                    return Ok(None);
                };
                if equal {
                    self.skip_delete(call, &mut tree, node, &mut values);
                    removed = true;
                }
            }
            let Some(next) = current.after(&tree) else {
                self.host.store_red_black_tree(call.marker, tree);
                return Ok(None);
            };
            held = next;
        }
        self.host.store_red_black_tree(call.marker, tree);
        Ok(Some(Value::Int(i32::from(removed))))
    }

    /// Remove `node`.
    fn skip_delete(
        &mut self,
        call: &SkipCall,
        tree: &mut RedBlackTree,
        node: usize,
        values: &mut Values,
    ) {
        values.remove(&collection_item_marker(&tree.node(node).key));
        tree.delete_entry(node);
        self.write_tree(call.receiver, tree, call.map, values);
    }

    /// `forEach` and `removeIf` on the view `kind` of `map`. `Ok(None)`: not
    /// a skip list's.
    pub(crate) fn skip_view_walk(
        &mut self,
        r: &MethodRef,
        map: &Value,
        kind: &str,
        function: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let (Some(marker), Some(view)) = (expect_ref(map).cloned(), View::of(kind)) else {
            return Ok(None);
        };
        // `forEach` of an unmodifiable map's view reads the map itself.
        let map = &match r.name.as_str() {
            "forEach" => crate::runtime::jar_object::stored_value(&self.behind_unmodifiable(&marker)),
            _ => map.clone(),
        };
        let Some(marker) = expect_ref(map).cloned() else {
            return Ok(None);
        };
        if self.tree_kind(map).is_none_or(|kind| !kind.concurrent) {
            return Ok(None);
        }
        if *function == NULL {
            return Err(null_pointer());
        }
        if r.name == "removeIf" && self.overrides_members(map) {
            // The entries go by the subclass's own `remove`.
            return self.count_and_taint_collection(r, map).map(Some);
        }
        let comparator = self.host.collection_comparator(&marker);
        let (tree, _) = self.load_tree(map, &marker, &comparator, true)?;
        if tree.tainted {
            self.host.store_red_black_tree(&marker, tree);
            return self.count_and_taint_collection(r, map).map(Some);
        }
        let call = SkipCall {
            receiver: map,
            marker: &marker,
            comparator: &comparator,
            map: true,
            function,
        };
        let answer = match (r.name.as_str(), view) {
            ("removeIf", View::Values | View::Entries) => {
                self.skip_remove_entries(&call, view, tree)?
            }
            (name, _) => self.skip_iterator_walk(&call, view, name == "removeIf", tree)?,
        };
        match answer {
            Some(answer) => Ok(Some(answer)),
            None => self.count_and_taint_collection(r, map).map(Some),
        }
    }

    /// Whether `list` is an object of a jar subclass.
    fn overrides_members(&self, list: &Value) -> bool {
        expect_ref(list)
            .and_then(|marker| crate::runtime::jar_object::marker_class(marker))
            .is_some_and(|class| TreeKind::of(class).is_none())
    }

    /// What an iterator over `value` walks, when that is a skip list.
    fn skip_source(&self, value: &Value) -> Option<SkipSource> {
        let marker = expect_ref(value)?;
        let inner = self.behind_unmodifiable(marker);
        let inner_value = crate::runtime::jar_object::stored_value(&inner);
        let (handed, view, viewed) = if let Some(map) = self.host.view_copy_source(&inner) {
            (map, View::of(&self.host.view_copy_kind(&inner)?)?, true)
        } else if let Some(map) = self.host.set_from_map_source(&inner_value) {
            (expect_ref(&map)?.clone(), View::Keys, true)
        } else {
            (marker.clone(), View::Keys, false)
        };
        let list = self.behind_unmodifiable(&handed);
        let kind = self.tree_kind(&crate::runtime::jar_object::stored_value(&list))?;
        // A map itself has no iterator.
        // Through an unmodifiable view, what is handed out is the view's: no `remove()`.
        let handed = match inner == *marker {
            true => handed,
            false => marker.clone(),
        };
        (kind.concurrent && kind.map == viewed).then_some(SkipSource { list, handed, view })
    }

    /// `iterator()` over a skip list or a view of one. `Ok(None)`: not one.
    pub(crate) fn skip_iterator(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        args: &[Value],
    ) -> Result<Option<(Value, SkipSource, SkipCursor)>, NativeError> {
        let Some(source) = self.skip_source(receiver) else {
            return Ok(None);
        };
        let list = crate::runtime::jar_object::stored_value(&source.list);
        let comparator = self.host.collection_comparator(&source.list);
        let map = self.tree_kind(&list).is_some_and(|kind| kind.map);
        let (tree, entries) = self.load_tree(&list, &source.list, &comparator, map)?;
        let cursor = SkipCursor {
            view: source.view,
            keys: tree.keys().into(),
            clock: tree.clock,
            last_insertion: tree.last_insertion,
            generation: self.host.collection_generation(&source.list),
            can_remove: false,
        };
        let tainted = tree.tainted;
        self.host.store_red_black_tree(&source.list, tree);
        if tainted {
            return Ok(None);
        }
        let iterator = self.host.invoke_instance(r, receiver, args)?;
        // Each iterator makes its own entries, and an unmodifiable view's copy may be
        // older than the list.
        let wrapped = expect_ref(receiver)
            .is_some_and(|marker| self.host.unmodifiable_view_source(marker).is_some());
        if (source.list != source.handed || wrapped || source.view == View::Entries)
            && let Some(marker) = crate::runtime::host_iterator::marker(&iterator).cloned()
        {
            let values = tree_values(&entries, map);
            let all = self.skip_elements(&source.handed, source.view, &cursor.keys, &values);
            self.host.set_host_iterator_rest(&marker, 0, all);
        }
        Ok(Some((iterator, source, cursor)))
    }

    /// What `view` of the collection `handed` hands out for `keys`.
    fn skip_elements(
        &mut self,
        handed: &str,
        view: View,
        keys: &[Value],
        values: &BTreeMap<String, Value>,
    ) -> Vec<Value> {
        let handed = crate::runtime::jar_object::stored_value(handed);
        keys.iter()
            .map(|key| {
                let value = values.get(&collection_item_marker(key)).unwrap_or(&NULL);
                self.skip_element(&handed, view, key, value)
            })
            .collect()
    }

    /// `next()` of the iterator `marker` over the skip list `source`, before
    /// the host moves it: the elements after the held one are those of the
    /// list as it is now.
    pub(crate) fn skip_iterator_next(
        &mut self,
        r: &MethodRef,
        marker: &str,
        source: &str,
        handed: &str,
        cursor: &mut SkipCursor,
    ) -> Result<(), NativeError> {
        let Some(at) = self.host.iterator_cursor(marker) else {
            return Ok(());
        };
        let Some(key) = cursor.keys.get(at).cloned() else {
            return Ok(());
        };
        cursor.can_remove = true;
        let generation = self.host.collection_generation(source);
        if generation.is_some() && generation == cursor.generation {
            return Ok(());
        }
        let list = crate::runtime::jar_object::stored_value(source);
        let comparator = self.host.collection_comparator(source);
        let map = self.tree_kind(&list).is_some_and(|kind| kind.map);
        let (tree, entries) = self.load_tree(&list, source, &comparator, map)?;
        let live = live_node(&tree, &key, cursor.clock);
        let next = next_node(&tree, live, &key, cursor.last_insertion).filter(|_| !tree.tainted);
        let Some(mut next) = next else {
            // Which element comes after the held one is not known.
            self.host.store_red_black_tree(source, tree);
            return self.host.unknown_operand_call(r).map(|_| ());
        };
        let mut keys = cursor.keys[..=at].to_vec();
        while let Some(node) = next {
            keys.push(tree.node(node).key.clone());
            next = tree.successor(node);
        }
        (cursor.clock, cursor.last_insertion) = (tree.clock, tree.last_insertion);
        cursor.generation = generation;
        self.host.store_red_black_tree(source, tree);
        let values = tree_values(&entries, map);
        let rest = self.skip_elements(handed, cursor.view, &keys[at + 1..], &values);
        self.host.set_host_iterator_rest(marker, at + 1, rest);
        cursor.keys = keys.into();
        Ok(())
    }

    /// `remove()` of an iterator over a skip list: `remove(key)` of the
    /// element it returned last.
    pub(crate) fn skip_iterator_remove(
        &mut self,
        marker: &str,
        source: &str,
        cursor: &mut SkipCursor,
    ) -> Result<Value, NativeError> {
        let last = self
            .host
            .iterator_cursor(marker)
            .filter(|_| std::mem::take(&mut cursor.can_remove))
            .and_then(|at| cursor.keys.get(at.checked_sub(1)?).cloned());
        let Some(key) = last else {
            return Err(thrown("java/lang/IllegalStateException"));
        };
        let list = crate::runtime::jar_object::stored_value(source);
        let Some(kind) = self.tree_kind(&list) else {
            return Ok(Value::Void);
        };
        let descriptor = if kind.map {
            "(Ljava/lang/Object;)Ljava/lang/Object;"
        } else {
            "(Ljava/lang/Object;)Z"
        };
        if kind.map {
            // A jar subclass may override it.
            self.call_virtual(
                crate::runtime::jdk_call::Site::Virtual,
                kind.class(),
                "remove",
                descriptor,
                &list,
                &[key],
            )?;
        } else {
            let remove = MethodRef {
                owner: kind.class().into(),
                name: "remove".into(),
                descriptor: descriptor.into(),
            };
            self.invoke_tree_collection(&remove, 0xb6, Some(&list), &[key])?;
        }
        Ok(Value::Void)
    }

    /// `ConcurrentSkipListMap.forEach`.
    fn skip_for_each(
        &mut self,
        call: &SkipCall,
        mut tree: RedBlackTree,
    ) -> Result<Option<Value>, NativeError> {
        let target = (
            "java/util/function/BiConsumer",
            "accept",
            "(Ljava/lang/Object;Ljava/lang/Object;)V",
        );
        let mut values = self.skip_values(call)?;
        let mut held = Held::at(&tree, tree.first());
        while let Some(current) = held {
            let args = [current.key.clone(), value_of(&values, &current.key)];
            let Called::Answer(_, live, now) = self.skip_call(call, target, tree, values, &args)?
            else {
                return Ok(None);
            };
            (tree, values) = (live, now);
            let Some(next) = current.after(&tree) else {
                self.host.store_red_black_tree(call.marker, tree);
                return Ok(None);
            };
            held = next;
        }
        self.host.store_red_black_tree(call.marker, tree);
        Ok(Some(Value::Void))
    }

    /// `ConcurrentSkipListMap.replaceAll`.
    fn skip_replace_all(
        &mut self,
        call: &SkipCall,
        mut tree: RedBlackTree,
    ) -> Result<Option<Value>, NativeError> {
        let mut values = self.skip_values(call)?;
        let mut held = Held::at(&tree, tree.first());
        while let Some(current) = held {
            while let Some(node) = current.live(&tree) {
                let written = tree.node(node).written;
                let old = value_of(&values, &current.key);
                let args = [current.key.clone(), old.clone()];
                let Called::Answer(value, live, now) =
                    self.skip_apply(call, tree, values, &args)?
                else {
                    return Ok(None);
                };
                (tree, values) = (live, now);
                if value == NULL {
                    self.host.store_red_black_tree(call.marker, tree);
                    return Err(null_pointer());
                }
                let Some(node) = current.live(&tree) else {
                    break;
                };
                let now = value_of(&values, &current.key);
                match same_value(&tree, node, written, &old, &now) {
                    Some(true) => {
                        tree.value_stored(node);
                        values.insert(collection_item_marker(&current.key), value);
                        self.write_tree(call.receiver, &mut tree, true, &values);
                        break;
                    }
                    Some(false) => {}
                    None => {
                        self.host.store_red_black_tree(call.marker, tree);
                        return Ok(None);
                    }
                }
            }
            let Some(next) = current.after(&tree) else {
                self.host.store_red_black_tree(call.marker, tree);
                return Ok(None);
            };
            held = next;
        }
        self.host.store_red_black_tree(call.marker, tree);
        Ok(Some(Value::Void))
    }

    /// The node of `key`; the tree is put back when the comparison throws.
    fn skip_find(
        &mut self,
        call: &SkipCall,
        tree: &RedBlackTree,
        key: &Value,
        walk: Walk,
    ) -> Result<Option<usize>, NativeError> {
        let found = self.tree_get(tree, call.comparator, key, walk);
        if found.is_err() {
            self.host.store_red_black_tree(call.marker, tree.clone());
        }
        found
    }

    /// `putIfAbsent` as one walk, which finds `key` or the place for it: `None` when
    /// `value` went in and the tree was put back, else the tree and the value kept.
    fn skip_put_if_absent(
        &mut self,
        call: &SkipCall,
        mut tree: RedBlackTree,
        values: &mut Values,
        key: &Value,
        value: &Value,
    ) -> Result<Option<(RedBlackTree, Value)>, NativeError> {
        let placed = match self.tree_search(&tree, call.comparator, key, Walk::Insert) {
            // The first key is compared with itself.
            Ok(Ok(None)) => self
                .tree_compare(call.comparator, key, key)
                .map(|_| tree.root = Some(tree.new_node(key.clone(), None))),
            Ok(Ok(Some((parent, left)))) => {
                tree.add_entry(key.clone(), parent, left);
                Ok(())
            }
            Ok(Err(node)) => {
                let kept = value_of(values, &tree.node(node).key);
                return Ok(Some((tree, kept)));
            }
            Err(error) => Err(error),
        };
        if let Err(error) = placed {
            self.host.store_red_black_tree(call.marker, tree);
            return Err(error);
        }
        values.insert(collection_item_marker(key), value.clone());
        self.write_tree(call.receiver, &mut tree, true, values);
        self.host.store_red_black_tree(call.marker, tree);
        Ok(None)
    }

    /// `computeIfAbsent`: `get`, the function, `putIfAbsent`.
    fn skip_compute_if_absent(
        &mut self,
        call: &SkipCall,
        tree: RedBlackTree,
        key: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let values = self.skip_values(call)?;
        if let Some(node) = self.skip_find(call, &tree, key, Walk::Get)? {
            let value = value_of(&values, &tree.node(node).key.clone());
            self.host.store_red_black_tree(call.marker, tree);
            return Ok(Some(value));
        }
        let target = (
            "java/util/function/Function",
            "apply",
            "(Ljava/lang/Object;)Ljava/lang/Object;",
        );
        let Called::Answer(value, tree, mut values) =
            self.skip_call(call, target, tree, values, std::slice::from_ref(key))?
        else {
            return Ok(None);
        };
        if value == NULL {
            self.host.store_red_black_tree(call.marker, tree);
            return Ok(Some(NULL));
        }
        if let Some((tree, kept)) = self.skip_put_if_absent(call, tree, &mut values, key, &value)? {
            self.host.store_red_black_tree(call.marker, tree);
            return Ok(Some(kept));
        }
        Ok(Some(value))
    }

    /// `computeIfPresent`, `compute` and `merge`: read the entry, run the
    /// function, store its result if the entry did not change, else start
    /// again.
    fn skip_compute(
        &mut self,
        call: &SkipCall,
        callback: TreeCallback,
        mut tree: RedBlackTree,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let key = &args[0];
        let mut values = self.skip_values(call)?;
        loop {
            let found = self.skip_find(call, &tree, key, Walk::Find)?;
            let held = Held::at(&tree, found);
            let (old, written) = found.map_or((NULL, 0), |node| {
                let node = tree.node(node);
                (value_of(&values, &node.key), node.written)
            });
            let operands = match (callback, &held) {
                (TreeCallback::ComputeIfPresent, None) => {
                    self.host.store_red_black_tree(call.marker, tree);
                    return Ok(Some(NULL));
                }
                (TreeCallback::Merge, None) => {
                    // No callback ran since the walk: the key is still absent.
                    self.skip_put_if_absent(call, tree, &mut values, key, &args[1])?;
                    return Ok(Some(args[1].clone()));
                }
                (TreeCallback::Merge, Some(_)) => [old.clone(), args[1].clone()],
                _ => [key.clone(), old.clone()],
            };
            let Called::Answer(value, live, now) =
                self.skip_apply(call, tree, values, &operands)?
            else {
                return Ok(None);
            };
            (tree, values) = (live, now);
            let Some(held) = held else {
                // `compute` of an absent key: `putIfAbsent`, or nothing.
                if value == NULL {
                    self.host.store_red_black_tree(call.marker, tree);
                    return Ok(Some(NULL));
                }
                let Some((live, _)) =
                    self.skip_put_if_absent(call, tree, &mut values, key, &value)?
                else {
                    return Ok(Some(value));
                };
                tree = live;
                continue;
            };
            if value == NULL {
                // `remove(key, old)`: found again, and compared with `equals`.
                let Some(node) = self.skip_find(call, &tree, key, Walk::Find)? else {
                    continue;
                };
                let stored = tree.node(node).key.clone();
                let now = value_of(&values, &stored);
                let Some(equal) = self.equals_unwritten(call, &tree, &old, &now)? else {
                    return Ok(None);
                };
                if equal {
                    self.skip_delete(call, &mut tree, node, &mut values);
                    self.host.store_red_black_tree(call.marker, tree);
                    return Ok(Some(NULL));
                }
                continue;
            }
            let Some(node) = held.live(&tree) else {
                continue;
            };
            let now = value_of(&values, &held.key);
            match same_value(&tree, node, written, &old, &now) {
                Some(true) => {
                    tree.value_stored(node);
                    values.insert(collection_item_marker(&held.key), value.clone());
                    self.write_tree(call.receiver, &mut tree, true, &values);
                    self.host.store_red_black_tree(call.marker, tree);
                    return Ok(Some(value));
                }
                Some(false) => {}
                None => {
                    self.host.store_red_black_tree(call.marker, tree);
                    return Ok(None);
                }
            }
        }
    }
}
