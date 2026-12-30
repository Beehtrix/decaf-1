package demo;

import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;

/** Keys found by value on the maps and sets that are no HashMap. */
public final class Probe {
    static StringBuilder log = new StringBuilder();

    static final class K {
        final String n;
        final int id;
        final int h;

        K(String n, int id, int h) {
            this.n = n;
            this.id = id;
            this.h = h;
        }

        @Override
        public int hashCode() {
            log.append("h").append(n).append(' ');
            return h;
        }

        @Override
        public boolean equals(Object o) {
            log.append("e(").append(n).append(',');
            log.append(o instanceof K k ? k.n : String.valueOf(o)).append(") ");
            return o instanceof K k && k.id == id;
        }

        @Override
        public String toString() {
            return n;
        }
    }

    static final class V {
        final String n;

        V(String n) {
            this.n = n;
        }

        @Override
        public boolean equals(Object o) {
            log.append("v(").append(n).append(',');
            log.append(o instanceof V v ? v.n : String.valueOf(o)).append(") ");
            return o instanceof V;
        }

        @Override
        public int hashCode() {
            return 1;
        }

        @Override
        public String toString() {
            return n;
        }
    }

    static final class Mutable {
        int h;

        Mutable(int h) {
            this.h = h;
        }

        @Override
        public int hashCode() {
            return h;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Mutable m && m.h == h;
        }
    }

    record R(int a, String b) {}

    static final class UuidMap extends ConcurrentHashMap<UUID, Integer> {
        int total(UUID id) {
            return getOrDefault(id, 0) + super.get(new UUID(1, 2));
        }
    }

    static K a() {
        return new K("A", 1, 7);
    }

    static K s() {
        return new K("S", 1, 7);
    }

    static String took(Object answer) {
        String out = answer + " " + log.toString().trim() + ";";
        log.setLength(0);
        return out;
    }

    static String thrown(Runnable call) {
        log.setLength(0);
        try {
            call.run();
            return took("none");
        } catch (RuntimeException e) {
            return took(e.getClass().getSimpleName() + ":" + e.getMessage());
        }
    }

    static Map<K, V> one(Map<K, V> map) {
        map.put(s(), new V("s"));
        log.setLength(0);
        return map;
    }

    static String lookups(Map<K, V> m) {
        StringBuilder out = new StringBuilder();
        one(m);
        out.append(took(m.get(a())));
        out.append(took(m.get(new K("B", 2, 7))));
        out.append(took(m.get(new K("C", 1, 8))));
        out.append(took(m.containsKey(a())));
        out.append(took(m.getOrDefault(a(), new V("d"))));
        out.append(took(m.containsValue(new V("w"))));
        out.append(took(m.put(a(), new V("p")) + "" + m.values()));
        out.append(took(m.putIfAbsent(a(), new V("q")) + "" + m.keySet()));
        out.append(took(m.replace(a(), new V("r"))));
        out.append(took(m.replace(new K("B", 2, 9), new V("r"))));
        out.append(took(m.replace(a(), new V("o"), new V("n")) + "" + m.values()));
        out.append(took(m.remove(a(), new V("x")) + "" + m.size()));
        out.append(took(m.remove(new K("B", 2, 9))));
        one(m);
        out.append(took(m.remove(a()) + "" + m.size()));
        out.append(took(m.get(a())));
        out.append(took(m.containsKey(a())));
        out.append(took(m.remove(a())));
        return out.toString();
    }

    public static String concurrentLookups() {
        return lookups(new ConcurrentHashMap<>());
    }

    public static String hashtableLookups() {
        return lookups(new Hashtable<>());
    }

    public static String weakLookups() {
        return lookups(new WeakHashMap<>());
    }

    static String sameObject(Map<K, V> m) {
        K key = s();
        V value = new V("s");
        m.put(key, value);
        log.setLength(0);
        StringBuilder out = new StringBuilder();
        out.append(took(m.get(key)));
        out.append(took(m.containsKey(key)));
        out.append(took(m.put(key, value)));
        out.append(took(m.replace(key, value, value)));
        out.append(took(m.remove(key, value)));
        return out.toString();
    }

    public static String sameObjects() {
        return sameObject(new ConcurrentHashMap<>())
                + sameObject(new Hashtable<>())
                + sameObject(new WeakHashMap<>());
    }

    static String computes(Map<K, V> m) {
        StringBuilder out = new StringBuilder();
        one(m);
        out.append(took(m.computeIfAbsent(a(), k -> new V("f"))));
        out.append(took(m.computeIfPresent(a(), (k, v) -> new V("g" + k + v))));
        out.append(took(m.compute(a(), (k, v) -> new V("i" + k + v))));
        out.append(took(m.merge(a(), new V("j"), (x, y) -> new V("m" + x + y))));
        out.append(took(m.computeIfPresent(new K("B", 2, 7), (k, v) -> new V("no"))));
        out.append(took(m.computeIfAbsent(new K("B", 2, 7), k -> null)));
        out.append(took(m.compute(a(), (k, v) -> null) + "" + m.size()));
        out.append(took(m.compute(a(), (k, v) -> new V("new"))));
        out.append(took(m.get(a())));
        m.clear();
        log.setLength(0);
        out.append(took(m.computeIfAbsent(a(), k -> new V("c"))));
        out.append(took(m.merge(new K("B", 2, 9), new V("d"), (x, y) -> y)));
        out.append(took(m.get(a()) + "" + m.get(new K("Bb", 2, 9)) + m.size()));
        return out.toString();
    }

    public static String concurrentComputes() {
        return computes(new ConcurrentHashMap<>());
    }

    public static String hashtableComputes() {
        return computes(new Hashtable<>());
    }

    public static String weakComputes() {
        return computes(new WeakHashMap<>());
    }

    static String bareViews(Map<K, V> m) {
        one(m);
        StringBuilder out = new StringBuilder();
        out.append(took(m.keySet().contains(a())));
        out.append(took(m.keySet().contains(new K("B", 2, 7))));
        out.append(took(m.entrySet().contains(Map.entry(a(), new V("x")))));
        out.append(took(m.entrySet().contains(Map.entry(new K("B", 2, 9), new V("x")))));
        out.append(took(m.keySet().containsAll(List.of(a()))));
        return out.toString();
    }

    public static String views() {
        return bareViews(new ConcurrentHashMap<>())
                + bareViews(new Hashtable<>())
                + bareViews(new WeakHashMap<>());
    }

    static String mapEquals(Map<K, V> m) {
        one(m);
        Map<K, V> other = new HashMap<>();
        other.put(a(), new V("o"));
        log.setLength(0);
        StringBuilder out = new StringBuilder();
        out.append(took(m.equals(other)));
        out.append(took(other.equals(m)));
        out.append(took(m.equals(new HashMap<>())));
        other.clear();
        other.putAll(m);
        out.append(took(other.keySet() + "" + other.values()));
        other.clear();
        other.put(a(), new V("z"));
        log.setLength(0);
        m.putAll(other);
        out.append(took(m.values()));
        out.append(took(new HashMap<>(m).get(a())));
        return out.toString();
    }

    public static String mapsEqual() {
        return mapEquals(new ConcurrentHashMap<>())
                + mapEquals(new Hashtable<>())
                + mapEquals(new WeakHashMap<>());
    }

    public static String copies() {
        Map<K, Integer> source = new LinkedHashMap<>();
        source.put(s(), 1);
        source.put(new K("T", 2, 9), 2);
        log.setLength(0);
        StringBuilder out = new StringBuilder();
        out.append(took(new ConcurrentHashMap<>(source).get(a())));
        out.append(took(new Hashtable<>(source).get(a())));
        out.append(took(new WeakHashMap<>(source).get(a())));
        List<K> keys = List.of(s(), new K("T", 2, 9), a());
        out.append(took(new CopyOnWriteArraySet<>(keys).size()));
        return out.toString();
    }

    static String setOps(Set<K> set) {
        StringBuilder out = new StringBuilder();
        set.add(s());
        log.setLength(0);
        out.append(took(set.add(a())));
        out.append(took(set.contains(a())));
        out.append(took(set.contains(new K("B", 2, 7))));
        out.append(took(set.contains(new K("C", 1, 8))));
        out.append(took(set.remove(a()) + "" + set.size()));
        out.append(took(set.addAll(List.of(new K("B", 2, 9), new K("D", 2, 9))) + "" + set.size()));
        out.append(took(set.containsAll(List.of(new K("E", 2, 9)))));
        out.append(took(set.removeAll(List.of(new K("F", 2, 9))) + "" + set.size()));
        out.append(took(set.equals(Set.of())));
        set.add(a());
        Set<K> other = new HashSet<>();
        other.add(s());
        log.setLength(0);
        out.append(took(set.equals(other)));
        out.append(took(other.equals(set)));
        out.append(took(set.retainAll(List.of(a())) + "" + set.size()));
        out.append(took(set.retainAll(List.of()) + "" + set.size()));
        return out.toString();
    }

    public static String copyOnWriteSets() {
        return setOps(new CopyOnWriteArraySet<>());
    }

    public static String setsFromHashMaps() {
        return setOps(Collections.newSetFromMap(new HashMap<>()))
                + setOps(Collections.newSetFromMap(new LinkedHashMap<>()));
    }

    public static String setsFromConcurrentMaps() {
        return setOps(Collections.newSetFromMap(new ConcurrentHashMap<>()));
    }

    public static String sameElement() {
        K key = s();
        Set<K> cow = new CopyOnWriteArraySet<>();
        cow.add(key);
        log.setLength(0);
        StringBuilder out = new StringBuilder();
        out.append(took(cow.add(key)));
        out.append(took(cow.contains(key)));
        out.append(took(cow.remove(key)));
        return out.toString();
    }

    static String values(Map<Object, Integer> m, Object stored, Object equal) {
        m.put(stored, 5);
        String out = "" + m.get(equal) + m.containsKey(equal) + m.put(equal, 6) + m.size();
        out += "" + m.merge(equal, 1, Integer::sum) + m.remove(equal) + m.size() + ";";
        return out;
    }

    static String sets(Set<Object> set, Object stored, Object equal) {
        set.add(stored);
        return "" + set.add(equal) + set.contains(equal) + set.size()
                + set.remove(equal) + set.size() + ";";
    }

    static List<Object[]> pairs() {
        List<Object[]> pairs = new ArrayList<>();
        pairs.add(new Object[] {new UUID(1, 2), new UUID(1, 2)});
        pairs.add(new Object[] {UUID.fromString("00000000-0000-0001-0000-000000000002"), new UUID(1, 2)});
        pairs.add(new Object[] {new UUID(1, 2), UUID.fromString("00000000-0000-0001-0000-000000000002")});
        pairs.add(new Object[] {new R(1, "x"), new R(1, "x")});
        pairs.add(new Object[] {List.of(1, "a"), new ArrayList<>(List.of(1, "a"))});
        pairs.add(new Object[] {Set.of(3), new HashSet<>(Set.of(3))});
        pairs.add(new Object[] {Map.entry("k", 1), Map.entry("k", 1)});
        return pairs;
    }

    public static String valueKeys() {
        StringBuilder out = new StringBuilder();
        for (Object[] p : pairs()) {
            out.append(values(new ConcurrentHashMap<>(), p[0], p[1]));
            out.append(values(new Hashtable<>(), p[0], p[1]));
            out.append(values(new WeakHashMap<>(), p[0], p[1]));
            out.append(sets(new CopyOnWriteArraySet<>(), p[0], p[1]));
            out.append(sets(Collections.newSetFromMap(new HashMap<>()), p[0], p[1]));
            out.append(sets(Collections.newSetFromMap(new ConcurrentHashMap<>()), p[0], p[1]));
        }
        return out.toString();
    }

    static String bulk(Set<UUID> set) {
        StringBuilder out = new StringBuilder();
        out.append(set.addAll(List.of(new UUID(1, 2), new UUID(3, 4), new UUID(1, 2))));
        out.append(set.size());
        out.append(set.containsAll(List.of(new UUID(3, 4), new UUID(1, 2))));
        out.append(set.retainAll(Set.of(new UUID(1, 2)))).append(set.size());
        out.append(set.removeAll(List.of(new UUID(1, 2)))).append(set.size()).append(';');
        out.append(set.add(new UUID(5, 6))).append(set.equals(Set.of(new UUID(5, 6))));
        return out.toString();
    }

    public static String bulkOfValues() {
        StringBuilder out = new StringBuilder();
        out.append(bulk(new CopyOnWriteArraySet<>()));
        out.append(bulk(Collections.newSetFromMap(new HashMap<>())));
        out.append(bulk(Collections.newSetFromMap(new ConcurrentHashMap<>())));
        Set<String> strings = Collections.newSetFromMap(new HashMap<>());
        out.append(strings.addAll(List.of("a", "b", "a"))).append(strings.size());
        out.append(strings.removeAll(List.of("a"))).append(strings.size()).append(strings);
        return out.toString();
    }

    public static String subclass() {
        UuidMap map = new UuidMap();
        map.put(new UUID(1, 2), 21);
        return "" + map.total(new UUID(1, 2)) + map.get(new UUID(1, 2)) + map.containsKey(new UUID(3, 4));
    }

    static String mutated(Map<Object, Integer> m) {
        Mutable key = new Mutable(1);
        m.put(key, 1);
        key.h = 2;
        return "" + m.containsKey(key) + m.get(new Mutable(1)) + m.containsKey(new Mutable(2))
                + m.size() + ";";
    }

    public static String mutatedKeys() {
        return mutated(new ConcurrentHashMap<>())
                + mutated(new Hashtable<>())
                + mutated(new WeakHashMap<>());
    }

    static String nullCalls(Map<String, String> m) {
        m.put("a", "1");
        return thrown(() -> m.get(null))
                + thrown(() -> m.containsKey(null))
                + thrown(() -> m.getOrDefault(null, "d"))
                + thrown(() -> m.put(null, "v"))
                + thrown(() -> m.put("b", null))
                + thrown(() -> m.putIfAbsent(null, "v"))
                + thrown(() -> m.remove(null))
                + thrown(() -> m.remove("a", null))
                + thrown(() -> m.replace(null, "v"))
                + thrown(() -> m.replace("a", null))
                + thrown(() -> m.replace("a", "1", null))
                + thrown(() -> m.containsValue(null))
                + thrown(() -> m.keySet().contains(null))
                + m.size();
    }

    public static String nulls() {
        return nullCalls(new ConcurrentHashMap<>()) + nullCalls(new Hashtable<>());
    }

    public static String exceptions() {
        Object bad = new Object() {
            @Override
            public int hashCode() {
                return 3;
            }

            @Override
            public boolean equals(Object o) {
                throw new IllegalStateException("asked");
            }
        };
        Object other = new Object() {
            @Override
            public int hashCode() {
                return 3;
            }

            @Override
            public boolean equals(Object o) {
                throw new IllegalStateException("stored");
            }
        };
        ConcurrentHashMap<Object, Integer> chm = new ConcurrentHashMap<>();
        chm.put(other, 1);
        Hashtable<Object, Integer> table = new Hashtable<>();
        table.put(other, 1);
        return thrown(() -> chm.get(bad)) + thrown(() -> chm.put(bad, 2))
                + thrown(() -> table.get(bad)) + thrown(() -> table.put(bad, 2))
                + chm.size() + table.size();
    }

    /** Two stored keys of one hash: which `equals` runs first follows the bin. */
    public static String sharedHash() {
        Map<K, Integer> m = new Hashtable<>();
        m.put(new K("S", 1, 7), 1);
        m.put(new K("T", 2, 7), 2);
        return "" + m.get(new K("A", 2, 7));
    }

    public static String bigKeys() {
        Map<java.math.BigInteger, Integer> m = new ConcurrentHashMap<>();
        m.put(new java.math.BigInteger("12"), 1);
        return "" + m.get(new java.math.BigInteger("12"));
    }

    record Id(int n) {}

    public static String backingMaps() {
        StringBuilder out = new StringBuilder();
        List<Map<Id, Boolean>> maps = List.of(new HashMap<>(), new ConcurrentHashMap<>());
        for (Map<Id, Boolean> m : maps) {
            Set<Id> set = Collections.newSetFromMap(m);
            set.add(new Id(1));
            set.add(new Id(1));
            set.addAll(List.of(new Id(2), new Id(3)));
            set.remove(new Id(2));
            out.append(m.size()).append(m.containsKey(new Id(1))).append(m.get(new Id(3)));
            out.append(m.containsKey(new Id(2))).append(set.size()).append(';');
        }
        return out.toString();
    }

    static String itself(Set<Id> set) {
        set.add(new Id(1));
        set.add(new Id(2));
        StringBuilder out = new StringBuilder();
        out.append(set.addAll(set)).append(set.containsAll(set)).append(set.equals(set));
        out.append(set.retainAll(set)).append(set.size());
        out.append(set.removeAll(set)).append(set.size()).append(';');
        return out.toString();
    }

    public static String ownArgument() {
        return itself(new CopyOnWriteArraySet<>())
                + itself(Collections.newSetFromMap(new HashMap<>()))
                + itself(Collections.newSetFromMap(new ConcurrentHashMap<>()));
    }

    public static String manyKeys() {
        Map<Id, List<Integer>> grouped = new ConcurrentHashMap<>();
        Hashtable<Id, Integer> table = new Hashtable<>();
        WeakHashMap<Id, Integer> weak = new WeakHashMap<>();
        for (int i = 0; i < 100; i++) {
            grouped.computeIfAbsent(new Id(i % 7), k -> new ArrayList<>()).add(i);
            table.merge(new Id(i % 7), 1, Integer::sum);
            weak.merge(new Id(i % 7), 1, Integer::sum);
        }
        for (int i = 0; i < 7; i += 2) {
            grouped.remove(new Id(i));
            table.remove(new Id(i));
            weak.remove(new Id(i));
        }
        return grouped.size() + " " + grouped.get(new Id(1)).size() + grouped.get(new Id(2))
                + table.size() + table.get(new Id(1)) + table.get(new Id(2))
                + weak.size() + weak.get(new Id(5)) + weak.get(new Id(6));
    }

    static String nullKey() {
        Map<Id, Integer> m = new WeakHashMap<>();
        m.put(new Id(1), 1);
        return "" + m.get(null) + m.put(null, 4) + m.get(null) + m.containsKey(null)
                + m.get(new Id(1)) + m.size() + m.remove(null) + m.size();
    }

    public static String weakNullKey() {
        return nullKey();
    }

    record Big(int a, String b) {}

    static Big big(int i) {
        return new Big(i, "x" + i);
    }

    static final class Wide {
        final int h;

        Wide(int h) {
            this.h = h;
        }

        @Override
        public int hashCode() {
            return h;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Wide w && w.h == h;
        }
    }

    /** Hashes above 65535 and below zero survive the changes of other keys. */
    static String wideHashes(Map<Object, Object> m) {
        Big k = big(100);
        m.put(k, 1);
        m.put("s", 2);
        String a = "" + m.get(k) + m.containsKey(k) + m.getOrDefault(k, 9);
        Wide negative = new Wide(-77777777), high = new Wide(0x7fff1234);
        m.put(negative, "n");
        m.put(high, "p");
        m.put("t", 3);
        a += "," + m.get(negative) + m.get(new Wide(0x7fff1234)) + m.get(k);
        m.computeIfAbsent(big(200), x -> 1);
        m.computeIfAbsent(big(200), x -> 2);
        m.merge(big(300), 1, (x, y) -> 9);
        m.merge(big(300), 1, (x, y) -> 9);
        a += "," + m.get(big(200)) + m.get(big(300)) + m.size();
        a += "," + m.remove(k) + m.remove(negative) + m.size();
        for (int i = 0; i < 100; i++) m.computeIfAbsent(big(i), x -> 1);
        for (int i = 0; i < 100; i++) m.computeIfAbsent(big(i), x -> 2);
        return a + "," + m.size();
    }

    public static String wideHashKeys() {
        return wideHashes(new ConcurrentHashMap<>()) + " " + wideHashes(new Hashtable<>()) + " "
                + wideHashes(new WeakHashMap<>()) + " " + wideHashes(new Properties());
    }

    static final class Moved {
        int id;

        Moved(int id) {
            this.id = id;
        }

        @Override
        public int hashCode() {
            return id;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Moved m && m.id == id;
        }
    }

    /** A key that left and came back through a method reference has its new hash. */
    static String reinserted(Map<Object, Object> m) {
        Moved k = new Moved(1);
        m.put(k, "a");
        m.clear();
        k.id = 2;
        BiConsumer<Object, Object> put = m::put;
        put.accept(k, "b");
        String a = "" + m.get(k) + m.containsKey(k) + m.remove(k) + m.size();
        m.put(k, "c");
        m.put("s", "s");
        m.remove(k);
        k.id = 3;
        put.accept(k, "d");
        return a + m.get(k) + m.size();
    }

    public static String reinsertedKeys() {
        return reinserted(new ConcurrentHashMap<>()) + " " + reinserted(new Hashtable<>()) + " "
                + reinserted(new WeakHashMap<>());
    }

    static final class Plain {
        final int id;

        Plain(int id) {
            this.id = id;
        }

        @Override
        public int hashCode() {
            return id;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Plain p && p.id == id;
        }
    }

    record Listed(List<Integer> l) {}

    static String byReference(Map<Object, Object> m, Object k, Object other) {
        BiConsumer<Object, Object> put = m::put;
        put.accept(k, "a");
        return "" + m.get(k) + m.containsKey(k) + m.get(other) + m.containsKey(other) + m.put(k, "b")
                + m.get(k) + m.remove(k) + m.size();
    }

    public static String keysPutByReference() {
        return byReference(new ConcurrentHashMap<>(), new Plain(1), new Plain(2)) + " "
                + byReference(new Hashtable<>(), new Plain(1), new Plain(1)) + " "
                + byReference(new WeakHashMap<>(), new Listed(List.of(1)), new Listed(List.of(2))) + " "
                + byReference(new ConcurrentHashMap<>(), new Listed(List.of(1)), new Listed(List.of(1)));
    }

    enum Letter {
        A,
        B
    }

    record Lettered(Letter letter, int x) {}

    static final class Alone {
        final int id;

        Alone(int id) {
            this.id = id;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof Alone a && a.id == id;
        }
    }

    static String identityMap(Map<Object, Object> m, Object k, Object other) {
        m.put(k, "a");
        return "" + m.get(k) + m.containsKey(k) + m.get(other) + m.put(k, "b") + m.get(k) + m.remove(other)
                + m.size();
    }

    static String identitySet(Set<Object> s, Object k, Object other) {
        s.add(k);
        String a = "" + s.contains(k) + s.add(k) + s.contains(other) + s.containsAll(List.of(other))
                + s.add(other) + s.size();
        return a + s.removeAll(List.of(k)) + s.size() + s.addAll(List.of(k, other)) + s.remove(k) + s.size();
    }

    public static String identityHashedKeys() {
        Lettered a = new Lettered(Letter.A, 1), same = new Lettered(Letter.A, 1);
        Alone one = new Alone(1), two = new Alone(1);
        return identityMap(new Hashtable<>(), a, new Lettered(Letter.B, 1)) + " "
                + identityMap(new Hashtable<>(), one, two) + " "
                + identityMap(new ConcurrentHashMap<>(), a, same) + " "
                + identityMap(new WeakHashMap<>(), one, two) + " "
                + identitySet(Collections.newSetFromMap(new HashMap<>()), a, same) + " "
                + identitySet(Collections.newSetFromMap(new LinkedHashMap<>()), one, two) + " "
                + identitySet(Collections.newSetFromMap(new ConcurrentHashMap<>()), one, a) + " "
                + identitySet(Collections.newSetFromMap(new HashMap<>()), one, List.of(1));
    }

    static String valuesWithEquals(Map<Object, Object> m) {
        Plain v = new Plain(1);
        m.put(1, new Plain(2));
        m.put(2, v);
        String a = "" + m.containsValue(v) + m.containsValue(new Plain(2)) + m.containsValue(new Plain(3));
        m.put(3, new Plain(4));
        Map<Object, Object> copy = new HashMap<>(m);
        return a + m.equals(copy) + copy.equals(m) + m.containsValue(v);
    }

    public static String valuesWithTheirOwnEquals() {
        return valuesWithEquals(new ConcurrentHashMap<>()) + " " + valuesWithEquals(new Hashtable<>()) + " "
                + valuesWithEquals(new WeakHashMap<>());
    }

    /** One hash for every key: which {@code equals} runs first cannot be seen. */
    static final class Crowded {
        private final int id;

        Crowded(int id) {
            this.id = id;
        }

        @Override
        public int hashCode() {
            return 7;
        }

        @Override
        public boolean equals(Object o) {
            if (this == o) return true;
            if (o == null || getClass() != o.getClass()) return false;
            return id == ((Crowded) o).id;
        }
    }

    static String crowded(Map<Object, Object> m) {
        Crowded a = new Crowded(1), b = new Crowded(2), c = new Crowded(3);
        m.put(a, "a");
        m.put(b, "b");
        m.put(c, "c");
        String s = "" + m.get(a) + m.get(new Crowded(2)) + m.get(new Crowded(4)) + m.put(new Crowded(3), "C")
                + m.remove(new Crowded(1)) + m.size() + m.containsValue("C");
        return s + m.equals(new HashMap<>(m));
    }

    public static String crowdedBin() {
        return crowded(new ConcurrentHashMap<>()) + " " + crowded(new Hashtable<>()) + " "
                + crowded(new WeakHashMap<>());
    }

    static final class Logged extends ConcurrentHashMap<Object, Object> {
        String calls = "";

        @Override
        public Object get(Object k) {
            calls += "G;";
            return super.get(k);
        }
    }

    public static String subclassedGet() {
        Logged m = new Logged();
        m.put(big(1), 1);
        String a = "" + m.getOrDefault(big(2), 0) + m.containsKey(big(1)) + m.containsKey(big(2));
        return a + m.calls;
    }

    static String copied(Map<Object, Object> source) {
        try {
            return "" + new ConcurrentHashMap<>(source).size();
        } catch (NullPointerException e) {
            return "npe";
        }
    }

    public static String copiedNulls() {
        Map<Object, Object> nullValue = new HashMap<>();
        nullValue.put(big(1), null);
        Map<Object, Object> nullKey = new HashMap<>();
        nullKey.put(null, 1);
        return copied(nullValue) + copied(nullKey) + copied(new HashMap<>(Map.of("a", 1)));
    }

    // Re-entrant members, `null`s, views and bulk calls.

    static String take() { String s = log.toString(); log.setLength(0); return s; }
    static String ex(Throwable t) { return t.getClass().getSimpleName() + ":" + t.getMessage(); }
    static String run(Callable<Object> c) { Hook.onHash = null; Hook.onEquals = null; take(); try { Object o = c.call(); return o + "/" + take(); } catch (Throwable t) { return ex(t) + "/" + take(); } }
    static class Hook {
        static Runnable onHash, onEquals;
        final int id;
        Hook(int id) { this.id = id; }
        public int hashCode() { Runnable r = onHash; onHash = null; if (r != null) r.run(); return id; }
        public boolean equals(Object o) { Runnable r = onEquals; onEquals = null; if (r != null) r.run(); return o instanceof Hook h && h.id == id; }
        public String toString() { return "H" + id; }
    }
    static class Mut {
        int v;
        Mut(int v) { this.v = v; }
        public int hashCode() { return v; }
        public boolean equals(Object o) { return o instanceof Mut m && m.v == v; }
        public String toString() { return "M" + v; }
    }
    static class Loud {
        final int id;
        Loud(int id) { this.id = id; }
        public int hashCode() { log.append("h" + id + ";"); return id; }
        public boolean equals(Object o) { log.append("e" + id + "?" + o + ";"); return o instanceof Loud l && l.id == id; }
        public String toString() { return "L" + id; }
    }
    static class Coll {
        public int hashCode() { return "a".hashCode(); }
        public boolean equals(Object o) { log.append("eq " + o + ";"); return false; }
        public String toString() { return "C"; }
    }
    record Num(int a) {}
    static String reGet(Map<Object, Object> m) { return run(() -> { Hook k = new Hook(1); Hook.onHash = () -> m.put(k, "inner"); Object g = m.get(k); return g + " " + m.size(); }); }
    static String reClear(Map<Object, Object> m) { return run(() -> { Hook k = new Hook(1); m.put(k, "old"); Hook.onHash = () -> m.clear(); Object g = m.put(k, "new"); return g + " " + m.size() + " " + m.get(k); }); }
    static String reEq(Map<Object, Object> m) { return run(() -> { Hook k = new Hook(1); m.put(k, "old"); Hook.onEquals = () -> m.clear(); Object g = m.put(new Hook(1), "new"); return g + " " + m.size() + " " + m.get(k); }); }
    static String nul(Set<Object> s, int op, boolean seeded) { return run(() -> { if (seeded) s.add(new Num(1)); Object r = switch (op) { case 0 -> s.add(null); case 1 -> s.contains(null); default -> s.remove(null); }; return r + " " + s.size(); }); }
    static Set<Object> chmSet() { return Collections.newSetFromMap(new ConcurrentHashMap<>()); }
    static String weak(BiFunction<Map<Object, Object>, Object, Object> f) { return run(() -> { Map<Object, Object> m = new WeakHashMap<>(); Num k = new Num(1); Object r = f.apply(m, k); return r + " " + m.size() + " " + m.get(k); }); }
    static class OwnEquals { final int n; OwnEquals(int n) { this.n = n; } public boolean equals(Object o) { return o == this; } public String toString() { return "I" + n; } }
    static String desync(Object a) { return run(() -> { Set<Object> s = Collections.newSetFromMap(new HashMap<>()); s.add(a); s.add(new Num(5)); s.add(new Num(1)); boolean d = s.remove(a); boolean e = s.remove(new Num(5)); boolean f = s.add(new Num(1)); s.add(new Num(7)); return d + " " + e + " " + f + " " + s.size() + " " + s + " " + s.contains(new Num(1)) + s.contains(new Num(7)); }); }
    static Set<Object> cow(Object... o) { Set<Object> s = new CopyOnWriteArraySet<>(); for (Object x : o) s.add(x); return s; }
    static String same(Map<Object, Object> m, Object k, Runnable change) { return run(() -> { m.put(k, 1); take(); change.run(); Object g = m.get(k); boolean c = m.containsKey(k); return g + " " + c; }); }
    static String unplaced(Map<Object, Object> m, boolean change) { return run(() -> { Mut k = new Mut(1); BiFunction<Object, Object, Object> put = m::put; put.apply(k, "v"); if (change) k.v = 2; return m.get(k) + " " + m.containsKey(k); }); }
    static class Div { final int d; Div(int d) { this.d = d; } public int hashCode() { return 7; } public boolean equals(Object o) { return o instanceof Div v && 10 / v.d == 10 / d; } public String toString() { return "D" + d; } }
    static class At { final String s; At(String s) { this.s = s; } public int hashCode() { return 7; } public boolean equals(Object o) { return o instanceof At v && v.s.charAt(0) == s.charAt(0); } public String toString() { return "A" + s; } }
    static class Nul { final String s; Nul(String s) { this.s = s; } public int hashCode() { return 7; } public boolean equals(Object o) { return o instanceof Nul v && v.s.length() == s.length(); } public String toString() { return "N" + s; } }
    static Map<Object, Object> filled(Map<Object, Object> m, Object k, Object v) { m.put(k, v); return m; }
    static Map.Entry<Object, Object> e(Object k, Object v) { return new AbstractMap.SimpleEntry<>(k, v); }
    static Map<Object, Object> louds(Map<Object, Object> m) { m.put(new Loud(1), 1); m.put(new Loud(2), 2); m.put(new Loud(3), 3); take(); return m; }
    static Map<Object, Object> withNull() { Map<Object, Object> s = new LinkedHashMap<>(); s.put("a", 1); s.put(null, 2); s.put("b", 3); return s; }
    static Map<Object, Object> nullVal() { Map<Object, Object> s = new LinkedHashMap<>(); s.put("a", 1); s.put("b", null); return s; }
    static Map<Object, Object> wn() { Map<Object, Object> m = new WeakHashMap<>(); m.put(new Loud(1), null); take(); return m; }
    static String held(Map<Object, Object> m, Object k, Object eq) { return run(() -> { m.put(k, "v1"); Map.Entry<Object, Object> h = m.entrySet().iterator().next(); m.remove(eq); m.put(k, "v2"); return h.getValue() + " " + m.get(k); }); }
    static class Cf { Object x = new Object[1]; final int id; Cf(int id) { this.id = id; } public int hashCode() { return 7; } public boolean equals(Object o) { if (!(o instanceof Cf c)) return false; ((Object[]) c.x)[0] = this; return c.id == id; } public String toString() { return "F" + id + (((Object[]) x)[0] == null ? "" : "!"); } }
    static <T> Map<Object, Object> vals(T first, T second) { Map<Object, Object> m = new ConcurrentHashMap<>(); m.put("b", first); m.put("a", second); return m; }
    static class Code { final int c; Code(int c) { this.c = c; } public int hashCode() { return c % 16 / 1; } public boolean equals(Object o) { return o instanceof Code k && k.c == c; } }

    public static String reGetChm() { return reGet(new ConcurrentHashMap<>()); }
    public static String reClearChm() { return reClear(new ConcurrentHashMap<>()); }
    public static String reEqHt() { return reEq(new Hashtable<>()); }
    public static String reCompute() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); Hook k = new Hook(1); Hook.onHash = () -> m.put(k, "inner"); Object g = m.computeIfAbsent(k, x -> "made"); return g + " " + m.size(); }); }
    public static String reRemoveVal() { return run(() -> { Map<Object, Object> m = new Hashtable<>(); m.put("k", new Hook(1)); m.put(new Num(1), 1); Hook.onEquals = () -> m.clear(); boolean b = m.remove("k", new Hook(1)); return b + " " + m.size(); }); }
    public static String reSetHash() { return run(() -> { Set<Object> s = Collections.newSetFromMap(new HashMap<>()); Hook k = new Hook(1); Hook.onHash = () -> s.add(k); boolean a = s.add(k); return a + " " + s.size(); }); }
    public static String nulAddChm() { return nul(chmSet(), 0, true); }
    public static String nulHasChm() { return nul(chmSet(), 1, true); }
    public static String nulDelChm() { return nul(chmSet(), 2, true); }
    public static String wCompute() { return weak((m, k) -> m.compute(k, (a, b) -> { m.put(new Num(1), "in"); return "out"; })); }
    public static String wIfAbsent() { return weak((m, k) -> m.computeIfAbsent(k, a -> { m.put(new Num(1), "in"); return "out"; })); }
    public static String wMerge() { return weak((m, k) -> { m.put(k, "a"); return m.merge(new Num(1), "b", (a, b) -> { m.remove(new Num(1)); m.put(new Num(1), "in"); return "out"; }); }); }
    public static String wDrop() { return weak((m, k) -> m.compute(k, (a, b) -> { m.put(new Num(1), "in"); return null; })); }
    public static String wDropP() { return weak((m, k) -> { m.put(k, "a"); return m.computeIfPresent(k, (a, b) -> { m.remove(k); m.put(new Num(1), "in"); return null; }); }); }
    public static String wPresentGone() { return weak((m, k) -> { m.put(k, "a"); return m.computeIfPresent(new Num(1), (a, b) -> { m.remove(k); return "out"; }); }); }
    public static String desyncId() { return desync(new OwnEquals(9)); }
    public static String desyncEnd() { return run(() -> { Set<Object> s = Collections.newSetFromMap(new HashMap<>()); OwnEquals a = new OwnEquals(3); s.add(new Num(5)); s.add(a); s.add(new Num(1)); s.remove(a); s.add(new Num(3)); s.remove(new Num(1)); return s.size() + " " + s; }); }
    public static String desyncMap() { return run(() -> { Map<Object, Boolean> m = new HashMap<>(); Set<Object> s = Collections.newSetFromMap(m); OwnEquals a = new OwnEquals(3); s.add(a); m.put(new Num(5), true); s.add(new Num(1)); s.remove(a); return m.size() + " " + m.keySet(); }); }
    public static String cowNull2() { return run(() -> cow(new Num(1), null).equals(cow(null, new Num(1)))); }
    public static String cowSame() { return run(() -> { Loud a = new Loud(1); Set<Object> s = cow(a); Set<Object> o = new LinkedHashSet<>(List.of(a)); take(); return s.equals(o); }); }
    public static String cowSizeLess() { return run(() -> { Set<Object> s = cow(new Loud(1), new Loud(2)); Set<Object> o = cow(new Loud(3)); take(); return s.equals(o); }); }
    public static String cowSizeMore() { return run(() -> { Set<Object> s = cow(new Loud(1)); Set<Object> o = cow(new Loud(1), new Loud(2)); take(); return s.equals(o); }); }
    public static String cowAddOk() { return run(() -> { Set<Object> s = new CopyOnWriteArraySet<>(List.of(new Num(1))); boolean a = s.addAll(List.of(new Num(1), new Num(2), new Num(2))); return a + " " + s; }); }
    public static String cowEqOk() { return run(() -> { Set<Object> s = new CopyOnWriteArraySet<>(List.of(new Num(1), new Num(2))); return s.equals(Set.of(new Num(2), new Num(1))) + " " + s.equals(Set.of(new Num(1))) + " " + s.equals(Set.of(new Num(1), new Num(2), new Num(3))); }); }
    public static String qCowThrow() { return run(() -> { Set<Object> s = new CopyOnWriteArraySet<>(List.of(new Div(5))); try { s.addAll(List.of(new At("x"), new Div(0))); } catch (ArithmeticException x) { return "ae " + s.size(); } return s.size(); }); }
    public static String entryChm() { Mut x = new Mut(1); return same(new ConcurrentHashMap<>(), Map.entry(x, "v"), () -> x.v = 2); }
    public static String entryHt() { Mut x = new Mut(1); return same(new Hashtable<>(), Map.entry(x, "v"), () -> x.v = 2); }
    public static String entryLoud() { Object e = Map.entry(new Loud(1), "v"); return same(new ConcurrentHashMap<>(), e, () -> {}); }
    public static String collideHt() { return run(() -> { Map<Object, Object> m = new Hashtable<>(); m.put("a", 1); m.put(new Coll(), 2); take(); return m.get("a") + " " + m.containsKey("a"); }); }
    public static String entryLoudHt() { Object e = Map.entry(new Loud(1), "v"); return same(new Hashtable<>(), e, () -> {}); }
    public static String simpleChm() { Mut x = new Mut(1); return same(new ConcurrentHashMap<>(), new AbstractMap.SimpleEntry<>(x, "v"), () -> x.v = 2); }
    public static String unChm() { return unplaced(new ConcurrentHashMap<>(), true); }
    public static String unList() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); BiFunction<Object, Object, Object> put = m::put; List<Object> k = new ArrayList<>(); put.apply(k, "v"); k.add(1); return m.get(k); }); }
    public static String unRecord() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); BiFunction<Object, Object, Object> put = m::put; Num k = new Num(1); put.apply(k, "v"); return m.get(k) + " " + m.get(new Num(1)); }); }
    public static String unUuid() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); BiFunction<Object, Object, Object> put = m::put; UUID k = new UUID(1, 2); put.apply(k, "v"); return m.get(k) + " " + m.get(new UUID(1, 2)); }); }
    public static String vEntryNullKeyHt() { return run(() -> filled(new Hashtable<>(), "a", 1).entrySet().contains(e(null, 1))); }
    public static String vAllShortHt() { return run(() -> filled(new Hashtable<>(), "a", 1).keySet().containsAll(Arrays.asList("zz", null))); }
    public static String vEntryUuidChm() { return run(() -> filled(new ConcurrentHashMap<>(), new UUID(1, 2), "v").entrySet().contains(e(new UUID(1, 2), "v"))); }
    public static String vEntryRec() { return run(() -> filled(new ConcurrentHashMap<>(), new Num(1), "v").entrySet().contains(e(new Num(1), "v"))); }
    public static String vEntryNullValHt() { return run(() -> { Loud a = new Loud(1); Map<Object, Object> m = filled(new Hashtable<>(), "k", a); m.put(new Num(1), 1); take(); return m.entrySet().contains(e("k", null)); }); }
    public static String sDivValues() { return run(() -> vals(new Div(0), new Div(5)).containsValue(new Div(5))); }
    public static String sAtValues() { return run(() -> vals(new At(""), new At("q")).containsValue(new At("q"))); }
    public static String sCastValues() { return run(() -> { Cf a = new Cf(1), b = new Cf(2); Map<Object, Object> m = vals(a, b); boolean f = m.containsValue(new Cf(2)); return f + " " + a + b; }); }
    public static String sNulValues() { return run(() -> vals(new Nul(null), new Nul("q")).containsValue(new Nul("q"))); }
    public static String sModConst() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); m.put(new Code(1), 1); m.put(new Code(17), 17); return m.get(new Code(17)) + " " + m.get(new Code(1)) + " " + m.containsValue(17); }); }
    public static String bPutHt() { return run(() -> { Map<Object, Object> s = louds(new Hashtable<>()); new ConcurrentHashMap<>().putAll(s); return 0; }); }
    public static String nCopyHt() { return run(() -> new Hashtable<>(withNull()).size()); }
    public static String nPutHt() { return run(() -> { Map<Object, Object> t = new Hashtable<>(); try { t.putAll(withNull()); } catch (NullPointerException x) { return "NPE " + t.size(); } return t.size(); }); }
    public static String nPutChm() { return run(() -> { Map<Object, Object> t = new ConcurrentHashMap<>(); try { t.putAll(withNull()); } catch (NullPointerException x) { return "NPE " + t.size(); } return t.size(); }); }
    public static String nPutHtV() { return run(() -> { Map<Object, Object> t = new Hashtable<>(); try { t.putAll(nullVal()); } catch (NullPointerException x) { return "NPE " + t.size(); } return t.size(); }); }
    public static String qEqSizeSet() { return run(() -> { Set<Object> s = Collections.newSetFromMap(new ConcurrentHashMap<>()); s.add(new Loud(1)); s.add(new Loud(2)); Set<Object> o = Set.of(new Num(1)); take(); return s.equals(o); }); }
    public static String qEmptyRemove() { return run(() -> { Set<Object> s = Collections.newSetFromMap(new ConcurrentHashMap<>()); Set<Object> big = new LinkedHashSet<>(); big.add(new Loud(1)); big.add(new Loud(2)); take(); return s.removeAll(big); }); }
    public static String lRemNull() { return run(() -> { Map<Object, Object> m = new ConcurrentHashMap<>(); m.put(new Loud(1), 1); take(); return m.remove(new Loud(1), null) + " " + m.size(); }); }
    public static String lHtValue() { return run(() -> { Map<Object, Object> m = new Hashtable<>(); m.put("k", new Loud(1)); take(); return m.containsValue("x") + " " + ((Hashtable<Object, Object>) m).contains("y"); }); }
    public static String lHtRemove() { return run(() -> { Map<Object, Object> m = new Hashtable<>(); m.put("k", new Loud(1)); take(); return m.remove("k", "x") + " " + m.replace("k", "x", "y") + " " + m.size(); }); }
    public static String lHtValueRec() { return run(() -> { Object yes = new Object() { public boolean equals(Object o) { return "x".equals(o); } public int hashCode() { return 0; } }; Map<Object, Object> m = new Hashtable<>(); m.put("k", yes); return m.containsValue("x") + " " + m.remove("k", "x") + " " + m.size(); }); }
    public static String wReplace() { return run(() -> wn().replace(new Loud(1), "v")); }
    public static String wRemove() { return run(() -> wn().remove(new Loud(1), null)); }
    public static String wCompNull() { return run(() -> wn().compute(new Loud(1), (a, b) -> null)); }
    public static String wEquals() { return run(() -> { Map<Object, Object> m = wn(); Map<Object, Object> o = new WeakHashMap<>(); o.put(new Loud(1), null); take(); return m.equals(o); }); }
    public static String weakNullPlain() { return run(() -> { Map<Object, Object> m = new WeakHashMap<>(); m.put(new Num(1), null); Object a = m.compute(new Num(1), (k, v) -> null); int n = m.size(); m.put(new Num(1), null); m.merge(new Num(1), "v", (x, y) -> y); return a + " " + n + " " + m; }); }
    public static String hHt() { return held(new Hashtable<>(), new Num(1), new Num(1)); }
    public static String hWeak() { return held(new WeakHashMap<>(), new Num(1), new Num(1)); }
    public static String hHtUuid() { return held(new Hashtable<>(), new UUID(1, 2), new UUID(1, 2)); }
    public static String hChm() { return held(new ConcurrentHashMap<>(), new Num(1), new Num(1)); }
    record NF(int id, String cache) { public int hashCode() { return id; } public boolean equals(Object o) { return o instanceof NF n && n.id == id; } }
    record TN(String a) { public int hashCode() { return a != null ? a.hashCode() : 0; } public boolean equals(Object o) { return o instanceof TN t && (a == null ? t.a == null : a.equals(t.a)); } }
    record NH(int id, String s) { public int hashCode() { return Objects.hash(id, s); } public boolean equals(Object o) { return o instanceof NH n && n.id == id && Objects.equals(s, n.s); } }
    public static String nfPut() { return run(() -> { var m = new Hashtable<Object,Object>(); var t = new HashMap<Object,Object>(); t.put(new NF(1, null), "a"); t.put(new NF(2, null), "b"); var h = new ConcurrentHashMap<Object,Object>(); h.putAll(t); return h.size() + " " + h.get(new NF(2, null)); }); }
    public static String nfEq() { return run(() -> { var a = new Hashtable<Object,Object>(); var b = new Hashtable<Object,Object>(); a.put(new NF(1, null), 1); b.put(new NF(1, null), 1); return a.equals(b); }); }
    public static String nfTern() { return run(() -> { var h = new ConcurrentHashMap<Object,Object>(); var l = new ArrayList<Object>(); l.add(new TN(null)); l.add(new TN("x")); var s = ConcurrentHashMap.newKeySet(); s.addAll(l); return s.size(); }); }
    public static String nfHash() { return run(() -> { var h = new ConcurrentHashMap<Object,Object>(); var t = new HashMap<Object,Object>(); t.put(new NH(1, null), "a"); t.put(new NH(2, null), "b"); h.putAll(t); return h.size() + " " + h.containsKey(new NH(1, null)); }); }
    public static String wDirectNew() { return run(() -> { var c = new Hashtable<Object,Object>(); c.put(new Loud(1), 1); c.put(new Loud(2), 2); take(); var t = new ConcurrentHashMap<Object,Object>(c); return t.size(); }); }
    public static String wUmPut() { return run(() -> { var c = new Hashtable<Object,Object>(); c.put(new Loud(1), 1); c.put(new Loud(2), 2); take(); var t = new Hashtable<Object,Object>(); t.putAll(Collections.unmodifiableMap(c)); return t.size(); }); }
    public static String mrGet() { return run(() -> { var h = new Hashtable<Object,Object>(); h.put(Map.entry(new Loud(1), "x"), "v"); take(); Function<Object,Object> g = h::get; return g.apply(Map.entry(new Loud(1), "x")); }); }
    public static String mrHas() { return run(() -> { var h = new Hashtable<Object,Object>(); h.put("a", new Loud(1)); take(); Predicate<Object> p = h::containsValue; return p.test(new Loud(1)); }); }
    public static String mrPutAll() { return run(() -> { var t = new Hashtable<Object,Object>(); var s = new HashMap<Object,Object>(); s.put("a", null); Consumer<Map<Object,Object>> c = t::putAll; try { c.accept(s); } catch (NullPointerException e) { return "NPE " + t; } return t; }); }
    public static String mrNew() { return run(() -> { var s = new HashMap<Object,Object>(); s.put(null, 2); Function<Map<Object,Object>,Object> f = Hashtable::new; try { return f.apply(s); } catch (NullPointerException e) { return "NPE"; } }); }
    public static String mrPut() { return run(() -> { var t = new ConcurrentHashMap<Object,Object>(); BiFunction<Object,Object,Object> f = t::put; f.apply(new R(1, "x"), "a"); return f.apply(new R(1, "x"), "b") + " " + t.get(new R(1, "x")); }); }
    public static String ksNull() { return run(() -> { var m = new ConcurrentHashMap<Object,Object>(); m.put(new R(1, "x"), 1); return m.keySet().containsAll(Arrays.asList(new R(1, "x"), null)); }); }
    public static String immMut() { return run(() -> { var m = new ConcurrentHashMap<Object,Object>(); var x = new Mut(1); var k = new AbstractMap.SimpleImmutableEntry<>(x, "v"); m.put(k, "v"); x.v = 2; return m.get(k) + " " + m.containsKey(k); }); }
    public static String repPlain() { return run(() -> { var m = new Hashtable<Object,Object>(); m.put("k", "v"); return m.replace("k", "v", "w") + " " + m.remove("k", "w") + " " + m.remove("k", "w"); }); }
    public static String repLoud() { return run(() -> { var m = new Hashtable<Object,Object>(); m.put("k", new Loud(1)); take(); return m.replace("k", new Loud(1), "w") + " " + m.get("k"); }); }
    public static String weakHeld() { return run(() -> { var m = new WeakHashMap<Object,Object>(); m.put("a", "v"); var e = m.entrySet().iterator().next(); m.remove("z"); m.remove("a"); m.put("a", "w"); return e.getValue() + " " + m.get("a"); }); }
    static final class NoNull { final int n; NoNull(int n) { this.n = n; } public int hashCode() { return 1; } public boolean equals(Object o) { if (getClass() != o.getClass()) return false; return n == ((NoNull) o).n; } }
    static final class Casts { final int n; Casts(int n) { this.n = n; } public int hashCode() { return 1; } public boolean equals(Object o) { return n == ((Casts) o).n; } }
    static final class Throws { public int hashCode() { return 1; } public boolean equals(Object o) { throw new IllegalStateException("eq"); } }
    static Map<Object, Object> with(Map<Object, Object> m, Object k, Object v) { m.put(k, v); return m; }
    static Set<Object> setWith(Map<Object, Boolean> m, Object k) { Set<Object> s = Collections.newSetFromMap(m); s.add(k); return s; }
    static Object told(Supplier<Object> s) { try { return s.get(); } catch (RuntimeException e) { return e.getClass().getSimpleName(); } }
    public static String eqHtMissing() { return "" + told(() -> with(new Hashtable<>(), "a", new NoNull(1)).equals(with(new Hashtable<>(), "b", new NoNull(1)))); }
    public static String eqHtClass() { return "" + told(() -> with(new Hashtable<>(), "a", new Casts(1)).equals(with(new Hashtable<>(), "a", new NoNull(1)))); }
    public static String eqHtTree() { return "" + told(() -> with(new Hashtable<>(), "a", 1).equals(with(new TreeMap<>(), 7, 1))); }
    public static String eqHtKey() { return "" + told(() -> with(new Hashtable<>(), new NoNull(1), 1).equals(with(new Hashtable<>(), new Casts(1), 1))); }
    public static String eqHtThrows() { return "" + told(() -> with(new Hashtable<>(), "a", new Throws()).equals(with(new Hashtable<>(), "a", new Throws()))); }
    public static String eqHtSame() { return "" + told(() -> with(new Hashtable<>(), "a", new NoNull(1)).equals(with(new Hashtable<>(), "a", new NoNull(1)))); }
    public static String eqHtSet() { return "" + told(() -> setWith(new Hashtable<>(), new Casts(1)).equals(setWith(new Hashtable<>(), new NoNull(1)))); }
    public static String eqHtSetRef() { return "" + told(() -> { Predicate<Object> p = setWith(new Hashtable<>(), new Casts(1))::equals; return p.test(setWith(new Hashtable<>(), new NoNull(1))); }); }
    public static String eqHtSetBack() { return "" + told(() -> { Predicate<Object> p = setWith(new Hashtable<>(), new NoNull(1))::equals; return p.test(setWith(new Hashtable<>(), new Casts(1))); }); }
    public static String eqHtSetThrows() { return "" + told(() -> { Predicate<Object> p = setWith(new Hashtable<>(), new Throws())::equals; return p.test(setWith(new Hashtable<>(), new Throws())); }); }
    public static String eqWkMissing() { return "" + told(() -> with(new WeakHashMap<>(), "a", new NoNull(1)).equals(with(new WeakHashMap<>(), "b", new NoNull(1)))); }
    public static String eqWkClass() { return "" + told(() -> with(new WeakHashMap<>(), "a", new Casts(1)).equals(with(new WeakHashMap<>(), "a", new NoNull(1)))); }
    public static String eqWkTree() { return "" + told(() -> with(new WeakHashMap<>(), "a", 1).equals(with(new TreeMap<>(), 7, 1))); }
    public static String eqWkKey() { return "" + told(() -> with(new WeakHashMap<>(), new NoNull(1), 1).equals(with(new WeakHashMap<>(), new Casts(1), 1))); }
    public static String eqWkThrows() { return "" + told(() -> with(new WeakHashMap<>(), "a", new Throws()).equals(with(new WeakHashMap<>(), "a", new Throws()))); }
    public static String eqWkSame() { return "" + told(() -> with(new WeakHashMap<>(), "a", new NoNull(1)).equals(with(new WeakHashMap<>(), "a", new NoNull(1)))); }
    public static String eqWkSet() { return "" + told(() -> setWith(new WeakHashMap<>(), new Casts(1)).equals(setWith(new WeakHashMap<>(), new NoNull(1)))); }
    public static String eqWkSetRef() { return "" + told(() -> { Predicate<Object> p = setWith(new WeakHashMap<>(), new Casts(1))::equals; return p.test(setWith(new WeakHashMap<>(), new NoNull(1))); }); }
    public static String eqWkSetBack() { return "" + told(() -> { Predicate<Object> p = setWith(new WeakHashMap<>(), new NoNull(1))::equals; return p.test(setWith(new WeakHashMap<>(), new Casts(1))); }); }
    public static String eqWkSetThrows() { return "" + told(() -> { Predicate<Object> p = setWith(new WeakHashMap<>(), new Throws())::equals; return p.test(setWith(new WeakHashMap<>(), new Throws())); }); }
    public static String eqChmMissing() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", new NoNull(1)).equals(with(new ConcurrentHashMap<>(), "b", new NoNull(1)))); }
    public static String eqChmClass() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", new Casts(1)).equals(with(new ConcurrentHashMap<>(), "a", new NoNull(1)))); }
    public static String eqChmTree() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", 1).equals(with(new TreeMap<>(), 7, 1))); }
    public static String eqChmKey() { return "" + told(() -> with(new ConcurrentHashMap<>(), new NoNull(1), 1).equals(with(new ConcurrentHashMap<>(), new Casts(1), 1))); }
    public static String eqChmThrows() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", new Throws()).equals(with(new ConcurrentHashMap<>(), "a", new Throws()))); }
    public static String eqChmSame() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", new NoNull(1)).equals(with(new ConcurrentHashMap<>(), "a", new NoNull(1)))); }
    public static String eqChmSet() { return "" + told(() -> setWith(new ConcurrentHashMap<>(), new Casts(1)).equals(setWith(new ConcurrentHashMap<>(), new NoNull(1)))); }
    public static String eqChmSetRef() { return "" + told(() -> { Predicate<Object> p = setWith(new ConcurrentHashMap<>(), new Casts(1))::equals; return p.test(setWith(new ConcurrentHashMap<>(), new NoNull(1))); }); }
    public static String eqChmSetBack() { return "" + told(() -> { Predicate<Object> p = setWith(new ConcurrentHashMap<>(), new NoNull(1))::equals; return p.test(setWith(new ConcurrentHashMap<>(), new Casts(1))); }); }
    public static String eqChmSetThrows() { return "" + told(() -> { Predicate<Object> p = setWith(new ConcurrentHashMap<>(), new Throws())::equals; return p.test(setWith(new ConcurrentHashMap<>(), new Throws())); }); }
    public static String eqHmMissing() { return "" + told(() -> with(new HashMap<>(), "a", new NoNull(1)).equals(with(new HashMap<>(), "b", new NoNull(1)))); }
    public static String eqHmClass() { return "" + told(() -> with(new HashMap<>(), "a", new Casts(1)).equals(with(new HashMap<>(), "a", new NoNull(1)))); }
    public static String eqHmTree() { return "" + told(() -> with(new HashMap<>(), "a", 1).equals(with(new TreeMap<>(), 7, 1))); }
    public static String eqHmKey() { return "" + told(() -> with(new HashMap<>(), new NoNull(1), 1).equals(with(new HashMap<>(), new Casts(1), 1))); }
    public static String eqHmThrows() { return "" + told(() -> with(new HashMap<>(), "a", new Throws()).equals(with(new HashMap<>(), "a", new Throws()))); }
    public static String eqHmSame() { return "" + told(() -> with(new HashMap<>(), "a", new NoNull(1)).equals(with(new HashMap<>(), "a", new NoNull(1)))); }
    public static String eqHmSet() { return "" + told(() -> setWith(new HashMap<>(), new Casts(1)).equals(setWith(new HashMap<>(), new NoNull(1)))); }
    public static String eqHmSetRef() { return "" + told(() -> { Predicate<Object> p = setWith(new HashMap<>(), new Casts(1))::equals; return p.test(setWith(new HashMap<>(), new NoNull(1))); }); }
    public static String eqHmSetBack() { return "" + told(() -> { Predicate<Object> p = setWith(new HashMap<>(), new NoNull(1))::equals; return p.test(setWith(new HashMap<>(), new Casts(1))); }); }
    public static String eqHmSetThrows() { return "" + told(() -> { Predicate<Object> p = setWith(new HashMap<>(), new Throws())::equals; return p.test(setWith(new HashMap<>(), new Throws())); }); }
    public static String eqWkNullImm() { return "" + told(() -> with(new WeakHashMap<>(), null, 1).equals(Map.of("a", 1))); }
    public static String eqHmNullImm() { return "" + told(() -> with(new HashMap<>(), null, 1).equals(Map.of("a", 1))); }
    static final class Bad { final int n; Bad(int n) { this.n = n; } public int hashCode() { return n; } public boolean equals(Object o) { return ((Bad) o).n == n; } }
    static final class Good { public int hashCode() { return 1; } }
    static Map<Object, Object> fold(Object k, Object v) { Map<Object, Object> m = new TreeMap<>((a, b) -> ("" + a).compareToIgnoreCase("" + b)); m.put(k, v); return m; }
    public static String eqHtLookup() { return "" + told(() -> with(new Hashtable<>(), new Bad(1), 1).equals(with(new HashMap<>(), new Good(), 1))); }
    public static String eqHtLookupBack() { return "" + told(() -> with(new Hashtable<>(), new Good(), 1).equals(with(new HashMap<>(), new Bad(1), 1))); }
    public static String eqHtKeySet() { return "" + told(() -> { Predicate<Object> p = with(new Hashtable<>(), new Bad(1), 1).keySet()::equals; return p.test(with(new Hashtable<>(), new Good(), 1).keySet()); }); }
    public static String eqHtKeySetBack() { return "" + told(() -> { Predicate<Object> p = with(new Hashtable<>(), new Good(), 1).keySet()::equals; return p.test(with(new Hashtable<>(), new Bad(1), 1).keySet()); }); }
    public static String eqHtTreeSame() { return "" + told(() -> with(new Hashtable<>(), "a", 1).equals(with(new TreeMap<>(), "a", 1))); }
    public static String eqHtTreeInts() { return "" + told(() -> with(new Hashtable<>(), 1, 1).equals(with(new TreeMap<>(), 2, 1))); }
    public static String eqWkLookup() { return "" + told(() -> with(new WeakHashMap<>(), new Bad(1), 1).equals(with(new HashMap<>(), new Good(), 1))); }
    public static String eqWkLookupBack() { return "" + told(() -> with(new WeakHashMap<>(), new Good(), 1).equals(with(new HashMap<>(), new Bad(1), 1))); }
    public static String eqWkKeySet() { return "" + told(() -> { Predicate<Object> p = with(new WeakHashMap<>(), new Bad(1), 1).keySet()::equals; return p.test(with(new WeakHashMap<>(), new Good(), 1).keySet()); }); }
    public static String eqWkKeySetBack() { return "" + told(() -> { Predicate<Object> p = with(new WeakHashMap<>(), new Good(), 1).keySet()::equals; return p.test(with(new WeakHashMap<>(), new Bad(1), 1).keySet()); }); }
    public static String eqWkTreeSame() { return "" + told(() -> with(new WeakHashMap<>(), "a", 1).equals(with(new TreeMap<>(), "a", 1))); }
    public static String eqWkTreeInts() { return "" + told(() -> with(new WeakHashMap<>(), 1, 1).equals(with(new TreeMap<>(), 2, 1))); }
    public static String eqChmLookup() { return "" + told(() -> with(new ConcurrentHashMap<>(), new Bad(1), 1).equals(with(new HashMap<>(), new Good(), 1))); }
    public static String eqChmLookupBack() { return "" + told(() -> with(new ConcurrentHashMap<>(), new Good(), 1).equals(with(new HashMap<>(), new Bad(1), 1))); }
    public static String eqChmKeySet() { return "" + told(() -> { Predicate<Object> p = with(new ConcurrentHashMap<>(), new Bad(1), 1).keySet()::equals; return p.test(with(new ConcurrentHashMap<>(), new Good(), 1).keySet()); }); }
    public static String eqChmKeySetBack() { return "" + told(() -> { Predicate<Object> p = with(new ConcurrentHashMap<>(), new Good(), 1).keySet()::equals; return p.test(with(new ConcurrentHashMap<>(), new Bad(1), 1).keySet()); }); }
    public static String eqChmTreeSame() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", 1).equals(with(new TreeMap<>(), "a", 1))); }
    public static String eqChmTreeInts() { return "" + told(() -> with(new ConcurrentHashMap<>(), 1, 1).equals(with(new TreeMap<>(), 2, 1))); }
    public static String eqChmFold() { return "" + told(() -> with(new ConcurrentHashMap<>(), "a", 1).equals(fold("A", 1))); }
    public static String eqHmLookup() { return "" + told(() -> with(new HashMap<>(), new Bad(1), 1).equals(with(new HashMap<>(), new Good(), 1))); }
    public static String eqHmLookupBack() { return "" + told(() -> with(new HashMap<>(), new Good(), 1).equals(with(new HashMap<>(), new Bad(1), 1))); }
    public static String eqHmKeySet() { return "" + told(() -> { Predicate<Object> p = with(new HashMap<>(), new Bad(1), 1).keySet()::equals; return p.test(with(new HashMap<>(), new Good(), 1).keySet()); }); }
    public static String eqHmKeySetBack() { return "" + told(() -> { Predicate<Object> p = with(new HashMap<>(), new Good(), 1).keySet()::equals; return p.test(with(new HashMap<>(), new Bad(1), 1).keySet()); }); }
    public static String eqHmTreeSame() { return "" + told(() -> with(new HashMap<>(), "a", 1).equals(with(new TreeMap<>(), "a", 1))); }
    public static String eqHmTreeInts() { return "" + told(() -> with(new HashMap<>(), 1, 1).equals(with(new TreeMap<>(), 2, 1))); }
}
