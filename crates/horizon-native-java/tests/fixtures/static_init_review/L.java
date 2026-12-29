package lib;
import java.util.*;
import java.lang.annotation.*;
public class L {
    public static List<String> log = new ArrayList<>(List.of("a", "b"));
    public static Object clear(String v) { log.clear(); return v; }
    public interface HidesP { Object F = clear("hidesP"); }
    public interface HidesK { Object F = clear("hidesK"); }
    public interface EmptyA { }
    public interface EmptyB { }
    public interface EmptyC { }
    public interface FieldsO { Object F = clear("fieldsO"); }
    public interface FieldsQ { Object F = clear("fieldsQ"); }
    public static class PutBase { public static int X = 1; }
    public enum OmEnum { A; static { clear(""); } }
    public enum OmEnum2 { A; static { clear(""); } }
    public enum OmEnum3 { A; static { clear(""); } }
    public enum OmEnum4 { A; static { clear(""); } }
    public interface OmFace { Object F = clear(""); default int d() { return 1; } }
    @Retention(RetentionPolicy.RUNTIME) public @interface OmAnn { OmEnum2 e() default OmEnum2.A; }
    @Retention(RetentionPolicy.RUNTIME) public @interface OmAnn2 { OmEnum3 e() default OmEnum3.A; }
    @OmAnn2 public static class OmSuper { }
    @Retention(RetentionPolicy.RUNTIME) public @interface OmAnn4 { OmEnum4 e() default OmEnum4.A; }
}
