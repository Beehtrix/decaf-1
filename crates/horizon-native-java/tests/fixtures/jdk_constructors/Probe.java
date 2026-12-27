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
import java.util.function.Function;
import java.util.function.IntFunction;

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

    public static String sortedCopy() {
        return row(() -> new ConcurrentSkipListMap<>(new TreeMap<>(one())).size());
    }

    public static String unknownCharset() {
        return row(() -> new OutputStreamWriter(new ByteArrayOutputStream(), "windows-1252") != null);
    }

    public static String priorityNullElement() {
        return row(() -> new PriorityBlockingQueue<>(Arrays.asList("x", null)).size());
    }

    public static void main(String[] args) throws Exception {
        for (String name : args) {
            System.out.println(name + "=" + Probe.class.getMethod(name).invoke(null));
        }
    }
}
