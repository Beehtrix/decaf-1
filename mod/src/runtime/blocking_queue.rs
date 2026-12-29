//! The bounded and concurrent queues of `java.util.concurrent` as JDK 25 runs
//! them: `ArrayBlockingQueue`, `LinkedBlockingQueue`, `LinkedBlockingDeque`,
//! `ConcurrentLinkedQueue` and `ConcurrentLinkedDeque`.
//!
//! The host keeps the elements as a list in queue order and the capacity
//! beside it (`Host::queue_capacity`). `QUEUES` holds what differs between the
//! classes. A call that would block is counted. Iterators, streams, `toArray`
//! and `toString` are left to the rest of the dispatch.

use super::*;

const NPE: &str = "java/lang/NullPointerException";
const IAE: &str = "java/lang/IllegalArgumentException";
pub(crate) const NULL_COLLECTION: &str =
    "Cannot invoke \"java.util.Collection.iterator()\" because \"c\" is null";
pub(crate) const NULL_UNIT: &str =
    "Cannot invoke \"java.util.concurrent.TimeUnit.toNanos(long)\" because \"unit\" is null";

/// The methods, as `name/argument count`, that one method calls on `this`: a
/// jar subclass that overrides one of them changes what the method does.
pub(crate) type SelfCalls = &'static [(&'static str, &'static [&'static str])];

/// How often elements have left a queue with a capacity.
#[derive(Clone, Copy, Debug, Default)]
pub struct QueueRemovals {
    /// Every removal.
    pub all: u32,
    /// Those that took an element from behind the head, which moves elements of
    /// an array queue.
    pub behind_head: u32,
}

/// What the host keeps beside the elements of a queue with a capacity.
#[derive(Clone, Debug, Default)]
pub(crate) struct QueueState {
    pub(crate) capacity: i32,
    pub(crate) removals: QueueRemovals,
    /// The iterators JDK 25 may still have linked to the queue: their table
    /// keys, and `UNSEEN_WALK` for a walk the runtime cannot follow. While
    /// there is one, `ArrayBlockingQueue` removes one element at a time. An
    /// emptied queue unlinks them all.
    pub(crate) walkers: std::collections::BTreeSet<String>,
}

/// A stream, spliterator or `containsAll` over the queue: it may have stopped
/// early and left an iterator linked.
pub(crate) const UNSEEN_WALK: &str = "";

/// What `queue_walked` keeps between the calls of one walk.
#[derive(Clone, Copy)]
pub(crate) struct WalkMark {
    /// The queue's generation when the walk was last known intact.
    generation: Option<u64>,
    /// `QueueRemovals::behind_head` from which the walk reads by position.
    behind_head: u32,
}

struct Queue {
    class: &'static str,
    /// The message of the exception a full queue throws; `None` is unbounded.
    full: Option<&'static str>,
    /// `remove(null)` throws rather than answering `false`.
    remove_null_throws: bool,
    /// `addAll` reads its whole argument, looking for `null`, before it adds.
    add_all_checks_first: bool,
    /// How many elements `forEach`, `removeIf`, `removeAll` and `retainAll`
    /// take from the queue at a time. The last three drop those that go at the
    /// end of each batch.
    batch: usize,
    /// They read each element of a batch when they get to it, so a callback
    /// that removes one is noticed. The others hold the whole batch.
    reads_in_place: bool,
    self_calls: SelfCalls,
}

const BOUNDED_CALLS: SelfCalls = &[
    ("add/1", &["offer/1"]),
    ("remove/0", &["poll/0"]),
    ("element/0", &["peek/0"]),
    ("addAll/1", &["add/1", "offer/1"]),
    ("containsAll/1", &["contains/1"]),
    ("isEmpty/0", &["size/0"]),
    ("drainTo/1", &["drainTo/2"]),
];

const QUEUES: &[Queue] = &[
    Queue {
        class: "java/util/concurrent/ArrayBlockingQueue",
        full: Some("Queue full"),
        remove_null_throws: false,
        add_all_checks_first: false,
        batch: usize::MAX,
        reads_in_place: true,
        self_calls: BOUNDED_CALLS,
    },
    Queue {
        class: "java/util/concurrent/LinkedBlockingQueue",
        full: Some("Queue full"),
        remove_null_throws: false,
        add_all_checks_first: false,
        batch: 64,
        reads_in_place: false,
        self_calls: BOUNDED_CALLS,
    },
    Queue {
        class: "java/util/concurrent/LinkedBlockingDeque",
        full: Some("Deque full"),
        remove_null_throws: false,
        add_all_checks_first: true,
        batch: 64,
        reads_in_place: false,
        self_calls: &[
            ("add/1", &["addLast/1", "offerLast/1"]),
            ("addFirst/1", &["offerFirst/1"]),
            ("addLast/1", &["offerLast/1"]),
            ("push/1", &["addFirst/1", "offerFirst/1"]),
            ("offer/1", &["offerLast/1"]),
            ("offer/3", &["offerLast/3"]),
            ("put/1", &["putLast/1"]),
            ("poll/0", &["pollFirst/0"]),
            ("poll/2", &["pollFirst/2"]),
            ("take/0", &["takeFirst/0"]),
            ("remove/0", &["removeFirst/0", "pollFirst/0"]),
            ("pop/0", &["removeFirst/0", "pollFirst/0"]),
            ("removeFirst/0", &["pollFirst/0"]),
            ("removeLast/0", &["pollLast/0"]),
            ("peek/0", &["peekFirst/0"]),
            ("element/0", &["getFirst/0", "peekFirst/0"]),
            ("getFirst/0", &["peekFirst/0"]),
            ("getLast/0", &["peekLast/0"]),
            ("remove/1", &["removeFirstOccurrence/1"]),
            ("containsAll/1", &["contains/1"]),
            ("isEmpty/0", &["size/0"]),
            ("drainTo/1", &["drainTo/2"]),
        ],
    },
    Queue {
        class: "java/util/concurrent/ConcurrentLinkedQueue",
        full: None,
        remove_null_throws: false,
        add_all_checks_first: true,
        batch: 1,
        reads_in_place: false,
        self_calls: &[
            ("add/1", &["offer/1"]),
            ("remove/0", &["poll/0"]),
            ("element/0", &["peek/0"]),
            ("containsAll/1", &["contains/1"]),
        ],
    },
    Queue {
        class: "java/util/concurrent/ConcurrentLinkedDeque",
        full: None,
        remove_null_throws: true,
        add_all_checks_first: true,
        batch: 1,
        reads_in_place: false,
        self_calls: &[
            ("add/1", &["offerLast/1"]),
            ("push/1", &["addFirst/1"]),
            ("offer/1", &["offerLast/1"]),
            ("poll/0", &["pollFirst/0"]),
            ("remove/0", &["removeFirst/0", "pollFirst/0"]),
            ("pop/0", &["removeFirst/0", "pollFirst/0"]),
            ("removeFirst/0", &["pollFirst/0"]),
            ("removeLast/0", &["pollLast/0"]),
            ("peek/0", &["peekFirst/0"]),
            ("element/0", &["getFirst/0", "peekFirst/0"]),
            ("getFirst/0", &["peekFirst/0"]),
            ("getLast/0", &["peekLast/0"]),
            ("remove/1", &["removeFirstOccurrence/1"]),
            ("containsAll/1", &["contains/1"]),
            ("isEmpty/0", &["peekFirst/0"]),
            ("clear/0", &["pollFirst/0"]),
        ],
    },
];

/// Whether `class` is a queue this module or `priority_queue.rs` answers for.
pub(crate) fn is_queue_class(class: &str) -> bool {
    queue_named(class).is_some()
        || matches!(
            class,
            "java/util/PriorityQueue" | "java/util/concurrent/PriorityBlockingQueue"
        )
}

fn queue_named(class: &str) -> Option<&'static Queue> {
    QUEUES.iter().find(|queue| queue.class == class)
}

/// What a call does when the queue is full (an insertion) or empty (a read).
#[derive(Clone, Copy, PartialEq)]
enum Stuck {
    Throw,
    /// Answers `false` or `null`.
    GiveUp,
    /// Waits, for the time the call gives if it gives one.
    Wait,
}

/// The insertion of one element `name` is: whether at the front, and what a
/// full queue does.
fn insertion(name: &str, arguments: usize) -> Option<(bool, Stuck)> {
    Some(match (name, arguments) {
        ("add" | "addLast", 1) => (false, Stuck::Throw),
        ("addFirst" | "push", 1) => (true, Stuck::Throw),
        ("offer" | "offerLast", 1) => (false, Stuck::GiveUp),
        ("offerFirst", 1) => (true, Stuck::GiveUp),
        ("put" | "putLast", 1) | ("offer" | "offerLast", 3) => (false, Stuck::Wait),
        ("putFirst", 1) | ("offerFirst", 3) => (true, Stuck::Wait),
        _ => return None,
    })
}

/// The read of one end `name` is: whether of the back, whether it removes the
/// element, and what an empty queue does.
fn end_read(name: &str, arguments: usize) -> Option<(bool, bool, Stuck)> {
    Some(match (name, arguments) {
        ("poll" | "pollFirst", 0) => (false, true, Stuck::GiveUp),
        ("pollLast", 0) => (true, true, Stuck::GiveUp),
        ("poll" | "pollFirst", 2) | ("take" | "takeFirst", 0) => (false, true, Stuck::Wait),
        ("pollLast", 2) | ("takeLast", 0) => (true, true, Stuck::Wait),
        ("remove" | "removeFirst" | "pop", 0) => (false, true, Stuck::Throw),
        ("removeLast", 0) => (true, true, Stuck::Throw),
        ("peek" | "peekFirst", 0) => (false, false, Stuck::GiveUp),
        ("peekLast", 0) => (true, false, Stuck::GiveUp),
        ("element" | "getFirst", 0) => (false, false, Stuck::Throw),
        ("getLast", 0) => (true, false, Stuck::Throw),
        _ => return None,
    })
}

/// The descriptor of a method `SelfCalls` names as called.
fn descriptor_of(call: &str) -> &'static str {
    match call {
        "addFirst/1" | "addLast/1" | "putLast/1" => "(Ljava/lang/Object;)V",
        "offerLast/3" => "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z",
        "pollFirst/2" => "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;",
        "drainTo/2" => "(Ljava/util/Collection;I)I",
        "size/0" => "()I",
        "toArray/0" => "()[Ljava/lang/Object;",
        _ if call.ends_with("/0") => "()Ljava/lang/Object;",
        _ => "(Ljava/lang/Object;)Z",
    }
}

fn thrown(class: &str, message: Option<&str>) -> NativeError {
    NativeError::UncaughtException {
        class: class.into(),
        message: message.map(str::to_owned),
        frame: None,
    }
}

fn boolean(flag: bool) -> Option<Value> {
    Some(Value::Int(i32::from(flag)))
}

impl<H: Host> Runtime<'_, H> {
    /// Whether `value` is a queue this module or `priority_queue.rs` answers
    /// for.
    pub(crate) fn is_modelled_queue(&self, value: &Value) -> bool {
        self.is_concurrent_queue(value) || self.is_priority_queue(value)
    }

    /// Whether `value` is one of `QUEUES`.
    pub(crate) fn is_concurrent_queue(&self, value: &Value) -> bool {
        self.host_collection_class(value)
            .is_some_and(|class| queue_named(&class).is_some())
    }

    /// A call on one of `QUEUES`. `Ok(None)` leaves it to the rest of the
    /// dispatch.
    pub(crate) fn invoke_blocking_queue(
        &mut self,
        r: &MethodRef,
        opcode: u8,
        receiver: Option<&Value>,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some(receiver) = receiver.filter(|_| matches!(opcode, 0xb6 | 0xb7 | 0xb9)) else {
            return Ok(None);
        };
        let Some(marker) = expect_ref(receiver).cloned() else {
            return Ok(None);
        };
        if r.name == "<init>" {
            return match queue_named(&r.owner) {
                Some(queue) => self.construct_queue(r, queue, receiver, &marker, args),
                None => Ok(None),
            };
        }
        let Some(queue) = self
            .host_collection_class(receiver)
            .as_deref()
            .and_then(queue_named)
        else {
            return Ok(None);
        };
        let call = format!("{}/{}", r.name, args.len());
        if self.self_call_overridden(queue.self_calls, receiver, &call) {
            return self.host.unknown_operand_call(r).map(Some);
        }
        if let Some((front, full)) = insertion(&r.name, args.len()) {
            return self.queue_insert(r, queue, &marker, args, front, full);
        }
        if let Some((back, remove, empty)) = end_read(&r.name, args.len()) {
            return self.queue_read_end(r, &marker, args, back, remove, empty);
        }
        self.queue_member(r, queue, receiver, &marker, args)
    }

    /// Whether `call` runs a method a jar subclass overrides.
    pub(crate) fn self_call_overridden(
        &self,
        self_calls: SelfCalls,
        receiver: &Value,
        call: &str,
    ) -> bool {
        let Some(class) = self.interpreted_object_class(receiver) else {
            return false;
        };
        self_calls
            .iter()
            .filter(|(caller, _)| *caller == call)
            .flat_map(|(_, called)| *called)
            .any(|called| self.jar_overrides(&class, called))
    }

    fn jar_overrides(&self, class: &str, call: &str) -> bool {
        let name = call.split('/').next().unwrap_or(call);
        matches!(
            self.member_owner(class, name, descriptor_of(call)),
            Some((_, true))
        )
    }

    fn construct_queue(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        receiver: &Value,
        marker: &str,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let (capacity, source) = match (r.descriptor.as_str(), args) {
            ("()V", []) => (i32::MAX, None),
            ("(I)V", [Value::Int(capacity)]) | ("(IZ)V", [Value::Int(capacity), _]) => {
                (*capacity, None)
            }
            ("(Ljava/util/Collection;)V", [source]) => (i32::MAX, Some(source)),
            ("(IZLjava/util/Collection;)V", [Value::Int(capacity), _, source]) => {
                (*capacity, Some(source))
            }
            _ => return Ok(None),
        };
        if capacity <= 0 {
            return Err(thrown(IAE, None));
        }
        let mut elements = Vec::new();
        if let Some(source) = source {
            if *source == Value::Ref(None) {
                return Err(thrown(NPE, Some(NULL_COLLECTION)));
            }
            let Some(incoming) = self.queue_source(source)? else {
                return self.host.unknown_operand_call(r).map(Some);
            };
            for element in incoming {
                if element == Value::Ref(None) {
                    return Err(thrown(NPE, None));
                }
                if elements.len() >= capacity as usize {
                    return Err(thrown(IAE, None));
                }
                elements.push(element);
            }
        }
        let array = queue.class == "java/util/concurrent/ArrayBlockingQueue";
        let empty = MethodRef {
            owner: queue.class.into(),
            name: "<init>".into(),
            descriptor: if array { "(I)V" } else { "()V" }.into(),
        };
        let size = [Value::Int(capacity)];
        self.host
            .invoke_instance(&empty, receiver, if array { &size } else { &[] })?;
        if queue.full.is_some() {
            self.host.set_queue_capacity(marker, capacity);
        }
        if !elements.is_empty() {
            self.host.replace_mutable_collection(receiver, elements);
        }
        Ok(Some(Value::Void))
    }

    /// The elements of a collection a queue copies, in the order it gives
    /// them; `None` when that is not known.
    fn queue_source(&mut self, source: &Value) -> Result<Option<Vec<Value>>, NativeError> {
        let known = matches!(
            self.host_collection_kind(source),
            Some(object_methods::CollectionKind::List | object_methods::CollectionKind::Set)
        ) || self.host.holds_collection(source);
        let own_iteration = self.interpreted_object_class(source).is_some_and(|class| {
            [
                ("iterator", "()Ljava/util/Iterator;"),
                ("toArray", "()[Ljava/lang/Object;"),
                ("forEach", "(Ljava/util/function/Consumer;)V"),
            ]
            .iter()
            .any(|(name, descriptor)| {
                matches!(self.member_owner(&class, name, descriptor), Some((_, true)))
            })
        });
        if !known
            || own_iteration
            || self.host_collection_kind(source) == Some(object_methods::CollectionKind::Map)
            || self.collection_uncertain(source)
            || self.identity_set_order_unknown(source)
        {
            return Ok(None);
        }
        self.collection_elements(source).map(Some)
    }

    /// The room left, `None` when the capacity is not known.
    fn queue_room(&self, queue: &Queue, marker: &str) -> Option<usize> {
        let len = self.host.collection_slice(marker)?.len();
        if queue.full.is_none() {
            return Some(usize::MAX);
        }
        let capacity = usize::try_from(self.host.queue_capacity(marker)?).ok()?;
        Some(capacity.saturating_sub(len))
    }

    fn queue_insert(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        marker: &str,
        args: &[Value],
        front: bool,
        full: Stuck,
    ) -> Result<Option<Value>, NativeError> {
        let element = &args[0];
        if *element == Value::Ref(None) {
            return Err(thrown(NPE, None));
        }
        if args.get(2) == Some(&Value::Ref(None)) {
            return Err(thrown(NPE, Some(NULL_UNIT)));
        }
        let Some(room) = self.queue_room(queue, marker) else {
            return self.host.unknown_operand_call(r).map(Some);
        };
        if room == 0 {
            return match (full, args.get(1)) {
                (Stuck::Throw, _) => Err(thrown("java/lang/IllegalStateException", queue.full)),
                (Stuck::GiveUp, _) => Ok(boolean(false)),
                (Stuck::Wait, Some(Value::Long(time))) if *time <= 0 => Ok(boolean(false)),
                (Stuck::Wait, _) => self.host.unknown_operand_call(r).map(Some),
            };
        }
        if let Some(list) = self.host.collection_vec_mut(marker) {
            let at = if front { 0 } else { list.len() };
            list.insert(at, element.clone());
            self.note_insertion(marker);
        }
        Ok(if r.descriptor.ends_with('V') {
            Some(Value::Void)
        } else {
            boolean(true)
        })
    }

    fn queue_read_end(
        &mut self,
        r: &MethodRef,
        marker: &str,
        args: &[Value],
        back: bool,
        remove: bool,
        empty: Stuck,
    ) -> Result<Option<Value>, NativeError> {
        if args.get(1) == Some(&Value::Ref(None)) {
            return Err(thrown(NPE, Some(NULL_UNIT)));
        }
        let Some(list) = self.host.collection_slice(marker) else {
            return self.host.unknown_operand_call(r).map(Some);
        };
        let end = if back { list.last() } else { list.first() };
        let Some(element) = end.cloned() else {
            return match (empty, args.first()) {
                (Stuck::Throw, _) => Err(thrown("java/util/NoSuchElementException", None)),
                (Stuck::GiveUp, _) => Ok(Some(Value::Ref(None))),
                (Stuck::Wait, Some(Value::Long(time))) if *time <= 0 => Ok(Some(Value::Ref(None))),
                (Stuck::Wait, _) => self.host.unknown_operand_call(r).map(Some),
            };
        };
        if remove && let Some(list) = self.host.collection_vec_mut(marker) {
            let behind_head = back && list.len() > 1;
            if back {
                list.pop();
            } else {
                list.remove(0);
            }
            self.host.note_queue_removal(marker, behind_head);
        }
        Ok(Some(element))
    }

    fn queue_member(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        receiver: &Value,
        marker: &str,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        match (r.name.as_str(), args) {
            ("size" | "isEmpty", []) => {
                let Some(len) = self.host.collection_slice(marker).map(<[Value]>::len) else {
                    return Ok(None);
                };
                Ok(if r.name == "size" {
                    Some(Value::Int(len as i32))
                } else {
                    boolean(len == 0)
                })
            }
            ("remainingCapacity", []) if queue.full.is_some() => {
                match self.queue_room(queue, marker) {
                    Some(room) => Ok(Some(Value::Int(room as i32))),
                    None => self.host.unknown_operand_call(r).map(Some),
                }
            }
            ("clear", []) => {
                let removes = self
                    .host
                    .collection_slice(marker)
                    .is_some_and(|list| !list.is_empty());
                self.host.replace_mutable_collection(receiver, Vec::new());
                if removes {
                    self.host.note_queue_removal(marker, false);
                }
                Ok(Some(Value::Void))
            }
            ("contains", [element]) => {
                let elements = self.collection_elements(receiver)?;
                let generation = self.host.collection_generation(marker);
                let found = self.queue_index_of(element, &elements, false)?;
                if self.host.collection_generation(marker) != generation {
                    // An `equals` changed the queue.
                    return self.host.unknown_operand_call(r).map(Some);
                }
                Ok(boolean(found.is_some()))
            }
            ("containsAll", [source]) => {
                if *source == Value::Ref(None) {
                    return Err(thrown(NPE, Some(NULL_COLLECTION)));
                }
                let Some(wanted) = self.queue_source(source)? else {
                    return self.host.unknown_operand_call(r).map(Some);
                };
                let elements = self.collection_elements(receiver)?;
                let generation = self.host.collection_generation(marker);
                let mut all = true;
                for element in &wanted {
                    if self.queue_index_of(element, &elements, false)?.is_none() {
                        all = false;
                        break;
                    }
                }
                if self.host.collection_generation(marker) != generation {
                    return self.host.unknown_operand_call(r).map(Some);
                }
                Ok(boolean(all))
            }
            ("remove" | "removeFirstOccurrence" | "removeLastOccurrence", [element]) => {
                if *element == Value::Ref(None) && queue.remove_null_throws {
                    return Err(thrown(NPE, None));
                }
                let mut elements = self.collection_elements(receiver)?;
                let last = r.name == "removeLastOccurrence";
                let generation = self.host.collection_generation(marker);
                let found = self.queue_index_of(element, &elements, last)?;
                if self.host.collection_generation(marker) != generation {
                    // An `equals` changed the queue.
                    return self.host.unknown_operand_call(r).map(Some);
                }
                if let Some(at) = found {
                    elements.remove(at);
                    self.host.replace_mutable_collection(receiver, elements);
                    self.host.note_queue_removal(marker, at > 0);
                }
                Ok(boolean(found.is_some()))
            }
            ("addAll", [source]) => self.queue_add_all(r, queue, receiver, marker, source),
            ("removeAll" | "retainAll", [source]) => {
                if *source == Value::Ref(None) {
                    return Err(thrown(NPE, None));
                }
                let retain = r.name == "retainAll";
                self.queue_remove_where(r, queue, receiver, marker, |this, element| {
                    let contained = this.bulk_argument_contains(source, element)?;
                    Ok(contained.map(|contained| contained != retain))
                })
            }
            ("removeIf", [predicate]) => {
                if *predicate == Value::Ref(None) {
                    return Err(thrown(NPE, None));
                }
                self.queue_remove_where(r, queue, receiver, marker, |this, element| {
                    let test = this.apply_callback(predicate, std::slice::from_ref(element))?;
                    Ok(Some(test != Value::Int(0)))
                })
            }
            ("forEach", [Value::Ref(None)]) => Err(thrown(NPE, None)),
            ("forEach", [action]) if !self.collection_uncertain(receiver) => {
                self.queue_for_each(r, queue, receiver, marker, action)
            }
            ("drainTo", [target]) => self.queue_drain_to(r, receiver, target, i32::MAX),
            ("drainTo", [target, Value::Int(most)]) => {
                self.queue_drain_to(r, receiver, target, *most)
            }
            _ => Ok(None),
        }
    }

    /// The first (or last) of `elements` the argument `equals`. `null` is in
    /// no queue.
    fn queue_index_of(
        &mut self,
        wanted: &Value,
        elements: &[Value],
        last: bool,
    ) -> Result<Option<usize>, NativeError> {
        if *wanted == Value::Ref(None) {
            return Ok(None);
        }
        for step in 0..elements.len() {
            let at = if last {
                elements.len() - 1 - step
            } else {
                step
            };
            if self.java_equals(wanted, &elements[at])? {
                return Ok(Some(at));
            }
        }
        Ok(None)
    }

    /// Drop the elements `doomed` picks, a batch at a time: an exception
    /// leaves the earlier batches removed. `None` from `doomed`, or a callback
    /// that changes the queue, is counted.
    ///
    /// With an iterator linked, `ArrayBlockingQueue` drops each element as soon
    /// as it is picked. The result is the same unless a later callback throws or
    /// reads the queue, so those are counted.
    fn queue_remove_where(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        receiver: &Value,
        marker: &str,
        mut doomed: impl FnMut(&mut Self, &Value) -> Result<Option<bool>, NativeError>,
    ) -> Result<Option<Value>, NativeError> {
        let elements = self.collection_elements(receiver)?;
        let removals = self.host.queue_removals(marker).all;
        let linked = queue.reads_in_place && self.host.queue_has_walker(marker);
        let mut picked = false;
        let mut at = 0;
        for batch in elements.chunks(queue.batch) {
            let generation = self.host.collection_generation(marker);
            let mut kept = Vec::with_capacity(batch.len());
            let mut behind_head = false;
            for element in batch {
                // Whether JDK 25's queue already differs from this one.
                let ahead = linked && picked;
                if ahead {
                    self.host.watch_queue_reads(marker);
                }
                let verdict = doomed(self, element);
                let read = ahead && self.host.unwatch_queue_reads();
                if read || (ahead && verdict.is_err()) {
                    self.host.unknown_operand_call(r)?;
                }
                let verdict = verdict?;
                picked |= verdict == Some(true);
                match verdict {
                    Some(true) => behind_head |= at > 0 || !kept.is_empty(),
                    Some(false) => kept.push(element.clone()),
                    None => return self.host.unknown_operand_call(r).map(Some),
                }
            }
            if self.host.collection_generation(marker) != generation {
                if queue.reads_in_place
                    && kept.len() == batch.len()
                    && self.only_appended(marker, &elements, removals)
                {
                    return Ok(boolean(false));
                }
                return self.host.unknown_operand_call(r).map(Some);
            }
            let end = at + batch.len();
            let next = at + kept.len();
            if next != end
                && let Some(list) = self.host.collection_vec_mut(marker)
            {
                list.splice(at..end, kept);
                self.host.note_queue_removal(marker, behind_head);
            }
            at = next;
        }
        Ok(boolean(at != elements.len()))
    }

    /// `source.contains(element)`, also for a queue or deque: each asks
    /// `element.equals(e)` of its elements in turn.
    pub(crate) fn bulk_argument_contains(
        &mut self,
        source: &Value,
        element: &Value,
    ) -> Result<Option<bool>, NativeError> {
        if let Some(contained) = self.argument_contains(source, element)? {
            return Ok(Some(contained));
        }
        let own_contains = self
            .interpreted_object_class(source)
            .is_some_and(|class| self.jar_overrides(&class, "contains/1"));
        if own_contains
            || self.collection_uncertain(source)
            || !(self.is_modelled_queue(source) || self.is_array_deque(source))
        {
            return Ok(None);
        }
        let elements = self.collection_elements(source)?;
        let found = self.queue_index_of(element, &elements, false)?;
        Ok(Some(found.is_some()))
    }

    /// Whether a walk over `snapshot` that has `snapshot[at..]` left to visit
    /// goes on as if nothing had changed since `before`: elements were only
    /// removed, and certainly none of those left. Equal elements cannot be told
    /// apart, so the first one left must have no earlier place to match.
    pub(crate) fn walk_is_intact(
        &self,
        marker: &str,
        before: crate::runtime::mod_count::ModStamp,
        snapshot: &[Value],
        at: usize,
    ) -> bool {
        let rest = snapshot.get(at..).unwrap_or_default();
        self.mod_stamp(marker) == before
            && self.host.collection_slice(marker).is_some_and(|live| {
                if rest.is_empty() {
                    return true;
                }
                if !live.ends_with(rest) {
                    return false;
                }
                // The earliest places the elements up to the first one left can
                // have had in `snapshot`.
                let mut from = snapshot.iter();
                live[..=live.len() - rest.len()]
                    .iter()
                    .all(|element| from.any(|old| old == element))
                    && from.len() < rest.len()
            })
    }

    /// Whether nothing was removed since `removals` were counted, and
    /// `elements` are still at the front.
    fn only_appended(&self, marker: &str, elements: &[Value], removals: u32) -> bool {
        self.host.queue_removals(marker).all == removals
            && self
                .host
                .collection_slice(marker)
                .is_some_and(|live| live.starts_with(elements))
    }

    /// `walker` now walks the queue `marker`. JDK 25 links no iterator to an
    /// empty queue.
    pub(crate) fn link_queue_walker(&mut self, marker: &str, walker: &str) {
        if self
            .host
            .collection_slice(marker)
            .is_some_and(|list| !list.is_empty())
        {
            self.host.set_queue_walker(marker, walker, true);
        }
    }

    /// Note the calls that walk a queue without an iterator the runtime sees:
    /// its own streams and spliterator, and a `containsAll` of it.
    pub(crate) fn note_unseen_queue_walk(
        &mut self,
        r: &MethodRef,
        receiver: Option<&Value>,
        args: &[Value],
    ) {
        let walked = match (r.name.as_str(), args) {
            ("stream" | "parallelStream" | "spliterator", []) => receiver,
            ("containsAll", [source]) => Some(source),
            _ => None,
        };
        if let Some(queue) = walked
            && self.is_concurrent_queue(queue)
            && let Some(marker) = expect_ref(queue)
        {
            self.link_queue_walker(marker, UNSEEN_WALK);
        }
    }

    /// The mark of a walk over the queue `source` that starts now.
    pub(crate) fn walk_mark(&self, source: &str) -> WalkMark {
        WalkMark {
            generation: self.host.collection_generation(source),
            behind_head: self.host.queue_removals(source).behind_head,
        }
    }

    /// After `done` elements of `Iterator.forEachRemaining` over the queue
    /// `source`. `ArrayBlockingQueue` reads its array as it goes and the linked
    /// blocking queues read `batch` elements at once, so there a change of what
    /// is left is counted, at once or at the end of a batch. `thrown`: the
    /// action threw, after which those iterators are not left where the host's is.
    ///
    /// `ArrayBlockingQueue`'s iterator follows a removal made while it hands on
    /// the element it held. From the next element on it reads the array by
    /// position, so a removal from behind the head is counted, also when it took
    /// an element already visited.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn queue_walked(
        &mut self,
        r: &MethodRef,
        source: &str,
        before: crate::runtime::mod_count::ModStamp,
        iterator: &str,
        done: usize,
        thrown: bool,
        mark: &mut WalkMark,
    ) -> Result<(), NativeError> {
        let Some(queue) = self
            .host_collection_class(&crate::runtime::jar_object::stored_value(source))
            .as_deref()
            .and_then(queue_named)
        else {
            return Ok(());
        };
        if !queue.reads_in_place && queue.batch == 1 {
            return Ok(());
        }
        let behind_head = self.host.queue_removals(source).behind_head;
        if done == 1 {
            mark.behind_head = behind_head;
        }
        let generation = self.host.collection_generation(source);
        let unchanged = generation.is_some() && generation == mark.generation;
        let looks = queue.reads_in_place || done.is_multiple_of(queue.batch);
        if !thrown && (unchanged || !looks) {
            return Ok(());
        }
        let (Some(at), Some(snapshot)) = (
            self.host.iterator_cursor(iterator),
            self.host.iterator_snapshot(iterator),
        ) else {
            return Ok(());
        };
        if at >= snapshot.len() {
            return Ok(());
        }
        let moved = queue.reads_in_place && behind_head != mark.behind_head;
        if thrown || moved || !self.walk_is_intact(source, before, snapshot, at) {
            self.host.unknown_operand_call(r)?;
        }
        mark.generation = generation;
        Ok(())
    }

    /// Note an insertion: an iterator may come to the new element. (These
    /// classes have no `modCount`, so the stamp counts nothing else.)
    fn note_insertion(&mut self, marker: &str) {
        self.bump_mod_count(marker, false);
    }

    fn queue_for_each(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        receiver: &Value,
        marker: &str,
        action: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let elements = self.collection_elements(receiver)?;
        let before = self.mod_stamp(marker);
        let removals = self.host.queue_removals(marker).all;
        let generation = self.host.collection_generation(marker);
        for (at, element) in elements.iter().enumerate() {
            if !self.run_functional(
                (
                    "java/util/function/Consumer",
                    "accept",
                    "(Ljava/lang/Object;)V",
                ),
                action,
                std::slice::from_ref(element),
            )? {
                return self.host.unknown_operand_call(r).map(Some);
            }
            if self.host.collection_generation(marker) == generation {
                continue;
            }
            let next = at + 1;
            let intact = if queue.reads_in_place {
                self.only_appended(marker, &elements, removals)
            } else if queue.batch == 1 || (next % queue.batch == 0 && next < elements.len()) {
                self.walk_is_intact(marker, before, &elements, next)
            } else {
                true
            };
            if !intact {
                return self.host.unknown_operand_call(r).map(Some);
            }
        }
        Ok(Some(Value::Void))
    }

    fn queue_add_all(
        &mut self,
        r: &MethodRef,
        queue: &Queue,
        receiver: &Value,
        marker: &str,
        source: &Value,
    ) -> Result<Option<Value>, NativeError> {
        if *source == Value::Ref(None) {
            let message = queue.add_all_checks_first.then_some(NULL_COLLECTION);
            return Err(thrown(NPE, message));
        }
        if source == receiver {
            return Err(thrown(IAE, None));
        }
        let (Some(incoming), Some(room)) =
            (self.queue_source(source)?, self.queue_room(queue, marker))
        else {
            return self.host.unknown_operand_call(r).map(Some);
        };
        let null = incoming
            .iter()
            .position(|element| *element == Value::Ref(None));
        if null.is_some() && queue.add_all_checks_first {
            return Err(thrown(NPE, None));
        }
        // The elements before a `null` or past the capacity stay.
        let end = null.unwrap_or(incoming.len());
        let added = end.min(room);
        if added > 0
            && let Some(list) = self.host.collection_vec_mut(marker)
        {
            list.extend_from_slice(&incoming[..added]);
            self.note_insertion(marker);
        }
        if end > room {
            return Err(thrown("java/lang/IllegalStateException", queue.full));
        }
        if null.is_some() {
            return Err(thrown(NPE, None));
        }
        Ok(boolean(added > 0))
    }

    fn queue_drain_to(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        target: &Value,
        most: i32,
    ) -> Result<Option<Value>, NativeError> {
        if *target == Value::Ref(None) {
            return Err(thrown(NPE, None));
        }
        if target == receiver {
            return Err(thrown(IAE, None));
        }
        let mut left = self.collection_elements(receiver)?;
        let most = usize::try_from(most).unwrap_or(0).min(left.len());
        if most == 0 {
            return Ok(Some(Value::Int(0)));
        }
        let Some(room) = self.drain_room(target) else {
            return self.host.unknown_operand_call(r).map(Some);
        };
        let moved: Vec<Value> = left.drain(..most.min(room)).collect();
        self.host.replace_mutable_collection(receiver, left);
        if !moved.is_empty() {
            let marker = expect_ref(receiver).cloned().unwrap_or_default();
            self.host.note_queue_removal(&marker, false);
        }
        self.drain_into(target, moved, most)
    }

    /// How many elements `drainTo` can add to `target`: another of `QUEUES`
    /// or a plain list. `None` for any other target, which is counted.
    pub(crate) fn drain_room(&self, target: &Value) -> Option<usize> {
        let class = self.host_collection_class(target)?;
        let marker = expect_ref(target)?;
        if self.collection_uncertain(target)
            || self
                .interpreted_object_class(target)
                .is_some_and(|class| self.jar_overrides(&class, "add/1"))
        {
            return None;
        }
        if let Some(queue) = queue_named(&class) {
            if self.self_call_overridden(queue.self_calls, target, "add/1") {
                return None;
            }
            return self.queue_room(queue, marker);
        }
        let plain = matches!(
            class.as_str(),
            "java/util/ArrayList" | "java/util/LinkedList" | "java/util/ArrayDeque"
        );
        (plain && self.host.collection_slice(marker).is_some()).then_some(usize::MAX)
    }

    /// Add what `drainTo` took to `target`, and answer `wanted`, the number it
    /// was to move. A `target` with room for fewer throws after the last one.
    pub(crate) fn drain_into(
        &mut self,
        target: &Value,
        moved: Vec<Value>,
        wanted: usize,
    ) -> Result<Option<Value>, NativeError> {
        let marker = expect_ref(target).cloned().unwrap_or_default();
        let short = moved.len() < wanted;
        for _ in &moved {
            self.bump_mod_count(&marker, false);
        }
        if let Some(layout) = self.host.deque_layout(&marker) {
            let size = self
                .host
                .collection_slice(&marker)
                .map_or(0, <[Value]>::len);
            // One `add` each.
            let layout =
                (size..size + moved.len()).fold(layout, |layout, size| layout.add_last(size));
            self.host.store_deque_layout(&marker, Some(layout));
        }
        if let Some(list) = self.host.collection_vec_mut(&marker) {
            list.extend(moved);
        }
        if short {
            let class = self.host_collection_class(target).unwrap_or_default();
            let full = queue_named(&class).and_then(|queue| queue.full);
            return Err(thrown("java/lang/IllegalStateException", full));
        }
        Ok(Some(Value::Int(wanted as i32)))
    }
}
