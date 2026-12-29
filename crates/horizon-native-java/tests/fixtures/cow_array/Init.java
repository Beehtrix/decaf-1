package lib;

/** Left out of the jar, so what it changes is uncertain to the interpreter. */
public class Init {
    public static void change(Object[] source) {
        source[0] = "changed";
    }
}
