package demo;

import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;

/** The bounded and concurrent queues, one row per method without arguments. */
public class Probe {
    record R(int id) {}

    /** Equal by `id`, and says which side `equals` ran on. */
    static final class Side {
        static final StringBuilder LOG = new StringBuilder();
        final String name;
        final int id;
        Side(String name, int id) { this.name = name; this.id = id; }
        @Override public boolean equals(Object other) {
            LOG.append(name).append('.').append(((Side) other).name).append(' ');
            return ((Side) other).id == id;
        }
        @Override public int hashCode() { return id; }
        @Override public String toString() { return name; }
    }

    /** Keeps the newest elements: `add` drops the head of a full queue. */
    static class Newest<E> extends ArrayBlockingQueue<E> {
        Newest(int size) { super(size); }
        @Override public boolean add(E e) {
            while (remainingCapacity() == 0) poll();
            return super.add(e);
        }
    }

    static class Doubling extends LinkedBlockingDeque<String> {
        @Override public boolean offerLast(String e) { return super.offerLast(e + e); }
    }

    interface Call { Object run() throws Exception; }

    static String of(Call call) {
        try {
            return String.valueOf(call.run());
        } catch (Throwable t) {
            return t.getClass().getName() + ": " + t.getMessage();
        }
    }

    static BlockingQueue<Object> array(int n) { return new ArrayBlockingQueue<>(n); }
    static BlockingQueue<Object> linked(int n) { return new LinkedBlockingQueue<>(n); }
    static BlockingDeque<Object> deque(int n) { return new LinkedBlockingDeque<>(n); }

    static List<BlockingQueue<Object>> bounded(int n) { return List.of(array(n), linked(n), deque(n)); }

    /** The queues whose iterators see later changes, with room for every row. */
    static final List<Supplier<Queue<Object>>> WEAK = List.of(() -> array(200), LinkedBlockingQueue::new,
        LinkedBlockingDeque::new, ConcurrentLinkedQueue::new, ConcurrentLinkedDeque::new);

    static final List<Supplier<Queue<Object>>> ALL = new ArrayList<>(WEAK);

    static { ALL.add(PriorityBlockingQueue::new); }

    static List<Queue<Object>> every() {
        return List.of(array(9), linked(9), deque(9), new ConcurrentLinkedQueue<>(), new ConcurrentLinkedDeque<>());
    }

    public static String capacities() {
        StringBuilder out = new StringBuilder();
        for (int n : new int[] {1, 0, -1}) {
            out.append(of(() -> array(n))).append(of(() -> linked(n))).append(of(() -> deque(n))).append(' ');
        }
        return out.toString();
    }

    public static String room() {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(3)) {
            out.append(q.remainingCapacity());
            q.add("a");
            q.offer("b");
            out.append(q.remainingCapacity()).append(q.size());
            q.poll();
            out.append(q.remainingCapacity()).append(q).append(' ');
        }
        return out.append(new LinkedBlockingQueue<>().remainingCapacity())
            .append(new LinkedBlockingDeque<>(List.of("a")).remainingCapacity()).toString();
    }

    public static String fullQueues() {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(1)) {
            q.add("a");
            out.append(of(() -> q.add("b"))).append(' ').append(of(() -> q.offer("b"))).append(' ')
                .append(of(() -> q.offer("b", 0, TimeUnit.SECONDS))).append(' ')
                .append(of(() -> q.addAll(List.of("b", "c")))).append(q).append('|');
        }
        return out.toString();
    }

    public static String fullDeque() {
        BlockingDeque<Object> q = deque(1);
        q.addFirst("a");
        return of(() -> { q.addFirst("b"); return 1; }) + of(() -> { q.addLast("b"); return 1; })
            + of(() -> { q.push("b"); return 1; }) + of(() -> q.offerFirst("b")) + of(() -> q.offerLast("b"))
            + of(() -> q.offerFirst("b", -1, TimeUnit.DAYS)) + q;
    }

    public static String nulls() {
        StringBuilder out = new StringBuilder();
        for (Queue<Object> q : every()) {
            q.add("a");
            out.append(of(() -> q.add(null))).append(of(() -> q.offer(null))).append(of(() -> q.contains(null)))
                .append(of(() -> q.remove(null))).append(of(() -> q.addAll(null))).append(of(() -> q.removeAll(null)))
                .append(of(() -> q.retainAll(null))).append(of(() -> q.containsAll(null)))
                .append(of(() -> q.removeIf(null))).append(of(() -> q.addAll(q)))
                .append(of(() -> q.addAll(Arrays.asList("b", null, "c")))).append(q).append('|');
        }
        return out.toString();
    }

    public static String nullUnits() {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(1)) {
            out.append(of(() -> q.offer("a", 1, null))).append(of(() -> q.offer(null, 1, null)));
            q.add("a");
            out.append(of(() -> q.poll(1, null))).append(q).append('|');
        }
        return out.toString();
    }

    public static String built() {
        List<Object> some = Arrays.asList("a", "b", null, "c");
        return of(() -> new ArrayBlockingQueue<>(2, false, List.of("a", "b"))) + of(() -> new ArrayBlockingQueue<>(1, false, some))
            + of(() -> new ArrayBlockingQueue<>(2, false, some)) + of(() -> new ArrayBlockingQueue<>(2, true, null))
            + of(() -> new ArrayBlockingQueue<>(0, true, null)) + of(() -> new LinkedBlockingQueue<>(some))
            + of(() -> new LinkedBlockingQueue<>((Collection<Object>) null)) + of(() -> new LinkedBlockingDeque<>(some))
            + of(() -> new LinkedBlockingDeque<>(List.of("a", "b"))) + of(() -> new ConcurrentLinkedQueue<>(some))
            + of(() -> new ConcurrentLinkedQueue<>(List.of("x"))) + of(() -> new ConcurrentLinkedDeque<>((Collection<Object>) null));
    }

    public static String ends() {
        StringBuilder out = new StringBuilder();
        for (Queue<Object> q : every()) {
            out.append(q.poll()).append(q.peek()).append(of(q::remove)).append(of(q::element));
            q.addAll(List.of("a", "b", "c"));
            out.append(q.peek()).append(q.element()).append(q.poll()).append(q.remove()).append(q.size()).append(q.isEmpty());
            q.clear();
            out.append(q).append(q.isEmpty()).append('|');
        }
        return out.toString();
    }

    public static String bothEnds() {
        StringBuilder out = new StringBuilder();
        for (Deque<Object> q : List.<Deque<Object>>of(deque(9), new ConcurrentLinkedDeque<>())) {
            out.append(q.pollFirst()).append(q.pollLast()).append(q.peekFirst()).append(q.peekLast())
                .append(of(q::removeFirst)).append(of(q::removeLast)).append(of(q::getFirst)).append(of(q::getLast)).append(of(q::pop));
            q.addLast("c");
            q.addFirst("b");
            q.push("a");
            out.append(q.offerLast("d")).append(q.offerFirst("z")).append(q).append(q.getFirst()).append(q.getLast())
                .append(q.peekLast()).append(q.pollLast()).append(q.removeLast()).append(q.pop()).append(q.removeFirst()).append(q).append('|');
        }
        return out.toString();
    }

    public static String waiting() throws Exception {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(2)) {
            q.put("a");
            out.append(q.offer("b", 1, TimeUnit.SECONDS)).append(q.take()).append(q.poll(1, TimeUnit.SECONDS))
                .append(q.poll(0, TimeUnit.SECONDS)).append(q.poll(-1, TimeUnit.SECONDS)).append(q);
        }
        BlockingDeque<Object> d = deque(2);
        d.putFirst("b");
        d.putLast("c");
        return out.append(d.takeLast()).append(d.takeFirst()).append(d.pollLast(0, TimeUnit.SECONDS)).toString();
    }

    public static String equalRecords() {
        StringBuilder out = new StringBuilder();
        for (Queue<Object> q : every()) {
            q.addAll(List.of(new R(1), new R(2), new R(1), new R(3)));
            out.append(q.contains(new R(2))).append(q.contains(new R(9))).append(q.remove(new R(1))).append(q.remove(new R(9)))
                .append(q.containsAll(List.of(new R(1), new R(3)))).append(q)
                .append(q.removeAll(List.of(new R(2)))).append(q.retainAll(List.of(new R(3)))).append(q).append('|');
        }
        return out.toString();
    }

    public static String whichSide() {
        StringBuilder out = new StringBuilder();
        for (Queue<Object> q : every()) {
            Side.LOG.setLength(0);
            q.addAll(List.of(new Side("a", 1), new Side("b", 2), new Side("c", 1)));
            q.contains(new Side("x", 2));
            q.remove(new Side("y", 2));
            if (q instanceof Deque<Object> d) {
                d.removeLastOccurrence(new Side("z", 1));
            }
            out.append(Side.LOG).append(q).append('|');
        }
        return out.toString();
    }

    public static String drained() {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(5)) {
            q.addAll(List.of("a", "b", "c", "d"));
            List<Object> to = new ArrayList<>(List.of("x"));
            BlockingQueue<Object> small = array(2);
            out.append(q.drainTo(to, 1)).append(q.drainTo(to, 0)).append(q.drainTo(to, -1)).append(to).append(q)
                .append(of(() -> q.drainTo(small))).append(small).append(q).append(q.drainTo(to)).append(to)
                .append(of(() -> q.drainTo(q))).append(of(() -> q.drainTo(null))).append('|');
        }
        return out.toString();
    }

    public static String removedIf() {
        StringBuilder out = new StringBuilder();
        for (Queue<Object> q : every()) {
            q.addAll(List.of("a", "bb", "c", "dd"));
            out.append(q.removeIf(e -> { out.append(q.size()); return ((String) e).length() == 1; })).append(q)
                .append(q.removeIf(e -> false));
            out.append(of(() -> q.removeIf(e -> { if (e.equals("dd")) throw new IllegalStateException("stop"); return true; })))
                .append(q).append('|');
        }
        return out.toString();
    }

    public static String subclasses() {
        Newest<String> newest = new Newest<>(2);
        for (String s : new String[] {"a", "b", "c"}) newest.add(s);
        return newest + "" + newest.offer("d") + newest.remainingCapacity() + newest.contains("c");
    }

    public static String byPriority() {
        PriorityBlockingQueue<Integer> q = new PriorityBlockingQueue<>(List.of(3, 1, 2));
        q.add(0);
        q.offer(5);
        String out = q.peek() + "" + q.size() + q.contains(5) + q.remove(5);
        while (!q.isEmpty()) out += q.poll();
        PriorityBlockingQueue<String> down = new PriorityBlockingQueue<>(4, Comparator.reverseOrder());
        down.addAll(List.of("a", "c", "b"));
        return out + down.poll() + down + of(() -> down.add(null)) + of(() -> new PriorityBlockingQueue<>(0))
            + of(() -> down.addAll(down)) + down.poll() + down.poll() + down.poll();
    }

    public static String byPriorityOnly() throws Exception {
        PriorityBlockingQueue<Integer> q = new PriorityBlockingQueue<>();
        q.put(3);
        q.addAll(List.of(1, 2, 0));
        List<Integer> to = new ArrayList<>();
        return q.take() + "" + q.remainingCapacity() + q.offer(7, 1, TimeUnit.SECONDS) + q.drainTo(to, 2) + to
            + q.poll(1, TimeUnit.SECONDS) + q.drainTo(to) + to;
    }

    /** The linked blocking queues test 64 elements, then unlink; the others one, or all. */
    public static String removalBatches() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : ALL) {
            Queue<Object> q = make.get();
            for (int i = 0; i < 150; i++) q.add(i);
            List<Integer> sizes = new ArrayList<>();
            q.removeIf(e -> {
                int i = (Integer) e;
                if (i % 50 == 0 || i == 64 || i == 128) sizes.add(q.size());
                return i % 3 != 0;
            });
            out.append(sizes).append(q.size());
            for (int at : new int[] {3, 99}) {
                Queue<Object> p = make.get();
                for (int i = 0; i < 150; i++) p.add(i);
                out.append(of(() -> p.removeIf(e -> {
                    if (e.equals(at)) throw new IllegalStateException("at " + at);
                    return true;
                }))).append(p.size());
            }
            out.append('|');
        }
        return out.toString();
    }

    public static String removeAllOfQueues() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : ALL) {
            for (Collection<Object> gone : List.<Collection<Object>>of(new ArrayDeque<>(List.of(2)),
                    new PriorityQueue<>(List.of(2, 9)), new ConcurrentLinkedQueue<>(List.of(3)),
                    new LinkedBlockingDeque<>(List.of(1, 3)), new PriorityBlockingQueue<>(List.of(1)))) {
                Queue<Object> q = make.get();
                q.addAll(List.of(1, 2, 3));
                out.append(q.removeAll(gone)).append(q).append(q.retainAll(gone)).append(q);
            }
            Queue<Object> q = make.get();
            q.addAll(List.of(1, 2, 3));
            out.append(q.retainAll(q)).append(q).append(q.removeAll(q)).append(q).append('|');
        }
        return out.toString();
    }

    /** What is left to visit stays the end of the queue, so the walk goes on. */
    public static String changedBehindTheWalk() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c", "d"));
            for (Object e : q) {
                out.append(e);
                if (!e.equals("c")) q.remove(e);
            }
            out.append(q);
            for (Object e : q) out.append(e).append(q.poll());
            out.append(q).append('|');
        }
        return out.toString();
    }

    /** An iterator holds its next element, whatever happens to the queue. */
    public static String nextIsHeld() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Queue<Object> q = make.get();
            q.add("a");
            Iterator<Object> it = q.iterator();
            q.clear();
            out.append(it.hasNext()).append(it.next()).append(it.hasNext()).append(of(it::next));
            q.addAll(List.of("a", "b"));
            it = q.iterator();
            q.poll();
            out.append(it.next()).append(it.next());
            q.add("c");
            out.append(it.hasNext()).append(q).append('|');
        }
        return out.toString();
    }

    public static String forEachOverAChange() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : List.of(WEAK.get(0), WEAK.get(1), WEAK.get(2))) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c"));
            q.forEach(e -> { out.append(e); q.add(e + "2"); });
            out.append(q).append('|');
        }
        for (Supplier<Queue<Object>> make : WEAK.subList(1, 5)) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c"));
            q.forEach(e -> { out.append(e); q.remove(e); });
            out.append(q).append('|');
        }
        LinkedBlockingQueue<Object> q = new LinkedBlockingQueue<>(List.of("a", "b", "c"));
        q.forEach(e -> { out.append(e); q.clear(); });
        ArrayBlockingQueue<Object> p = new ArrayBlockingQueue<>(9, false, List.of("a", "b"));
        return out.append(q).append(p.removeIf(e -> !p.add(e + "2"))).append(p).toString();
    }

    public static String countedClearedWalk() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c", "d"));
            for (Object e : q) {
                out.append(e);
                if (e.equals("a")) q.clear();
            }
        }
        return out.toString();
    }

    public static String countedGrowingWalk() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c", "d"));
            for (Object e : q) {
                out.append(e);
                if (q.size() < 6) q.add(e + "2");
            }
        }
        return out.toString();
    }

    public static String countedRotatingWalk() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c", "d"));
            int left = 9;
            for (Object e : q) {
                out.append(e);
                if (left-- == 0) break;
                q.remove(e);
                q.add(e);
            }
        }
        return out.toString();
    }

    public static String countedForEach() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK.subList(3, 5)) {
            Queue<Object> q = make.get();
            q.addAll(List.of("a", "b", "c", "d"));
            q.forEach(e -> { out.append(e); if (q.size() < 6) q.add(e + "2"); });
        }
        return out.toString();
    }

    public static String countedDrainedWalk() {
        StringBuilder out = new StringBuilder();
        LinkedBlockingQueue<Object> q = new LinkedBlockingQueue<>(List.of(1, 2, 3));
        for (Object e : q) {
            out.append(e);
            q.drainTo(new ArrayList<>());
        }
        return out.append(q).toString();
    }

    public static String comparatorThrowsInDrain() {
        StringBuilder out = new StringBuilder();
        for (int limit = 0; limit < 6; limit++) {
            int[] left = {1000};
            PriorityBlockingQueue<Integer> q = new PriorityBlockingQueue<>(11, (a, b) -> {
                if (left[0]-- == 0) throw new IllegalStateException("compare");
                return a - b;
            });
            for (int i = 0; i < 8; i++) q.add(i);
            left[0] = limit;
            List<Integer> taken = new ArrayList<>();
            out.append(of(() -> q.drainTo(taken))).append(taken).append(q.size()).append('|');
        }
        return out.toString();
    }

    static class Task implements Delayed {
        public long getDelay(TimeUnit unit) { return 0; }
        public int compareTo(Delayed other) { return 0; }
    }

    public static String delayed() {
        PriorityQueue<Object> q = new PriorityQueue<>();
        q.add(new Task());
        PriorityBlockingQueue<Object> b = new PriorityBlockingQueue<>();
        b.add(new Task());
        b.add(new Task());
        return "" + q.size() + b.size();
    }

    public static String references() {
        IntFunction<Queue<Object>> array = ArrayBlockingQueue::new;
        Function<List<Integer>, Queue<Integer>> least = PriorityQueue::new;
        Function<List<Integer>, Queue<Integer>> blocking = PriorityBlockingQueue::new;
        Supplier<Queue<Object>> linked = LinkedBlockingDeque::new;
        Queue<Object> q = array.apply(2);
        String out = of(() -> { List.of("a", "b", "c").forEach(q::add); return 1; }) + q;
        Queue<Integer> p = least.apply(List.of(3, 1, 2));
        Queue<Integer> b = blocking.apply(List.of(3, 1, 2));
        Supplier<Integer> next = p::poll;
        Supplier<Integer> after = b::poll;
        List.of(0, 9).forEach(p::offer);
        List.of(0, 9).forEach(b::offer);
        Predicate<Object> held = q::contains;
        return out + next.get() + next.get() + p + after.get() + after.get() + b + held.test("b") + linked.get().offer("z")
            + of(() -> array.apply(0));
    }

    public static String notComparable() {
        return of(() -> new PriorityQueue<Object>().add(new R(1))) + of(() -> new PriorityBlockingQueue<Object>().add(new R(1)));
    }

    public static String throwingOffer() {
        StringBuilder out = new StringBuilder();
        Comparator<Integer> noSevens = (a, b) -> {
            if (a == 7 && b == 1) throw new IllegalStateException("seven");
            return a == 7 ? -1 : a - b;
        };
        for (Queue<Integer> q : List.<Queue<Integer>>of(new PriorityQueue<>(noSevens), new PriorityBlockingQueue<>(9, noSevens))) {
            q.addAll(List.of(1, 2, 3, 4));
            out.append(of(() -> q.add(7))).append(q.size()).append(q).append('|');
        }
        return out.toString();
    }

    public static String countedTake() throws Exception {
        Thread.currentThread().interrupt();
        return of(() -> linked(1).take());
    }

    public static String countedOverride() {
        Doubling q = new Doubling();
        q.add("a");
        return q.toString();
    }

    public static String forEachNull() {
        StringBuilder out = new StringBuilder();
        List<Queue<Object>> queues = new ArrayList<>(every());
        queues.add(new PriorityBlockingQueue<>());
        queues.add(new PriorityQueue<>());
        for (Queue<Object> q : queues) {
            out.append(of(() -> { q.forEach(null); return 'x'; }).length());
            q.add("a");
            out.append(of(() -> { q.forEach(null); return 'x'; }).length()).append(' ');
        }
        return out.toString();
    }
    private static Collection<Object> with(Supplier<Queue<Object>> make, String... elements) {
        Queue<Object> q = make.get();
        q.addAll(List.of(elements));
        return q;
    }
    public static String remaining() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Collection<Object> q = with(make, "a", "b", "c", "d");
            Iterator<Object> it = q.iterator();
            out.append(it.next());
            it.forEachRemaining(out::append);
            out.append(it.hasNext());
            Iterator<Object> polled = q.iterator();
            polled.forEachRemaining(e -> { out.append(e); ((Queue<Object>) q).poll(); });
            out.append(q).append('|');
        }
        return out.toString();
    }
    public static String duplicateWalk() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK) {
            Collection<Object> q = with(make, "a", "b", "a");
            Iterator<Object> it = q.iterator();
            out.append(it.next());
            q.remove("b");
            while (it.hasNext()) out.append(it.next());
            out.append(q).append('|');
        }
        return out.toString();
    }
    public static String drainedIntoDeque() {
        StringBuilder out = new StringBuilder();
        for (BlockingQueue<Object> q : bounded(9)) {
            ArrayDeque<Object> d = new ArrayDeque<>(4);
            for (int i = 0; i < 6; i++) q.add(i);
            q.drainTo(d);
            d.forEach(out::append);
            d.descendingIterator().forEachRemaining(out::append);
            d.addFirst("x");
            for (Object e : d) out.append(e);
            out.append('|');
        }
        return out.toString();
    }
    public static String queueIsNoList() {
        StringBuilder out = new StringBuilder();
        List<Object> list = List.of("a");
        for (Queue<Object> q : every()) {
            q.add("a");
            List<Object> held = new ArrayList<>(List.of(q));
            out.append(held.contains(list)).append(held.indexOf(list)).append(held.remove(list))
                .append(list.equals(q)).append(Objects.equals(list, q)).append(Objects.equals(q, list))
                .append(List.of(list).equals(List.of(q))).append(held.contains(q)).append(' ');
        }
        return out.toString();
    }
    public static String nullArguments() {
        return of(() -> new PriorityBlockingQueue<Object>((Collection<Object>) null))
            + of(() -> new PriorityQueue<Object>((Collection<Object>) null))
            + of(() -> new PriorityQueue<Object>((PriorityQueue<Object>) null))
            + of(() -> new PriorityQueue<Object>((SortedSet<Object>) null))
            + of(() -> new PriorityQueue<Object>((Comparator<Object>) null))
            + of(() -> new PriorityBlockingQueue<Object>().containsAll(null))
            + of(() -> new PriorityQueue<Object>().containsAll(null));
    }
    public static String staleReferences() {
        List<String> list = new ArrayList<>(List.of("a", "b", "c"));
        List<String> part = list.subList(0, 2);
        list.add("d");
        Function<Collection<String>, Collection<String>> linked = LinkedBlockingQueue::new;
        Function<Collection<String>, Collection<String>> blocking = PriorityBlockingQueue::new;
        return of(() -> linked.apply(part)) + of(() -> blocking.apply(part));
    }
    public static String countedDuplicateWalk() {
        Deque<Object> q = new LinkedBlockingDeque<>(List.of("a", "a"));
        Iterator<Object> it = q.iterator();
        q.pollLast();
        StringBuilder out = new StringBuilder();
        while (it.hasNext()) out.append(it.next());
        return out.toString();
    }
    public static String countedIteratorRemove() {
        Queue<Object> q = new LinkedBlockingQueue<>(List.of("a", "b"));
        Iterator<Object> it = q.iterator();
        it.next();
        q.add("c");
        return of(() -> { it.remove(); return q; });
    }
    private static String thrownAtB(BlockingQueue<Object> q) {
        StringBuilder out = new StringBuilder();
        q.addAll(List.of("a", "b", "c", "d"));
        Iterator<Object> it = q.iterator();
        of(() -> {
            it.forEachRemaining(e -> {
                out.append(e);
                if (e.equals("b")) throw new IllegalStateException();
            });
            return 1;
        });
        while (it.hasNext()) out.append(it.next());
        return out.toString();
    }
    public static String countedThrowingRemaining() {
        return thrownAtB(array(9));
    }
    public static String countedThrowingLinkedRemaining() {
        return thrownAtB(linked(9));
    }
    public static String countedClearedRemaining() {
        Queue<Object> q = new ArrayBlockingQueue<>(9, false, List.of("a", "b"));
        StringBuilder out = new StringBuilder();
        q.iterator().forEachRemaining(e -> { out.append(e); q.clear(); });
        return out.toString();
    }
    public static String countedBatchRemaining() {
        Queue<Object> q = new LinkedBlockingQueue<>();
        for (int i = 0; i < 70; i++) q.add("x" + i);
        StringBuilder out = new StringBuilder();
        q.iterator().forEachRemaining(e -> { out.append(e); if (e.equals("x63")) q.remove("x64"); });
        return out.indexOf("x64") + "," + out.length();
    }
    public static String countedPolledAndAdded() {
        Queue<Object> q = new ArrayBlockingQueue<>(9, false, List.of("a", "b"));
        StringBuilder out = new StringBuilder();
        boolean[] first = {true};
        q.forEach(e -> {
            out.append(e);
            if (first[0]) { first[0] = false; q.poll(); q.poll(); q.add("a"); q.add("b"); }
        });
        return out.toString();
    }
    /** Equal to `name`, after running `action`. */
    static Object acting(String name, Runnable action) {
        return new Object() {
            @Override public boolean equals(Object other) { action.run(); return name.equals(other); }
            @Override public int hashCode() { return name.hashCode(); }
        };
    }
    public static String countedEqualsRemoves() {
        Queue<Object> q = new ArrayBlockingQueue<>(9, false, List.of("a", "b", "c"));
        return "" + q.contains(acting("b", () -> q.remove("b"))) + q;
    }
    public static String countedEqualsClears() {
        Queue<Object> q = new PriorityBlockingQueue<>(List.of("a", "b", "c"));
        return "" + q.remove(acting("c", q::clear)) + q;
    }
    public static String countedSetReference() {
        Function<Collection<String>, Collection<String>> make = LinkedBlockingQueue::new;
        return "" + make.apply(Set.of("a", "b")).size();
    }
    public static String countedToArray() {
        PriorityBlockingQueue<Object> q = new PriorityBlockingQueue<>() {
            @Override public Object[] toArray() { return new Object[] {"z"}; }
        };
        q.add("a");
        StringBuilder out = new StringBuilder();
        for (Object e : q) out.append(e);
        return out.toString();
    }
    public static void main(String[] rows) throws Exception {
        for (String row : rows) {
            System.out.println(row + "=" + Probe.class.getMethod(row).invoke(null));
        }
    }

    public static String longWalk() {
        StringBuilder out = new StringBuilder();
        for (Queue<Integer> q : List.<Queue<Integer>>of(
                new ArrayBlockingQueue<>(200), new LinkedBlockingQueue<>(),
                new LinkedBlockingDeque<>(), new ConcurrentLinkedQueue<>(),
                new ConcurrentLinkedDeque<>())) {
            for (int i = 0; i < 150; i++) q.add(i);
            int[] sum = {0};
            q.iterator().forEachRemaining(x -> sum[0] += x);
            Iterator<Integer> late = q.iterator();
            late.next();
            late.next();
            q.poll();
            late.forEachRemaining(x -> sum[0] += x);
            q.iterator().forEachRemaining(x -> { sum[0] += x; q.poll(); });
            out.append(sum[0]).append(q).append(' ');
        }
        return out.toString();
    }

    /** What `forEachRemaining` hands on from an array queue of a..e after `skip` calls of `next`,
     *  with `change` run in the call for `at`. */
    private static String arrayWalk(int skip, String at, Consumer<Queue<Object>> change) {
        Queue<Object> q = new ArrayBlockingQueue<>(5, false, List.of("a", "b", "c", "d", "e"));
        Iterator<Object> it = q.iterator();
        for (int i = 0; i < skip; i++) it.next();
        StringBuilder out = new StringBuilder();
        it.forEachRemaining(e -> { out.append(e); if (at.equals(e)) change.accept(q); });
        return out.append(q).toString();
    }
    /** Taking from the head moves no element, so the walk goes on. */
    public static String headRemovedRemaining() {
        return arrayWalk(0, "c", q -> q.poll()) + arrayWalk(0, "c", q -> q.remove("a"))
            + arrayWalk(0, "c", q -> { q.poll(); q.poll(); q.poll(); })
            + arrayWalk(0, "c", q -> q.removeIf(e -> e.equals("a") || e.equals("b")))
            + arrayWalk(0, "c", q -> q.removeAll(List.of("a")))
            + arrayWalk(0, "c", q -> q.retainAll(List.of("b", "c", "d", "e")))
            + arrayWalk(0, "c", q -> ((BlockingQueue<Object>) q).drainTo(new ArrayList<>(), 2))
            + arrayWalk(2, "d", q -> q.poll());
    }
    /** The iterator follows a removal made while it hands on the element it held. */
    public static String heldRemovedRemaining() {
        return arrayWalk(1, "b", q -> q.remove("b")) + arrayWalk(2, "c", q -> q.remove("b"))
            + arrayWalk(2, "c", q -> q.remove("c")) + arrayWalk(1, "b", q -> q.removeIf("b"::equals))
            + arrayWalk(3, "d", q -> { q.remove("b"); q.remove("c"); });
    }
    /** Nothing is read after the last element. */
    public static String lastRemovedRemaining() {
        return arrayWalk(0, "e", q -> q.remove("b")) + arrayWalk(0, "e", q -> q.removeIf("c"::equals))
            + arrayWalk(0, "e", Queue::clear);
    }
    /** The linked queues' iterators hold nodes, which a removal does not move. */
    public static String visitedRemovedRemaining() {
        StringBuilder out = new StringBuilder();
        for (Supplier<Queue<Object>> make : WEAK.subList(1, 5)) {
            Queue<Object> q = (Queue<Object>) with(make, "a", "b", "c", "d", "e");
            q.iterator().forEachRemaining(e -> { out.append(e); if ("c".equals(e)) q.remove("b"); });
            out.append(q).append('|');
        }
        return out.toString();
    }
    public static String countedShiftedRemaining() {
        return arrayWalk(0, "c", q -> q.remove("b"));
    }
    public static String countedShiftedCurrentRemaining() {
        return arrayWalk(0, "b", q -> q.remove("b"));
    }
    public static String countedShiftedEarlierRemaining() {
        return arrayWalk(0, "d", q -> q.remove("c"));
    }
    public static String countedShiftedRemoveIfRemaining() {
        return arrayWalk(0, "c", q -> q.removeIf("b"::equals));
    }
    public static String countedShiftedRemoveAllRemaining() {
        return arrayWalk(0, "c", q -> q.removeAll(List.of("b")));
    }
    public static String countedShiftedRetainAllRemaining() {
        return arrayWalk(0, "c", q -> q.retainAll(List.of("a", "c", "d", "e")));
    }
    public static String countedPolledAndShiftedRemaining() {
        return arrayWalk(0, "d", q -> { q.poll(); q.remove("c"); });
    }
    public static String countedShiftedAfterHeldRemaining() {
        return arrayWalk(1, "c", q -> q.remove("b"));
    }
    /** The second of two equal elements leaves, and the list looks as after a `poll`. */
    public static String countedShiftedDuplicateRemaining() {
        Queue<Object> q = new ArrayBlockingQueue<>(3, false, List.of("a", "a", "b"));
        StringBuilder out = new StringBuilder();
        int[] calls = {0}, seen = {0};
        q.iterator().forEachRemaining(e -> {
            out.append(e);
            if (++calls[0] == 2) q.removeIf(x -> ++seen[0] == 2);
        });
        return out.append(q).toString();
    }
    private static ArrayBlockingQueue<Object> array() {
        return new ArrayBlockingQueue<>(5, false, List.of("a", "b", "c", "d", "e"));
    }
    /** {@code removeIf} of what is in {@code doomed}, throwing at {@code at}. */
    private static void removeUntil(Queue<Object> q, String doomed, String at) {
        try {
            q.removeIf(x -> {
                if (at.equals(x)) throw new IllegalStateException();
                return doomed.contains((String) x);
            });
        } catch (IllegalStateException ignored) {
        }
    }
    /** {@code removeIf} of b and c, recording the size each call sees. */
    private static String sizesSeen(Queue<Object> q) {
        StringBuilder out = new StringBuilder();
        q.removeIf(x -> {
            out.append(q.size());
            return "b".equals(x) || "c".equals(x);
        });
        return out.append(q).toString();
    }
    /** With no iterator linked, the queue tests every element before it removes one. */
    public static String unwalkedRemoveIf() {
        Queue<Object> q = array();
        removeUntil(q, "ab", "c");
        return q + sizesSeen(q) + sizesSeen(new LinkedBlockingQueue<>(List.of("a", "b", "c")));
    }
    /** An iterator that answered {@code hasNext} with {@code false} is linked no more. */
    public static String finishedWalkRemoveIf() {
        Queue<Object> q = array();
        StringBuilder out = new StringBuilder();
        for (Object e : q) out.append(e);
        q.iterator().forEachRemaining(out::append);
        removeUntil(q, "b", "d");
        return out.append(q).append(sizesSeen(q)).toString();
    }
    /** An emptied queue unlinks its iterators. */
    public static String emptiedWalkRemoveIf() {
        Queue<Object> q = array();
        Iterator<Object> it = q.iterator();
        q.clear();
        q.addAll(List.of("a", "b", "c", "d", "e"));
        removeUntil(q, "b", "d");
        Iterator<Object> late = q.iterator();
        while (q.poll() != null) {
        }
        q.addAll(List.of("a", "b", "c"));
        removeUntil(q, "a", "c");
        return q.toString() + it.hasNext() + late.hasNext();
    }
    /** A walk that neither throws into the predicate nor lets it look changes nothing. */
    public static String walkedPlainRemoveIf() {
        Queue<Object> q = array();
        Iterator<Object> it = q.iterator();
        it.next();
        q.removeIf("a"::equals);
        removeUntil(q, "", "d");
        return q.toString() + it.next() + it.next();
    }
    public static String countedThrownWalkRemaining() {
        Queue<Object> q = array();
        StringBuilder out = new StringBuilder();
        q.iterator().forEachRemaining(e -> {
            out.append(e);
            if ("c".equals(e)) removeUntil(q, "b", "d");
        });
        return out.toString() + q;
    }
    public static String countedThrownLeadingRun() {
        Queue<Object> q = array();
        q.iterator();
        removeUntil(q, "ab", "c");
        return q.toString();
    }
    public static String countedThrownInLoop() {
        Queue<Object> q = array();
        for (Object e : q) {
            removeUntil(q, "b", "d");
            break;
        }
        return q.toString();
    }
    public static String countedSizesSeenWalked() {
        Queue<Object> q = array();
        Iterator<Object> it = q.iterator();
        return sizesSeen(q) + it.next();
    }
    public static String countedSizesSeenRemoveAll() {
        ArrayBlockingQueue<Object> q = array();
        q.iterator();
        StringBuilder out = new StringBuilder();
        q.removeAll(new AbstractCollection<Object>() {
            public Iterator<Object> iterator() {
                return List.<Object>of("b", "c").iterator();
            }
            public int size() {
                return 2;
            }
            public boolean contains(Object x) {
                out.append(q.size());
                return "b".equals(x) || "c".equals(x);
            }
        });
        return out.append(q).toString();
    }
    public static String countedIteratorReadInside() {
        Queue<Object> q = array();
        Iterator<Object> it = q.iterator();
        StringBuilder out = new StringBuilder();
        q.removeIf(x -> {
            if ("d".equals(x)) {
                out.append(it.next()).append(it.next());
            }
            return "b".equals(x);
        });
        return out.toString() + q;
    }
    public static String countedCopiedInside() {
        Queue<Object> q = array();
        q.iterator();
        StringBuilder out = new StringBuilder();
        q.removeIf(x -> {
            if ("c".equals(x)) out.append(new ArrayList<>(q));
            return "b".equals(x);
        });
        return out.toString() + q;
    }
    public static String countedThrownAfterAnyMatch() {
        Queue<Object> q = array();
        q.stream().anyMatch("a"::equals);
        removeUntil(q, "b", "d");
        return q.toString();
    }
    public static String countedThrownAfterContainsAll() {
        Queue<Object> q = array();
        List.of("a").containsAll(q);
        removeUntil(q, "b", "d");
        return q.toString();
    }
    public static String countedThrownAfterWrappedWalk() {
        Queue<Object> q = array();
        Collections.unmodifiableCollection(q).iterator().next();
        removeUntil(q, "b", "d");
        return q.toString();
    }
    public static String countedThrownAfterMethodReferenceWalk() {
        Queue<Object> q = array();
        Supplier<Iterator<Object>> walk = q::iterator;
        walk.get();
        removeUntil(q, "b", "d");
        return q.toString();
    }
}
