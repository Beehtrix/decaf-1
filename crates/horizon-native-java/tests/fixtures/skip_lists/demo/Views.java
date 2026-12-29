package demo;

import java.util.Comparator;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.concurrent.ConcurrentNavigableMap;
import java.util.concurrent.ConcurrentSkipListMap;
import java.util.concurrent.ConcurrentSkipListSet;
import java.util.stream.Collectors;

public final class Views {

    static final class NoCompare {
    }

    static String thrown(Runnable r) {
        try {
            r.run();
            return "no-exception";
        } catch (RuntimeException e) {
            return e.toString();
        }
    }

    public static String mNaturalOrder() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(3, "c");
        m.put(1, "a");
        m.put(2, "b");
        return "order=" + m.keySet() + " size=" + m.size();
    }

    public static String mReverseOrder() {
        Comparator<Integer> cmp = Comparator.reverseOrder();
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(cmp);
        m.put(1, "a");
        m.put(3, "c");
        m.put(2, "b");
        return "order=" + m.keySet() + " same=" + (m.comparator() == cmp);
    }

    public static String mComparingThenComparing() {
        ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(
            Comparator.comparing(String::length).thenComparing(Comparator.naturalOrder()));
        m.put("bb", "x");
        m.put("a", "x");
        m.put("ccc", "x");
        m.put("aa", "x");
        return "order=" + m.keySet();
    }

    public static String mCaseInsensitiveMerge() {
        ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(String.CASE_INSENSITIVE_ORDER);
        m.put("AbC", "1");
        m.put("aBc", "2");
        return "size=" + m.size() + " get=" + m.get("ABC");
    }

    public static String mNullKeyPut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return thrown(() -> m.put(null, "x"));
    }

    public static String mNullValuePut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return thrown(() -> m.put(1, null));
    }

    public static String mNullKeyGet() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return thrown(() -> m.get(null));
    }

    public static String mNonComparableKey() {
        ConcurrentSkipListMap<NoCompare, String> m = new ConcurrentSkipListMap<>();
        String first = thrown(() -> m.put(new NoCompare(), "a"));
        String second = thrown(() -> m.put(new NoCompare(), "b"));
        return "first=" + first + " second=" + second + " size=" + m.size();
    }

    public static String mMixedKeys() {
        ConcurrentSkipListMap<Comparable<?>, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return thrown(() -> m.put("b", "c"));
    }

    public static String mComparatorNatural() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return "comp=" + (m.comparator() == null ? "natural" : "custom");
    }

    public static String mComparatorCustom() {
        Comparator<Integer> cmp = Comparator.reverseOrder();
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(cmp);
        return "comp=" + (m.comparator() == null ? "natural" : "custom");
    }

    public static String mFirstLast() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(5, "e");
        m.put(1, "a");
        m.put(9, "i");
        return "first=" + m.firstKey() + " last=" + m.lastKey();
    }

    public static String mFirstLastEmpty() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return thrown(() -> m.firstKey());
    }

    public static String mFloorCeiling() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(2, "x");
        m.put(4, "x");
        m.put(6, "x");
        return "f3=" + m.floorKey(3) + " c3=" + m.ceilingKey(3) + " f1=" + String.valueOf(m.floorKey(1)) + " c9=" + String.valueOf(m.ceilingKey(9)) + " f2=" + m.floorKey(2);
    }
    public static String mHigherLower() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(2, "x");
        m.put(4, "x");
        m.put(6, "x");
        return "h4=" + m.higherKey(4) + " l4=" + m.lowerKey(4) + " h6=" + String.valueOf(m.higherKey(6)) + " l2=" + String.valueOf(m.lowerKey(2));
    }

    public static String mPollFirst() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "first=" + m.pollFirstEntry() + " size=" + m.size();
    }

    public static String mPollLast() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "last=" + m.pollLastEntry() + " size=" + m.size();
    }

    public static String mPollEmpty() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return "pollFirst=" + String.valueOf(m.pollFirstEntry()) + " pollLast=" + String.valueOf(m.pollLastEntry());
    }

    public static String mSubMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        ConcurrentNavigableMap<Integer, String> sm = m.subMap(2, 4);
        return "view=" + sm;
    }

    public static String mSubMapWriteThrough() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.subMap(2, 4).put(3, "z");
        return "get=" + m.get(3);
    }

    public static String mSubMapOutOfRangePut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(4, "d");
        return thrown(() -> m.subMap(2, 4).put(1, "x"));
    }

    public static String mSubMapBadBounds() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return thrown(() -> m.subMap(4, 2));
    }

    public static String mHeadMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        return "view=" + m.headMap(3);
    }

    public static String mHeadMapOutOfRangePut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(4, "d");
        return thrown(() -> m.headMap(3).put(4, "x"));
    }

    public static String mTailMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        return "view=" + m.tailMap(3);
    }

    public static String mTailMapOutOfRangePut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(4, "d");
        return thrown(() -> m.tailMap(3).put(2, "x"));
    }

    public static String mDescendingMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "view=" + m.descendingMap();
    }

    public static String mDescendingMapWriteThrough() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.descendingMap().put(2, "z");
        return "get=" + m.get(2);
    }

    public static String mDescendingMapTwice() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "same=" + (m.descendingMap().descendingMap() == m);
    }
    public static String mSizeIsEmpty() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "size=" + m.size() + " empty=" + m.isEmpty();
    }

    public static String mContains() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "ck=" + m.containsKey(1) + " ck9=" + m.containsKey(9) + " cv=" + m.containsValue("a") + " cv9=" + m.containsValue("z");
    }

    public static String mGetMissing() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "get=" + String.valueOf(m.get(9));
    }

    public static String mPutOldValue() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return "p1=" + String.valueOf(m.put(1, "a")) + " p2=" + m.put(1, "b") + " get=" + m.get(1);
    }

    public static String mRemove() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "r=" + m.remove(1) + " r9=" + String.valueOf(m.remove(9)) + " size=" + m.size();
    }

    public static String mPutIfAbsent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "p1=" + m.putIfAbsent(1, "b") + " p2=" + String.valueOf(m.putIfAbsent(2, "c")) + " get=" + m.get(1) + " get2=" + m.get(2);
    }

    public static String mReplace() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "r1=" + m.replace(1, "b") + " get=" + m.get(1) + " r9=" + String.valueOf(m.replace(9, "z"));
    }
    public static String mReverseOrderFirstLast() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(Comparator.reverseOrder());
        m.put(1, "a");
        m.put(9, "i");
        m.put(5, "e");
        return "first=" + m.firstKey() + " last=" + m.lastKey() + " order=" + m.keySet();
    }

    public static String mCaseInsensitiveNavigation() {
        ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(String.CASE_INSENSITIVE_ORDER);
        m.put("AbC", "1");
        m.put("bCd", "2");
        String nav = "ceiling=" + m.ceilingKey("ABC") + " higher=" + m.higherKey("abc") + " lower=" + m.lowerKey("BCD") + " contains=" + m.containsKey("BcD");
        String rm = m.remove("aBc");
        return nav + " rm=" + rm + " size=" + m.size() + " get=" + String.valueOf(m.get("ABC")) + " order=" + m.keySet();
    }

    public static String mComparatorCopyPreserved() {
        TreeMap<Integer, String> t = new TreeMap<>(Comparator.reverseOrder());
        t.put(1, "a");
        t.put(2, "b");
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(t);
        return "order=" + m.keySet() + " comp=" + (m.comparator() == null ? "natural" : "custom") + " sameCmp=" + (m.comparator() == t.comparator());
    }

    public static String mCopyFromMapNatural() {
        Map<String, Integer> src = new HashMap<>();
        src.put("b", 2);
        src.put("a", 1);
        src.put("c", 3);
        ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(src);
        return "order=" + m.keySet() + " size=" + m.size() + " comp=" + (m.comparator() == null ? "natural" : "custom");
    }

    public static String mNullKeyReads() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "get=" + thrown(() -> m.get(null)) + " ck=" + thrown(() -> m.containsKey(null)) + " god=" + thrown(() -> m.getOrDefault(null, "d")) + " floor=" + thrown(() -> m.floorKey(null)) + " ceil=" + thrown(() -> m.ceilingKey(null)) + " high=" + thrown(() -> m.higherKey(null)) + " low=" + thrown(() -> m.lowerKey(null));
    }

    public static String mNullKeyWrites() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "pia=" + thrown(() -> m.putIfAbsent(null, "x")) + " rep=" + thrown(() -> m.replace(null, "x")) + " rem=" + thrown(() -> m.remove(null)) + " putFirst=" + thrown(() -> m.putFirst(null, "x")) + " putLast=" + thrown(() -> m.putLast(null, "x"));
    }

    public static String mNullKeyFunctionOps() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "compute=" + thrown(() -> m.compute(null, (k, v) -> "x")) + " cia=" + thrown(() -> m.computeIfAbsent(null, k -> "x")) + " cip=" + thrown(() -> m.computeIfPresent(null, (k, v) -> "x")) + " merge=" + thrown(() -> m.merge(null, "x", (a, b) -> a));
    }

    public static String mNullKeyViews() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "sub=" + thrown(() -> m.subMap(null, 5)) + " head=" + thrown(() -> m.headMap(null)) + " tail=" + thrown(() -> m.tailMap(null)) + " floorEntry=" + thrown(() -> m.floorEntry(null));
    }

    public static String mNullValueWrites() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "put=" + thrown(() -> m.put(2, null)) + " pia=" + thrown(() -> m.putIfAbsent(2, null)) + " rep=" + thrown(() -> m.replace(1, null)) + " merge=" + thrown(() -> m.merge(1, null, (a, b) -> a)) + " putLast=" + thrown(() -> m.putLast(3, null));
    }

    public static String mNullValueCompute() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        String r1 = m.compute(1, (k, v) -> null);
        String r2 = m.compute(9, (k, v) -> null);
        return "r1=" + r1 + " r2=" + r2 + " has1=" + m.containsKey(1) + " has9=" + m.containsKey(9) + " size=" + m.size();
    }

    public static String mNonComparableGet() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return thrown(() -> m.get(new NoCompare()));
    }

    public static String mMixedKeysFloorKey() {
        ConcurrentSkipListMap<Comparable<?>, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "floor=" + thrown(() -> m.floorKey("x")) + " contains=" + thrown(() -> m.containsKey("x"));
    }

    public static String mSetMixedKeys() {
        ConcurrentSkipListSet<Comparable<?>> s = new ConcurrentSkipListSet<>();
        s.add(1);
        return "add=" + thrown(() -> s.add("x")) + " size=" + s.size() + " contains=" + thrown(() -> s.contains("y"));
    }
    public static String mFloorCeilingEntries() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(2, "x");
        m.put(4, "x");
        m.put(6, "x");
        return "f3=" + m.floorEntry(3) + " c3=" + m.ceilingEntry(3) + " f2=" + m.floorEntry(2) + " f1=" + String.valueOf(m.floorEntry(1)) + " c9=" + String.valueOf(m.ceilingEntry(9));
    }

    public static String mEntriesEmptyMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return "fe=" + String.valueOf(m.firstEntry()) + " le=" + String.valueOf(m.lastEntry()) + " pf=" + String.valueOf(m.pollFirstEntry()) + " pl=" + String.valueOf(m.pollLastEntry()) + " size=" + m.size();
    }

    public static String mLastKeyEmpty() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        return "lastKey=" + thrown(() -> m.lastKey()) + " keys=" + m.keySet();
    }

    public static String mPollEntriesSequence() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "pf=" + m.pollFirstEntry() + " pl=" + m.pollLastEntry() + " pf2=" + m.pollFirstEntry() + " pf3=" + String.valueOf(m.pollFirstEntry()) + " size=" + m.size();
    }

    public static String mSetNavigation() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>();
        s.add(2);
        s.add(4);
        s.add(6);
        String nav = "floor3=" + s.floor(3) + " ceil3=" + s.ceiling(3) + " higher3=" + s.higher(3) + " lower3=" + s.lower(3) + " first=" + s.first() + " last=" + s.last();
        return nav + " pf=" + s.pollFirst() + " pl=" + s.pollLast() + " pf2=" + s.pollFirst() + " empty=" + s.isEmpty() + " firstThrows=" + thrown(() -> s.first()) + " lastThrows=" + thrown(() -> s.last());
    }

    public static String mHeadTailInclusivePut() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(4, "d");
        String headIncl = thrown(() -> m.headMap(3, true).put(3, "z"));
        String headExcl = thrown(() -> m.headMap(3).put(3, "z"));
        String tailIncl = thrown(() -> m.tailMap(3, true).put(3, "y"));
        String tailExcl = thrown(() -> m.tailMap(3).put(3, "y"));
        return "headIncl=" + headIncl + " headExcl=" + headExcl + " tailIncl=" + tailIncl + " tailExcl=" + tailExcl + " order=" + m.keySet();
    }

    public static String mSubMapRemoveThrough() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        String r = m.subMap(2, 4).remove(3);
        return "r=" + r + " base=" + m.keySet() + " size=" + m.size();
    }

    public static String mSubMapPutIfAbsentOutOfRange() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(4, "d");
        String pia = thrown(() -> m.subMap(2, 4).putIfAbsent(1, "x"));
        String rep = thrown(() -> m.subMap(2, 4).replace(1, "a", "z"));
        String rem = thrown(() -> m.subMap(2, 4).remove(1));
        return "pia=" + pia + " replace=" + rep + " remove=" + rem + " base=" + m.keySet();
    }

    public static String mSubMapKeySetAndClear() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        ConcurrentNavigableMap<Integer, String> sm = m.subMap(2, 4);
        String ks = sm.keySet().toString();
        sm.clear();
        return "ks=" + ks + " afterClear=" + m.keySet() + " smSize=" + sm.size() + " values=" + sm.values();
    }

    public static String mDescendingSubMapViews() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        m.put(4, "d");
        return "desc=" + m.descendingMap() + " sub=" + m.descendingMap().subMap(4, 2) + " head=" + m.descendingMap().headMap(3) + " tail=" + m.descendingMap().tailMap(3);
    }

    public static String mDescendingKeySets() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "dks=" + m.descendingKeySet() + " nks=" + m.navigableKeySet() + " descOfNks=" + m.navigableKeySet().descendingSet() + " keySet=" + m.keySet();
    }

    public static String mViewEquals() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        ConcurrentSkipListMap<Integer, String> other = new ConcurrentSkipListMap<>();
        other.put(2, "b");
        other.put(3, "c");
        return "subVsMap=" + m.subMap(2, 4).equals(other) + " mapVsSub=" + other.equals(m.subMap(2, 4)) + " subVsTree=" + m.subMap(2, 4).equals(new TreeMap<>(other)) + " descVsMap=" + m.descendingMap().equals(other);
    }
    public static String mComputeInsertAbsent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        String r = m.compute(5, (k, v) -> v == null ? "new" : v + "!");
        return "r=" + r + " get=" + m.get(5) + " size=" + m.size();
    }

    public static String mComputeUpdatePresent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        String r = m.compute(1, (k, v) -> v + k);
        return "r=" + r + " get=" + m.get(1) + " size=" + m.size();
    }

    public static String mComputeIfAbsentNoCallWhenPresent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        int[] calls = {0};
        String r = m.computeIfAbsent(1, k -> { calls[0]++; return "b"; });
        return "r=" + r + " calls=" + calls[0] + " get=" + m.get(1) + " size=" + m.size();
    }

    public static String mComputeCallsWhenAbsent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        int[] cia = {0};
        int[] cip = {0};
        String a = m.computeIfAbsent(7, k -> { cia[0]++; return "x"; });
        String b = m.computeIfPresent(8, (k, v) -> { cip[0]++; return "y"; });
        return "a=" + a + " ciaCalls=" + cia[0] + " b=" + String.valueOf(b) + " cipCalls=" + cip[0] + " size=" + m.size();
    }

    public static String mMergeInsertAndUpdate() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        String a = m.merge(1, "a", (x, y) -> x + y);
        String b = m.merge(1, "b", (x, y) -> x + y);
        return "a=" + a + " b=" + b + " get=" + m.get(1) + " size=" + m.size();
    }

    public static String mMergeNullResultRemoves() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        String r = m.merge(1, "b", (x, y) -> null);
        return "r=" + r + " has=" + m.containsKey(1) + " size=" + m.size();
    }

    public static String mReplaceKeyValue() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "wrongOld=" + m.replace(1, "zz", "y") + " rightOld=" + m.replace(1, "a", "y") + " get=" + m.get(1) + " absent=" + m.replace(9, "a", "z") + " single=" + String.valueOf(m.replace(9, "z"));
    }

    public static String mRemoveKeyValue() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "wrong=" + m.remove(1, "zz") + " right=" + m.remove(1, "a") + " size=" + m.size() + " absent=" + m.remove(9, "z");
    }

    public static String mGetOrDefaultPresentAbsent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        return "present=" + m.getOrDefault(1, "d") + " absent=" + m.getOrDefault(9, "d") + " nullDefault=" + String.valueOf(m.getOrDefault(9, null));
    }

    public static String mIteratorWhileMapChanges() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        for (int i = 1; i <= 5; i++) {
            m.put(i, "v" + i);
        }
        Iterator<Integer> it = m.keySet().iterator();
        m.remove(2);
        m.put(6, "v6");
        StringBuilder seen = new StringBuilder();
        while (it.hasNext()) {
            seen.append(it.next()).append(",");
        }
        return "seen=" + seen + " size=" + m.size() + " keys=" + m.keySet();
    }

    public static String mEntryIteratorSetValueThrows() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        Iterator<Map.Entry<Integer, String>> it = m.entrySet().iterator();
        Map.Entry<Integer, String> e = it.next();
        return "set=" + thrown(() -> e.setValue("z")) + " get=" + m.get(1) + " entry=" + e;
    }

    public static String mKeySetIteratorRemove() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        Iterator<Integer> it = m.keySet().iterator();
        it.next();
        return "rm=" + thrown(it::remove) + " size=" + m.size() + " keys=" + m.keySet();
    }
    public static String mCloneIndependent() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(Comparator.reverseOrder());
        m.put(1, "a");
        m.put(2, "b");
        ConcurrentSkipListMap<Integer, String> c = m.clone();
        c.put(3, "c");
        return "base=" + m.keySet() + " clone=" + c.keySet() + " same=" + (m == c) + " cmp=" + (c.comparator() == null ? "natural" : "custom") + " sameCmp=" + (m.comparator() == c.comparator());
    }

    public static String mSetCopyFromSortedSet() {
        TreeSet<Integer> t = new TreeSet<>(Comparator.reverseOrder());
        t.add(1);
        t.add(3);
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(t);
        return "set=" + s + " comp=" + (s.comparator() == null ? "natural" : "custom") + " sameCmp=" + (s.comparator() == t.comparator()) + " size=" + s.size();
    }

    public static String mEqualsHashCodeTreeMap() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        TreeMap<Integer, String> t = new TreeMap<>();
        t.put(2, "b");
        t.put(1, "a");
        return "eq=" + m.equals(t) + " revEq=" + t.equals(m) + " hcEq=" + (m.hashCode() == t.hashCode()) + " hc=" + m.hashCode();
    }

    public static String mEqualsReverseAndNull() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        ConcurrentSkipListMap<Integer, String> r = new ConcurrentSkipListMap<>(Comparator.reverseOrder());
        r.put(1, "a");
        return "self=" + m.equals(m) + " rev=" + m.equals(r) + " null=" + m.equals(null) + " type=" + m.equals("x") + " hcRevEq=" + (m.hashCode() == r.hashCode());
    }

    public static String mToStringOrder() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(3, "c");
        m.put(1, "a");
        m.put(2, "b");
        return "toString=" + m + " entrySet=" + m.entrySet();
    }

    public static String mStreamKeys() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        return "keys=" + m.keySet().stream().collect(Collectors.toList()) + " sum=" + m.keySet().stream().mapToInt(Integer::intValue).sum() + " count=" + m.entrySet().stream().count();
    }

    public static String mStreamEntriesFilter() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        String filtered = m.entrySet().stream().filter(e -> e.getKey() > 1)
            .map(e -> e.getKey() + "=" + e.getValue()).collect(Collectors.joining(";"));
        return "filtered=" + filtered + " descTop2=" + m.descendingMap().keySet().stream().limit(2).collect(Collectors.toList());
    }

    public static String mKeyValuesRemoveThrough() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(1, "a");
        m.put(2, "b");
        m.put(3, "c");
        boolean kr = m.keySet().remove(1);
        String vr = thrown(() -> m.values().remove("b"));
        return "keyRemove=" + kr + " valueRemove=" + vr + " keys=" + m.keySet() + " size=" + m.size();
    }

    public static String mPutFirstPutLast() {
        ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
        m.put(2, "b");
        String a = thrown(() -> m.putFirst(1, "a"));
        String b = thrown(() -> m.putLast(3, "c"));
        String move = thrown(() -> m.putFirst(3, "z"));
        return "putFirst=" + a + " putLast=" + b + " move=" + move + " order=" + m.keySet() + " size=" + m.size();
    }

    public static String mSetAddAllRetainRemove() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(1, 2, 3));
        boolean added = s.addAll(List.of(3, 4, 5));
        boolean retained = s.retainAll(List.of(4, 5));
        boolean removed = s.removeAll(List.of(4, 9));
        return "addAll=" + added + " retainAll=" + retained + " removeAll=" + removed + " set=" + s + " size=" + s.size();
    }

    public static String mSetSubSetHeadTail() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(1, 2, 3, 4));
        return "sub=" + s.subSet(2, true, 3, true) + " subEx=" + s.subSet(2, 3) + " head=" + s.headSet(3) + " tail=" + s.tailSet(3) + " dsub=" + s.descendingSet().subSet(3, true, 1, true);
    }

    public static String mSetHeadTailOutOfRangeAdd() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(1, 4));
        String headAdd = thrown(() -> s.headSet(3).add(4));
        String tailAdd = thrown(() -> s.tailSet(3).add(1));
        String subAdd = thrown(() -> s.subSet(2, 3).add(4));
        return "headAdd=" + headAdd + " tailAdd=" + tailAdd + " subAdd=" + subAdd + " set=" + s;
    }

    public static String mSetReverseFirstLast() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(Comparator.reverseOrder());
        s.add(1);
        s.add(9);
        s.add(5);
        return "first=" + s.first() + " last=" + s.last() + " floor6=" + s.floor(6) + " ceil6=" + s.ceiling(6) + " desc=" + s.descendingSet() + " comp=" + (s.comparator() == null ? "natural" : "custom");
    }

    public static String mSetIteratorWhileModified() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(1, 2, 3, 4));
        Iterator<Integer> it = s.iterator();
        s.remove(2);
        s.add(5);
        StringBuilder seen = new StringBuilder();
        while (it.hasNext()) {
            seen.append(it.next()).append(",");
        }
        return "seen=" + seen + " set=" + s;
    }

    public static String mSetNulls() {
        ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>();
        s.add(1);
        return "add=" + thrown(() -> s.add(null)) + " contains=" + thrown(() -> s.contains(null)) + " remove=" + thrown(() -> s.remove(null)) + " floor=" + thrown(() -> s.floor(null)) + " ceiling=" + thrown(() -> s.ceiling(null)) + " sub=" + thrown(() -> s.subSet(null, 2));
    }
}