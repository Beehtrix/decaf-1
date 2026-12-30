package demo;

import it.unimi.dsi.fastutil.Hash;
import it.unimi.dsi.fastutil.ints.Int2ObjectOpenHashMap;
import it.unimi.dsi.fastutil.objects.Object2IntOpenHashMap;
import it.unimi.dsi.fastutil.objects.Object2ObjectArrayMap;
import it.unimi.dsi.fastutil.objects.Object2ObjectLinkedOpenHashMap;
import it.unimi.dsi.fastutil.objects.Object2ObjectOpenCustomHashMap;
import it.unimi.dsi.fastutil.objects.Object2ObjectOpenHashMap;
import it.unimi.dsi.fastutil.objects.Object2ObjectRBTreeMap;
import it.unimi.dsi.fastutil.objects.ObjectOpenCustomHashSet;
import it.unimi.dsi.fastutil.objects.Reference2ObjectOpenHashMap;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentSkipListMap;
import lib.Init;

public class Copy {
    /** Fills itself the first time it is asked for its size or entries. */
    static class Lazy extends HashMap<String, Integer> {
        @Override
        public int size() {
            put("a", 1);
            return super.size();
        }

        @Override
        public Set<Map.Entry<String, Integer>> entrySet() {
            put("a", 1);
            return super.entrySet();
        }
    }

    static class Rejecting extends Object2ObjectLinkedOpenHashMap<String, Integer> {
        Rejecting(Map<String, Integer> source) {
            super(source);
        }

        @Override
        public Integer put(String key, Integer value) {
            return null;
        }
    }

    public static String openReads() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s); return m.size() + " " + m.get("a") + " " + m.containsKey("zz") + " " + m.containsValue(9) + " " + m.get("none");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String openOwnContents() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s); s.put("new", 0); m.put("w", 5); m.remove("a"); return m.size() + " " + s.size() + " " + m.containsKey("new") + " " + s.containsKey("w") + " " + s.containsKey("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String openOneEntry() {
        try {
            Map<String, Integer> m = new Object2ObjectOpenHashMap<>(Map.of("k", 1)); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String openFromEmpty() {
        try {
            Map<String, Integer> m = new Object2ObjectOpenHashMap<>(new HashMap<>()); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedReads() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(s); return m.size() + " " + m.get("a") + " " + m.containsKey("zz") + " " + m.containsValue(9) + " " + m.get("none");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedOwnContents() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(s); s.put("new", 0); m.put("w", 5); m.remove("a"); return m.size() + " " + s.size() + " " + m.containsKey("new") + " " + s.containsKey("w") + " " + s.containsKey("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedOneEntry() {
        try {
            Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(Map.of("k", 1)); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedFromEmpty() {
        try {
            Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(new HashMap<>()); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String treeReads() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectRBTreeMap<>(s); return m.size() + " " + m.get("a") + " " + m.containsKey("zz") + " " + m.containsValue(9) + " " + m.get("none");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String treeOwnContents() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectRBTreeMap<>(s); s.put("new", 0); m.put("w", 5); m.remove("a"); return m.size() + " " + s.size() + " " + m.containsKey("new") + " " + s.containsKey("w") + " " + s.containsKey("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String treeOneEntry() {
        try {
            Map<String, Integer> m = new Object2ObjectRBTreeMap<>(Map.of("k", 1)); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String treeFromEmpty() {
        try {
            Map<String, Integer> m = new Object2ObjectRBTreeMap<>(new HashMap<>()); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrayReads() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectArrayMap<>(s); return m.size() + " " + m.get("a") + " " + m.containsKey("zz") + " " + m.containsValue(9) + " " + m.get("none");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrayOwnContents() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectArrayMap<>(s); s.put("new", 0); m.put("w", 5); m.remove("a"); return m.size() + " " + s.size() + " " + m.containsKey("new") + " " + s.containsKey("w") + " " + s.containsKey("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrayOneEntry() {
        try {
            Map<String, Integer> m = new Object2ObjectArrayMap<>(Map.of("k", 1)); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrayFromEmpty() {
        try {
            Map<String, Integer> m = new Object2ObjectArrayMap<>(new HashMap<>()); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedOrder() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(s); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrayOrder() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectArrayMap<>(s); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String linkedFromTree() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(new TreeMap<>(s)); String o = ""; for (String k : m.keySet()) { o += k + "=" + m.get(k) + ","; } return o;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String loadFactor() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s, 0.5f); return m.size() + " " + m.get("q");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String objectToInt() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Object2IntOpenHashMap<String> m = new Object2IntOpenHashMap<>(s); return m.getInt("q") + " " + m.getInt("none") + " " + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String intKeys() {
        try {
            HashMap<Integer, String> s = new HashMap<>(); s.put(5, "f"); s.put(1, "o"); Int2ObjectOpenHashMap<String> m = new Int2ObjectOpenHashMap<>(s); return m.size() + " " + m.get(5) + " " + m.get(1);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String fromFastutil() {
        try {
            Object2ObjectOpenHashMap<String, Integer> s = new Object2ObjectOpenHashMap<>(); s.put("f", 6); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s); return m.size() + " " + m.get("f");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String fromWrapper() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(Collections.unmodifiableMap(s)); return m.size() + " " + m.get("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String fromConcurrent() {
        try {
            ConcurrentHashMap<String, Integer> s = new ConcurrentHashMap<>(); s.put("c", 3); Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s); return m.size() + " " + m.get("c");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptyArrays() {
        try {
            Map<String, String> m = new Object2ObjectOpenHashMap<>(new String[0], new String[0]); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String arrays() {
        try {
            Map<String, String> m = new Object2ObjectOpenHashMap<>(new String[] {"k", "l"}, new String[] {"v", "w"}); return m.size() + " " + m.get("l");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String fromNull() {
        try {
            Map<String, Integer> s = null; Map<String, Integer> m = new Object2ObjectOpenHashMap<>(s); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String changedSource() {
        try {
            HashMap<String, Integer> s = new HashMap<>(); s.put("bb", 2); s.put("a", 1); s.put("zz", 3); s.put("q", 9); s.put("mm", 4); Init.change(s); Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(s); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String unusedArrays() {
        try {
            Map<String, String> m = new Object2ObjectArrayMap<>(new String[4], new String[4], 0); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptyIntoTree() {
        try {
            Map<String, Integer> m = new Object2ObjectRBTreeMap<>(new TreeMap<String, Integer>()); return "" + m.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String subclass() {
        try {
            Map<String, Integer> s = new HashMap<>(); s.put("a", 1); return "" + new Rejecting(s).size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String sortedSource() {
        try {
            TreeMap<String, Integer> s = new TreeMap<>(String.CASE_INSENSITIVE_ORDER); s.put("A", 1); Map<String, Integer> m = new Object2ObjectRBTreeMap<>((SortedMap<String, Integer>) s); return "" + m.get("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String referenceMap() {
        try {
            Map<String, String> s = new HashMap<>(); s.put(new String("a"), "1"); Map<String, String> m = new Reference2ObjectOpenHashMap<>(s); return "" + m.get(new String("a"));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String lazySource() {
        try {
            Map<String, Integer> m = new Object2ObjectLinkedOpenHashMap<>(new Lazy()); return m.size() + " " + m.get("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    static final Hash.Strategy<String> IGNORE_CASE = new Hash.Strategy<String>() {
        public int hashCode(String key) {
            return key == null ? 0 : key.toLowerCase(Locale.ROOT).hashCode();
        }

        public boolean equals(String a, String b) {
            return a == null ? b == null : a.equalsIgnoreCase(b);
        }
    };

    static String putAndGet(Map<String, Integer> map) {
        map.put("A", 1);
        return "" + map.get("a");
    }

    public static String emptyComparatorSource() {
        try {
            return putAndGet(new Object2ObjectRBTreeMap<>(new TreeMap<String, Integer>(String.CASE_INSENSITIVE_ORDER)));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptySkipListSource() {
        try {
            return putAndGet(new Object2ObjectRBTreeMap<>(new ConcurrentSkipListMap<String, Integer>(String.CASE_INSENSITIVE_ORDER)));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptyComparatorAsMap() {
        try {
            Map<String, Integer> s = new TreeMap<>(String.CASE_INSENSITIVE_ORDER); return putAndGet(new Object2ObjectRBTreeMap<>(s));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptyStrategySource() {
        try {
            return putAndGet(new Object2ObjectOpenCustomHashMap<>(new HashMap<String, Integer>(), IGNORE_CASE));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String emptyStrategyArrays() {
        try {
            return putAndGet(new Object2ObjectOpenCustomHashMap<>(new String[0], new Integer[0], IGNORE_CASE));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String comparatorArrays() {
        try {
            return putAndGet(new Object2ObjectRBTreeMap<>(new String[0], new Integer[0], String.CASE_INSENSITIVE_ORDER));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String comparatorOnly() {
        try {
            return putAndGet(new Object2ObjectRBTreeMap<String, Integer>(String.CASE_INSENSITIVE_ORDER));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String nullComparator() {
        try {
            return putAndGet(new Object2ObjectRBTreeMap<String, Integer>((Comparator<String>) null));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String strategyOnly() {
        try {
            return putAndGet(new Object2ObjectOpenCustomHashMap<String, Integer>(IGNORE_CASE));
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String strategySet() {
        try {
            Set<String> s = new ObjectOpenCustomHashSet<>(IGNORE_CASE); s.add("A"); return "" + s.contains("a");
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static void main(String[] args) {
        System.out.println("comparatorArrays=" + comparatorArrays());
        System.out.println("comparatorOnly=" + comparatorOnly());
        System.out.println("nullComparator=" + nullComparator());
        System.out.println("strategyOnly=" + strategyOnly());
        System.out.println("strategySet=" + strategySet());
        System.out.println("emptyComparatorSource=" + emptyComparatorSource());
        System.out.println("emptySkipListSource=" + emptySkipListSource());
        System.out.println("emptyComparatorAsMap=" + emptyComparatorAsMap());
        System.out.println("emptyStrategySource=" + emptyStrategySource());
        System.out.println("emptyStrategyArrays=" + emptyStrategyArrays());
        System.out.println("referenceMap=" + referenceMap());
        System.out.println("lazySource=" + lazySource());
        System.out.println("unusedArrays=" + unusedArrays());
        System.out.println("emptyIntoTree=" + emptyIntoTree());
        System.out.println("subclass=" + subclass());
        System.out.println("sortedSource=" + sortedSource());
        System.out.println("openReads=" + openReads());
        System.out.println("openOwnContents=" + openOwnContents());
        System.out.println("openOneEntry=" + openOneEntry());
        System.out.println("openFromEmpty=" + openFromEmpty());
        System.out.println("linkedReads=" + linkedReads());
        System.out.println("linkedOwnContents=" + linkedOwnContents());
        System.out.println("linkedOneEntry=" + linkedOneEntry());
        System.out.println("linkedFromEmpty=" + linkedFromEmpty());
        System.out.println("treeReads=" + treeReads());
        System.out.println("treeOwnContents=" + treeOwnContents());
        System.out.println("treeOneEntry=" + treeOneEntry());
        System.out.println("treeFromEmpty=" + treeFromEmpty());
        System.out.println("arrayReads=" + arrayReads());
        System.out.println("arrayOwnContents=" + arrayOwnContents());
        System.out.println("arrayOneEntry=" + arrayOneEntry());
        System.out.println("arrayFromEmpty=" + arrayFromEmpty());
        System.out.println("linkedOrder=" + linkedOrder());
        System.out.println("arrayOrder=" + arrayOrder());
        System.out.println("linkedFromTree=" + linkedFromTree());
        System.out.println("loadFactor=" + loadFactor());
        System.out.println("objectToInt=" + objectToInt());
        System.out.println("intKeys=" + intKeys());
        System.out.println("fromFastutil=" + fromFastutil());
        System.out.println("fromWrapper=" + fromWrapper());
        System.out.println("fromConcurrent=" + fromConcurrent());
        System.out.println("emptyArrays=" + emptyArrays());
        System.out.println("arrays=" + arrays());
        System.out.println("fromNull=" + fromNull());
        System.out.println("changedSource=" + changedSource());
    }
}
