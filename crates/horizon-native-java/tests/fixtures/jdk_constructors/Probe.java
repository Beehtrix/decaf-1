package demo;

import java.io.*;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.UndeclaredThrowableException;
import java.math.BigDecimal;
import java.net.URISyntaxException;
import java.nio.file.AccessDeniedException;
import java.nio.file.FileSystemException;
import java.nio.file.NoSuchFileException;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.Supplier;

/** What JDK constructors check, record and call before the object is ready. */
@SuppressWarnings({"unchecked", "rawtypes", "serial"})
public class Probe {
    static StringBuilder log = new StringBuilder();

    static void hit(Object what) {
        log.append(what).append(' ');
    }

    interface Body {
        Object run() throws Throwable;
    }

    /** The calls logged, then the answer or what was thrown. */
    static String row(Body body) {
        log.setLength(0);
        Object answer;
        try {
            answer = body.run();
        } catch (Throwable thrown) {
            answer = "threw " + thrown;
        }
        return log + "-> " + answer;
    }

    static String both(Throwable made) {
        return made.getMessage() + " / " + made.getCause();
    }

    // Sources of a copy.

    static class Reversing extends TreeSet<String> {
        Reversing(SortedSet<String> source) {
            super(source);
        }

        @Override
        public boolean addAll(Collection<? extends String> source) {
            hit(comparator() == null ? "natural" : "ordered");
            return super.addAll(source);
        }
    }

    static class OtherIterator extends ArrayList<String> {
        OtherIterator() {
            add(null);
            add("b");
        }

        @Override
        public Iterator<String> iterator() {
            return Arrays.asList("z").iterator();
        }
    }

    // When a constructor takes the text, and what becomes of the cause.

    static class Named extends Exception {
        @Override
        public String toString() {
            hit("toString");
            return "N";
        }
    }

    static class LoggedError extends AssertionError {
        LoggedError(Object detail) {
            super(detail);
        }

        @Override
        public Throwable fillInStackTrace() {
            hit("fill");
            return this;
        }
    }

    static class LoggedBootstrap extends BootstrapMethodError {
        LoggedBootstrap(Throwable cause) {
            super(cause);
        }

        @Override
        public Throwable fillInStackTrace() {
            hit("fill");
            return this;
        }
    }

    static class Causing extends RuntimeException {
        Causing(String message) {
            super(message);
        }

        @Override
        public Throwable fillInStackTrace() {
            initCause(new Error("set"));
            return this;
        }
    }

    static class NotFound extends ClassNotFoundException {
        NotFound(String message) {
            super(message);
        }

        @Override
        public Throwable fillInStackTrace() {
            initCause(new Error("set"));
            return this;
        }
    }

    static class NamingCause extends javax.naming.NamingException {
        NamingCause(String message) {
            super(message);
        }

        @Override
        public Throwable fillInStackTrace() {
            initCause(new Error("set"));
            return this;
        }
    }

    static class CausedTwice extends BootstrapMethodError {
        CausedTwice(Throwable cause) {
            super(cause);
        }

        @Override
        public Throwable fillInStackTrace() {
            initCause(new Error("set"));
            return this;
        }
    }

    static class Chars implements CharSequence {
        public int length() {
            return 1;
        }

        public char charAt(int index) {
            return 'q';
        }

        public CharSequence subSequence(int from, int to) {
            return this;
        }

        @Override
        public String toString() {
            hit("toString");
            return "q";
        }
    }

    static class Due implements Delayed {
        public long getDelay(TimeUnit unit) {
            return 0;
        }

        public int compareTo(Delayed other) {
            return 0;
        }
    }

    static class Offering extends DelayQueue<Due> {
        Offering(Collection<Due> source) {
            super(source);
        }

        @Override
        public boolean offer(Due due) {
            hit("offer");
            return super.offer(due);
        }
    }

    static class SizedOnce extends IdentityHashMap<String, String> {
        SizedOnce(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            hit("put");
            return super.put(key, value);
        }
    }

    static class Entries extends HashMap<String, String> {
        @Override
        public Set<Map.Entry<String, String>> entrySet() {
            hit("entrySet");
            return super.entrySet();
        }
    }

    static class Compared extends TreeSet<String> {
        @Override
        public Comparator<? super String> comparator() {
            hit("comparator");
            return super.comparator();
        }
    }

    static class Adding extends TreeSet<String> {
        Adding(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add");
            return super.add(element);
        }
    }

    static HashMap<String, String> entry(String key, String value) {
        HashMap<String, String> map = new HashMap<>();
        map.put(key, value);
        return map;
    }

    // Overridable methods a throwable's constructor calls.

    static class Quiet extends RuntimeException {
        Quiet() {}

        Quiet(String message) {
            super(message);
        }

        Quiet(Throwable cause) {
            super(cause);
        }

        Quiet(String message, boolean writable) {
            super(message, null, true, writable);
        }

        @Override
        public synchronized Throwable fillInStackTrace() {
            hit("fill:" + getMessage() + ":" + getCause());
            return this;
        }
    }

    static class QuietState extends IllegalStateException {
        QuietState(String message, Throwable cause) {
            super(message, cause);
        }

        @Override
        public synchronized Throwable fillInStackTrace() {
            hit("fill");
            return this;
        }
    }

    static class Refusing extends Exception {
        @Override
        public synchronized Throwable fillInStackTrace() {
            throw new IllegalStateException("no stack");
        }
    }

    static class CallsSuper extends Exception {
        CallsSuper(String message) {
            super(message);
        }

        @Override
        public synchronized Throwable fillInStackTrace() {
            hit(super.fillInStackTrace() == this);
            return this;
        }
    }

    static class QuietFormat extends DuplicateFormatFlagsException {
        QuietFormat() {
            super(null);
        }

        @Override
        public synchronized Throwable fillInStackTrace() {
            hit("fill");
            return this;
        }
    }

    static class OwnCause extends AssertionError {
        OwnCause(Object detail) {
            super(detail);
        }

        @Override
        public synchronized Throwable initCause(Throwable cause) {
            hit("init:" + cause);
            return super.initCause(cause);
        }
    }

    public static String quiet() {
        return row(() -> both(new Quiet()));
    }

    public static String quietMessage() {
        return row(() -> both(new Quiet("m")));
    }

    public static String quietCause() {
        return row(() -> both(new Quiet(new Text("T"))));
    }

    public static String quietWritable() {
        return row(() -> both(new Quiet("m", true)));
    }

    public static String quietNotWritable() {
        return row(() -> both(new Quiet("m", false)));
    }

    public static String quietState() {
        return row(() -> both(new QuietState("m", new Error("c"))));
    }

    public static String fillCallsSuper() {
        return row(() -> both(new CallsSuper("m")));
    }

    public static String fillBeforeNullCheck() {
        return row(() -> new QuietFormat());
    }

    public static String initCauseNotCalled() {
        return row(() -> both(new OwnCause("s")));
    }

    public static String fillThrows() {
        return row(() -> both(new Refusing()));
    }

    public static String initCauseOverridden() {
        return row(() -> both(new OwnCause(new Error("c"))));
    }

    // Overridable methods a copy constructor calls.

    static class AddSet extends HashSet<String> {
        AddSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add:" + element);
            return super.add(element + "!");
        }
    }

    static class AddAllSet extends HashSet<String> {
        AddAllSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean addAll(Collection<? extends String> source) {
            hit("addAll:" + source.size() + ":" + size());
            return super.addAll(source);
        }
    }

    static class AddLinkedSet extends LinkedHashSet<String> {
        AddLinkedSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add:" + element);
            return super.add(element);
        }
    }

    static class AddTreeSet extends TreeSet<String> {
        AddTreeSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add:" + element);
            return super.add(element);
        }
    }

    static class PutTreeMap extends TreeMap<String, String> {
        PutTreeMap(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            hit("put:" + key);
            return super.put(key, value + "!");
        }
    }

    static class PutBoth extends Hashtable<String, String> {
        PutBoth(Map<String, String> source) {
            super(source);
        }

        @Override
        public synchronized void putAll(Map<? extends String, ? extends String> source) {
            hit("putAll");
            super.putAll(source);
        }

        @Override
        public synchronized String put(String key, String value) {
            hit("put:" + key);
            return super.put(key, value);
        }
    }

    static class PutTable extends Hashtable<String, String> {
        PutTable(Map<String, String> source) {
            super(source);
        }

        @Override
        public synchronized String put(String key, String value) {
            hit("put:" + key);
            return super.put(key, value);
        }
    }

    static class PutWeak extends WeakHashMap<String, String> {
        PutWeak(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            hit("put:" + key);
            return super.put(key, value);
        }
    }

    static class PutSkip extends ConcurrentSkipListMap<String, String> {
        PutSkip(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            hit("put:" + key);
            return super.put(key, value);
        }
    }

    static class PutAllConcurrent extends ConcurrentHashMap<String, String> {
        PutAllConcurrent(Map<String, String> source) {
            super(source);
        }

        @Override
        public void putAll(Map<? extends String, ? extends String> source) {
            hit("putAll:" + source);
            super.putAll(source);
        }
    }

    static class AddAllList extends LinkedList<String> {
        AddAllList(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean addAll(Collection<? extends String> source) {
            hit("addAll:" + source);
            return source != null && super.addAll(source);
        }
    }

    static class AddAllAtList extends LinkedList<String> {
        AddAllAtList(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean addAll(int index, Collection<? extends String> source) {
            hit("addAll@" + index);
            return super.addAll(index, source);
        }
    }

    static class LastDeque extends ArrayDeque<String> {
        LastDeque(Collection<String> source) {
            super(source);
        }

        @Override
        public void addLast(String element) {
            hit("addLast:" + element);
            super.addLast(element);
        }
    }

    static class PlainList extends ArrayList<String> {
        PlainList(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add");
            return super.add(element);
        }

        @Override
        public boolean addAll(Collection<? extends String> source) {
            hit("addAll");
            return super.addAll(source);
        }
    }

    static class PlainMap extends HashMap<String, String> {
        PlainMap(Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            hit("put");
            return super.put(key, value);
        }
    }

    static final List<String> TWO = List.of("x", "y");

    static Map<String, String> one() {
        Map<String, String> map = new HashMap<>();
        map.put("k", "v");
        return map;
    }

    public static String setAdd() {
        return row(() -> new AddSet(TWO));
    }

    public static String setAddAll() {
        return row(() -> new AddAllSet(TWO));
    }

    public static String setNull() {
        return row(() -> new AddAllSet(null));
    }

    public static String linkedSetAdd() {
        return row(() -> new AddLinkedSet(TWO));
    }

    public static String treeSetAdd() {
        return row(() -> new AddTreeSet(TWO));
    }

    public static String treeMapPut() {
        return row(() -> new PutTreeMap(one()));
    }

    public static String hashtablePut() {
        return row(() -> new PutTable(one()));
    }

    static Map<String, String> many(int count) {
        Map<String, String> map = new LinkedHashMap<>();
        for (int i = 0; i < count; i++) {
            map.put(String.valueOf((char) ('a' + i)), "v");
        }
        return map;
    }

    static class Sized extends HashMap<String, String> {
        final int said;

        Sized(int said) {
            super(many(6));
            this.said = said;
        }

        @Override
        public int size() {
            hit("size");
            return said;
        }
    }

    public static String hashtablePutSix() {
        return row(() -> new PutTable(many(6)));
    }

    public static String hashtableBothSix() {
        return row(() -> new PutBoth(many(6)));
    }

    public static String hashtablePutTwenty() {
        return row(() -> new PutTable(many(20)));
    }

    public static String hashtablePutSizeAsked() {
        return row(() -> new PutTable(new Sized(6)));
    }

    public static String hashtablePutSizeClaimed() {
        return row(() -> new PutTable(new Sized(9)));
    }

    public static String weakPutSix() {
        return row(() -> new PutWeak(many(6)));
    }

    public static String weakPutTwenty() {
        return row(() -> new PutWeak(many(20)));
    }

    static class OwnTable extends Hashtable<String, String> {
        OwnTable(Map<String, String> source) {
            super(source);
        }
    }

    public static String hashtableCopySix() {
        return row(() -> new Hashtable<>(many(6)));
    }

    public static String hashtableSubclassSix() {
        return row(() -> new OwnTable(many(6)));
    }

    public static String weakPutSizeAsked() {
        return row(() -> new PutWeak(new Sized(6)));
    }

    public static String weakPutSizeClaimed() {
        return row(() -> new PutWeak(new Sized(100)));
    }

    public static String treeMapPutSizeAsked() {
        return row(() -> new PutTreeMap(new Sized(6)));
    }

    public static String concurrentPutSizeAsked() {
        return row(() -> new PutAllConcurrent(new Sized(6)));
    }

    static Map<String, String> keys(String names) {
        Map<String, String> map = new LinkedHashMap<>();
        for (String name : names.split(" ")) {
            map.put(name, "v");
        }
        return map;
    }

    static final String COLLIDING =
            "k985 k588 k847 k313 k254 k904 k434 k606 k978 k748 k569 k473 k317 k263";

    static class SuperConcurrent extends ConcurrentHashMap<String, String> {
        SuperConcurrent(Map<String, String> source) {
            super(source);
        }

        @Override
        public void putAll(Map<? extends String, ? extends String> source) {
            hit("putAll");
            super.putAll(source);
        }
    }

    static class EachConcurrent extends ConcurrentHashMap<String, String> {
        EachConcurrent(Map<String, String> source) {
            super(source);
        }

        @Override
        public void putAll(Map<? extends String, ? extends String> source) {
            source.forEach(this::put);
        }
    }

    public static String weakPutColliding() {
        return row(() -> new PutWeak(keys(COLLIDING)));
    }

    public static String concurrentSuperThree() {
        return row(() -> new SuperConcurrent(keys("k62 k34 k92")));
    }

    public static String concurrentSuperColliding() {
        return row(() -> new SuperConcurrent(keys(COLLIDING)));
    }

    public static String concurrentEachThree() {
        return row(() -> new EachConcurrent(keys("k62 k34 k92")));
    }

    public static String concurrentSuperTwenty() {
        return row(() -> new SuperConcurrent(many(20)));
    }

    static class OwnConcurrent extends ConcurrentHashMap<String, String> {}

    static String filled(Map<String, String> map) {
        for (String name : "k62 k34 k92".split(" ")) {
            map.put(name, "v");
        }
        return map.toString();
    }

    public static String concurrentPlainPut() {
        return row(() -> filled(new ConcurrentHashMap<>()));
    }

    public static String concurrentSubclassPut() {
        return row(() -> filled(new OwnConcurrent()));
    }

    public static String concurrentPlainCopy() {
        return row(() -> new ConcurrentHashMap<>(keys("k62 k34 k92")));
    }

    static final String TWELVE =
            "k985 k588 k847 k313 k254 k904 k434 k606 k978 k748 k569 k473";

    public static String weakPutTwelve() {
        return row(() -> new PutWeak(keys(TWELVE)));
    }

    public static String concurrentSuperTwelve() {
        return row(() -> new SuperConcurrent(keys(TWELVE)));
    }

    public static String hashtablePutTwelve() {
        return row(() -> new PutTable(keys(TWELVE)));
    }

    public static String hashtablePutSaidSmallest() {
        return row(() -> new PutTable(new Sized(Integer.MIN_VALUE)));
    }

    public static String hashtablePutSaidLargest() {
        return row(() -> new PutTable(new Sized(Integer.MAX_VALUE)));
    }

    public static String hashtablePutSaidQuarter() {
        return row(() -> new PutTable(new Sized(1 << 30)));
    }

    public static String hashtableBoth() {
        return row(() -> new PutBoth(one()));
    }

    public static String treeSetSorted() {
        return row(() -> new AddTreeSet(new TreeSet<>(TWO)));
    }

    public static String treeSetKeys() {
        return row(() -> new AddTreeSet(new TreeMap<>(one()).keySet()));
    }

    public static String treeSetOtherOrder() {
        return row(() -> {
            Set<String> reversed = new TreeSet<>(Comparator.reverseOrder());
            reversed.addAll(TWO);
            return new AddTreeSet(reversed);
        });
    }

    public static String treeMapSorted() {
        return row(() -> new PutTreeMap(new TreeMap<>(one())));
    }

    public static String hashtablePutAllLater() {
        return row(() -> {
            PutTable table = new PutTable(Map.of());
            table.putAll(one());
            return table;
        });
    }

    public static String weakPut() {
        return row(() -> new PutWeak(one()));
    }

    public static String skipMapPut() {
        return row(() -> new PutSkip(one()));
    }

    public static String concurrentPutAll() {
        return row(() -> new PutAllConcurrent(one()));
    }

    public static String linkedListAddAll() {
        return row(() -> new AddAllList(TWO));
    }

    public static String linkedListNull() {
        return row(() -> new AddAllList(null));
    }

    public static String linkedListAddAllAt() {
        return row(() -> new AddAllAtList(TWO));
    }

    public static String arrayDequeAddLast() {
        return row(() -> new LastDeque(TWO));
    }

    public static String arrayListCallsNone() {
        return row(() -> new PlainList(TWO));
    }

    public static String hashMapCallsNone() {
        return row(() -> new PlainMap(one()));
    }

    // The text of a program object given as cause or detail.

    static class Text extends Exception {
        final String text;

        Text(String text) {
            this.text = text;
        }

        @Override
        public String toString() {
            hit("toString");
            return text;
        }
    }

    static class Detail {
        @Override
        public String toString() {
            hit("toString");
            return "D";
        }
    }

    static class Failing extends Exception {
        @Override
        public String toString() {
            throw new IllegalStateException("no text");
        }
    }

    static class Wrapped extends Exception {
        Wrapped(Throwable cause) {
            super(cause);
        }
    }

    public static String causeText() {
        return row(() -> new RuntimeException(new Text("T")).getMessage());
    }

    public static String causeTextNull() {
        return row(() -> new RuntimeException(new Text(null)).getMessage());
    }

    public static String causeThroughSuper() {
        return row(() -> new Wrapped(new Text("T")).getMessage());
    }

    public static String causeWithMessage() {
        return row(() -> new RuntimeException("m", new Text("T")).getMessage());
    }

    public static String causeNull() {
        return row(() -> both(new RuntimeException((Throwable) null)));
    }

    public static String causeFails() {
        return row(() -> new RuntimeException(new Failing()));
    }

    public static String detailText() {
        return row(() -> both(new AssertionError(new Detail())));
    }

    public static String detailThrowable() {
        return row(() -> new AssertionError(new Text("T")).getMessage());
    }

    public static String detailValues() {
        return row(() -> new AssertionError((Object) null).getMessage()
                + new AssertionError((Object) "s").getMessage()
                + new AssertionError((Object) 5).getMessage()
                + new AssertionError(true).getMessage()
                + new AssertionError('c').getMessage()
                + new AssertionError(7L).getMessage()
                + new AssertionError(1.5f).getMessage()
                + new AssertionError(1e-5).getMessage());
    }

    // Messages of single classes.

    public static String unchecked() {
        return row(() -> both(new UncheckedIOException(new IOException("i"))));
    }

    public static String uncheckedNull() {
        return row(() -> both(new UncheckedIOException("m", null)));
    }

    public static String invocationTarget() {
        return row(() -> both(new InvocationTargetException(new Error("b"))));
    }

    public static String undeclared() {
        return row(() -> both(new UndeclaredThrowableException(new Error("b"), "m")));
    }

    public static String initializerError() {
        return row(() -> both(new ExceptionInInitializerError(new Error("b"))));
    }

    public static String indexTexts() {
        return row(() -> new ArrayIndexOutOfBoundsException(3).getMessage()
                + "," + new IndexOutOfBoundsException(4).getMessage()
                + "," + new StringIndexOutOfBoundsException(-5).getMessage());
    }

    public static String formatTexts() {
        return row(() -> new UnknownFormatConversionException("q").getMessage()
                + "," + new DuplicateFormatFlagsException("-").getMessage()
                + "," + new MissingFormatArgumentException("%s").getMessage()
                + "," + new IllegalFormatPrecisionException(2).getMessage()
                + "," + new FormatFlagsConversionMismatchException("#", 'c').getMessage());
    }

    public static String formatNull() {
        return row(() -> new UnknownFormatConversionException(null));
    }

    public static String fileTexts() {
        return row(() -> new FileSystemException("f", "o", "r").getMessage()
                + "," + new AccessDeniedException("f", null, "r").getMessage()
                + "," + new NoSuchFileException(null, null, "r").getMessage()
                + "," + new NoSuchFileException("f").getMessage());
    }

    public static String uriTexts() {
        return row(() -> new URISyntaxException("in", "why", 2).getMessage()
                + "," + new URISyntaxException("in", "why").getMessage());
    }

    public static String uriIndex() {
        return row(() -> new URISyntaxException("in", "why", -2));
    }

    // Arguments the JDK rejects.

    static String rejected(Body... bodies) {
        StringBuilder all = new StringBuilder();
        for (Body body : bodies) {
            all.append(row(body)).append("; ");
        }
        return all.toString();
    }

    public static String queueCapacities() {
        return rejected(
                () -> new ArrayBlockingQueue<>(0),
                () -> new LinkedBlockingQueue<>(0),
                () -> new LinkedBlockingDeque<>(0),
                () -> new PriorityBlockingQueue<>(0),
                () -> new ArrayBlockingQueue<>(2, true).size());
    }

    public static String queueCopies() {
        return rejected(
                () -> new ArrayBlockingQueue<>(1, false, TWO),
                () -> new ArrayBlockingQueue<>(1, false, Arrays.asList("x", null)),
                () -> new ArrayBlockingQueue<>(1, false, Arrays.asList("x", "y", null)),
                () -> new LinkedBlockingQueue<>(Arrays.asList("x", null)),
                () -> new ArrayBlockingQueue<>(2, false, TWO));
    }

    public static String mapCapacities() {
        return rejected(
                () -> new Hashtable<>(-1),
                () -> new Hashtable<>(1, 0f),
                () -> new IdentityHashMap<>(-1),
                () -> new WeakHashMap<>(-1),
                () -> new WeakHashMap<>(1, Float.NaN),
                () -> new ConcurrentHashMap<>(-1),
                () -> new ConcurrentHashMap<>(1, 0.75f, 0));
    }

    public static String nullCopies() {
        return rejected(
                () -> new ArrayList<>((Collection) null),
                () -> new HashSet<>((Collection) null),
                () -> new HashMap<>((Map) null),
                () -> new TreeMap<>((Map) null),
                () -> new TreeSet<>((SortedSet) null),
                () -> new PriorityQueue<>((Collection) null),
                () -> new ConcurrentHashMap<>((Map) null),
                () -> new CopyOnWriteArrayList<>((Object[]) null));
    }

    public static String nullComparator() {
        return row(() -> {
            PriorityQueue<String> queue = new PriorityQueue<>((Comparator<String>) null);
            queue.addAll(List.of("b", "a"));
            return queue.peek();
        });
    }

    public static String streams() {
        return rejected(
                () -> new ByteArrayOutputStream(-1),
                () -> new StringReader(null),
                () -> new StringWriter(-1),
                () -> new BufferedWriter(null),
                () -> new BufferedReader(new StringReader("a"), 0),
                () -> new BufferedInputStream(new ByteArrayInputStream(new byte[1]), 0),
                () -> new File((String) null),
                () -> new File("a", (String) null));
    }

    public static String charsets() {
        OutputStream out = new ByteArrayOutputStream();
        return rejected(
                () -> new OutputStreamWriter(null, "UTF-8"),
                () -> new OutputStreamWriter(out, (String) null),
                () -> new OutputStreamWriter(out, "no charset"),
                () -> new OutputStreamWriter(out, "utf8") != null,
                () -> new PrintStream((OutputStream) null),
                () -> new PrintStream(out, true, "?"),
                () -> new InputStreamReader(new ByteArrayInputStream(new byte[1]), ""));
    }

    public static String charsetCaught() {
        return row(() -> {
            try {
                return new OutputStreamWriter(new ByteArrayOutputStream(), "");
            } catch (IOException caught) {
                return "caught";
            }
        });
    }

    public static String decimals() {
        return row(() -> new BigDecimal((String) null));
    }

    // Constructor references run the same constructors.

    public static String referenceText() {
        Function<Throwable, RuntimeException> make = RuntimeException::new;
        return row(() -> make.apply(new Text("T")).getMessage());
    }

    public static String referenceRejects() {
        IntFunction<Object> make = ArrayBlockingQueue::new;
        return row(() -> make.apply(0));
    }

    public static String referenceSorts() {
        Function<Collection<String>, Set<String>> make = TreeSet::new;
        return row(() -> make.apply(List.of("b", "c", "a")));
    }

    public static String referenceMessage() {
        Function<Throwable, Throwable> make = InvocationTargetException::new;
        return row(() -> both(make.apply(new Error("b"))));
    }

    // Counted: no model holds what Java's object does, or the names Java knows.

    static class SkPlain {}

    static class SkFiltered extends LinkedHashMap<Object, Object> {
        SkFiltered() {
            put("a", 1);
            put("b", null);
        }

        @Override
        public Set<Map.Entry<Object, Object>> entrySet() {
            hit("entrySet");
            Map<Object, Object> shown = new LinkedHashMap<>();
            shown.put("a", 1);
            return shown.entrySet();
        }
    }

    static class SkAdding extends ConcurrentSkipListSet<Object> {
        SkAdding(SortedSet<Object> source) {
            super(source);
        }

        @Override
        public boolean add(Object element) {
            hit("add " + element);
            return super.add(element);
        }
    }

    static class SkCompared extends ConcurrentSkipListSet<Object> {
        @Override
        @SuppressWarnings("unchecked")
        public Comparator<? super Object> comparator() {
            hit("comparator");
            return (Comparator<Object>) (Comparator<?>) Collections.reverseOrder();
        }
    }

    static Map<Object, Object> mixedThenNull() {
        Map<Object, Object> map = new LinkedHashMap<>();
        map.put("a", 1);
        map.put(2, 2);
        map.put("b", null);
        return map;
    }

    public static String skipSetMixedThenNull() {
        return row(() -> new ConcurrentSkipListSet<Object>(Arrays.<Object>asList("a", 1, null)));
    }

    public static String skipSetPlainThenNull() {
        return row(() -> new ConcurrentSkipListSet<Object>(Arrays.<Object>asList(new SkPlain(), null))
                .size());
    }

    public static String skipSetNullFirst() {
        return row(() -> new ConcurrentSkipListSet<Object>(Arrays.<Object>asList(null, "a")));
    }

    public static String skipMapMixedThenNull() {
        return row(() -> new ConcurrentSkipListMap<>(mixedThenNull()));
    }

    public static String skipMapHiddenNull() {
        return row(() -> new ConcurrentSkipListMap<>(new SkFiltered()));
    }

    public static String skipSetSortedCopyAdding() {
        return row(() -> new SkAdding(
                new ConcurrentSkipListSet<>(Arrays.<Object>asList("b", "a"))));
    }

    public static String skipSetSortedCopyComparator() {
        return row(() -> {
            SkCompared source = new SkCompared();
            source.add("a");
            source.add("b");
            ConcurrentSkipListSet<Object> copy =
                    new ConcurrentSkipListSet<>((SortedSet<Object>) source);
            copy.add("c");
            return copy;
        });
    }

    public static String sortedCopy() {
        return row(() -> new ConcurrentSkipListMap<>(new TreeMap<>(one())).size());
    }

    public static String unknownCharset() {
        return row(() -> new OutputStreamWriter(new ByteArrayOutputStream(), "windows-1252") != null);
    }

    public static String priorityNullElement() {
        return row(() -> new PriorityBlockingQueue<>(Arrays.asList("x", null)).size());
    }

    public static String sortedSourceComparator() {
        return row(() -> {
            TreeSet<String> source = new TreeSet<>(Comparator.reverseOrder());
            source.add("a");
            source.add("c");
            return new Reversing(source);
        });
    }

    public static String otherIteratorCopy() {
        return row(() -> {
            return new LinkedBlockingQueue<String>(new OtherIterator());
        });
    }

    public static String unorderedCopy() {
        return row(() -> {
            return new ArrayBlockingQueue<String>(2, false, Set.of("a", "b")).peek().length();
        });
    }

    public static String unorderedOverflow() {
        return row(() -> {
            return new ArrayBlockingQueue<String>(1, false, Set.of("a", "b"));
        });
    }

    public static String detailTextFirst() {
        return row(() -> {
            return both(new LoggedError(new Named()));
        });
    }

    public static String causeTextFirst() {
        return row(() -> {
            return both(new LoggedBootstrap(new Named()));
        });
    }

    public static String causeSetInFill() {
        return row(() -> {
            return both(new Causing("m"));
        });
    }

    public static String causeNulledByNotFound() {
        return row(() -> {
            return both(new NotFound("m"));
        });
    }

    public static String causeNulledByNaming() {
        return row(() -> {
            return new NamingCause("m").getCause();
        });
    }

    public static String causeSetTwice() {
        return row(() -> {
            return both(new CausedTwice(new Error("t")));
        });
    }

    public static String bracesInArgument() {
        return row(() -> {
            return new FormatFlagsConversionMismatchException("{1}", 'x').getMessage();
        });
    }

    public static String parsedDataText() {
        return row(() -> {
            return new java.time.format.DateTimeParseException("m", new Chars(), 0).getMessage();
        });
    }

    public static String xmlParse() {
        return row(() -> {
            return new javax.management.modelmbean.XMLParseException().getMessage()
                    + new javax.management.modelmbean.XMLParseException("m").getMessage();
        });
    }

    public static String saxMessage() {
        return row(() -> {
            return new org.xml.sax.SAXParseException("m", null).getMessage();
        });
    }

    public static String saxText() {
        return row(() -> {
            return new org.xml.sax.SAXParseException("m", null).toString();
        });
    }

    public static String saxPosition() {
        return row(() -> {
            return new org.xml.sax.SAXParseException("m", "p", "s", 3, 4).getMessage();
        });
    }

    public static String delayNullElement() {
        return row(() -> {
            return new DelayQueue<Due>(Arrays.asList(new Due(), null)).size();
        });
    }

    public static String delayOffer() {
        return row(() -> {
            return new Offering(List.of(new Due())).size();
        });
    }

    public static String concurrentNullValue() {
        return row(() -> {
            return new ConcurrentHashMap<>(entry("a", null)).size();
        });
    }

    public static String skipListNullKey() {
        return row(() -> {
            return new ConcurrentSkipListMap<>(entry(null, "1")).size();
        });
    }

    public static String hashtableNullValue() {
        return row(() -> {
            return new Hashtable<>(entry("a", null)).size();
        });
    }

    public static String emptyIdentitySource() {
        return row(() -> {
            return new SizedOnce(new Entries()).size();
        });
    }

    public static String emptySortedSource() {
        return row(() -> {
            return new Adding(new Compared()).size();
        });
    }

    public static String dequeAddLast() {
        return row(() -> {
            Deque<String> deque = new ArrayDeque<>();
            deque.addLast("x");
            return deque;
        });
    }

    // A copy reads its source the way the JDK's body does, through the source's overrides.

    /** Stores `a` and `null`; `forEach` and `iterator` show `only`. */
    static class Showing extends ArrayList<String> {
        Showing() {
            add("a");
            add(null);
        }

        @Override
        public void forEach(Consumer<? super String> action) {
            hit("forEach");
            action.accept("only");
        }

        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("only").iterator();
        }
    }

    static class EachOnly extends ArrayList<String> {
        EachOnly() {
            add("a");
        }

        @Override
        public void forEach(Consumer<? super String> action) {
            hit("forEach");
            action.accept("x");
            action.accept("y");
        }
    }

    static class EachNull extends ArrayList<String> {
        EachNull() {
            add("a");
        }

        @Override
        public void forEach(Consumer<? super String> action) {
            hit("forEach");
            action.accept("x");
            action.accept(null);
        }
    }

    /** `ArrayList.forEach` reads the storage, so only `iterator` callers see `z`. */
    static class IteratorOnly extends ArrayList<String> {
        IteratorOnly() {
            add("a");
        }

        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("z").iterator();
        }
    }

    /** `LinkedList` inherits `Iterable.forEach`, which asks `iterator`. */
    static class LinkedShowing extends LinkedList<String> {
        LinkedShowing() {
            add("a");
        }

        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("z").iterator();
        }
    }

    static class Measured extends ArrayList<String> {
        Measured() {
            add("b");
            add("a");
        }

        @Override
        public int size() {
            hit("size");
            return super.size();
        }
    }

    static class Own extends AbstractCollection<String> {
        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("o", "p").iterator();
        }

        @Override
        public int size() {
            hit("size");
            return 2;
        }
    }

    static class AddingSet extends HashSet<String> {
        AddingSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean add(String element) {
            hit("add:" + element);
            return super.add(element);
        }
    }

    static class WholeSet extends LinkedHashSet<String> {
        WholeSet(Collection<String> source) {
            super(source);
        }

        @Override
        public boolean addAll(Collection<? extends String> source) {
            hit("addAll");
            return super.addAll(source);
        }
    }

    static String grown(Deque<String> deque) {
        deque.addFirst("first");
        deque.addLast("last");
        return deque + " " + deque.size();
    }

    public static String lastShowing() {
        return row(() -> new LastDeque(new Showing()));
    }

    public static String plainShowing() {
        return row(() -> grown(new ArrayDeque<>(new Showing())));
    }

    public static String lastEachOnly() {
        return row(() -> grown(new LastDeque(new EachOnly())));
    }

    public static String plainEachOnly() {
        return row(() -> new ArrayDeque<>(new EachOnly()));
    }

    public static String lastEachNull() {
        return row(() -> new LastDeque(new EachNull()));
    }

    public static String plainEachNull() {
        return row(() -> new ArrayDeque<>(new EachNull()));
    }

    public static String lastIteratorOnly() {
        return row(() -> new LastDeque(new IteratorOnly()));
    }

    public static String plainIteratorOnly() {
        return row(() -> new ArrayDeque<>(new IteratorOnly()));
    }

    public static String lastLinkedShowing() {
        return row(() -> new LastDeque(new LinkedShowing()));
    }

    public static String plainLinkedShowing() {
        return row(() -> new ArrayDeque<>(new LinkedShowing()));
    }

    public static String lastMeasured() {
        return row(() -> new LastDeque(new Measured()));
    }

    public static String plainMeasured() {
        return row(() -> new ArrayDeque<>(new Measured()));
    }

    public static String lastOwn() {
        return row(() -> new LastDeque(new Own()));
    }

    public static String plainOwn() {
        return row(() -> grown(new ArrayDeque<>(new Own())));
    }

    public static String referenceShowing() {
        Function<Collection<String>, Deque<String>> make = ArrayDeque::new;
        return row(() -> make.apply(new Showing()));
    }

    public static String setAddMeasured() {
        return row(() -> new AddingSet(new Measured()));
    }

    public static String setAddAllMeasured() {
        return row(() -> new WholeSet(new Measured()));
    }

    /** `LinkedList.iterator()` is `listIterator()`, so this changes `forEach` too. */
    static class LinkedListing extends LinkedList<String> {
        LinkedListing() {
            add("a");
        }

        @Override
        public ListIterator<String> listIterator(int index) {
            hit("listIterator");
            return new ArrayList<>(List.of("z")).listIterator();
        }
    }

    /** `Vector.forEach` reads the storage, as `ArrayList`'s does. */
    static class VectorIterator extends Vector<String> {
        VectorIterator() {
            add("a");
        }

        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("z").iterator();
        }
    }

    static class Unchanged extends ArrayList<String> {
        Unchanged() {
            add("b");
            add("a");
        }
    }

    public static String lastLinkedListing() {
        return row(() -> new LastDeque(new LinkedListing()));
    }

    public static String plainLinkedListing() {
        return row(() -> new ArrayDeque<>(new LinkedListing()));
    }

    public static String lastVectorIterator() {
        return row(() -> new LastDeque(new VectorIterator()));
    }

    public static String plainVectorIterator() {
        return row(() -> new ArrayDeque<>(new VectorIterator()));
    }

    public static String lastUnchanged() {
        return row(() -> new LastDeque(new Unchanged()));
    }

    public static String plainUnchanged() {
        return row(() -> grown(new ArrayDeque<>(new Unchanged())));
    }

    public static String lastViewShowing() {
        return row(() -> new LastDeque(Collections.unmodifiableList(new Showing())));
    }

    public static String setAddShowing() {
        return row(() -> new AddingSet(new IteratorOnly()));
    }

    static <C extends Collection<String>> C filled(C made) {
        made.add("b");
        made.add("a");
        made.add("c");
        return made;
    }

    // No `row` around each copy: a test thread nests only a few jar frames.
    static String copies(List<Supplier<Collection<String>>> sources) {
        log.setLength(0);
        StringBuilder all = new StringBuilder();
        for (Supplier<Collection<String>> source : sources) {
            all.append(new LastDeque(source.get()));
        }
        return log + "-> " + all;
    }

    static Map<String, String> sorted() {
        Map<String, String> map = new TreeMap<>();
        map.put("b", "2");
        map.put("a", "1");
        return map;
    }

    public static String lastFromLists() {
        return copies(List.of(
                () -> filled(new ArrayList<>()),
                () -> filled(new LinkedList<>()),
                () -> filled(new Vector<>()),
                () -> filled(new Stack<>()),
                () -> filled(new CopyOnWriteArrayList<>()),
                () -> List.of("b", "a"),
                () -> Arrays.asList("b", "a"),
                () -> filled(new ArrayList<>()).subList(1, 3),
                () -> Collections.emptyList(),
                () -> Collections.singletonList("s")));
    }

    public static String lastFromQueuesAndSorted() {
        return copies(List.of(
                () -> filled(new ArrayDeque<>()),
                () -> filled(new PriorityQueue<>()),
                () -> filled(new ConcurrentLinkedQueue<>()),
                () -> filled(new LinkedBlockingQueue<>()),
                () -> filled(new ArrayBlockingQueue<>(3)),
                () -> filled(new TreeSet<>()),
                () -> filled(new LinkedHashSet<>()),
                () -> sorted().keySet(),
                () -> sorted().values()));
    }

    static class Plain extends LinkedList<String> {}

    static class PlainTree extends TreeSet<String> {}

    static class PlainQueue extends ArrayDeque<String> {}

    static class Indexed extends AbstractList<String> {
        @Override
        public String get(int index) {
            hit("get");
            return "i" + index;
        }

        @Override
        public int size() {
            return 2;
        }
    }

    public static String lastFromSubclasses() {
        return copies(List.of(
                () -> filled(new Plain()),
                () -> filled(new PlainTree()),
                () -> filled(new PlainQueue()),
                () -> new Indexed()));
    }

    public static String plainFromSubclasses() {
        return row(() -> "" + new ArrayDeque<>(filled(new Plain()))
                + new ArrayDeque<>(filled(new PlainTree()))
                + new ArrayDeque<>(filled(new PlainQueue()))
                + new ArrayDeque<>(new Indexed()));
    }

    static class Closing extends ArrayList<String> {
        @Override
        public void forEach(Consumer<? super String> action) {
            throw new IllegalStateException("closed");
        }
    }

    public static String plainRefusing() {
        return row(() -> new ArrayDeque<String>(new Closing()));
    }

    public static void main(String[] args) throws Exception {
        for (String name : args) {
            System.out.println(name + "=" + Probe.class.getMethod(name).invoke(null));
        }
    }

    static class KeptCause extends javax.xml.stream.XMLStreamException {
        @Override
        public synchronized Throwable fillInStackTrace() {
            initCause(new IllegalStateException("kept"));
            return this;
        }
    }

    static class Positioned extends org.xml.sax.SAXParseException {
        Positioned() {
            super("m", "p", "s", 3, 4);
        }
    }

    static class PassingPut extends java.util.concurrent.ConcurrentSkipListMap<String, String> {
        PassingPut(java.util.Map<String, String> source) {
            super(source);
        }

        @Override
        public String put(String key, String value) {
            return super.put(key, value);
        }
    }

    public static String xmlCauseKept() {
        Throwable cause = new KeptCause().getCause();
        return cause == null ? "none" : cause.getMessage();
    }

    public static String saxSubclassText() {
        return new Positioned().toString();
    }

    static class Restated extends Positioned {
        @Override
        public String toString() {
            return super.toString();
        }
    }

    public static String saxSuperText() {
        return new Restated().toString();
    }

    public static String skipListPutNull() {
        java.util.Map<String, String> source = new java.util.HashMap<>();
        source.put("a", null);
        try {
            new PassingPut(source);
            return "copied";
        } catch (NullPointerException e) {
            return "threw";
        }
    }

    /** `PriorityBlockingQueue.forEach` walks its heap, not the order of the insertions. */
    static class HeapOrdered extends java.util.concurrent.PriorityBlockingQueue<String> {
        HeapOrdered() {
            add("c");
            add("b");
            add("a");
            add("d");
        }

        @Override
        public Iterator<String> iterator() {
            hit("iterator");
            return List.of("z").iterator();
        }
    }

    public static String heapOrderedEach() {
        return row(() -> {
            StringBuilder seen = new StringBuilder();
            new HeapOrdered().forEach(element -> seen.append(element));
            return seen.toString();
        });
    }

    public static String heapOrderedCopy() {
        return row(() -> new ArrayDeque<String>(new HeapOrdered()));
    }
}
