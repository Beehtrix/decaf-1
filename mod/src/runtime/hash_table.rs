//! The bucket table of a `java.util.HashMap` (and the `HashSet`,
//! `LinkedHashMap` and `LinkedHashSet` built on it), as JDK 25 lays it out.
//!
//! The host keeps a map's entries in a plain list. A `HashMap` iterates its
//! table bin by bin, so its order depends on every key's hash, the table's
//! capacity and the history of puts and resizes: `HashSet` of
//! `"pear","b","apple","a"` iterates `apple,a,pear,b` on a JVM. This module
//! keeps the table the JDK would have, so the host's list can be put in that
//! order, and so a lookup knows which entries the JDK compares a key with
//! (only those in the key's bin with an equal hash).
//!
//! What it models, from `HashMap`'s source:
//!
//! - **`hash(key)`** is `h ^ (h >>> 16)`; a key's bin is that masked by
//!   `capacity - 1`.
//! - **Sizing.** A table is allocated by the first insertion: at the
//!   capacity a constructor stored in `threshold` (`tableSizeFor`), or 16.
//!   `resize()` doubles it and its threshold (`capacity * loadFactor`,
//!   computed in `float` while the capacity is below 16), and splits every
//!   bin into its low and high half keeping order.
//! - **`putVal`** (`put`, `putIfAbsent`, `HashSet.add`, `putAll`) appends to
//!   the bin's tail, turns a bin that already held 8 nodes into a tree (or
//!   resizes a table smaller than 64 instead), then resizes when the size
//!   passes the threshold.
//! - **`computeIfAbsent`/`compute`/`merge`** resize *before* inserting when
//!   the size already passed the threshold, insert at the bin's **head**, and
//!   treeify a bin that already held 7 nodes.
//! - **Removal** unlinks a node; the table never shrinks, `clear` keeps it.
//!
//! A tree bin orders and searches its nodes by `compareTo` and identity
//! hashes, which this does not model: once a bin would become a tree the
//! table is marked [`HashTable::treeified`] and its order is unknown. So is
//! the order of a table holding a key whose hash no run can reproduce (an
//! identity hash): such a key is kept in [`HashTable::unplaced`], counted in
//! the size but in no bin.
//!
//! Each node keeps the key's [`Value`] itself, not only its item marker: a
//! handle's origin says which object it is, so `p.key == key` (the same
//! handle added twice) and a stored handle's own `equals` answer exactly. A
//! node is still found by its marker (the host's list holds one entry per
//! marker), and its stored hash is the one it was inserted with, so a key
//! whose hash changed after it was put (a chat component appended to) is not
//! in its new bin, as in the JDK.
//!
//! `ConcurrentHashMap` (and `Properties`, which holds one), `Hashtable` and
//! `WeakHashMap` keep a table of their own shape, which [`Layout`] tells
//! apart: how a hash picks its bin, where in the bin a new node goes, when
//! and how the table grows, and which way it is walked. Their rules come from
//! runs of JDK 25 (`tests/fixtures/map_order`), not from its source.

use std::collections::{BTreeMap, HashMap};

use crate::runtime::{NativeError, Value, collection_item_marker};

/// `HashMap.DEFAULT_INITIAL_CAPACITY`.
const DEFAULT_CAPACITY: usize = 16;
/// `HashMap.MAXIMUM_CAPACITY`.
const MAXIMUM_CAPACITY: usize = 1 << 30;
/// `HashMap.TREEIFY_THRESHOLD`.
pub(crate) const TREEIFY_THRESHOLD: usize = 8;
/// `HashMap.MIN_TREEIFY_CAPACITY`.
const MIN_TREEIFY_CAPACITY: usize = 64;

/// `HashMap.hash(key)` for a key whose `hashCode()` is `hash`. It is its
/// own inverse: `spread(spread(h)) == h`.
pub(crate) fn spread(hash: i32) -> i32 {
    hash ^ ((hash as u32) >> 16) as i32
}

/// `HashMap.tableSizeFor(cap)`: the power of two at or above `cap`.
pub(crate) fn table_size_for(cap: i64) -> i32 {
    if cap <= 1 {
        return 1;
    }
    let size = (cap as u64).next_power_of_two();
    size.min(MAXIMUM_CAPACITY as u64) as i32
}

/// `(int) Math.ceil(n / (double) 0.75f)`: `HashMap.calculateHashMapCapacity`.
pub(crate) fn capacity_for(mappings: usize) -> i64 {
    (mappings as f64 / f64::from(0.75_f32)).ceil() as i64
}

/// The bins of a table too large to make.
const BINS_OF_UNKNOWN_ORDER: usize = 1 << 16;

/// Whose table it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    HashMap,
    /// `ConcurrentHashMap`: a new node goes to its bin's tail. A table at
    /// three quarters of its size doubles, and a doubled bin keeps the order
    /// of its last run of nodes that stay together and reverses the others.
    Concurrent,
    /// `Hashtable`: a bin is the hash modulo a size that is no power of two, a
    /// new node goes to its bin's head, and the bins are walked backwards.
    Hashtable,
    /// `WeakHashMap`: as `Hashtable`, over a power of two and a hash spread
    /// its own way. Growing moves every node to its new bin's head, and a
    /// table found nearly empty then moves them all back.
    Weak,
}

/// A `HashMap.Node`: the key, its item marker (how the host's list names
/// it), and the spread hash it was inserted with.
#[derive(Clone, Debug, PartialEq)]
struct Node {
    marker: String,
    key: Value,
    /// Spread as its [`Layout`] spreads it.
    hash: i32,
}

/// One table's state. Nodes are named by the host's item markers and keep
/// their key's value and the spread hash it was inserted with, as a
/// `HashMap.Node` does.
#[derive(Clone, Debug, PartialEq)]
pub struct HashTable {
    /// The JDK's `table`, bin by bin; empty until the first insertion.
    bins: Vec<Vec<Node>>,
    /// The JDK's `threshold` (the initial capacity before allocation).
    threshold: i64,
    load_factor: f32,
    /// Keys whose hash is an identity hash, by marker: in the size, in no
    /// bin.
    pub(crate) unplaced: BTreeMap<String, Value>,
    /// A bin became a tree, whose order this does not model.
    pub(crate) treeified: bool,
    /// Iterates in insertion order (`LinkedHashMap`/`LinkedHashSet`), which
    /// the host's list already is.
    pub(crate) linked: bool,
    /// A `LinkedHashMap` in access order, whose reordering moves through
    /// `linked_order` when a node is accessed.
    pub(crate) access_order: bool,
    /// The linked-list order of a `LinkedHashMap`/`LinkedHashSet`. For an
    /// access-order map this changes when an existing node is touched. The
    /// ordinary hash bins remain the lookup table and do not move.
    pub(crate) linked_order: Vec<String>,
    /// Filled from a source whose order was unknown.
    pub(crate) tainted: bool,
    /// The rule of a collection that is no `HashMap`, whose keys this table
    /// only indexes (`value_keys.rs`): its list keeps its own order.
    pub(crate) foreign: Option<crate::runtime::value_keys::KeyRule>,
    layout: Layout,
    /// Every node by marker, with its key's `hashCode()` (`None`: unplaced), so
    /// `contains`/`stored_hash`/`remove`/`refresh` reach a node in its bin
    /// without walking the table (#203).
    index: HashMap<String, Option<i32>>,
    /// The host collection generation (`collection_store.rs`) at which the
    /// table last mirrored the host's list exactly (the same keys and, when
    /// [`Self::ordered`], in this table's order): while the generation is
    /// still that, the reconciliation (`Runtime::resync_hash_table`) has
    /// nothing to do. Every structural change clears it; the paths that
    /// change the list and the table together set it again.
    pub(crate) synced: Option<u64>,
    /// Moves on every structural change (insert, remove, resize, clear), as
    /// a `HashMap`'s `modCount` does for a function run inside `compute`.
    pub(crate) version: u64,
    /// For an insertion-ordered table (`linked`) mirrored by its list: each
    /// key's entry index in the list, `None` until rebuilt after a removal
    /// shifted them (#203).
    pub(crate) positions: Option<HashMap<String, usize>>,
}

impl HashTable {
    pub(crate) fn root_texts<'a>(&'a self, out: &mut Vec<&'a str>) {
        for bin in &self.bins {
            for node in bin {
                out.push(node.marker.as_str());
                crate::runtime::heap::visit_value_texts(&node.key, |t| out.push(t));
            }
        }
        for (marker, value) in &self.unplaced {
            out.push(marker.as_str());
            crate::runtime::heap::visit_value_texts(value, |t| out.push(t));
        }
    }

    /// `new HashMap<>(initialCapacity, loadFactor)`; `None` is `new
    /// HashMap<>()`.
    pub(crate) fn new(initial_capacity: Option<i32>, load_factor: f32) -> Self {
        Self {
            bins: Vec::new(),
            threshold: initial_capacity.map_or(0, |cap| i64::from(table_size_for(cap.into()))),
            load_factor,
            unplaced: BTreeMap::new(),
            treeified: false,
            linked: false,
            access_order: false,
            linked_order: Vec::new(),
            tainted: false,
            foreign: None,
            layout: Layout::HashMap,
            index: HashMap::new(),
            synced: None,
            version: 0,
            positions: None,
        }
    }

    /// The table of a new map of another class, made with these arguments
    /// (`None`: without a capacity). `threshold` holds the size of the table
    /// to come until the first insertion makes it.
    pub(crate) fn laid_out(layout: Layout, capacity: Option<i32>, load_factor: f32) -> Self {
        let size = match (layout, capacity) {
            (Layout::HashMap, capacity) => return Self::new(capacity, load_factor),
            (Layout::Concurrent | Layout::Weak, None) => DEFAULT_CAPACITY as i64,
            (Layout::Concurrent, Some(cap)) => {
                // Java sizes for at least one writer (`concurrencyLevel`).
                let cap = cap.max(1) as f32;
                table_size_for((1.0 + f64::from(cap / load_factor)) as i64).into()
            }
            (Layout::Hashtable, None) => 11,
            (Layout::Hashtable, Some(cap)) => i64::from(cap.max(1)),
            (Layout::Weak, Some(cap)) => table_size_for(cap.into()).into(),
        };
        let mut table = Self::new(None, load_factor);
        table.layout = layout;
        table.threshold = size;
        table
    }

    /// The table a copy constructor starts with, for `mappings` entries.
    pub(crate) fn for_copy(layout: Layout, mappings: usize) -> Self {
        let mappings = i32::try_from(mappings).unwrap_or(i32::MAX);
        let capacity = match layout {
            Layout::HashMap => return Self::new(None, 0.75),
            Layout::Concurrent => mappings,
            Layout::Hashtable => mappings.saturating_mul(2).max(11),
            Layout::Weak => capacity_for(mappings as usize).clamp(16, i64::from(i32::MAX)) as i32,
        };
        Self::laid_out(layout, Some(capacity), 0.75)
    }

    /// `hash(key)` for a key whose `hashCode()` is `hash`.
    fn spread(&self, hash: i32) -> i32 {
        match self.layout {
            Layout::HashMap => spread(hash),
            Layout::Concurrent => spread(hash) & i32::MAX,
            Layout::Hashtable => hash,
            Layout::Weak => {
                let hash = hash as u32;
                let hash = hash ^ (hash >> 20) ^ (hash >> 12);
                (hash ^ (hash >> 7) ^ (hash >> 4)) as i32
            }
        }
    }

    /// The bin of a spread hash in a table of `size` bins.
    fn bin_in(&self, spread: i32, size: usize) -> usize {
        match self.layout {
            Layout::Hashtable => (spread & i32::MAX) as usize % size,
            _ => spread as u32 as usize & (size - 1),
        }
    }

    fn bin_of(&self, hash: i32) -> usize {
        self.bin_in(self.spread(hash), self.bins.len())
    }

    /// Whether the bins are walked from the last to the first.
    fn backwards(&self) -> bool {
        matches!(self.layout, Layout::Hashtable | Layout::Weak)
    }

    /// The nodes in the bins, as an iterator meets them.
    fn nodes(&self) -> impl Iterator<Item = &Node> {
        let (forwards, backwards) = if self.backwards() {
            (&[][..], &self.bins[..])
        } else {
            (&self.bins[..], &[][..])
        };
        forwards.iter().chain(backwards.iter().rev()).flatten()
    }

    /// The positions in iteration order of the nodes from the first bin to the
    /// last, as `Hashtable.forEach` and `WeakHashMap.forEach` meet them.
    pub(crate) fn forwards(&self) -> Vec<usize> {
        let mut start = if self.backwards() { self.len() } else { 0 };
        self.bins
            .iter()
            .flat_map(|bin| {
                if self.backwards() {
                    start -= bin.len();
                    start..start + bin.len()
                } else {
                    start += bin.len();
                    start - bin.len()..start
                }
            })
            .collect()
    }

    /// Whether the host's list is kept in this table's iteration order
    /// (`Runtime::resync_hash_table` sorts it so): not an insertion-ordered
    /// table, and an order that is known.
    pub(crate) fn ordered(&self) -> bool {
        !self.linked && !self.order_unknown()
    }

    /// The position of the node `marker` in iteration order: the nodes of
    /// the bins before its own, then its place in its bin. `None` for an
    /// unplaced key and a marker not in the table.
    pub(crate) fn rank_of(&self, marker: &str) -> Option<usize> {
        if self.linked {
            return self.linked_order.iter().position(|item| item == marker);
        }
        let bin = self.bin_of((*self.index.get(marker)?)?);
        let within = self.bins[bin]
            .iter()
            .position(|node| node.marker == marker)?;
        let before = if self.backwards() {
            &self.bins[bin + 1..]
        } else {
            &self.bins[..bin]
        };
        Some(before.iter().map(Vec::len).sum::<usize>() + within)
    }

    /// Whether the table's iteration order is unknown. One entry (or none)
    /// has only one order, wherever it sits.
    pub(crate) fn order_unknown(&self) -> bool {
        if self.len() <= 1 {
            return false;
        }
        // A linked table iterates in its linked-list order, which the host's
        // list mirrors, wherever its keys hash (an unplaced key, a tree bin).
        if self.linked {
            return self.tainted;
        }
        !self.unplaced.is_empty() || self.treeified || self.tainted
    }

    /// Whether a lookup's `equals` calls are unknown: an unplaced key may sit
    /// in any bin, and a tree bin searches by `compareTo`.
    pub(crate) fn lookups_unknown(&self) -> bool {
        !self.unplaced.is_empty() || self.treeified
    }

    pub(crate) fn len(&self) -> usize {
        self.index.len()
    }

    /// The number of bins (a resize changes it).
    pub(crate) fn capacity(&self) -> usize {
        self.bins.len()
    }

    /// Whether the table has been allocated (`table != null`).
    pub(crate) fn allocated(&self) -> bool {
        !self.bins.is_empty()
    }

    /// Whether a node is named `marker`.
    pub(crate) fn contains(&self, marker: &str) -> bool {
        self.index.contains_key(marker)
    }

    /// The keys a lookup with `hash` compares, in bin order: the bin's nodes
    /// whose stored hash equals that of `hash`, in the bin's order.
    pub(crate) fn candidates(&self, hash: i32) -> Vec<Value> {
        if self.bins.is_empty() {
            return Vec::new();
        }
        let spread = self.spread(hash);
        self.bins[self.bin_of(hash)]
            .iter()
            .filter(|node| node.hash == spread)
            .map(|node| node.key.clone())
            .collect()
    }

    /// The `hashCode()` the node `marker` was put with, when it is in a bin.
    pub(crate) fn stored_hash(&self, marker: &str) -> Option<i32> {
        *self.index.get(marker)?
    }

    /// The node `marker` in its bin, through the index.
    fn node_mut(&mut self, marker: &str) -> Option<&mut Node> {
        let bin = self.bin_of((*self.index.get(marker)?)?);
        self.bins[bin].iter_mut().find(|node| node.marker == marker)
    }

    /// The nodes' markers in iteration order (bin by bin), unplaced keys last.
    pub(crate) fn order(&self) -> Vec<String> {
        if self.linked {
            return self.linked_order.clone();
        }
        self.nodes()
            .map(|node| node.marker.clone())
            .chain(self.unplaced.keys().cloned())
            .collect()
    }

    /// The stored keys, in the order of [`Self::order`].
    pub(crate) fn keys(&self) -> Vec<Value> {
        if self.linked {
            return self
                .linked_order
                .iter()
                .filter_map(|marker| {
                    self.unplaced.get(marker).cloned().or_else(|| {
                        self.bins
                            .iter()
                            .flatten()
                            .find(|node| node.marker == *marker)
                            .map(|node| node.key.clone())
                    })
                })
                .collect();
        }
        self.nodes()
            .map(|node| node.key.clone())
            .chain(self.unplaced.values().cloned())
            .collect()
    }

    /// Point the node `marker` at `key` itself: the host's list holds the
    /// object a node stands for (a path that rebuilt the list, or a literal
    /// read again, may hand back a fresh value for it).
    pub(crate) fn refresh_named(&mut self, marker: &str, key: &Value) {
        if let Some(stored) = self.unplaced.get_mut(marker) {
            *stored = key.clone();
            return;
        }
        if let Some(node) = self.node_mut(marker) {
            node.key = key.clone();
        }
    }

    /// `HashMap.resize()`. The constructor is lazy, so this is the first
    /// place a large requested table is refused: Java would allocate the
    /// backing array here, not in `HashMap.<init>`.
    fn resize(&mut self) -> Result<(), NativeError> {
        if self.layout != Layout::HashMap {
            return self.grow();
        }
        self.version += 1;
        self.synced = None;
        let old_cap = self.bins.len();
        let old_thr = self.threshold;
        let mut new_thr = 0_i64;
        let new_cap;
        if old_cap > 0 {
            if old_cap >= MAXIMUM_CAPACITY {
                self.threshold = i64::from(i32::MAX);
                return Ok(());
            }
            new_cap = old_cap << 1;
            if new_cap < MAXIMUM_CAPACITY && old_cap >= DEFAULT_CAPACITY {
                new_thr = old_thr << 1;
            }
        } else if old_thr > 0 {
            new_cap = old_thr as usize;
        } else {
            new_cap = DEFAULT_CAPACITY;
            new_thr = 12;
        }
        if new_thr == 0 {
            let ft = new_cap as f32 * self.load_factor;
            new_thr = if new_cap < MAXIMUM_CAPACITY && ft < MAXIMUM_CAPACITY as f32 {
                ft as i64
            } else {
                i64::from(i32::MAX)
            };
        }
        if new_cap > crate::runtime::MAX_ARRAY_ELEMENTS {
            return Err(crate::runtime::array_bound_error(new_cap as u128));
        }
        self.threshold = new_thr;
        let mut bins = vec![Vec::new(); new_cap];
        for (index, bin) in std::mem::take(&mut self.bins).into_iter().enumerate() {
            // Low and high halves, each keeping the bin's order.
            for node in bin {
                let high = node.hash as u32 as usize & old_cap != 0;
                bins[index + if high { old_cap } else { 0 }].push(node);
            }
        }
        self.bins = bins;
        Ok(())
    }

    /// Put every node at the head of its bin in a table of `size` bins.
    fn move_to_heads(&mut self, size: usize) -> Result<(), NativeError> {
        if size > crate::runtime::MAX_ARRAY_ELEMENTS {
            return Err(crate::runtime::array_bound_error(size as u128));
        }
        let mut old = std::mem::replace(&mut self.bins, vec![Vec::new(); size]);
        // `Hashtable` empties its old table from the last bin.
        if self.layout == Layout::Hashtable {
            old.reverse();
        }
        for node in old.into_iter().flatten() {
            let bin = self.bin_in(node.hash, size);
            self.bins[bin].insert(0, node);
        }
        Ok(())
    }

    /// The size at which a table of a [`Layout`] other than `HashMap`'s grows.
    fn full_at(&self) -> i64 {
        let size = self.bins.len();
        match self.layout {
            Layout::Concurrent => (size - size / 4) as i64,
            _ => (size as f32 * self.load_factor) as i64,
        }
    }

    /// Make the table, or its next larger one, of a [`Layout`] other than
    /// `HashMap`'s.
    fn grow(&mut self) -> Result<(), NativeError> {
        self.version += 1;
        self.synced = None;
        let old = self.bins.len();
        let doubled = if old == 0 {
            self.threshold.max(1) as usize
        } else {
            old * 2
        };
        if doubled >= crate::runtime::MAX_ARRAY_ELEMENTS {
            // More bins than this runtime makes: the keys are still found, in
            // an order it does not know.
            self.tainted = true;
            if old == 0 {
                self.move_to_heads(BINS_OF_UNKNOWN_ORDER)?;
            }
            self.threshold = i64::MAX;
            return Ok(());
        }
        if old == 0 {
            self.move_to_heads(doubled)?;
        } else {
            match self.layout {
                Layout::HashMap => {}
                Layout::Hashtable => self.move_to_heads(old * 2 + 1)?,
                Layout::Weak => self.grow_weak(old * 2)?,
                Layout::Concurrent => self.split_bins()?,
            }
        }
        self.threshold = self.full_at();
        Ok(())
    }

    fn grow_weak(&mut self, size: usize) -> Result<(), NativeError> {
        let (old, full_at) = (self.bins.len(), self.full_at());
        self.move_to_heads(size)?;
        if (self.len() as i64) < full_at / 2 {
            self.move_to_heads(old)?;
        }
        Ok(())
    }

    /// Double a `ConcurrentHashMap`'s table.
    fn split_bins(&mut self) -> Result<(), NativeError> {
        let old = self.bins.len();
        if old * 2 > crate::runtime::MAX_ARRAY_ELEMENTS {
            return Err(crate::runtime::array_bound_error(old as u128 * 2));
        }
        let mut bins = vec![Vec::new(); old * 2];
        for (index, mut bin) in std::mem::take(&mut self.bins).into_iter().enumerate() {
            let high = |node: &Node| node.hash as u32 as usize & old != 0;
            let Some(last) = bin.last().map(high) else {
                continue;
            };
            let run = bin
                .iter()
                .rposition(|node| high(node) != last)
                .map_or(0, |before| before + 1);
            let kept = bin.split_off(run);
            for node in bin.into_iter().rev() {
                bins[index + if high(&node) { old } else { 0 }].push(node);
            }
            bins[index + if last { old } else { 0 }].extend(kept);
        }
        // An unplaced key may have ended the old bin's last run elsewhere,
        // and so turned around two nodes that share a new bin.
        if !self.unplaced.is_empty() && bins.iter().any(|bin| bin.len() > 1) {
            self.tainted = true;
        }
        self.bins = bins;
        Ok(())
    }

    /// Double a `ConcurrentHashMap`'s table until it takes `mappings`.
    fn grow_for(&mut self, mappings: usize) -> Result<(), NativeError> {
        let wanted = i64::from(table_size_for((mappings + mappings / 2 + 1) as i64));
        while wanted > self.threshold && self.bins.len() < MAXIMUM_CAPACITY {
            self.grow()?;
        }
        Ok(())
    }

    /// Insert into a table of a [`Layout`] other than `HashMap`'s: all its
    /// members put a new node the same way.
    fn insert_laid_out(&mut self, key: &Value, hash: Option<i32>) -> Result<(), NativeError> {
        let marker = collection_item_marker(key);
        if self.bins.is_empty() {
            self.grow()?;
        }
        if self.layout == Layout::Hashtable && self.len() as i64 >= self.threshold {
            self.grow()?;
        }
        self.version += 1;
        self.synced = None;
        self.index.insert(marker.clone(), hash);
        if let Some(hash) = hash {
            let (bin, node) = (
                self.bin_of(hash),
                Node {
                    marker,
                    key: key.clone(),
                    hash: self.spread(hash),
                },
            );
            if self.layout == Layout::Concurrent {
                let held = self.bins[bin].len();
                self.bins[bin].push(node);
                self.after_walk(held)?;
            } else {
                self.bins[bin].insert(0, node);
            }
        } else {
            if self.layout == Layout::Concurrent {
                self.unplaced_joins(TREEIFY_THRESHOLD);
            }
            self.unplaced.insert(marker, key.clone());
        }
        let size = self.len() as i64;
        match self.layout {
            Layout::Concurrent => {
                while size >= self.threshold && self.bins.len() < MAXIMUM_CAPACITY {
                    self.grow()?;
                }
            }
            Layout::Weak if size > self.threshold => self.grow()?,
            _ => {}
        }
        Ok(())
    }

    /// The nodes a `ConcurrentHashMap` write passes in the bin of `hash`: up
    /// to the node `found`, or all of them. 0 for the other layouts, whose
    /// writes only look at a bin's length when they add to it.
    pub(crate) fn nodes_walked(&mut self, hash: Option<i32>, found: Option<&str>) -> usize {
        // An unplaced key's own bin is not known: the longest one may be it.
        if self.layout == Layout::Concurrent
            && found.is_some_and(|marker| self.unplaced.contains_key(marker))
        {
            self.unplaced_joins(TREEIFY_THRESHOLD - 1);
        }
        let hash = match found {
            Some(marker) => self.stored_hash(marker),
            None => hash,
        };
        let (Layout::Concurrent, Some(hash), false) = (self.layout, hash, self.bins.is_empty())
        else {
            return 0;
        };
        let bin = &self.bins[self.bin_of(hash)];
        found
            .and_then(|marker| bin.iter().position(|node| node.marker == marker))
            .map_or(bin.len(), |index| index + 1)
    }

    /// What a `ConcurrentHashMap` write does once it passed `walked` nodes,
    /// also when it only replaced or removed a value: at 8 the table grows,
    /// or the bin becomes a tree.
    pub(crate) fn after_walk(&mut self, walked: usize) -> Result<(), NativeError> {
        if self.layout != Layout::Concurrent {
            return Ok(());
        }
        self.near_limit(walked, TREEIFY_THRESHOLD);
        if walked < TREEIFY_THRESHOLD {
            return Ok(());
        }
        if self.bins.len() < MIN_TREEIFY_CAPACITY {
            return self.grow_for(self.bins.len() * 2);
        }
        self.treeified = true;
        Ok(())
    }

    /// An unplaced key may sit in any bin. Where the `held` nodes of a bin
    /// are below `limit` but reach it with the unplaced keys, whether Java
    /// resized the table or built a tree there is not known, nor the order
    /// afterwards.
    fn near_limit(&mut self, held: usize, limit: usize) {
        if !self.linked && held < limit && held + self.unplaced.len() >= limit {
            self.tainted = true;
        }
    }

    /// [`Self::near_limit`] for one more unplaced key, which may join the
    /// longest bin.
    fn unplaced_joins(&mut self, limit: usize) {
        if !self.linked
            && !self.tainted
            && self.bins.iter().map(Vec::len).max().unwrap_or(0) + self.unplaced.len() >= limit
        {
            self.tainted = true;
        }
    }

    /// `treeifyBin`: a table below 64 bins resizes instead.
    fn treeify_bin(&mut self) -> Result<(), NativeError> {
        if self.bins.len() < MIN_TREEIFY_CAPACITY {
            self.resize()?;
        } else {
            self.treeified = true;
        }
        Ok(())
    }

    /// `putMapEntries`' pre-sizing for `mappings` more entries, before they
    /// are put one by one.
    pub(crate) fn presize(&mut self, mappings: usize) -> Result<(), NativeError> {
        match self.layout {
            // It grows for the entries it already has, even with none to add.
            Layout::Concurrent => {
                if self.bins.is_empty() {
                    return Ok(());
                }
                return self.grow_for(self.len() + mappings);
            }
            Layout::Hashtable => return Ok(()),
            _ if mappings == 0 => return Ok(()),
            Layout::HashMap => {}
            Layout::Weak => {
                if self.bins.is_empty() {
                    self.grow()?;
                }
                if mappings as i64 > self.threshold {
                    let wanted = (mappings as f64 / f64::from(self.load_factor)).ceil();
                    let wanted = (wanted as i64).min(MAXIMUM_CAPACITY as i64) as usize;
                    let mut size = self.bins.len();
                    while size < wanted {
                        size *= 2;
                    }
                    if size > self.bins.len() {
                        self.version += 1;
                        self.synced = None;
                        self.grow_weak(size)?;
                        self.threshold = self.full_at();
                    }
                }
                return Ok(());
            }
        }
        if self.bins.is_empty() {
            let wanted = (mappings as f64 / f64::from(self.load_factor)).ceil();
            let wanted = if wanted < MAXIMUM_CAPACITY as f64 {
                wanted as i64
            } else {
                MAXIMUM_CAPACITY as i64
            };
            if wanted > self.threshold {
                self.threshold = table_size_for(wanted).into();
            }
        } else {
            while mappings as i64 > self.threshold && self.bins.len() < MAXIMUM_CAPACITY {
                self.resize()?;
            }
        }
        Ok(())
    }

    /// The start of `computeIfAbsent`/`compute`/`merge`: they resize before
    /// they search, whether or not the key is there, when the size already
    /// passed the threshold or no table is allocated.
    pub(crate) fn begin_compute(&mut self) -> Result<(), NativeError> {
        if self.layout != Layout::HashMap {
            return Ok(());
        }
        if self.len() as i64 > self.threshold || self.bins.is_empty() {
            self.resize()?;
        }
        Ok(())
    }

    /// `putVal`'s insertion of `key`, whose `hashCode()` is `hash` (`None`:
    /// an identity hash): allocate, append to the bin's tail, treeify a bin
    /// that already held 8 nodes, resize past the threshold.
    pub(crate) fn insert(&mut self, key: &Value, hash: Option<i32>) -> Result<(), NativeError> {
        if self.layout != Layout::HashMap {
            return self.insert_laid_out(key, hash);
        }
        let marker = collection_item_marker(key);
        let size = self.len() as i64;
        if self.bins.is_empty() {
            self.resize()?;
        }
        self.version += 1;
        self.synced = None;
        self.index.insert(marker.clone(), hash);
        if self.linked {
            self.linked_order.push(marker.clone());
        }
        if let Some(hash) = hash {
            let spread = spread(hash);
            let bin = spread as u32 as usize & (self.bins.len() - 1);
            let held = self.bins[bin].len();
            self.bins[bin].push(Node {
                marker,
                key: key.clone(),
                hash: spread,
            });
            self.near_limit(held, TREEIFY_THRESHOLD);
            if held >= TREEIFY_THRESHOLD {
                self.treeify_bin()?;
            }
        } else {
            self.unplaced_joins(TREEIFY_THRESHOLD);
            self.unplaced.insert(marker, key.clone());
        }
        if size + 1 > self.threshold {
            self.resize()?;
        }
        Ok(())
    }

    /// `computeIfAbsent`/`compute`/`merge`'s insertion (after
    /// [`Self::begin_compute`]): the bin's head, treeifying a bin that
    /// already held 7 nodes, and no resize afterwards.
    pub(crate) fn insert_at_head(
        &mut self,
        key: &Value,
        hash: Option<i32>,
    ) -> Result<(), NativeError> {
        if self.layout != Layout::HashMap {
            return self.insert_laid_out(key, hash);
        }
        let marker = collection_item_marker(key);
        if self.bins.is_empty() {
            self.resize()?;
        }
        self.version += 1;
        self.synced = None;
        self.index.insert(marker.clone(), hash);
        if self.linked {
            self.linked_order.push(marker.clone());
        }
        if let Some(hash) = hash {
            let spread = spread(hash);
            let bin = spread as u32 as usize & (self.bins.len() - 1);
            let held = self.bins[bin].len();
            self.bins[bin].insert(
                0,
                Node {
                    marker,
                    key: key.clone(),
                    hash: spread,
                },
            );
            self.near_limit(held, TREEIFY_THRESHOLD - 1);
            if held >= TREEIFY_THRESHOLD - 1 {
                self.treeify_bin()?;
            }
        } else {
            self.unplaced_joins(TREEIFY_THRESHOLD - 1);
            self.unplaced.insert(marker, key.clone());
        }
        Ok(())
    }

    /// Unlink the node `marker`.
    pub(crate) fn remove(&mut self, marker: &str) {
        let Some(hash) = self.index.remove(marker) else {
            return;
        };
        if self.linked {
            self.linked_order.retain(|item| item != marker);
        }
        self.version += 1;
        self.synced = None;
        let Some(hash) = hash else {
            self.unplaced.remove(marker);
            return;
        };
        let bin = self.bin_of(hash);
        if let Some(index) = self.bins[bin].iter().position(|n| n.marker == marker) {
            self.bins[bin].remove(index);
        }
    }

    /// `clear()`: every node goes, the table stays.
    pub(crate) fn clear(&mut self) {
        for bin in &mut self.bins {
            bin.clear();
        }
        self.unplaced.clear();
        self.index.clear();
        self.linked_order.clear();
        self.version += 1;
        self.synced = None;
    }
}

#[cfg(test)]
#[path = "hash_table_tests.rs"]
mod layout_tests;

#[cfg(test)]
#[path = "hash_perf_tests.rs"]
mod perf_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::hash_map_order::java_string_hash;

    fn table_of(keys: &[&str]) -> HashTable {
        let mut table = HashTable::new(None, 0.75);
        for key in keys {
            table
                .insert(
                    &Value::Ref(Some((*key).into())),
                    Some(java_string_hash(key)),
                )
                .unwrap();
        }
        table
    }

    /// OpenJDK 25.0.5: `HashSet` of `"pear","b","apple","a"` iterates
    /// `apple, a, pear, b`.
    #[test]
    fn a_hash_set_of_strings_iterates_in_bucket_order() {
        let table = table_of(&["pear", "b", "apple", "a"]);
        let order = ["apple", "a", "pear", "b"].map(|key| Value::Ref(Some(key.into())));
        assert_eq!(table.keys(), order);
    }

    /// `tableSizeFor` and the threshold `new HashMap<>(n)` starts with.
    #[test]
    fn initial_capacities_round_up_to_powers_of_two() {
        assert_eq!(table_size_for(0), 1);
        assert_eq!(table_size_for(1), 1);
        assert_eq!(table_size_for(13), 16);
        assert_eq!(table_size_for(16), 16);
        assert_eq!(table_size_for(17), 32);
        // `new HashMap<>(0)`: the first put allocates one bin with threshold
        // `(int) (1 * 0.75f) = 0`, so it resizes to two at once.
        let mut table = HashTable::new(Some(0), 0.75);
        table.insert(&Value::Int(1), Some(1)).unwrap();
        assert_eq!(table.bins.len(), 2);
        assert_eq!(table.threshold, 1);
    }
}
