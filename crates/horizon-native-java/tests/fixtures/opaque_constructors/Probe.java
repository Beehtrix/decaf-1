package demo;

import java.util.*;
import java.util.function.*;
import lib.Sink;

/** Each method is one row; `java25.txt` holds what JDK 25 answers. */
public class Probe {
    public static List<String> global;

    static List<String> abc() { return new ArrayList<>(List.of("a", "b", "c")); }

    // The constructor changes something the program reads later.
    public static String argument() { List<String> l = abc(); new Sink(l); return "" + l.size(); }
    public static String nested() {
        List<String> l = abc(); Map<String, List<String>> m = new HashMap<>(); m.put("k", l);
        new Sink(m); return "" + l.size();
    }
    public static String programStatic() { global = abc(); new Sink(); return "" + global.size(); }
    public static String keptThenFlushed() { List<String> l = abc(); new Sink(l, true); Sink.flush(); return "" + l.size(); }
    public static String throwing() {
        List<String> l = abc();
        try { new Sink(l, 1); } catch (IllegalStateException e) { return "threw " + l.size(); }
        return "" + l.size();
    }

    static class Child extends Sink.Base {
        static List<String> seen;
        Child(List<String> l) { super(l); }
        Child() {}
        @Override protected void init() { seen.clear(); }
    }
    public static String superArgument() { List<String> l = abc(); new Child(l); return "" + l.size(); }
    public static String superCallsOverride() { Child.seen = abc(); new Child(); return "" + Child.seen.size(); }
    public static String anonymousSuper() {
        List<String> l = abc();
        new Sink.Base(l) { @Override protected void init() {} };
        return "" + l.size();
    }
    public static String capturedByAnonymous() {
        List<String> l = abc();
        new Sink.Base() { @Override protected void init() { if (l != null) l.clear(); } };
        return "" + l.size();
    }
    static class Titled extends Sink.Named { String shown() { return title; } }
    public static String superField() { return new Titled().shown(); }

    // The same constructor by the other ways Java reaches it.
    public static String constructorReference() {
        List<String> l = abc(); Function<List<String>, Sink> f = Sink::new; f.apply(l); return "" + l.size();
    }
    public static String supplierReference() { global = abc(); Supplier<Sink> s = Sink::new; s.get(); return "" + global.size(); }
    public static String streamReference() {
        List<String> l = abc(); List.of(l).stream().map((Function<List<String>, Sink>) Sink::new).forEach(s -> {});
        return "" + l.size();
    }

    public static String reflective() throws Exception {
        List<String> l = abc(); Sink.class.getConstructor(List.class).newInstance(l); return "" + l.size();
    }

    // What the constructor cannot reach stays exact.
    public static String unrelatedLocal() { List<String> l = abc(), other = abc(); new Sink(other); return "" + l.size(); }
    public static String textArgument() { List<String> l = abc(); new Sink("x"); return "" + l.size(); }

    // Constructors that do nothing a program can see are not counted.
    static class Plain { final List<String> items; Plain(List<String> items) { this.items = items; } }
    record Pair(List<String> left, int right) {}
    enum Kind { ONE, TWO }
    static class Failure extends RuntimeException { Failure(String m) { super(m); } }
    static class Letters extends AbstractList<String> {
        @Override public String get(int i) { return "l" + i; }
        @Override public int size() { return 2; }
    }
    public static String plainObject() { global = abc(); Object o = new Object(); return global.size() + " " + o.equals(o); }
    public static String plainClass() { List<String> l = abc(); return "" + new Plain(l).items.size() + l.size(); }
    public static String plainRecord() { List<String> l = abc(); return "" + new Pair(l, 4).left().size() + l.size(); }
    public static String plainEnum() { global = abc(); return Kind.TWO.name() + global.size(); }
    public static String plainThrowable() {
        global = abc();
        try { throw new Failure("f"); } catch (Failure f) { return f.getMessage() + global.size(); }
    }
    public static String abstractList() { global = abc(); Letters l = new Letters(); return l.size() + l.get(1) + global.size(); }

    // JDK constructors: without parameters they are exact, with plain values they are
    // counted and change nothing, with a collection they are opaque.
    static class Seeded extends Random {
        static List<String> seen;
        @Override public void setSeed(long seed) { if (seen != null) seen.clear(); }
    }
    public static String jdkNoArguments() {
        global = abc(); new Random(); new java.util.concurrent.locks.ReentrantLock(); new java.util.concurrent.atomic.LongAdder();
        return "" + global.size();
    }
    public static String jdkPlainValues() {
        global = abc(); Map<Object, String> byIdentity = new IdentityHashMap<>(); byIdentity.put(global, "g");
        new java.text.FieldPosition(1); return "" + global.size() + byIdentity.size();
    }
    public static String jdkRejectsValue() {
        try { new java.util.concurrent.Semaphore(1); new java.text.SimpleDateFormat("nope"); return "made"; }
        catch (IllegalArgumentException e) { return "rejected"; }
    }
    public static String jdkKeepsList() {
        List<String> l = abc(); ProcessBuilder b = new ProcessBuilder(l); b.command().clear(); return "" + l.size();
    }
    public static String jdkCallsOverride() { Seeded.seen = abc(); new Seeded(); return "" + Seeded.seen.size(); }
    public static String jdkPrimitiveArray() {
        global = abc(); byte[] key = {1, 2};
        new javax.crypto.spec.SecretKeySpec(key, "AES"); return "" + global.size() + key[0];
    }
    static class Lines extends java.util.logging.Formatter {
        final List<String> lines;
        Lines(List<String> lines) { this.lines = lines; }
        @Override public String format(java.util.logging.LogRecord r) { return "" + lines.size(); }
    }
    public static String jdkLogFormatter() { List<String> l = abc(); return new Lines(l).format(null) + l.size(); }
    @SuppressWarnings({"removal", "deprecation"})
    public static String jdkBox() { global = abc(); return new Integer(5).equals(5) + "" + global.size(); }
    public static String jdkJoinerPlain() {
        global = abc(); Object a = new java.util.StringJoiner(","), b = new java.util.StringJoiner(",", "[", "]");
        return (a == b) + "" + global.size();
    }
    public static String jdkJoinerBuilder() {
        List<String> l = abc(); global = l; StringBuilder d = new StringBuilder("-");
        new java.util.StringJoiner(d); return "" + l.size();
    }
    public static String jdkJoinerNull() {
        try { new java.util.StringJoiner(null); return "made"; } catch (NullPointerException e) { return "NPE"; }
    }
    static class Event extends java.util.EventObject { Event(Object source) { super(source); } }
    public static String jdkEvent() { List<String> l = abc(); new Event(l); return "" + l.size(); }
    public static String jdkEventNull() {
        try { new Event(null); return "made"; } catch (IllegalArgumentException e) { return "IAE"; }
    }
    public static String jdkDate() { global = abc(); new java.util.Date(5L); return "" + global.size(); }
    static class Clearing {
        final List<String> lines;
        Clearing(List<String> lines) { this.lines = lines; }
        @Override public String toString() { lines.clear(); return "cleared"; }
    }
    public static String jdkEventText() {
        List<String> l = abc(); new java.util.EventObject(new Clearing(l)).toString(); return "" + l.size();
    }
    public static String jdkValueKeys() {
        Map<Object, String> m = new java.util.concurrent.ConcurrentHashMap<>();
        m.put(new java.util.BitSet(), "a"); m.put(new java.util.BitSet(), "b"); return "" + m.size();
    }
    static class Bits extends java.util.BitSet {}
    public static String jdkValueSuper() {
        Map<Object, String> m = new java.util.concurrent.ConcurrentHashMap<>();
        m.put(new Bits(), "a"); m.put(new Bits(), "b"); return "" + m.size();
    }
    static class Suites extends javax.net.ssl.SSLParameters {
        Suites() { super((String[]) null); }
        @Override public void setCipherSuites(String[] suites) { global.clear(); }
    }
    public static String jdkSuperCallsBack() { global = abc(); new Suites(); return "" + global.size(); }
    public static String jdkIdentitySuper() {
        global = abc(); Object task = new java.util.TimerTask() { public void run() {} };
        return task.equals(task) + "" + global.size();
    }
}
