//! The runtime's arrays, with a compact backing for primitive ones (#274).
//!
//! Every array used to be a `Vec<Value>`: a `Value` is 32 bytes, so EntityCulling's
//! `new byte[4 << 20]` (`ArrayOcclusionCache`) held 128 MiB where Java holds 4 MiB. An array is
//! now [`ArrayData`]: a `byte[]` keeps one `i8` per element, every other array keeps its
//! `Value`s as before (the other primitive kinds follow in later slices of
//! hj-notes/compact-arrays-plan.md). The kind is chosen once, from the array's class, when the
//! array is made, so a typed array never holds a reference.
//!
//! Loads and stores answer as the JVM's typed instructions do: `baload` sign-extends to an
//! `int`, `bastore` keeps the low 8 bits (`(byte) value`), so a store from bytecode javac did not
//! narrow (`bipush`-free generated code, Kotlin) reads back what Java reads. Readers that want
//! every element as a [`Value`] (most models) use [`ArrayData::values`], which borrows a reference
//! array and builds the `Value`s of a typed one.

use std::borrow::Cow;

use crate::runtime::{MethodRef, Value};

/// A reference backing keeps its own conservative provenance. Unrestricted
/// mutable borrows mark it before exposure; typed stores update it precisely.
#[derive(Clone, Debug)]
pub(crate) struct ReferenceArray {
    values: Vec<Value>,
    may_unknown: bool,
}
impl ReferenceArray {
    pub(crate) const fn empty() -> Self {
        Self {
            values: Vec::new(),
            may_unknown: false,
        }
    }
}
impl From<Vec<Value>> for ReferenceArray {
    fn from(values: Vec<Value>) -> Self {
        let may_unknown = values.iter().any(crate::runtime::unknown_observation::may_need_walk);
        Self {
            values,
            may_unknown,
        }
    }
}
impl PartialEq for ReferenceArray {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}
impl std::ops::Deref for ReferenceArray {
    type Target = Vec<Value>;
    fn deref(&self) -> &Vec<Value> {
        &self.values
    }
}
impl std::ops::DerefMut for ReferenceArray {
    fn deref_mut(&mut self) -> &mut Vec<Value> {
        self.may_unknown = true;
        &mut self.values
    }
}

/// One array's elements.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ArrayData {
    /// Any array not yet given a typed backing: reference arrays (checked by `aastore`, mirrored
    /// by `Arrays.asList` views) and the primitive kinds of later slices.
    Ref(ReferenceArray),
    /// `byte[]`: one `i8` per element.
    Byte(Vec<i8>),
    /// An array an opaque callee may have written ([`TaintedArray`]).
    Tainted(Box<TaintedArray>),
}

/// An array an opaque callee could reach: an element the program has not stored since then may
/// hold something else. No reader gets the old value of such an element: a load, and every
/// element of [`ArrayData::values`], answers an unknown value instead. `inner` still keeps the
/// old values, because the callee may have left them there and the reachability walk and the
/// heap collector have to follow them. The length cannot change. Once every element has been
/// stored again the array goes back to `inner`, unless a callee reached it: the callee may
/// have kept it, so it stays in this form and each later opaque call marks it whole again once
/// the program has stored into it ([`ArrayData::queue_kept`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TaintedArray {
    inner: ArrayData,
    /// The call that may have written the array.
    call: MethodRef,
    /// Which elements may hold something else, and how many.
    changed: Vec<bool>,
    remaining: usize,
    /// An opaque callee has been given the array, not only a copy of its elements.
    reached: bool,
    /// Already listed for the next opaque call to mark again.
    queued: bool,
}

impl TaintedArray {
    fn unknown(&self) -> Value {
        crate::runtime::unknown_value(&self.call)
    }

    fn known_again(&mut self, index: usize) {
        if std::mem::replace(&mut self.changed[index], false) {
            self.remaining -= 1;
        }
    }
}

impl From<Vec<Value>> for ArrayData {
    fn from(values: Vec<Value>) -> Self {
        Self::Ref(values.into())
    }
}

/// The `int` a `bastore` (or a model) writes: the low 8 bits of an `int`, a `Byte`'s own value.
fn byte_of(value: &Value) -> Option<i8> {
    match value {
        Value::Int(value) => Some(*value as i8),
        Value::Boxed(crate::runtime::Boxed::Byte(value)) => Some(*value),
        _ => None,
    }
}

impl ArrayData {
    /// An opaque callee may have written any element: all of them are unknown until stored
    /// again. An empty array has none to write.
    pub(crate) fn taint(&mut self, call: &MethodRef) {
        let length = self.len();
        if length == 0 {
            return;
        }
        if let Self::Tainted(tainted) = self {
            tainted.call.clone_from(call);
            tainted.changed.fill(true);
            tainted.remaining = length;
            tainted.reached = true;
            tainted.queued = false;
            return;
        }
        let inner = std::mem::replace(self, Self::Byte(Vec::new()));
        *self = Self::Tainted(Box::new(TaintedArray {
            inner,
            call: call.clone(),
            changed: vec![true; length],
            remaining: length,
            reached: true,
            queued: false,
        }));
    }

    /// A copy of the array is one no callee was given.
    pub(crate) fn unkept(&mut self) {
        if let Self::Tainted(tainted) = self {
            tainted.reached = false;
            tainted.queued = false;
            self.settle();
        }
    }

    /// Element `index` may hold something `call` wrote (a copy of such an element).
    pub(crate) fn mark_changed(&mut self, index: usize, call: &MethodRef) {
        if index >= self.len() {
            return;
        }
        if !matches!(self, Self::Tainted(_)) {
            let length = self.len();
            let inner = std::mem::replace(self, Self::Byte(Vec::new()));
            *self = Self::Tainted(Box::new(TaintedArray {
                inner,
                call: call.clone(),
                changed: vec![false; length],
                remaining: 0,
                reached: false,
                queued: false,
            }));
        }
        if let Self::Tainted(tainted) = self
            && !std::mem::replace(&mut tainted.changed[index], true)
        {
            tainted.remaining += 1;
        }
    }

    /// The call that may have written an element that is still unknown.
    pub(crate) fn tainted_by(&self) -> Option<&MethodRef> {
        match self {
            Self::Tainted(tainted) if tainted.remaining != 0 => Some(&tainted.call),
            _ => None,
        }
    }

    /// The array is about to be borrowed for writing. `true` the first time since the last
    /// opaque call for an array a callee may have kept: the caller lists it.
    pub(crate) fn queue_kept(&mut self) -> bool {
        match self {
            Self::Tainted(tainted) if tainted.reached => {
                !std::mem::replace(&mut tainted.queued, true)
            }
            _ => false,
        }
    }

    /// Whether element `index` is unknown.
    #[inline]
    pub(crate) fn possibly_changed(&self, index: usize) -> bool {
        match self {
            Self::Tainted(tainted) => tainted.changed.get(index).copied().unwrap_or(false),
            _ => false,
        }
    }

    /// Element `index` as it was before the callee. Only for a copy, which then marks its
    /// target element ([`Self::mark_changed`]) where the source is [`Self::possibly_changed`].
    pub(crate) fn copy_load(&self, index: usize) -> Option<Value> {
        match self {
            Self::Tainted(tainted) => tainted.inner.load(index),
            _ => self.load(index),
        }
    }

    /// Drop the taint of a copy once every element has been stored again.
    fn settle(&mut self) {
        if let Self::Tainted(tainted) = self
            && tainted.remaining == 0
            && !tainted.reached
        {
            *self = std::mem::replace(&mut tainted.inner, Self::Byte(Vec::new()));
        }
    }

    /// Run a store of one element on the backing of a tainted array.
    #[inline(never)]
    #[cold]
    fn store_tainted(&mut self, index: usize, store: impl FnOnce(&mut Self) -> bool) -> bool {
        let Self::Tainted(tainted) = self else {
            return false;
        };
        if !store(&mut tainted.inner) {
            return false;
        }
        tainted.known_again(index);
        self.settle();
        true
    }

    pub(crate) fn may_contain_unknown(&self) -> bool {
        match self {
            Self::Ref(values) => values.may_unknown,
            Self::Byte(_) => false,
            Self::Tainted(tainted) => tainted.inner.may_contain_unknown(),
        }
    }

    /// The array of `class` (`[B`, `[Ljava/lang/String;`...) holding `values`: a `byte[]` whose
    /// values are all `int`s keeps them as bytes (each narrowed as `bastore` narrows); anything
    /// else keeps its `Value`s.
    pub(crate) fn of_class(class: &str, values: Vec<Value>) -> Self {
        if class == "[B"
            && let Some(bytes) = values.iter().map(byte_of).collect::<Option<Vec<i8>>>()
        {
            return Self::Byte(bytes);
        }
        Self::Ref(values.into())
    }

    /// A new `byte[length]` of zeros, or `None` where the allocator refuses (never an abort).
    pub(crate) fn zeroed_bytes(length: usize) -> Option<Self> {
        let mut bytes = Vec::new();
        bytes.try_reserve_exact(length).ok()?;
        bytes.resize(length, 0);
        Some(Self::Byte(bytes))
    }

    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Ref(values) => values.len(),
            Self::Byte(bytes) => bytes.len(),
            Self::Tainted(tainted) => tainted.inner.len(),
        }
    }

    /// An unknown element's load, out of line: the arms that reach it are on the loads' hot path.
    #[inline(never)]
    #[cold]
    fn load_tainted(&self, index: usize, boolean: bool) -> Option<Value> {
        let Self::Tainted(tainted) = self else {
            return None;
        };
        if self.possibly_changed(index) {
            return Some(tainted.unknown());
        }
        if boolean {
            tainted.inner.boolean_load(index)
        } else {
            tainted.inner.load(index)
        }
    }

    /// Element `index` as the JVM's load pushes it (`baload`: the byte sign-extended to `int`).
    #[inline]
    pub(crate) fn load(&self, index: usize) -> Option<Value> {
        match self {
            Self::Ref(values) => values.get(index).cloned(),
            Self::Byte(bytes) => bytes.get(index).map(|byte| Value::Int(i32::from(*byte))),
            Self::Tainted(_) => self.load_tainted(index, false),
        }
    }

    /// `boolean[]` shares the JVM's `baload` opcode with `byte[]`, but its
    /// stored value is always the low bit and its load is always `0` or `1`.
    #[inline]
    pub(crate) fn boolean_load(&self, index: usize) -> Option<Value> {
        match self {
            Self::Ref(values) => values.get(index).and_then(|value| match value {
                Value::Int(value) => Some(Value::Int(value & 1)),
                _ => None,
            }),
            Self::Byte(_) => None,
            Self::Tainted(_) => self.load_tainted(index, true),
        }
    }

    /// Store `value` at `index` as the JVM's store does (`bastore`: the low 8 bits). `false` when
    /// `index` is out of range, or the value is no `int` for a `byte[]` (the caller's type error).
    pub(crate) fn store(&mut self, index: usize, value: Value) -> bool {
        match self {
            Self::Ref(values) => {
                values.may_unknown |= crate::runtime::unknown_observation::may_need_walk(&value);
                match values.values.get_mut(index) {
                    Some(slot) => {
                        *slot = value;
                        true
                    }
                    None => false,
                }
            }
            Self::Byte(bytes) => match (bytes.get_mut(index), byte_of(&value)) {
                (Some(slot), Some(byte)) => {
                    *slot = byte;
                    true
                }
                _ => false,
            },
            Self::Tainted(_) => self.store_tainted(index, |inner| inner.store(index, value)),
        }
    }

    /// Store the value of a `bastore` into a `boolean[]` (`value & 1`).
    pub(crate) fn boolean_store(&mut self, index: usize, value: Value) -> bool {
        match self {
            Self::Ref(values) => match (values.values.get_mut(index), value) {
                (Some(slot), Value::Int(value)) => {
                    *slot = Value::Int(value & 1);
                    true
                }
                _ => false,
            },
            Self::Byte(_) => false,
            Self::Tainted(_) => {
                self.store_tainted(index, |inner| inner.boolean_store(index, value))
            }
        }
    }

    /// `Arrays.fill(a, value)` over the whole array; `false` for a value its kind cannot hold.
    pub(crate) fn fill(&mut self, value: Value) -> bool {
        match self {
            Self::Ref(values) => {
                values.may_unknown = crate::runtime::unknown_observation::may_need_walk(&value);
                values.values.fill(value);
                true
            }
            Self::Byte(bytes) => match byte_of(&value) {
                Some(byte) => {
                    bytes.fill(byte);
                    true
                }
                None => false,
            },
            Self::Tainted(tainted) => {
                if !tainted.inner.fill(value) {
                    return false;
                }
                tainted.remaining = 0;
                tainted.changed.fill(false);
                self.settle();
                true
            }
        }
    }

    /// Every element as a [`Value`]: a reference array borrowed, a typed one built (as its loads
    /// would push each element). Hot paths use [`Self::load`]/[`Self::len`] or the typed slices.
    pub(crate) fn values(&self) -> Cow<'_, [Value]> {
        match self {
            Self::Ref(values) => Cow::Borrowed(values),
            Self::Byte(bytes) => Cow::Owned(
                bytes
                    .iter()
                    .map(|byte| Value::Int(i32::from(*byte)))
                    .collect(),
            ),
            Self::Tainted(tainted) if tainted.remaining == 0 => tainted.inner.values(),
            Self::Tainted(tainted) => {
                let unknown = tainted.unknown();
                let mut values = tainted.inner.values().into_owned();
                for (value, changed) in values.iter_mut().zip(&tainted.changed) {
                    if *changed {
                        value.clone_from(&unknown);
                    }
                }
                Cow::Owned(values)
            }
        }
    }

    /// A reference array's elements, for the paths that only ever write those (`aastore`'s
    /// views, `toArray(T[])`); `None` for a typed array.
    pub(crate) fn refs_mut(&mut self) -> Option<&mut Vec<Value>> {
        // A borrower may move elements around: keep each unknown one as an unknown value.
        if let Self::Tainted(tainted) = self
            && tainted.remaining != 0
        {
            if !matches!(tainted.inner, Self::Ref(_)) {
                return None;
            }
            let values = self.values().into_owned();
            if let Self::Tainted(tainted) = self {
                if !tainted.reached {
                    *self = Self::Ref(values.into());
                } else {
                    tainted.inner = Self::Ref(values.into());
                    tainted.changed.fill(false);
                    tainted.remaining = 0;
                }
            }
        }
        match self {
            Self::Ref(values) => {
                values.may_unknown = true;
                Some(&mut values.values)
            }
            Self::Tainted(tainted) => tainted.inner.refs_mut(),
            Self::Byte(_) => None,
        }
    }

    /// A `byte[]`'s bytes.
    pub(crate) fn bytes(&self) -> Option<&[i8]> {
        match self {
            Self::Byte(bytes) => Some(bytes),
            Self::Tainted(tainted) if tainted.remaining == 0 => tainted.inner.bytes(),
            Self::Ref(_) | Self::Tainted(_) => None,
        }
    }

    pub(crate) fn bytes_mut(&mut self) -> Option<&mut Vec<i8>> {
        match self {
            Self::Byte(bytes) => Some(bytes),
            Self::Tainted(tainted) if tainted.remaining == 0 => tainted.inner.bytes_mut(),
            Self::Ref(_) | Self::Tainted(_) => None,
        }
    }

    /// The length of a `byte[]`, tainted or not.
    pub(crate) fn byte_len(&self) -> Option<usize> {
        match self {
            Self::Byte(bytes) => Some(bytes.len()),
            Self::Ref(_) => None,
            Self::Tainted(tainted) => tainted.inner.byte_len(),
        }
    }

    /// The values the heap collector traces: a typed array holds no references.
    pub(crate) fn references(&self) -> &[Value] {
        match self {
            Self::Ref(values) => values,
            Self::Byte(_) => &[],
            Self::Tainted(tainted) => tainted.inner.references(),
        }
    }

    /// `src[src_pos..src_pos + length]` into `self[dst_pos..]` when both are `byte[]`
    /// (`System.arraycopy`, which copies as if through a temporary, so overlap is safe). The caller
    /// checked the bounds. `None` when either is not a `byte[]`.
    pub(crate) fn copy_bytes(
        &mut self,
        dst_pos: usize,
        source: &[i8],
        src_pos: usize,
        length: usize,
    ) -> Option<()> {
        if let Self::Tainted(tainted) = self {
            tainted.inner.copy_bytes(dst_pos, source, src_pos, length)?;
            for index in dst_pos..dst_pos + length {
                tainted.known_again(index);
            }
            self.settle();
            return Some(());
        }
        let target = self.bytes_mut()?;
        target
            .get_mut(dst_pos..dst_pos + length)?
            .copy_from_slice(source.get(src_pos..src_pos + length)?);
        Some(())
    }
}

/// Borrow an existing array for writes, invalidating the cached static graph
/// before any partial write or exceptional return can occur.
#[inline(never)]
pub(crate) fn for_write<'a>(
    arrays: &'a mut std::collections::BTreeMap<String, ArrayData>,
    fields: &mut std::collections::BTreeMap<String, Value>,
    key: &str,
) -> Option<&'a mut ArrayData> {
    let class = crate::runtime::host_array::class_of_key(key);
    if class.starts_with("[L") || class.starts_with("[[") {
        fields.remove(crate::runtime::reachable_taint::STATICS_SCANNED);
    }
    let data = arrays.get_mut(key)?;
    // A store into an array a callee may have kept: the next opaque call marks it again.
    if data.queue_kept() {
        fields.insert(
            format!("{}{key}", crate::runtime::reachable_taint::KEPT_STORED),
            Value::Int(1),
        );
    }
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `baload` sign-extends, `bastore` keeps the low 8 bits, a `byte[]` costs a byte per element.
    #[test]
    fn a_byte_array_narrows_and_sign_extends() {
        let mut array = ArrayData::of_class("[B", vec![Value::Int(0); 3]);
        assert!(array.store(0, Value::Int(200)));
        assert!(array.store(1, Value::Int(300)));
        assert!(array.store(2, Value::Int(-129)));
        assert_eq!(array.load(0), Some(Value::Int(-56)));
        assert_eq!(array.load(1), Some(Value::Int(44)));
        assert_eq!(array.load(2), Some(Value::Int(127)));
        assert!(!array.store(3, Value::Int(1)));
        assert_eq!(array.bytes().map(<[i8]>::len), Some(3));
        assert_eq!(
            ArrayData::zeroed_bytes(4 << 20)
                .unwrap()
                .bytes()
                .map(<[i8]>::len),
            Some(4 << 20)
        );
    }

    /// Only a `byte[]` of `int`s is typed; anything else keeps its values unchanged.
    #[test]
    fn other_arrays_keep_their_values() {
        let refs = vec![Value::Ref(Some("x".into()))];
        assert_eq!(
            ArrayData::of_class("[B", refs.clone()),
            ArrayData::Ref(refs.clone().into())
        );
        assert_eq!(
            ArrayData::of_class("[I", vec![Value::Int(300)]).load(0),
            Some(Value::Int(300))
        );
    }

    #[test]
    fn boolean_array_bastore_masks_to_one() {
        let mut array = ArrayData::of_class("[Z", vec![Value::Int(0)]);
        assert!(array.boolean_store(0, Value::Int(300)));
        assert_eq!(array.boolean_load(0), Some(Value::Int(0)));
        assert!(array.boolean_store(0, Value::Int(301)));
        assert_eq!(array.boolean_load(0), Some(Value::Int(1)));
    }
}
