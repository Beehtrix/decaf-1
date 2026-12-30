package demo;

import java.util.*;
import java.util.concurrent.*;
import java.util.function.Function;

/** Each row lets a class omitted from the jar change a collection, then constructs from it. */
public class Uncertain {
    static int puts;

    static class Id extends IdentityHashMap<String, String> {
        Id() {}

        Id(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            puts++;
            return super.put(key, value);
        }
    }

    static class Tree extends TreeMap<String, String> {
        Tree(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            puts++;
            return super.put(key, value);
        }
    }

    static class Items extends ArrayList<String> {
        Items(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String value) {
            puts++;
            return super.add(value);
        }
    }

    interface Body {
        Object run() throws Exception;
    }

    static String row(Body body) {
        try {
            return String.valueOf(body.run());
        } catch (Throwable thrown) {
            return thrown.getClass().getSimpleName();
        }
    }

    static List<String> emptied(String... items) {
        List<String> list = new ArrayList<>(Arrays.asList(items));
        lib.Init.clear(list);
        return list;
    }

    static Map<String, String> filled() {
        Map<String, String> map = new HashMap<>();
        lib.Init.put(map);
        return map;
    }

    public static String linkedQueueOfClearedNull() {
        return row(() -> new LinkedBlockingQueue<>(emptied((String) null)).size());
    }

    public static String arrayQueueOfClearedTwo() {
        return row(() -> new ArrayBlockingQueue<>(1, false, emptied("a", "b")).size());
    }

    public static String arrayDequeOfClearedNull() {
        return row(() -> new ArrayDeque<>(emptied((String) null)).size());
    }

    public static String concurrentMapOfClearedNull() {
        return row(() -> {
            Map<String, String> map = new HashMap<>();
            map.put("k", null);
            lib.Init.clearMap(map);
            return new ConcurrentHashMap<>(map).size();
        });
    }

    public static String identityCopyOfFilled() {
        return row(() -> {
            new Id(filled());
            return puts;
        });
    }

    public static String identityRefOfFilled() {
        return row(() -> {
            Function<Map<String, String>, Id> make = Id::new;
            make.apply(filled());
            return puts;
        });
    }

    public static String identityPutAllOfFilled() {
        return row(() -> {
            new Id().putAll(filled());
            return puts;
        });
    }

    public static String treeCopyOfFilled() {
        return row(() -> {
            new Tree(filled());
            return puts;
        });
    }

    public static String listCopyOfCleared() {
        return row(() -> {
            new Items(emptied("a"));
            return puts;
        });
    }

    public static String errorDetailCleared() {
        return row(() -> new AssertionError(emptied("a")).getMessage());
    }

    static class Queue extends LinkedBlockingQueue<String> {
        Queue(Collection<String> source) {
            super(source);
        }
    }

    public static String linkedQueueOfViewOfCleared() {
        return row(() -> new LinkedBlockingQueue<>(
                Collections.unmodifiableList(emptied((String) null))).size());
    }

    public static String superQueueOfViewOfCleared() {
        return row(() -> new Queue(
                Collections.unmodifiableList(emptied((String) null))).size());
    }

    public static String arrayQueueOfViewOfCleared() {
        return row(() -> new ArrayBlockingQueue<>(
                1, false, Collections.unmodifiableList(emptied("a", "b"))).size());
    }

    public static String concurrentMapOfViewOfCleared() {
        return row(() -> {
            Map<String, String> map = new HashMap<>();
            map.put("k", null);
            lib.Init.clearMap(map);
            return new ConcurrentHashMap<>(Collections.unmodifiableMap(map)).size();
        });
    }

    public static String identityCopyOfViewOfFilled() {
        return row(() -> {
            new Id(Collections.unmodifiableMap(filled()));
            return puts;
        });
    }

    public static String identityRefOfViewOfFilled() {
        return row(() -> {
            Function<Map<String, String>, Id> make = Id::new;
            make.apply(Collections.unmodifiableMap(filled()));
            return puts;
        });
    }
}
