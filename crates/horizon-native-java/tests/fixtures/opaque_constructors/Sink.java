package lib;

import java.util.*;

/** Run by the JDK oracle, left out of the probe jar: its constructors are the opaque code. */
public class Sink {
    static Object kept;

    /** Reaches the program's own static. */
    public Sink() { demo.Probe.global.clear(); }

    /** Changes its argument. */
    public Sink(List<?> list) { list.clear(); }

    /** Changes what its argument holds. */
    public Sink(Map<String, List<String>> map) { map.values().forEach(List::clear); }

    /** Keeps its argument for {@link #flush}. */
    public Sink(Object keep, boolean ignored) { kept = keep; }

    /** Changes its argument, then throws. */
    public Sink(List<?> list, int bad) { list.clear(); throw new IllegalStateException("bad " + bad); }

    /** Changes nothing. */
    public Sink(String text) {}

    public static void flush() { ((List<?>) kept).clear(); }

    /** A superclass whose constructor calls a method the program overrides. */
    public abstract static class Base {
        public Base() { init(); }
        public Base(List<?> list) { list.clear(); }
        protected abstract void init();
    }

    /** A superclass whose constructor sets a field the subclass reads. */
    public static class Named {
        protected String title;
        public Named() { title = "named"; }
    }
}
