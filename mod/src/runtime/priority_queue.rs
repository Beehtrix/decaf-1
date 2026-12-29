//! `java.util.PriorityQueue` (and `java.util.concurrent.PriorityBlockingQueue`
//! where the two classes agree) as JDK 25 runs them.
//!
//! The host kept a priority queue as a FIFO list: `poll` answered the
//! oldest element, not the least (`PriorityQueue<Ver>` of 2,1,9,5 polled
//! `b,a,e,f`; the JDK polls `a,b,f,e`), and its iteration order, which is the
//! heap array's, was insertion order. This module keeps the host's list as
//! that array and runs the JDK's heap operations on it, calling the
//! comparator (or the elements' `compareTo`, `jar_compare.rs`) exactly as
//! `siftUp`/`siftDown`/`heapify` do:
//!
//! - `add`/`offer` append and sift up (`null` throws);
//! - `poll`/`remove()` take the root, move the last element there and sift
//!   it down; `peek`/`element`;
//! - `remove(Object)`/`contains` find an element with `o.equals(e)` in array
//!   order; `removeAt` sifts the last element down, then up;
//! - `removeIf`/`removeAll`/`retainAll` (`bulkRemove`) test each element in
//!   array order, compact, and `heapify`;
//! - the constructors: a capacity (below 1 throws), a comparator, or a
//!   collection (a `SortedSet` or another `PriorityQueue` lends its comparator
//!   and order; anything else is copied and heapified); `addAll` adds each.
//!
//! The comparator lives beside the host's row (`Host::collection_comparator`).

use super::*;

const PRIORITY_QUEUE: &str = "java/util/PriorityQueue";
const PRIORITY_BLOCKING_QUEUE: &str = "java/util/concurrent/PriorityBlockingQueue";

/// What `PriorityBlockingQueue`'s methods call on `this`.
const BLOCKING_CALLS: blocking_queue::SelfCalls = &[
    ("add/1", &["offer/1"]),
    ("put/1", &["offer/1"]),
    ("offer/3", &["offer/1"]),
    ("remove/0", &["poll/0"]),
    ("element/0", &["peek/0"]),
    ("addAll/1", &["add/1", "offer/1"]),
    ("containsAll/1", &["contains/1"]),
    ("isEmpty/0", &["size/0"]),
    ("iterator/0", &["toArray/0"]),
    ("toString/0", &["toArray/0"]),
    ("drainTo/1", &["drainTo/2"]),
];

/// The `NullPointerException` a `null` collection `c` gets, naming the method
/// the JDK called on it.
fn null_argument(method: &str) -> NativeError {
    NativeError::UncaughtException {
        class: "java/lang/NullPointerException".into(),
        message: Some(format!(
            "Cannot invoke \"{method}()\" because \"c\" is null"
        )),
        frame: None,
    }
}

/// The queue's state for one call: its array and comparator (`None`:
/// natural order).
struct Heap {
    es: Vec<Value>,
    comparator: Option<Value>,
    /// The queue's row, which a callback may change behind `es`.
    receiver: Option<Value>,
    /// Its `modCount` when the call began (`mod_count.rs`).
    mc: mod_count::ModStamp,
    /// True for `PriorityBlockingQueue` (snapshot bulk ops, no fail-fast CME).
    blocking: bool,
}

fn thrown(class: &str) -> NativeError {
    NativeError::UncaughtException {
        class: class.into(),
        message: None,
        frame: None,
    }
}

impl<H: Host> Runtime<'_, H> {
    /// `comparator.compare(a, b)`, or `a.compareTo(b)` without one (`null`
    /// throws `NullPointerException`, as `compareTo` on it does).
    pub(crate) fn ordered_compare(
        &mut self,
        comparator: &Option<Value>,
        a: &Value,
        b: &Value,
    ) -> Result<i32, NativeError> {
        match comparator {
            Some(comparator) => self.compare_with(comparator, a, b),
            None => {
                if *a == Value::Ref(None) || *b == Value::Ref(None) {
                    return Err(thrown("java/lang/NullPointerException"));
                }
                self.natural_order(a, b)
            }
        }
    }

    /// `siftUp(k, x)`.
    fn sift_up(&mut self, heap: &mut Heap, mut k: usize, x: Value) -> Result<(), NativeError> {
        while k > 0 {
            let parent = (k - 1) >> 1;
            let e = heap.es[parent].clone();
            if self.ordered_compare(&heap.comparator, &x, &e)? >= 0 {
                break;
            }
            heap.es[k] = e;
            k = parent;
        }
        heap.es[k] = x;
        Ok(())
    }

    /// `offer(x)`. After an exception the queue has its old size.
    fn heap_offer(&mut self, heap: &mut Heap, x: Value) -> Result<(), NativeError> {
        if x == Value::Ref(None) {
            return Err(thrown("java/lang/NullPointerException"));
        }
        let k = heap.es.len();
        if k == 0 && heap.comparator.is_none() {
            // Nothing to compare the first element with, but it is cast.
            self.checkcast(&x, "java/lang/Comparable")?;
        }
        heap.es.push(x.clone());
        let result = self.sift_up(heap, k, x);
        if result.is_err() {
            heap.es.truncate(k);
        }
        result
    }

    /// `poll()` of a queue that is not empty.
    fn heap_poll(&mut self, heap: &mut Heap) -> Result<Value, NativeError> {
        let result = heap.es[0].clone();
        let x = heap.es.pop().unwrap_or(Value::Ref(None));
        let n = heap.es.len();
        if n > 0 {
            self.sift_down(heap, 0, x, n)?;
        }
        Ok(result)
    }

    /// `siftDown(k, x)` over the first `n` elements.
    fn sift_down(
        &mut self,
        heap: &mut Heap,
        mut k: usize,
        x: Value,
        n: usize,
    ) -> Result<(), NativeError> {
        let half = n >> 1;
        while k < half {
            let mut child = (k << 1) + 1;
            let mut c = heap.es[child].clone();
            let right = child + 1;
            if right < n && self.ordered_compare(&heap.comparator, &c, &heap.es[right].clone())? > 0
            {
                child = right;
                c = heap.es[child].clone();
            }
            if self.ordered_compare(&heap.comparator, &x, &c)? <= 0 {
                break;
            }
            heap.es[k] = c;
            k = child;
        }
        heap.es[k] = x;
        Ok(())
    }

    /// `heapify()`.
    fn heapify(&mut self, heap: &mut Heap) -> Result<(), NativeError> {
        let n = heap.es.len();
        for i in (0..(n >> 1)).rev() {
            let x = heap.es[i].clone();
            self.sift_down(heap, i, x, n)?;
        }
        Ok(())
    }

    /// `removeAt(i)`.
    fn remove_at(&mut self, heap: &mut Heap, i: usize) -> Result<(), NativeError> {
        let s = heap.es.len() - 1;
        let moved = heap.es.pop().unwrap_or(Value::Ref(None));
        if s != i {
            self.sift_down(heap, i, moved.clone(), s)?;
            if heap.es[i] == moved {
                self.sift_up(heap, i, moved)?;
            }
        }
        Ok(())
    }

    /// `indexOf(o)`: `o.equals(es[i])` in array order.
    fn heap_index_of(&mut self, heap: &Heap, o: &Value) -> Result<Option<usize>, NativeError> {
        if *o == Value::Ref(None) {
            return Ok(None);
        }
        for (index, element) in heap.es.iter().enumerate() {
            if self.java_equals(o, element)? {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    /// The priority-queue class of `value`, if it is a `PriorityQueue` or
    /// `PriorityBlockingQueue` (or a jar subclass's row).
    fn priority_queue_class(&self, value: &Value) -> Option<&'static str> {
        match self.host_collection_class(value).as_deref() {
            Some(PRIORITY_QUEUE) => Some(PRIORITY_QUEUE),
            Some(PRIORITY_BLOCKING_QUEUE) => Some(PRIORITY_BLOCKING_QUEUE),
            _ => None,
        }
    }

    /// Whether `value` is a host `PriorityQueue` or `PriorityBlockingQueue`.
    pub(crate) fn is_priority_queue(&self, value: &Value) -> bool {
        self.priority_queue_class(value).is_some()
    }

    /// The members of a `PriorityQueue` or `PriorityBlockingQueue`. `Ok(None)`
    /// leaves the call to the rest of the dispatch.
    pub(crate) fn invoke_priority_queue(
        &mut self,
        r: &MethodRef,
        opcode: u8,
        receiver: Option<&Value>,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some(receiver) = receiver.filter(|_| matches!(opcode, 0xb6 | 0xb7 | 0xb9)) else {
            return Ok(None);
        };
        if r.name == "<init>" {
            let owner = match r.owner.as_str() {
                PRIORITY_QUEUE => PRIORITY_QUEUE,
                PRIORITY_BLOCKING_QUEUE => PRIORITY_BLOCKING_QUEUE,
                _ => return Ok(None),
            };
            return self.construct_priority_queue(owner, &r.descriptor, receiver, args);
        }
        let Some(owner) = self.priority_queue_class(receiver) else {
            return Ok(None);
        };
        let Some(marker) = expect_ref(receiver).cloned() else {
            return Ok(None);
        };
        let mut heap = Heap {
            es: self.collection_elements(receiver)?,
            comparator: self.host.collection_comparator(&marker),
            receiver: Some(receiver.clone()),
            mc: self.mod_stamp(&marker),
            blocking: owner == PRIORITY_BLOCKING_QUEUE,
        };
        let before = heap.es.clone();
        let mut result = Ok(None);
        if heap.blocking {
            let call = format!("{}/{}", r.name, args.len());
            if self.self_call_overridden(BLOCKING_CALLS, receiver, &call) {
                return self.host.unknown_operand_call(r).map(Some);
            }
            result = self.blocking_member(r, receiver, &mut heap, args);
        }
        if matches!(result, Ok(None)) {
            result = self.priority_queue_member(r, receiver, &mut heap, args);
        }
        // The array as it is now, even after a comparator threw mid-sift
        // (the JDK's array is left the same way).
        if heap.es != before {
            self.host.replace_mutable_collection(receiver, heap.es);
        }
        result
    }

    /// The members only `PriorityBlockingQueue` has. It is never full; a read
    /// that would wait is counted.
    fn blocking_member(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        heap: &mut Heap,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        match (r.name.as_str(), args) {
            ("put", [element]) => {
                self.heap_offer(heap, element.clone())?;
                Ok(Some(Value::Void))
            }
            ("offer", [element, _, _]) => {
                self.heap_offer(heap, element.clone())?;
                Ok(Some(Value::Int(1)))
            }
            ("poll", [_, Value::Ref(None)]) => Err(NativeError::UncaughtException {
                class: "java/lang/NullPointerException".into(),
                message: Some(blocking_queue::NULL_UNIT.into()),
                frame: None,
            }),
            ("take", []) | ("poll", [_, _]) if !heap.es.is_empty() => {
                self.heap_poll(heap).map(Some)
            }
            ("poll", [Value::Long(time), _]) if *time <= 0 => Ok(Some(Value::Ref(None))),
            ("take", []) | ("poll", [_, _]) => self.host.unknown_operand_call(r).map(Some),
            ("remainingCapacity", []) => Ok(Some(Value::Int(i32::MAX))),
            ("drainTo", [target, ..]) => {
                if *target == Value::Ref(None) {
                    return Err(thrown("java/lang/NullPointerException"));
                }
                if target == receiver {
                    return Err(thrown("java/lang/IllegalArgumentException"));
                }
                let most = match args.get(1) {
                    Some(Value::Int(most)) => usize::try_from(*most).unwrap_or(0),
                    _ => usize::MAX,
                }
                .min(heap.es.len());
                if most == 0 {
                    return Ok(Some(Value::Int(0)));
                }
                let Some(room) = self.drain_room(target) else {
                    return self.host.unknown_operand_call(r).map(Some);
                };
                let mut moved = Vec::with_capacity(most.min(room));
                while moved.len() < most.min(room) {
                    // Java hands the head over before it repairs the heap, and
                    // a comparator may throw while it does.
                    moved.push(heap.es[0].clone());
                    if let Err(error) = self.heap_poll(heap) {
                        let handed_over = moved.len();
                        self.drain_into(target, moved, handed_over)?;
                        return Err(error);
                    }
                }
                self.drain_into(target, moved, most)
            }
            _ => Ok(None),
        }
    }

    fn priority_queue_member(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        heap: &mut Heap,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let boolean = |flag: bool| Some(Value::Int(i32::from(flag)));
        match (r.name.as_str(), r.descriptor.as_str(), args) {
            ("add" | "offer", "(Ljava/lang/Object;)Z", [element]) => {
                self.heap_offer(heap, element.clone())?;
                Ok(boolean(true))
            }
            ("poll" | "remove", "()Ljava/lang/Object;", []) => {
                if heap.es.is_empty() {
                    if r.name == "remove" {
                        return Err(thrown("java/util/NoSuchElementException"));
                    }
                    return Ok(Some(Value::Ref(None)));
                }
                self.heap_poll(heap).map(Some)
            }
            ("peek" | "element", "()Ljava/lang/Object;", []) => match heap.es.first() {
                Some(first) => Ok(Some(first.clone())),
                None if r.name == "element" => Err(thrown("java/util/NoSuchElementException")),
                None => Ok(Some(Value::Ref(None))),
            },
            ("remove", "(Ljava/lang/Object;)Z", [element]) => {
                let Some(found) = self.heap_search(r, heap, element)? else {
                    return Ok(boolean(false));
                };
                match found {
                    Some(index) => {
                        self.remove_at(heap, index)?;
                        Ok(boolean(true))
                    }
                    None => Ok(boolean(false)),
                }
            }
            ("contains", "(Ljava/lang/Object;)Z", [element]) => Ok(boolean(
                self.heap_search(r, heap, element)?.flatten().is_some(),
            )),
            ("containsAll", "(Ljava/util/Collection;)Z", [source]) => {
                // `AbstractCollection.containsAll`: `contains(e)` for each of
                // `c`'s elements, in `c`'s order.
                if *source == Value::Ref(None) {
                    return Err(crate::runtime::immutable_collections::contains_all_null(None));
                }
                if self.host_collection_kind(source) != Some(object_methods::CollectionKind::List) {
                    let others = self.collection_elements(source).unwrap_or_default();
                    let pure = heap
                        .es
                        .iter()
                        .chain(&others)
                        .all(|value| self.pure_equality(value));
                    if !pure && self.host_collection_kind(source).is_some() {
                        // `c`'s order decides which `equals` run: counted.
                        return self.host.unknown_operand_call(r).map(|_| None);
                    }
                    return Ok(None);
                }
                for element in self.collection_elements(source)? {
                    if self.heap_search(r, heap, &element)?.flatten().is_none() {
                        return Ok(boolean(false));
                    }
                }
                Ok(boolean(true))
            }
            ("clear", "()V", []) => {
                heap.es.clear();
                Ok(Some(Value::Void))
            }
            ("comparator", "()Ljava/util/Comparator;", []) => {
                Ok(Some(heap.comparator.clone().unwrap_or(Value::Ref(None))))
            }
            ("addAll", "(Ljava/util/Collection;)Z", [source]) => {
                if *source == Value::Ref(None) {
                    return Err(thrown("java/lang/NullPointerException"));
                }
                if source == receiver {
                    return Err(thrown("java/lang/IllegalArgumentException"));
                }
                if self.host_collection_kind(source).is_none() && !self.is_priority_queue(source) {
                    return Ok(None);
                }
                let mut changed = false;
                for element in self.collection_elements(source)? {
                    self.heap_offer(heap, element)?;
                    changed = true;
                }
                Ok(boolean(changed))
            }
            ("forEach", "(Ljava/util/function/Consumer;)V", [Value::Ref(None)]) => {
                Err(thrown("java/lang/NullPointerException"))
            }
            ("forEach", "(Ljava/util/function/Consumer;)V", [action]) => {
                // `for (i = 0, n = size; i < n; i++) action.accept(es[i])`,
                // then the `modCount` check. After a change the JDK reads the
                // array it captured, which may since have been sifted: counted.
                let action = action.clone();
                let before = heap.es.clone();
                let mut counted = false;
                let marker = expect_ref(receiver).cloned().unwrap_or_default();
                let changed = |this: &Self, heap: &Heap| -> Result<bool, NativeError> {
                    Ok(this.mod_stamp(&marker) != heap.mc
                        || this.collection_elements(receiver)? != before)
                };
                for element in before.clone() {
                    if !self.run_functional(
                        (
                            "java/util/function/Consumer",
                            "accept",
                            "(Ljava/lang/Object;)V",
                        ),
                        &action,
                        &[element],
                    )? {
                        return self.host.unknown_operand_call(r).map(Some);
                    }
                    if !counted && changed(self, heap)? {
                        self.host.unknown_operand_call(r)?;
                        counted = true;
                    }
                }
                let moved = changed(self, heap)?;
                if moved {
                    if heap.blocking {
                        if !counted {
                            self.host.unknown_operand_call(r)?;
                        }
                        return Ok(Some(Value::Void));
                    }
                    heap.es = self.collection_elements(receiver)?;
                    return Err(thrown("java/util/ConcurrentModificationException"));
                }
                heap.es = self.collection_elements(receiver)?;
                Ok(Some(Value::Void))
            }
            (name @ ("removeAll" | "retainAll"), "(Ljava/util/Collection;)Z", [source]) => {
                if *source == Value::Ref(None) {
                    return Err(thrown("java/lang/NullPointerException"));
                }
                let retain = name == "retainAll";
                let mut doomed = Vec::with_capacity(heap.es.len());
                for element in heap.es.clone() {
                    let Some(contained) = self.bulk_argument_contains(source, &element)? else {
                        return self.host.unknown_operand_call(r).map(Some);
                    };
                    doomed.push(contained != retain);
                }
                self.bulk_remove(r, heap, &doomed)
            }
            ("removeIf", "(Ljava/util/function/Predicate;)Z", [predicate]) => {
                if *predicate == Value::Ref(None) {
                    return Err(thrown("java/lang/NullPointerException"));
                }
                let mut doomed = Vec::with_capacity(heap.es.len());
                for element in heap.es.clone() {
                    let test = self.apply_callback(predicate, std::slice::from_ref(&element))?;
                    doomed.push(matches!(test, Value::Int(flag) if flag != 0));
                }
                self.bulk_remove(r, heap, &doomed)
            }
            _ => Ok(None),
        }
    }

    /// [`Self::heap_index_of`], `None` when an `equals` changed the queue:
    /// counted, and the call leaves the queue as the `equals` made it.
    fn heap_search(
        &mut self,
        r: &MethodRef,
        heap: &mut Heap,
        element: &Value,
    ) -> Result<Option<Option<usize>>, NativeError> {
        let marker = heap
            .receiver
            .as_ref()
            .and_then(expect_ref)
            .cloned()
            .unwrap_or_default();
        let generation = self.host.collection_generation(&marker);
        let found = self.heap_index_of(heap, element)?;
        if self.host.collection_generation(&marker) != generation {
            self.host.unknown_operand_call(r)?;
            return Ok(None);
        }
        Ok(Some(found))
    }

    /// `bulkRemove`: drop the doomed elements, keep the rest in array order,
    /// and `heapify` when anything went.
    fn bulk_remove(
        &mut self,
        r: &MethodRef,
        heap: &mut Heap,
        doomed: &[bool],
    ) -> Result<Option<Value>, NativeError> {
        // `if (modCount != expectedModCount) throw CME`, before compacting:
        // a predicate that changed a `PriorityQueue` leaves it as it made it.
        // `PriorityBlockingQueue` does not throw CME and overwrites concurrent
        // adds, so count instead when a callback mutated it.
        if let Some(receiver) = &heap.receiver {
            let live = self.collection_elements(receiver)?;
            let marker = expect_ref(receiver).cloned().unwrap_or_default();
            let verdict = self.mod_stamp(&marker).verdict(heap.mc);
            if live != heap.es || verdict == crate::runtime::mod_count::ModVerdict::Changed {
                if heap.blocking {
                    return self.host.unknown_operand_call(r).map(Some);
                }
                heap.es = live;
                return Err(thrown("java/util/ConcurrentModificationException"));
            }
            if verdict == crate::runtime::mod_count::ModVerdict::Unknown {
                // The predicate may have changed the queue's state.
                self.host.unknown_operand_call(r)?;
            }
        }
        if !doomed.contains(&true) {
            return Ok(Some(Value::Int(0)));
        }
        let mut kept = Vec::with_capacity(heap.es.len());
        for (element, doomed) in heap.es.iter().zip(doomed) {
            if !doomed {
                kept.push(element.clone());
            }
        }
        heap.es = kept;
        self.heapify(heap)?;
        Ok(Some(Value::Int(1)))
    }

    /// The constructors.
    fn construct_priority_queue(
        &mut self,
        owner: &str,
        descriptor: &str,
        receiver: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some(marker) = expect_ref(receiver).cloned() else {
            return Ok(None);
        };
        let empty = MethodRef {
            owner: owner.into(),
            name: "<init>".into(),
            descriptor: "()V".into(),
        };
        let (capacity, comparator, source) = match args {
            [] => (None, None, None),
            [Value::Int(capacity)] => (Some(*capacity), None, None),
            [Value::Int(capacity), comparator] => (Some(*capacity), Some(comparator.clone()), None),
            [other]
                if self.host_collection_kind(other).is_some() || self.is_priority_queue(other) =>
            {
                (None, None, Some(other.clone()))
            }
            [Value::Ref(None)] if descriptor != "(Ljava/util/Comparator;)V" => {
                let method = match descriptor {
                    "(Ljava/util/PriorityQueue;)V" => "java.util.PriorityQueue.comparator",
                    "(Ljava/util/SortedSet;)V" => "java.util.SortedSet.comparator",
                    "(Ljava/util/Collection;)V" => "java.util.Collection.toArray",
                    _ => return Err(thrown("java/lang/NullPointerException")),
                };
                return Err(null_argument(method));
            }
            [comparator] if owner == PRIORITY_QUEUE => (None, Some(comparator.clone()), None),
            _ => return Ok(None),
        };
        if capacity.is_some_and(|capacity| capacity < 1) {
            return Err(thrown("java/lang/IllegalArgumentException"));
        }
        self.host.invoke_instance(&empty, receiver, &[])?;
        let comparator = comparator.filter(|comparator| *comparator != Value::Ref(None));
        let Some(source) = source else {
            if let Some(comparator) = &comparator {
                self.host
                    .set_collection_comparator(&marker, comparator.clone());
            }
            return Ok(Some(Value::Void));
        };
        let elements = self.collection_elements(&source)?;
        let source_marker = expect_ref(&source).cloned().unwrap_or_default();
        let sorted_set = self
            .host_collection_class(&source)
            .is_some_and(|class| crate::runtime::tree_map::is_sorted_set(&class));
        // `PriorityQueue` and `PriorityBlockingQueue` lend comparators only to
        // their own class, not to each other.
        let same_class = self.priority_queue_class(&source) == Some(owner);
        // A sorted map's `keySet()` is a `SortedSet` too: its comparator orders
        // the queue, and the copy of a view does not keep it.
        if self.host.view_copy_kind(&source_marker).as_deref() == Some("keySet")
            && let Some(map) = self.host.view_copy_source(&source_marker)
            && let map = crate::runtime::jar_object::stored_value(&map)
            && self.is_sorted_collection(&map)
            && let Some(map) = expect_ref(&map)
            && self.host.collection_comparator(map).is_some()
        {
            self.host.unknown_operand_call(&MethodRef {
                descriptor: descriptor.into(),
                ..empty.clone()
            })?;
        }
        let lent = if sorted_set || same_class {
            self.host.collection_comparator(&source_marker)
        } else {
            None
        };
        // `initElementsFromCollection` checks for nulls only for one element
        // or with a comparator; `heapify` meets the rest.
        if (elements.len() == 1 || lent.is_some()) && elements.contains(&Value::Ref(None)) {
            return Err(thrown("java/lang/NullPointerException"));
        }
        let mut heap = Heap {
            es: elements,
            comparator: lent.clone(),
            receiver: None,
            mc: mod_count::ModStamp::default(),
            blocking: owner == PRIORITY_BLOCKING_QUEUE,
        };
        // A `SortedSet` is already in order; a queue of the exact same class is
        // already a heap; anything else is heapified.
        let already = sorted_set || (same_class && source_marker.starts_with(&format!("{owner}#")));
        let result = if already {
            Ok(())
        } else {
            self.heapify(&mut heap)
        };
        if let Some(comparator) = lent {
            self.host.set_collection_comparator(&marker, comparator);
        }
        self.host.replace_mutable_collection(receiver, heap.es);
        result.map(|()| Some(Value::Void))
    }
}
