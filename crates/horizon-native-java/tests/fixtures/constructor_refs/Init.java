package lib;

import java.util.Collection;
import java.util.Map;

/** Left out of the jar, so what it changes is uncertain to the interpreter. */
public class Init {
    public static void clear(Collection<?> source) {
        source.clear();
    }

    public static void clearMap(Map<?, ?> source) {
        source.clear();
    }
}
