package demo;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.util.AbstractCollection;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Set;
import java.util.function.Supplier;
import java.util.stream.Collector;
import java.util.stream.IntStream;
import java.util.stream.LongStream;
import java.util.stream.Stream;
import lib.Mutator;

public final class Probe {
    public static Object[] objects;
    public static int[] ints;
    public static int[] table;

    public record Box(int[] values) {}

    public static final class Holder {
        public int[] values = {1};
    }

    public static final class Carrier extends RuntimeException {
        public final Object value;

        public Carrier(Object value) {
            this.value = value;
        }
    }

    enum Color {
        RED,
        GREEN
    }

    public static String objectArgument() {
        Object[] a = {"a"};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String intArgument() {
        int[] a = {1};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String objectStatic() {
        objects = new Object[] {"a"};
        ints = new int[] {1};
        Mutator.writeStatics();
        return "" + objects[0];
    }

    public static String intStatic() {
        objects = new Object[] {"a"};
        ints = new int[] {1};
        Mutator.writeStatics();
        return "" + ints[0];
    }

    public static String booleanElement() {
        boolean[] a = {true};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String byteElement() {
        byte[] a = {1};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String charElement() {
        char[] a = {'a'};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String shortElement() {
        short[] a = {1};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String longElement() {
        long[] a = {1L};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String floatElement() {
        float[] a = {1.5f};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String doubleElement() {
        double[] a = {1.5};
        Mutator.write(a);
        return "" + a[0];
    }

    public static String innerWritten() {
        int[][] grid = {{1}};
        Mutator.writeInner(grid);
        return "" + grid[0][0];
    }

    public static String innerReplaced() {
        int[][] grid = {{1}};
        Mutator.replaceInner(grid);
        return "" + grid[0][0];
    }

    public static String innerHeld() {
        int[] inner = {1};
        int[][] grid = {inner};
        Mutator.writeInner(grid);
        return "" + inner[0];
    }

    public static String inRecord() {
        Box box = new Box(new int[] {1});
        Mutator.writeBox(box);
        return "" + box.values()[0];
    }

    public static String inList() {
        List<int[]> list = new ArrayList<>();
        list.add(new int[] {1});
        Mutator.writeList(list);
        return "" + list.get(0)[0];
    }

    public static String inMap() {
        Map<String, int[]> map = new HashMap<>();
        map.put("k", new int[] {1});
        Mutator.writeMap(map);
        return "" + map.get("k")[0];
    }

    public static String inField() {
        Holder holder = new Holder();
        Mutator.writeHolder(holder);
        return "" + holder.values[0];
    }

    public static String inLambda() {
        int[] a = {1};
        Supplier<int[]> supplier = () -> a;
        Mutator.writeCaptured(supplier);
        return "" + a[0];
    }

    public static String asListAfter() {
        Object[] a = {"a"};
        Mutator.write(a);
        List<Object> view = Arrays.asList(a);
        return "" + view.get(0);
    }

    public static String asListBefore() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        return "" + view.get(0);
    }

    public static String asListPassed() {
        Object[] a = {"a"};
        Mutator.writeFirst(Arrays.asList(a));
        return "" + a[0];
    }

    public static String cloned() {
        int[] a = {1};
        Mutator.write(a);
        int[] b = a.clone();
        return "" + b[0];
    }

    public static String copiedOf() {
        int[] a = {1};
        Mutator.write(a);
        int[] b = Arrays.copyOf(a, 2);
        return "" + b[0];
    }

    public static String copiedRange() {
        Object[] a = {"z", "a"};
        Mutator.write(a);
        Object[] b = Arrays.copyOfRange(a, 0, 1);
        return "" + b[0];
    }

    public static String copiedPadding() {
        int[] a = {1};
        Mutator.write(a);
        int[] b = Arrays.copyOf(a, 2);
        return "" + b[1] + "/" + b.length;
    }

    public static String arraycopied() {
        int[] a = {1};
        Mutator.write(a);
        int[] b = new int[2];
        System.arraycopy(a, 0, b, 1, 1);
        return "" + b[1];
    }

    public static String arraycopiedBytes() {
        byte[] a = {1};
        Mutator.write(a);
        byte[] b = new byte[2];
        System.arraycopy(a, 0, b, 1, 1);
        return "" + b[1];
    }

    public static String copiedByHand() {
        byte[] a = {1};
        Mutator.write(a);
        byte[] b = new byte[1];
        for (int i = 0; i < a.length; i++) {
            b[i] = a[i];
        }
        return "" + b[0];
    }

    public static String streamed() {
        int[] a = {1};
        Mutator.write(a);
        return "" + Arrays.stream(a).sum();
    }

    public static String streamedBefore() {
        Object[] a = {"a"};
        Stream<Object> stream = Arrays.stream(a);
        Mutator.write(a);
        return "" + stream.findFirst().get();
    }

    public static String printed() {
        int[] a = {1};
        Mutator.write(a);
        return Arrays.toString(a);
    }

    public static String printedDeep() {
        int[][] grid = {{1}};
        Mutator.writeInner(grid);
        return Arrays.deepToString(grid);
    }

    public static String hashed() {
        int[] a = {1};
        Mutator.write(a);
        return "" + Arrays.hashCode(a);
    }

    public static String equalArrays() {
        int[] a = {1};
        int[] b = {1};
        Mutator.write(a);
        return "" + Arrays.equals(a, b);
    }

    public static String valueOfChars() {
        char[] a = {'a'};
        Mutator.write(a);
        return String.valueOf(a);
    }

    public static String stringOfChars() {
        char[] a = {'a'};
        Mutator.write(a);
        return new String(a);
    }

    public static String stringOfBytes() {
        byte[] a = {65};
        Mutator.writeText(a);
        return new String(a);
    }

    public static String appended() {
        char[] a = {'a'};
        Mutator.write(a);
        return new StringBuilder().append(a).toString();
    }

    public static String formatted() {
        Object[] a = {"a"};
        Mutator.write(a);
        return String.format("%s", a);
    }

    public static String reflected() {
        int[] a = {1};
        Mutator.write(a);
        return "" + java.lang.reflect.Array.get(a, 0);
    }

    public static String reflectiveWrite() {
        int[] a = {1};
        Mutator.writeAny(a);
        return "" + a[0];
    }

    public static String forEach() {
        int[] a = {1};
        Mutator.write(a);
        int sum = 0;
        for (int value : a) {
            sum += value;
        }
        return "" + sum;
    }

    public static String listOf() {
        Object[] a = {"a"};
        Mutator.write(a);
        return List.of(a).toString();
    }

    public static String sorted() {
        int[] a = {3, 1};
        Mutator.write(a);
        a[0] = 9;
        Arrays.sort(a);
        return "" + a[0];
    }

    public static String partlyStored() {
        int[] a = {1, 1};
        Mutator.write(a);
        a[1] = 9;
        return "" + a[0];
    }

    public static String writtenAgain() {
        objects = new Object[] {"a"};
        ints = new int[] {1};
        Mutator.writeStatics();
        ints[0] = 5;
        Mutator.writeStatics();
        return "" + ints[0];
    }

    public static String beyondBound() {
        table = new int[] {1};
        Object[] wide = new Object[5000];
        Mutator.writeBeyondBound(wide);
        return "" + table[0];
    }

    public static String length() {
        int[] a = {1, 2, 3};
        Object[] b = {"a"};
        Mutator.write(a);
        Mutator.write(b);
        return a.length + "/" + b.length + "/" + java.lang.reflect.Array.getLength(a);
    }

    public static String storedAfter() {
        int[] a = {1};
        Mutator.write(a);
        a[0] = 7;
        return "" + a[0];
    }

    public static String storedOtherElement() {
        int[] a = {1, 1};
        Mutator.write(a);
        a[1] = 9;
        return "" + a[1];
    }

    public static String filledAfter() {
        int[] a = {1, 1};
        byte[] b = {1, 1};
        Mutator.write(a);
        Mutator.write(b);
        Arrays.fill(a, 3);
        Arrays.fill(b, (byte) 4);
        return a[0] + a[1] + "/" + (b[0] + b[1]) + "/" + Arrays.toString(a);
    }

    public static String overwrittenByCopy() {
        int[] a = {1, 1};
        byte[] b = {1, 1};
        Mutator.write(a);
        Mutator.write(b);
        System.arraycopy(new int[] {5, 6}, 0, a, 0, 2);
        System.arraycopy(new byte[] {7, 8}, 0, b, 0, 2);
        return Arrays.toString(a) + Arrays.toString(b);
    }

    public static String reusedBuffer() {
        int[] buffer = new int[2];
        String out = "";
        for (int i = 0; i < 3; i++) {
            Mutator.write(buffer);
            buffer[0] = i;
            buffer[1] = i + 1;
            out += buffer[0] + buffer[1];
        }
        return out;
    }

    public static String viewStoredAfter() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        a[0] = "c";
        return "" + view.get(0) + a[0];
    }

    public static String comparedIdentity() {
        Object[] a = {"a"};
        Mutator.write(a);
        return a[0] == "a" ? "same" : "other";
    }

    public static String comparedNull() {
        Object[] a = {null};
        Mutator.write(a);
        return a[0] == null ? "null" : "set";
    }

    public static String typeTest() {
        Object[] a = {Integer.valueOf(1)};
        Mutator.write(a);
        return a[0] instanceof String ? "string" : "other";
    }

    public static String branched() {
        boolean[] a = {true};
        Mutator.write(a);
        return a[0] ? "yes" : "no";
    }

    public static String switched() {
        int[] a = {1};
        Mutator.write(a);
        return switch (a[0]) {
            case 1 -> "one";
            case 2 -> "two";
            default -> "none";
        };
    }

    public static String doubledStore() {
        double[] a = {1.5};
        Mutator.write(a);
        double x;
        double y = x = a[0];
        return "" + (x + y);
    }

    public static String viewContains() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        return "" + view.contains("a");
    }

    public static String viewText() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        return view.toString();
    }

    public static String viewIterated() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Iterator<Object> iterator = view.iterator();
        Mutator.write(a);
        return "" + iterator.next();
    }

    public static String unmodifiableView() {
        Object[] a = {"a"};
        List<Object> view = Collections.unmodifiableList(Arrays.asList(a));
        Mutator.write(a);
        return "" + view.get(0);
    }

    public static String subListView() {
        Object[] a = {"a", "z"};
        List<Object> view = Arrays.asList(a).subList(0, 1);
        Mutator.write(a);
        return "" + view.get(0);
    }

    public static String copiedView() {
        Object[] a = {"a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        return "" + new ArrayList<>(view).get(0);
    }

    public static String viewWrittenAfter() {
        Object[] a = {"a", "a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        a[1] = "d";
        return "" + a[0];
    }

    public static String joined() {
        String[] a = {"a"};
        Mutator.write((Object[]) a);
        return String.join(",", a);
    }

    public static String addedAll() {
        Object[] a = {"a"};
        Mutator.write(a);
        List<Object> list = new ArrayList<>();
        Collections.addAll(list, a);
        return "" + list.get(0);
    }

    public static String inputStream() throws IOException {
        byte[] a = {65};
        ByteArrayInputStream in = new ByteArrayInputStream(a);
        Mutator.writeText(a);
        return "" + in.read();
    }

    public static String bufferedStream() throws IOException {
        byte[] a = {65};
        Mutator.writeText(a);
        ByteArrayInputStream in = new ByteArrayInputStream(a);
        return "" + in.read();
    }

    public static String identityKept() {
        int[] a = {1};
        Mutator.write(a);
        List<int[]> list = new ArrayList<>();
        list.add(a);
        Map<int[], String> map = new HashMap<>();
        map.put(a, "kept");
        return map.get(a) + list.contains(a) + list.indexOf(a) + a.equals(a) + (a.length);
    }

    public static String readInto() throws IOException {
        byte[] a = {1, 1};
        Mutator.write(a);
        new ByteArrayInputStream(new byte[] {7, 8}).read(a);
        return Arrays.toString(a);
    }

    public static String storedIntoView() {
        Object[] a = {"a", "a"};
        List<Object> view = Arrays.asList(a);
        Mutator.write(a);
        a[0] = "c";
        a[1] = "d";
        view.set(1, "e");
        return "" + a[0] + a[1] + view;
    }

    public static String enumSwitch() {
        // The first switch initialises the switch map the callee could reach.
        String before = letter(Color.GREEN);
        Mutator.touch();
        return before + letter(Color.GREEN);
    }

    private static String letter(Color color) {
        return switch (color) {
            case RED -> "r";
            case GREEN -> "g";
        };
    }

    public static String enumValues() {
        Color first = Color.values()[0];
        Mutator.touch();
        return first.name() + Color.values()[1].name() + Color.values().length;
    }

    public static String madeAfter() {
        int[] a = {1};
        Mutator.write(a);
        int[] b = {4};
        return "" + b[0];
    }

    public static String emptyArray() {
        int[] a = new int[0];
        Mutator.touch();
        Mutator.write(new int[1]);
        return Arrays.toString(a) + a.length;
    }

    public static String keptStored() {
        int[] a = {0};
        Mutator.keep(a);
        a[0] = 1;
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptBytes() {
        byte[] a = {0};
        Mutator.keep(a);
        a[0] = 1;
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptStrings() {
        String[] a = {"a"};
        Mutator.keep(a);
        a[0] = "c";
        Mutator.writeKept();
        return a[0];
    }

    public static String keptFilled() {
        int[] a = {0};
        Mutator.keep(a);
        Arrays.fill(a, 1);
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptCopiedInto() {
        int[] a = {0};
        Mutator.keep(a);
        System.arraycopy(new int[] {1}, 0, a, 0, 1);
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptTwice() {
        int[] a = {0};
        Mutator.keep(a);
        a[0] = 1;
        Mutator.writeKept();
        a[0] = 1;
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptElement() {
        Object[] outer = new Object[1];
        Mutator.keep(outer);
        int[] a = {1};
        outer[0] = a;
        Mutator.writeKept();
        return "" + a[0];
    }

    public static String keptStoredAfter() {
        int[] a = {0};
        Mutator.keep(a);
        a[0] = 1;
        return "" + a[0];
    }

    public static String keptPureReader() {
        int[] a = {0};
        Mutator.keep(a);
        a[0] = 1;
        int[] other = {3};
        Mutator.write(new int[1]);
        a[0] = 1;
        return Arrays.toString(other) + a[0];
    }

    public static String keptCollectedOther() {
        int[] a = {0};
        int[] b = {5};
        Mutator.keep(a);
        b[0] = 6;
        Mutator.writeKept();
        return "" + b[0];
    }

    public static String methodReferenceStream() {
        int[] a = {1};
        Stream<int[]> s = Stream.of(a, a);
        Iterable<int[]> it = s::iterator;
        Mutator.writeArrays(it);
        return "" + a[0];
    }

    public static String mappedStream() {
        int[] a = {1};
        Mutator.writeStream(List.of(a).stream().map(x -> x));
        return "" + a[0];
    }

    public static String mapperCapture() {
        int[] a = {1};
        Mutator.writeStream(Stream.of("x").map(x -> a));
        return "" + a[0];
    }

    public static String throwableCause() {
        int[] a = {1};
        Mutator.writeThrown(new RuntimeException("m", new Carrier(a)));
        return "" + a[0];
    }

    public static String throwableSuppressed() {
        int[] a = {1};
        RuntimeException e = new RuntimeException("m");
        e.addSuppressed(new Carrier(a));
        Mutator.writeThrown(e);
        return "" + a[0];
    }

    public static String causeList() {
        List<String> list = new ArrayList<>(List.of("a"));
        Mutator.writeThrown(new RuntimeException("m", new Carrier(list)));
        return list.get(0);
    }

    public static String viewSize() {
        int[] a = {1};
        List<int[]> view = Arrays.asList(a, a);
        Mutator.write(a);
        return "" + view.size() + view.isEmpty() + Arrays.asList(new Object[] {a}).size();
    }

    public static String viewSetStores() {
        String[] a = {"a", "c"};
        List<String> view = Arrays.asList(a);
        Mutator.write((Object[]) a);
        view.set(0, "d");
        return a[0] + view.size();
    }

    public static String viewSetOld() {
        String[] a = {"a"};
        List<String> view = Arrays.asList(a);
        Mutator.write((Object[]) a);
        String old = view.set(0, "d");
        return old;
    }

    public static String builderLength() {
        char[] a = {'a'};
        Mutator.write(a);
        StringBuilder b = new StringBuilder("k");
        b.append(a);
        return "" + b.length();
    }

    public static String stringLength() {
        char[] a = {'a'};
        Mutator.write(a);
        return "" + new String(a).length();
    }

    enum Colour { RED, GREEN }

    // Private tables: the first group never leaves the class.
    private static final int[] TABLE_READ = {1};
    private static final String[] TABLE_NAMES = {"a"};
    private static final int[] TABLE_COPIED = {1, 2};
    private static final Colour[] TABLE_VALUES = Colour.values();
    private static final int[] TABLE_RETURNED = {1};
    private static final int[] TABLE_PASSED = {1};
    private static final int[] TABLE_CAPTURED = {1};
    private static final String[] TABLE_LISTED = {"a"};
    private static final int[][] TABLE_ROWS = {{1}};

    public static String privateTableRead() {
        Mutator.write(new int[1]);
        return "" + TABLE_READ[0] + TABLE_READ.length;
    }

    public static String privateTableStrings() {
        Mutator.write(new Object[1]);
        String all = "";
        for (String name : TABLE_NAMES) {
            all += name;
        }
        return all + TABLE_NAMES[0];
    }

    public static String privateTableCopied() {
        Mutator.write(new int[1]);
        int[] into = new int[2];
        System.arraycopy(TABLE_COPIED, 0, into, 0, 2);
        return "" + TABLE_COPIED.clone()[0] + Arrays.copyOf(TABLE_COPIED, 2)[1] + into[0]
                + Arrays.toString(TABLE_COPIED);
    }

    public static String privateTableOfValues() {
        Mutator.write(new Object[1]);
        return TABLE_VALUES[0].name() + TABLE_VALUES.length;
    }

    private static int[] returnedTable() {
        return TABLE_RETURNED;
    }

    public static String privateTableReturned() {
        Mutator.write(returnedTable());
        return "" + TABLE_RETURNED[0];
    }

    public static String privateTablePassed() {
        Mutator.write(TABLE_PASSED);
        return "" + TABLE_PASSED[0];
    }

    public static String privateTableCaptured() {
        Mutator.writeCaptured(() -> TABLE_CAPTURED);
        return "" + TABLE_CAPTURED[0];
    }

    public static String privateTableListed() {
        Mutator.writeFirst(Arrays.asList((Object[]) TABLE_LISTED));
        return TABLE_LISTED[0];
    }

    public static String privateTableRow() {
        Mutator.write(TABLE_ROWS[0]);
        return "" + TABLE_ROWS[0][0];
    }

    // Only the initializer writes this one.
    private static final int[] TABLE_BUILT = new int[4];
    // The callee writes these through a method of `Probe` it is given.
    private static final int[] TABLE_STORED = {1};
    private static final int[] TABLE_FILLED = {1};
    private static final int[] TABLE_SORTED = {2, 1};
    private static final int[] TABLE_COPIED_INTO = {1};
    private static final String[] TABLE_ALIASED = {"a"};

    static {
        for (int i = 0; i < TABLE_BUILT.length; i++) {
            TABLE_BUILT[i] = i * i;
        }
    }

    public static String privateTableBuilt() {
        Mutator.run(() -> {});
        return "" + TABLE_BUILT[3];
    }

    public static String privateTableStored() {
        Mutator.run(() -> TABLE_STORED[0]++);
        return "" + TABLE_STORED[0];
    }

    public static String privateTableFilled() {
        Mutator.run(() -> Arrays.fill(TABLE_FILLED, 2));
        return "" + TABLE_FILLED[0];
    }

    public static String privateTableSorted() {
        Mutator.run(() -> Arrays.sort(TABLE_SORTED));
        return "" + TABLE_SORTED[0];
    }

    public static String privateTableCopiedInto() {
        Mutator.run(() -> System.arraycopy(new int[] {2}, 0, TABLE_COPIED_INTO, 0, 1));
        return "" + TABLE_COPIED_INTO[0];
    }

    public static String privateTableAliased() {
        Mutator.run(() -> {
            String[] table = TABLE_ALIASED;
            table[0] = "b";
        });
        return TABLE_ALIASED[0];
    }

    public static int[] evilInts = {1};

    static Object[] tainted(Object... a) { Mutator.write(a); return a; }
    static Object evil() { Object[] o = {"a"}; Mutator.evil(o); return o[0]; }
    static char[] chars() { char[] a = {'a'}; Mutator.write(a); return a; }
    static int[] nums() { int[] a = {1}; Mutator.write(a); return a; }
    static char[] hand() { char[] a = chars(), b = new char[1]; b[0] = a[0]; return b; }
    static int[] handInt() { int[] a = nums(), b = new int[1]; b[0] = a[0]; return b; }
    static void poke(int[] a) { a[0] = 2; }
    static MethodHandle pokeHandle() throws Exception { return MethodHandles.lookup().findStatic(Probe.class, "poke", MethodType.methodType(void.class, int[].class)); }

    public static String copyOfNarrow() {
        try { return Arrays.toString(Arrays.copyOf(tainted("a"), 1, String[].class)); } catch (ArrayStoreException e) { return "ASE"; }
    }
    public static String rangeNarrow() {
        try { return Arrays.toString(Arrays.copyOfRange(tainted("a"), 0, 1, String[].class)); } catch (ArrayStoreException e) { return "ASE"; }
    }
    public static String copyNarrowStoredMisfit() {
        Object[] a = tainted("a", "x"); a[0] = Integer.valueOf(1);
        try { return Arrays.toString(Arrays.copyOf(a, 2, String[].class)); } catch (ArrayStoreException e) { return "ASE " + e.getMessage(); }
    }
    public static String copyNarrowLateMisfit() {
        Object[] a = tainted("a", "x"); a[1] = Integer.valueOf(1);
        try { return Arrays.toString(Arrays.copyOf(a, 2, String[].class)); } catch (ArrayStoreException e) { return "ASE"; }
    }
    public static String copyNarrowStoredFits() {
        Object[] a = tainted("a"); a[0] = "c";
        return Arrays.toString(Arrays.copyOf(a, 1, String[].class));
    }
    public static String copyNarrowPlain() {
        try { return Arrays.toString(Arrays.copyOf(new Object[] {1}, 1, String[].class)); } catch (ArrayStoreException e) { return "ASE"; }
    }
    public static String ownValueOf() { Object e = evil(); evilInts = new int[] {1}; String.valueOf(e); return "" + evilInts[0]; }
    public static String ownAppend() { Object e = evil(); evilInts = new int[] {1}; new StringBuilder().append(e); return "" + evilInts[0]; }
    public static String ownToString() { Object e = evil(); evilInts = new int[] {1}; e.toString(); return "" + evilInts[0]; }
    public static String inertUnit() { int[] a = {1}; String.valueOf(java.util.concurrent.TimeUnit.SECONDS); new StringBuilder().append(java.math.RoundingMode.UP); return "" + a[0] + evilInts.length; }
    public static String inertCharset() { byte[] a = {65}; Mutator.write(a); evilInts = new int[] {1}; new String(a, java.nio.charset.StandardCharsets.UTF_8); return "" + evilInts[0]; }
    public static String jdkBigInteger() { evilInts = new int[] {1}; String.valueOf((Object) java.math.BigInteger.ONE); return "" + evilInts[0]; }
    public static String jdkDate() { evilInts = new int[] {1}; String.valueOf((Object) java.time.LocalDate.of(2000, 1, 2)); return "" + evilInts[0]; }
    public static String jdkInstant() { evilInts = new int[] {1}; String.valueOf((Object) java.time.Instant.EPOCH); return "" + evilInts[0]; }
    public static String jdkAppend() { evilInts = new int[] {1}; new StringBuilder().append(java.math.BigInteger.ONE); return "" + evilInts[0]; }
    public static String jdkUriHash() { evilInts = new int[] {1}; java.net.URI.create("a:b").hashCode(); return "" + evilInts[0]; }
    public static String newStringHand() { return new String(hand()); }
    public static String valueOfHand() { return String.valueOf(hand()); }
    public static String sumHand() { return "" + IntStream.of(handInt()).sum(); }
    public static String longHand() { long[] a = {1}; Mutator.write(a); long[] b = new long[1]; b[0] = a[0]; return "" + LongStream.of(b).sum(); }
    public static String selfStore() { int[] a = nums(); a[0] = a[0]; return "" + a[0]; }
    public static String selfStoreText() { char[] a = chars(); a[0] = a[0]; return new String(a); }
    public static String handOverwritten() { char[] b = hand(); b[0] = 'z'; return new String(b); }
    public static String plainCopy() { char[] a = {'a'}, b = new char[1]; b[0] = a[0]; return new String(b) + String.valueOf(b) + IntStream.of(new int[] {3}).sum(); }
    public static String intOfLazy() { int[] a = {1}; IntStream s = IntStream.of(a); Mutator.write(a); return "" + s.findFirst().getAsInt(); }
    public static String longOfLazy() { long[] a = {1}; LongStream s = LongStream.of(a); Mutator.write(a); return "" + s.sum(); }
    public static String intOfOwnStore() { int[] a = {1}; IntStream s = IntStream.of(a); a[0] = 5; return "" + s.findFirst().getAsInt(); }
    public static String intOfMapped() { int[] a = {1}; IntStream s = IntStream.of(a).map(x -> x * 10); Mutator.write(a); return "" + s.sum(); }
    public static String intOfPlain() { int[] a = {3, 1, 2}; return Arrays.toString(IntStream.of(a).sorted().toArray()) + IntStream.of(a).count() + IntStream.of(a).max().getAsInt(); }
    public static String bound() throws Exception { int[] a = {1}; Mutator.call(pokeHandle().bindTo(a)); return "" + a[0]; }
    public static String inserted() throws Exception { int[] a = {1}; Mutator.call(MethodHandles.insertArguments(pokeHandle(), 0, (Object) a)); return "" + a[0]; }
    public static String arrayedHandle() throws Throwable { int[] a = {1}; Mutator.handles(new Object[] {pokeHandle().bindTo(a)}); return "" + a[0]; }
    public static String listedHandle() throws Exception { int[] a = {1}; Mutator.callAll(List.of(pokeHandle().bindTo(a))); return "" + a[0]; }
    public static String built() { int[] a = {1}; Stream.Builder<int[]> b = Stream.builder(); b.add(a); Mutator.builder(b); return "" + a[0]; }
    public static String supplied() { int[] a = {1}; Mutator.supply(Collector.of(() -> a, (x, y) -> {}, (x, y) -> x)); return "" + a[0]; }
    public static String combined() { int[] a = {1}; Mutator.combine(Collector.of(() -> new int[1], (x, y) -> {}, (x, y) -> { a[0] = 2; return a; })); return "" + a[0]; }
    public static String accumulated() { int[] a = {1}; Mutator.finish(Collector.of(() -> 0, (x, y) -> a[0] = 2, (x, y) -> x)); return "" + a[0]; }
    public static String finished() { int[] a = {1}; Mutator.finish(Collector.of(() -> 0, (x, y) -> {}, (x, y) -> x, x -> a[0] = 2)); return "" + a[0]; }
    public static String stagedIterator() { int[] a = {1}; Mutator.iterate(Stream.of(a).map(x -> x).iterator()); return "" + a[0]; }
    public static String stagedIteratorCapture() { int[] a = {1}; Mutator.iterate(Stream.of("x").map(x -> a).iterator()); return "" + a[0]; }
    public static String stagedIteratorPulled() { int[] a = {1}; var it = Stream.of(a, a).filter(x -> true).iterator(); it.hasNext(); Mutator.iterate(it); return "" + a[0]; }
    public static String unreachedBuilder() { int[] a = {1}, c = {3}; Stream.Builder<int[]> b = Stream.builder(); b.add(a); Mutator.builder(b); return "" + c[0]; }
    public static String clonedKept() { int[] a = {1}; Mutator.keep(a); a[0] = 1; int[] b = a.clone(); Mutator.touch(); return "" + b[0]; }
    public static String cloneAfterKeep() { int[] a = {1}; Mutator.keep(a); int[] b = a.clone(); b[0] = 5; Mutator.touch(); return "" + b[0]; }
    public static String cloneThenPassed() { int[] a = {1}; int[] b = a.clone(); Mutator.write(b); return "" + b[0]; }
    public static String toArrayTainted() {
        String[] d = {"q", "r"}; Mutator.write(d);
        var c = new AbstractCollection<String>() { public int size() { return 1; } public Iterator<String> iterator() { return List.of("z").iterator(); } };
        String[] r = c.toArray(d); return r[0] + r[1] + (r == d);
    }
    public static String fillView() { String[] a = {"a"}; List<String> l = Arrays.asList(a); Arrays.fill(a, "z"); return l.get(0) + l; }
    public static String fillRangeView() { Integer[] a = {1, 2}; List<Integer> l = Arrays.asList(a); Arrays.fill(a, 1, 2, 9); return "" + l; }
    public static String fillRangeByte() { byte[] a = {1, 1, 1}; Arrays.fill(a, 1, 2, (byte) 9); return Arrays.toString(a); }
    public static String fillRangeChar() { char[] a = {'a', 'a', 'a'}; Arrays.fill(a, 1, 2, 'z'); return new String(a); }
    public static String fillRangeString() { String[] a = {"a", "a", "a"}; Arrays.fill(a, 1, 2, "z"); return Arrays.toString(a); }
    public static String fillRangeBad() { String[] a = {"a"}; try { Arrays.fill(a, 1, 0, "z"); return "no"; } catch (IllegalArgumentException e) { return e.getMessage(); } }
    public static String sortView() { String[] a = {"b", "a"}; List<String> l = Arrays.asList(a); Arrays.sort(a, Comparator.reverseOrder()); Arrays.sort(a, Comparator.naturalOrder()); return "" + l; }
    public static String keyArray() { int[] a = nums(); Map<Object, String> m = new HashMap<>(); m.put(a, "v"); return m.get(a) + Set.of(a.length).size(); }
    public static String constructedInt() { int[] a = {1}; new Mutator(a); return String.valueOf(a[0]); }
    public static String constructedObject() { String[] a = {"a"}; new Mutator((Object[]) a); return a[0]; }
}
