package demo;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ConcurrentMap;
import java.util.concurrent.ConcurrentSkipListMap;
import java.util.concurrent.ConcurrentSkipListSet;

public final class Reference {
  interface T { Object call() throws Throwable; }

  static void r(StringBuilder sb, String label, T t) {
    String v;
    try {
      v = String.valueOf(t.call());
    } catch (Throwable e) {
      v = "EXC " + e.getClass().getName() + ": " + e.getMessage();
    }
    sb.append(label).append('=').append(v).append('\n');
  }

  /** Every way the map shows its order, in one line. */
  static String shape(Map<?, ?> m) {
    StringBuilder sb = new StringBuilder();
    sb.append(m.size()).append(' ').append(m).append(" K").append(m.keySet()).append(" V").append(m.values());
    sb.append(" E").append(m.entrySet()).append(" F");
    m.forEach((k, v) -> sb.append(k).append(':').append(v).append(','));
    sb.append(" I");
    for (Object k : m.keySet()) sb.append(k).append(',');
    return sb.toString();
  }

  // ---- null handling: ConcurrentHashMap ----

  // ---- null handling: ConcurrentSkipListMap ----
  @SuppressWarnings({"rawtypes", "unchecked"})
  public static String nullsCslm() {
    StringBuilder sb = new StringBuilder();
    r(sb, "put.nullkey", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); m.put(null, "v"); return m; });
    r(sb, "put.nullval", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); m.put("a", null); return m; });
    r(sb, "put.nullkey.nonempty", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); m.put("x", "1"); m.put(null, "v"); return m; });
    r(sb, "put.ok", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); String o = m.put("a", "1"); return o + "|" + m.put("a", "2") + "|" + m; });
    r(sb, "putIfAbsent.nullkey", () -> new ConcurrentSkipListMap<String, String>().putIfAbsent(null, "v"));
    r(sb, "putIfAbsent.nullval", () -> new ConcurrentSkipListMap<String, String>().putIfAbsent("a", null));
    r(sb, "replace3.nullkey", () -> new ConcurrentSkipListMap<String, String>().replace(null, "v"));
    r(sb, "replace3.nullval", () -> new ConcurrentSkipListMap<String, String>().replace("a", null));
    r(sb, "replace4.nullold", () -> new ConcurrentSkipListMap<String, String>().replace("a", null, "n"));
    r(sb, "replace4.nullnew", () -> new ConcurrentSkipListMap<String, String>().replace("a", "o", null));
    r(sb, "get.null", () -> new ConcurrentSkipListMap<String, String>().get(null));
    r(sb, "containsKey.null", () -> new ConcurrentSkipListMap<String, String>().containsKey(null));
    r(sb, "containsValue.null", () -> new ConcurrentSkipListMap<String, String>().containsValue(null));
    r(sb, "remove.null", () -> new ConcurrentSkipListMap<String, String>().remove(null));
    r(sb, "remove2.nullkey", () -> new ConcurrentSkipListMap<String, String>().remove(null, "v"));
    r(sb, "remove2.nullval", () -> new ConcurrentSkipListMap<String, String>().remove("a", null));
    r(sb, "getOrDefault.nullkey", () -> new ConcurrentSkipListMap<String, String>().getOrDefault(null, "d"));
    r(sb, "compute.nullkey", () -> new ConcurrentSkipListMap<String, String>().compute(null, (k, v) -> "x"));
    r(sb, "computeIfAbsent.nullkey", () -> new ConcurrentSkipListMap<String, String>().computeIfAbsent(null, k -> "x"));
    r(sb, "computeIfAbsent.fnnull", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); return m.computeIfAbsent("a", k -> null) + "|" + m; });
    r(sb, "computeIfPresent.nullkey", () -> new ConcurrentSkipListMap<String, String>().computeIfPresent(null, (k, v) -> "x"));
    r(sb, "merge.nullkey", () -> new ConcurrentSkipListMap<String, String>().merge(null, "v", (a, b) -> a + b));
    r(sb, "merge.nullval", () -> new ConcurrentSkipListMap<String, String>().merge("a", null, (a, b) -> a + b));
    r(sb, "putAll.nullkey", () -> {
      HashMap<String, String> src = new HashMap<>(); src.put(null, "2");
      ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>();
      m.putAll(src); return m;
    });
    r(sb, "ctor.map.nullkey", () -> { HashMap<String, String> src = new HashMap<>(); src.put(null, "2"); return new ConcurrentSkipListMap<>(src); });
    r(sb, "ctor.map.nullval", () -> { HashMap<String, String> src = new HashMap<>(); src.put("a", null); return new ConcurrentSkipListMap<>(src); });
    r(sb, "map.put.nullkey", () -> { Map<String, String> m = new ConcurrentSkipListMap<>(); m.put(null, "v"); return m; });
    r(sb, "map.put.nullval", () -> { Map<String, String> m = new ConcurrentSkipListMap<>(); m.put("a", null); return m; });
    r(sb, "map.get.null", () -> { Map<String, String> m = new ConcurrentSkipListMap<>(); return m.get(null); });
    r(sb, "replace4.nullkey", () -> new ConcurrentSkipListMap<String, String>().replace(null, "o", "n"));
    r(sb, "floorKey.null", () -> new ConcurrentSkipListMap<String, String>().floorKey(null));
    r(sb, "ceilingKey.null", () -> new ConcurrentSkipListMap<String, String>().ceilingKey(null));
    r(sb, "higherEntry.null", () -> new ConcurrentSkipListMap<String, String>().higherEntry(null));
    r(sb, "lowerEntry.null.nonempty", () -> { ConcurrentSkipListMap<String, String> m = new ConcurrentSkipListMap<>(); m.put("a", "1"); return m.lowerEntry(null); });
    // Through `Map`: a `ConcurrentSkipListMap`'s own `keySet()` stays counted (`cslmKeySet*`).
    r(sb, "keySet.contains.null", () -> { Map<String, String> m = new ConcurrentSkipListMap<>(); return m.keySet().contains(null); });
    r(sb, "ctor.map.nullarg", () -> new ConcurrentSkipListMap<>((Map) null));
    r(sb, "ctor.sortedmap.nullarg", () -> new ConcurrentSkipListMap<>((SortedMap) null));
    r(sb, "firstKey.empty", () -> new ConcurrentSkipListMap<String, String>().firstKey());
    r(sb, "lastKey.empty", () -> new ConcurrentSkipListMap<String, String>().lastKey());
    return sb.toString();
  }


  // ---- iteration order: ConcurrentHashMap ----
  /** The order a map shows through its four views, hashed, with the first keys in clear. */
  static String digest(Map<?, ?> m) {
    int hk = 0, hv = 0, he = 0;
    StringBuilder first = new StringBuilder();
    int c = 0;
    for (Object k : m.keySet()) { hk = 31 * hk + k.hashCode(); if (c++ < 14) first.append(k).append(','); }
    for (Object v : m.values()) hv = 31 * hv + v.hashCode();
    for (Map.Entry<?, ?> e : m.entrySet()) he = 31 * he + e.getKey().hashCode();
    int[] hf = {0};
    m.forEach((k, v) -> { hf[0] = 31 * hf[0] + k.hashCode(); });
    return m.size() + " [" + first + "] " + hk + " " + hv + " " + he + " " + hf[0] + " " + m.toString().hashCode();
  }

  static int next(int x) { return x * 1103515245 + 12345; }

  static final class Key {
    final int h;
    Key(int h) { this.h = h; }
    @Override public int hashCode() { return h; }
    @Override public boolean equals(Object o) { return o instanceof Key k && k.h == h; }
    @Override public String toString() { return "K" + h; }
  }

  record Pt(int x, int y) { }


  @SuppressWarnings({"rawtypes", "unchecked"})
  public static String nullsCsls() {
    StringBuilder sb = new StringBuilder();
    r(sb, "add.null", () -> new ConcurrentSkipListSet<String>().add(null));
    r(sb, "add.null.nonempty", () -> { ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>(); s.add("a"); return s.add(null); });
    r(sb, "contains.null", () -> new ConcurrentSkipListSet<String>().contains(null));
    r(sb, "remove.null", () -> new ConcurrentSkipListSet<String>().remove(null));
    r(sb, "floor.null", () -> new ConcurrentSkipListSet<String>().floor(null));
    r(sb, "ceiling.null", () -> new ConcurrentSkipListSet<String>().ceiling(null));
    r(sb, "higher.null", () -> new ConcurrentSkipListSet<String>().higher(null));
    r(sb, "lower.null", () -> new ConcurrentSkipListSet<String>().lower(null));
    r(sb, "addAll.nullfirst", () -> { ArrayList<String> src = new ArrayList<>(); src.add(null); src.add("a"); ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>(); try { s.addAll(src); return "no exception"; } catch (NullPointerException e) { return "NPE " + s; } });
    r(sb, "ctor.collection.null", () -> { ArrayList<String> src = new ArrayList<>(); src.add(null); return new ConcurrentSkipListSet<>(src); });
    r(sb, "ctor.collection.nullarg", () -> new ConcurrentSkipListSet<>((Collection) null));
    r(sb, "ctor.sortedset.nullarg", () -> new ConcurrentSkipListSet<>((SortedSet) null));
    r(sb, "first.empty", () -> new ConcurrentSkipListSet<String>().first());
    r(sb, "last.empty", () -> new ConcurrentSkipListSet<String>().last());
    r(sb, "pollFirst.empty", () -> new ConcurrentSkipListSet<String>().pollFirst());
    r(sb, "pollLast.empty", () -> new ConcurrentSkipListSet<String>().pollLast());
    r(sb, "floor.empty", () -> new ConcurrentSkipListSet<String>().floor("a"));
    return sb.toString();
  }

  // ---- ordering: ConcurrentSkipListMap / ConcurrentSkipListSet ----
  static ConcurrentSkipListMap<Integer, Integer> skipInts(int n, int mod, int seed) {
    ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>();
    int x = seed;
    for (int i = 0; i < n; i++) { x = next(x); m.put((x >>> 8) % mod - mod / 3, i); }
    return m;
  }

  static String entry(Map.Entry<?, ?> e) {
    return e == null ? "null" : e.getKey() + "=" + e.getValue();
  }

  public static String orderCslm() {
    StringBuilder sb = new StringBuilder();
    r(sb, "str.cab", () -> { ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(); m.put("c", 3); m.put("a", 1); m.put("b", 2); return shape(m); });
    r(sb, "str.mixedcase", () -> { ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(); String[] ks = {"b", "B", "a", "A", "ab", "aB", "", "z", "Z", "é", "😀", "ﬁ", "10", "9", "1"}; for (int i = 0; i < ks.length; i++) m.put(ks[i], i); return shape(m); });
    r(sb, "int.sorted", () -> { ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>(); m.put(30, "c"); m.put(-5, "z"); m.put(2, "b"); m.put(100, "d"); m.put(0, "a"); return shape(m); });
    for (int n : new int[] {1, 2, 5, 11, 12, 13, 50, 300}) {
      r(sb, "lcg." + n, () -> n <= 14 ? shape(skipInts(n, 1000, n)) : digest(skipInts(n, 100000, n)));
    }
    r(sb, "long.keys", () -> { ConcurrentSkipListMap<Long, Integer> m = new ConcurrentSkipListMap<>(); for (int i = 0; i < 12; i++) m.put((i * 7919L % 13 - 6) * 10000000000L, i); return shape(m); });
    r(sb, "double.keys", () -> { ConcurrentSkipListMap<Double, Integer> m = new ConcurrentSkipListMap<>(); double[] ks = {1.5, -0.0, 0.0, Double.NaN, -2.25, Double.POSITIVE_INFINITY, Double.NEGATIVE_INFINITY, 1e-9}; for (int i = 0; i < ks.length; i++) m.put(ks[i], i); return shape(m); });
    r(sb, "float.keys", () -> { ConcurrentSkipListMap<Float, Integer> m = new ConcurrentSkipListMap<>(); float[] ks = {3.5f, -1f, 0.25f, 100f}; for (int i = 0; i < ks.length; i++) m.put(ks[i], i); return shape(m); });
    r(sb, "char.keys", () -> { ConcurrentSkipListMap<Character, Integer> m = new ConcurrentSkipListMap<>(); for (int i = 0; i < 10; i++) m.put((char) ('z' - i * 3), i); return shape(m); });
    r(sb, "short.keys", () -> { ConcurrentSkipListMap<Short, Integer> m = new ConcurrentSkipListMap<>(); for (int i = 0; i < 8; i++) m.put((short) (1000 - i * 333), i); return shape(m); });
    r(sb, "byte.keys", () -> { ConcurrentSkipListMap<Byte, Integer> m = new ConcurrentSkipListMap<>(); for (int i = 0; i < 8; i++) m.put((byte) (i * 40 - 120), i); return shape(m); });
    r(sb, "bool.keys", () -> { ConcurrentSkipListMap<Boolean, Integer> m = new ConcurrentSkipListMap<>(); m.put(true, 1); m.put(false, 0); return shape(m); });
    r(sb, "put.replace", () -> { ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(); m.put("b", 1); m.put("a", 2); m.put("b", 3); return m.put("a", 4) + "|" + shape(m); });
    r(sb, "putIfAbsent", () -> { ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(); m.putIfAbsent("b", 1); m.putIfAbsent("a", 2); return m.putIfAbsent("b", 9) + "|" + shape(m); });
    r(sb, "remove.readd", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(10, 100, 3); Integer k = m.firstKey(); m.remove(k); m.put(k, 7); m.remove(m.lastKey()); return shape(m); });
    r(sb, "remove2", () -> { ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>(); m.put(3, 30); m.put(1, 10); return m.remove(1, 99) + "|" + m.remove(1, 10) + "|" + shape(m); });
    r(sb, "replace", () -> { ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>(); m.put(3, 30); m.put(1, 10); m.replace(3, 31); m.replace(1, 10, 11); m.replace(2, 5); return shape(m); });
    r(sb, "clear.readd", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(10, 100, 4); m.clear(); m.put(9, 1); m.put(2, 2); return shape(m); });
    r(sb, "navigation", () -> {
      ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
      for (int k : new int[] {50, 10, 40, 20, 30}) m.put(k, "v" + k);
      StringBuilder o = new StringBuilder();
      o.append(m.firstKey()).append('|').append(m.lastKey()).append('|').append(entry(m.firstEntry())).append('|').append(entry(m.lastEntry())).append('|');
      for (int p : new int[] {5, 10, 25, 30, 50, 55}) {
        o.append(p).append(':').append(m.floorKey(p)).append(',').append(m.ceilingKey(p)).append(',').append(m.lowerKey(p)).append(',').append(m.higherKey(p)).append(',')
            .append(entry(m.floorEntry(p))).append(',').append(entry(m.ceilingEntry(p))).append(',').append(entry(m.lowerEntry(p))).append(',').append(entry(m.higherEntry(p))).append(';');
      }
      return o;
    });
    r(sb, "navigation.str", () -> {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>();
      for (String k : new String[] {"pear", "apple", "fig", "kiwi"}) m.put(k, k.length());
      return m.floorKey("g") + "|" + m.ceilingKey("g") + "|" + m.lowerKey("apple") + "|" + m.higherKey("pear") + "|" + m.floorKey("apple") + "|" + m.ceilingKey("zzz");
    });
    r(sb, "navigation.empty", () -> {
      ConcurrentSkipListMap<Integer, String> m = new ConcurrentSkipListMap<>();
      return entry(m.firstEntry()) + "|" + entry(m.lastEntry()) + "|" + m.floorKey(1) + "|" + m.ceilingKey(1) + "|" + m.lowerKey(1) + "|" + m.higherKey(1) + "|" + entry(m.pollFirstEntry()) + "|" + entry(m.pollLastEntry());
    });
    r(sb, "pollFirst.drain", () -> {
      ConcurrentSkipListMap<Integer, Integer> m = skipInts(9, 100, 5);
      StringBuilder o = new StringBuilder();
      while (!m.isEmpty()) { o.append(entry(m.pollFirstEntry())).append(m.size() > 1 ? "," + entry(m.pollLastEntry()) + ";" : ";"); }
      return o + "|" + m;
    });
    r(sb, "entry.immutable", () -> { ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>(); m.put(1, 1); Map.Entry<Integer, Integer> e = m.firstEntry(); e.setValue(5); return e; });
    r(sb, "entry.snapshot", () -> { ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>(); m.put(1, 1); Map.Entry<Integer, Integer> e = m.firstEntry(); m.put(1, 2); return e + "|" + m.firstEntry() + "|" + (e == m.firstEntry()); });
    r(sb, "views.follow", () -> {
      ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>();
      m.put(5, 50); m.put(3, 30);
      Map<Integer, Integer> viewed = m;
      Set<Integer> ks = viewed.keySet(); Collection<Integer> vs = m.values(); Set<Map.Entry<Integer, Integer>> es = m.entrySet();
      m.put(4, 40); m.put(1, 10);
      return ks + "|" + vs + "|" + es;
    });
    r(sb, "iterator.entries", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(6, 100, 6); StringBuilder o = new StringBuilder(); for (Map.Entry<Integer, Integer> e : m.entrySet()) o.append(e.getKey()).append('=').append(e.getValue()).append(','); return o; });
    r(sb, "ctor.hashmap", () -> { HashMap<Integer, Integer> src = new HashMap<>(); for (int i = 0; i < 12; i++) src.put(i * 31 % 17, i); return shape(new ConcurrentSkipListMap<>(src)); });
    r(sb, "ctor.treemap", () -> { TreeMap<String, Integer> src = new TreeMap<>(); src.put("b", 1); src.put("a", 2); return shape(new ConcurrentSkipListMap<>(src)); });
    r(sb, "putAll", () -> { HashMap<Integer, Integer> src = new HashMap<>(); for (int i = 0; i < 12; i++) src.put(i * 31 % 17, i); ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>(); m.put(100, 1); m.put(-1, 2); m.putAll(src); return shape(m); });
    r(sb, "copy.arraylist", () -> new ArrayList<>(((Map<Integer, Integer>) skipInts(8, 100, 7)).keySet()));
    r(sb, "copy.arraylist.values", () -> new ArrayList<>(skipInts(8, 100, 7).values()));
    r(sb, "copy.linkedhashmap", () -> new LinkedHashMap<>(skipInts(8, 100, 8)));
    r(sb, "copy.hashmap", () -> new HashMap<>(skipInts(8, 100, 9)));
    r(sb, "copy.treemap", () -> new TreeMap<>(skipInts(8, 100, 10)));
    r(sb, "copy.toArray", () -> Arrays.toString(((Map<Integer, Integer>) skipInts(8, 100, 11)).keySet().toArray()));
    r(sb, "equals", () -> { ConcurrentSkipListMap<Integer, Integer> a = skipInts(6, 100, 12); HashMap<Integer, Integer> b = new HashMap<>(a); return a.equals(b) + "|" + b.equals(a) + "|" + (a.hashCode() == b.hashCode()); });
    r(sb, "containsValue", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(6, 100, 13); return m.containsValue(3) + "|" + m.containsValue(99); });
    r(sb, "getOrDefault", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(6, 100, 13); return m.getOrDefault(m.firstKey(), -1) + "|" + m.getOrDefault(12345, -1); });
    r(sb, "size.isEmpty", () -> { ConcurrentSkipListMap<Integer, Integer> m = skipInts(6, 100, 14); int s = m.size(); m.clear(); return s + "|" + m.size() + "|" + m.isEmpty(); });
    return sb.toString();
  }

  public static String orderCsls() {
    StringBuilder sb = new StringBuilder();
    r(sb, "str.cab", () -> { ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>(); s.add("c"); s.add("a"); s.add("b"); s.add("a"); return s + "|" + s.size(); });
    r(sb, "int.sorted", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); for (int k : new int[] {30, -5, 2, 100, 0, 2}) s.add(k); return s; });
    r(sb, "add.result", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); return s.add(2) + "|" + s.add(1) + "|" + s.add(2) + "|" + s; });
    r(sb, "lcg.many", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); int x = 9; int h = 0; for (int i = 0; i < 300; i++) { x = next(x); s.add((x >>> 8) % 100000); } int c = 0; StringBuilder o = new StringBuilder(); for (Integer v : s) { h = 31 * h + v; if (c++ < 10) o.append(v).append(','); } return s.size() + " " + o + " " + h; });
    r(sb, "forEach", () -> { ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>(); s.add("y"); s.add("x"); s.add("z"); StringBuilder o = new StringBuilder(); s.forEach(v -> o.append(v).append(',')); return o; });
    r(sb, "iterator", () -> { ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>(); s.add("y"); s.add("x"); s.add("z"); StringBuilder o = new StringBuilder(); for (String v : s) o.append(v).append(','); return o; });
    r(sb, "navigation", () -> {
      ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>();
      for (int k : new int[] {50, 10, 40, 20, 30}) s.add(k);
      StringBuilder o = new StringBuilder();
      o.append(s.first()).append('|').append(s.last()).append('|');
      for (int p : new int[] {5, 10, 25, 30, 50, 55}) o.append(p).append(':').append(s.floor(p)).append(',').append(s.ceiling(p)).append(',').append(s.lower(p)).append(',').append(s.higher(p)).append(';');
      return o;
    });
    r(sb, "pollFirst.drain", () -> {
      ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>();
      for (int k : new int[] {7, 3, 9, 1, 5}) s.add(k);
      StringBuilder o = new StringBuilder();
      while (!s.isEmpty()) { o.append(s.pollFirst()); if (!s.isEmpty()) o.append(',').append(s.pollLast()); o.append(';'); }
      return o + "|" + s;
    });
    r(sb, "remove.contains", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); s.add(3); s.add(1); s.add(2); return s.remove(1) + "|" + s.remove(7) + "|" + s.contains(2) + "|" + s.contains(1) + "|" + s; });
    r(sb, "addAll", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); s.add(100); HashSet<Integer> src = new HashSet<>(); for (int i = 0; i < 10; i++) src.add(i * 37 % 23); return s.addAll(src) + "|" + s; });
    r(sb, "ctor.list", () -> new ConcurrentSkipListSet<>(List.of(5, 3, 9, 1, 3)));
    r(sb, "ctor.treeset", () -> new ConcurrentSkipListSet<>(new TreeSet<>(List.of("q", "e", "r"))));
    r(sb, "copy.arraylist", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); for (int k : new int[] {4, 8, 2}) s.add(k); return new ArrayList<>(s); });
    r(sb, "copy.toArray", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); for (int k : new int[] {4, 8, 2}) s.add(k); return Arrays.toString(s.toArray()); });
    r(sb, "copy.linkedhashset", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(); for (int k : new int[] {4, 8, 2}) s.add(k); return new LinkedHashSet<>(s); });
    r(sb, "equals.hashCode", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(3, 1, 2)); HashSet<Integer> h = new HashSet<>(List.of(1, 2, 3)); return s.equals(h) + "|" + h.equals(s) + "|" + (s.hashCode() == h.hashCode()); });
    r(sb, "clear", () -> { ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>(List.of(3, 1, 2)); s.clear(); s.add(9); s.add(4); return s; });
    return sb.toString();
  }

  // ---- calls that stay counted (the test checks each one is) ----

  public static String cslmComparator() {
    try {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>(Comparator.reverseOrder());
      m.put("a", 1); m.put("b", 2); m.put("c", 3);
      return m.toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslmMixedKeys() {
    try {
      ConcurrentSkipListMap<Object, Integer> m = new ConcurrentSkipListMap<>();
      m.put(1, 1);
      m.put("a", 2);
      return m.toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  /** A `ConcurrentSkipListMap`'s `keySet()` is weakly consistent: a key put or removed ahead of the walk shows. */
  public static String cslmKeySetWalk() {
    try {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>();
      for (int i = 0; i < 5; i++) m.put("k" + i, i);
      StringBuilder o = new StringBuilder();
      for (String s : m.keySet()) { o.append(s).append(','); if (s.equals("k0")) m.put("k35", 1); }
      return o.toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslmKeySetIteratorRemove() {
    try {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>();
      for (int i = 0; i < 5; i++) m.put("k" + i, i);
      StringBuilder o = new StringBuilder();
      Iterator<String> it = m.keySet().iterator();
      while (it.hasNext()) { String s = it.next(); o.append(s).append(','); if (s.equals("k0")) m.remove("k3"); }
      return o.toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  /** A key of the wrong class throws `ClassCastException` from a key set's `contains`. */
  @SuppressWarnings({"rawtypes", "unchecked"})
  public static String cslmKeySetWrongClass() {
    try {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>();
      m.put("b", 1);
      return String.valueOf(((Set) m.keySet()).contains(5)) + ((Set) m.keySet()).containsAll(List.of(5));
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  /** The host's strings cannot hold a lone surrogate, which orders against a supplementary character. */
  public static String cslmLoneSurrogateProbe() {
    try {
      ConcurrentSkipListMap<String, Integer> m = new ConcurrentSkipListMap<>();
      m.put("b", 1); m.put("\ud83d\ude00", 2); m.put("\uffff", 3);
      return m.ceilingKey("\ud83d") + "|" + m.floorKey("\ud83d").length() + "|" + m.higherKey("\ud83d");
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslsLoneSurrogateAdd() {
    try {
      ConcurrentSkipListSet<String> s = new ConcurrentSkipListSet<>();
      s.add("\ud83d\ude00"); s.add("\uffff"); s.add("\ud83d");
      return s.toString() + s.size();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslmSubMap() {
    try {
      ConcurrentSkipListMap<Integer, Integer> m = new ConcurrentSkipListMap<>();
      for (int i = 0; i < 6; i++) m.put(i, i);
      return m.headMap(3).toString() + m.descendingMap();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslsDescending() {
    try {
      ConcurrentSkipListSet<Integer> s = new ConcurrentSkipListSet<>();
      for (int i = 0; i < 6; i++) s.add(i);
      return s.descendingSet().toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }
  public static String cslmJarKeys() {
    try {
      ConcurrentSkipListMap<Cmp, Integer> m = new ConcurrentSkipListMap<>();
      m.put(new Cmp(3), 1); m.put(new Cmp(1), 2); m.put(new Cmp(2), 3);
      return m.toString();
    } catch (RuntimeException e) {
      return "threw";
    }
  }

  static final class Cmp implements Comparable<Cmp> {
    final int v;
    Cmp(int v) { this.v = v; }
    @Override public int compareTo(Cmp o) { return Integer.compare(v, o.v); }
    @Override public String toString() { return "C" + v; }
  }

}
