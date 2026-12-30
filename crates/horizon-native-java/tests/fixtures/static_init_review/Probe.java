package demo;
import java.lang.annotation.*;
import java.util.*;
import java.util.function.*;
import java.lang.invoke.*;
public class Probe {
    static List<String> g = new ArrayList<>(List.of("x", "y"));
    static int bad(String s) { g.add(s); throw new IllegalStateException(s); }
    static int note(String s) { g.add(s); return 1; }
    static Object give() { g.clear(); return "g"; }
    static String at(Object o) { return o + "|" + g; }
    // 1: resolution order
    public static String hiddenProtected() { return at(demo.pa.PA.Child.F); }
    public static String inheritedPublic() { return at(demo.pa.PA.PubChild.F); }
    public static String hiddenPackage() { return at(demo.pa.PA.PkChild.F); }
    static class Sub extends demo.pa.PA.SubChild { static Object read() { return F; } }
    public static String protectedFromSub() { return at(Sub.read()); }
    static class PkgParent { static Object F = "pkg"; }
    static class PkgChild extends PkgParent implements lib.L.EmptyC { }
    public static String packageSame() { return at(PkgChild.F); }
    static class ProParent { protected static Object F = "pro"; }
    static class ProChild extends ProParent implements lib.L.EmptyC { }
    public static String protectedSame() { return at(ProChild.F); }
    // 2: only the declaring class
    interface FieldsChild extends lib.L.FieldsO { int BAD = bad("child"); }
    public static String inheritedInterfaceField() { return at(FieldsChild.F); }
    static class ThrowParent { static int B = bad("parent"); }
    static class Q extends ThrowParent implements lib.L.FieldsQ { }
    public static String superThrows() { return at(Q.F); }
    static class PutSub extends lib.L.PutBase { static int N = note("putsub"); }
    public static String putInherited() { PutSub.X = 5; return at(PutSub.X); }
    static class DP { static Object V = "v"; }
    static class DC extends DP { static int N = note("dc"); }
    public static String jarInherited() { return at(DC.V); }
    static class Own extends DP { static Object W = "w"; static int N = note("own"); }
    public static String ownField() { return at(Own.W); }
    // 3: enum defaults
    enum Thrower { A; static { bad("thrower"); } }
    enum Noter { A; static { note("noter"); } }
    enum FaceEnum implements lib.L.OmFace { A }
    @Retention(RetentionPolicy.RUNTIME) @interface DefA { Thrower a() default Thrower.A; lib.L.OmEnum b() default lib.L.OmEnum.A; }
    @DefA static class UsesA { }
    public static String defaultsOmitted() { try { return at(UsesA.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass()); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DefB { FaceEnum a() default FaceEnum.A; Noter b() default Noter.A; }
    @DefB static class UsesB { }
    public static String defaultsFace() { return at(UsesB.class.isAnnotationPresent(Deprecated.class)); }
    interface Inert { Object F = note("inert"); }
    enum InertEnum implements Inert { A }
    enum Plain { A }
    @Retention(RetentionPolicy.RUNTIME) @interface DefC { InertEnum a() default InertEnum.A; Noter2 b() default Noter2.A; }
    enum Noter2 { A; static { note("noter2"); } }
    @DefC static class UsesC { }
    public static String defaultsInert() { return at(UsesC.class.isAnnotationPresent(Deprecated.class)); }
    // 4: omitted annotation interface and superclass
    @lib.L.OmAnn static class UsesOm { }
    public static String omittedAnnotation() { return at(UsesOm.class.isAnnotationPresent(Deprecated.class)); }
    static class SubOm extends lib.L.OmSuper { }
    public static String omittedSuper() { return at(SubOm.class.getDeclaredAnnotations().length); }
    public static String omittedSuperGet() { return at(SubOm.class.getAnnotation(Deprecated.class)); }
    @lib.L.OmAnn4 static class UsesOm4 { @lib.L.OmAnn4 public int f; }
    public static String omittedOnField() throws Exception { return at(UsesOm4.class.getField("f").isAnnotationPresent(Deprecated.class)); }
    // 5: initializers that can throw or never settle
    enum LowNull { A(null); final String s; LowNull(String s) { this.s = s.toLowerCase(); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DefD { LowNull a() default LowNull.A; Noter3 b() default Noter3.A; }
    enum Noter3 { A; static { note("noter3"); } }
    @DefD static class UsesD { }
    public static String defaultsLowNull() { try { return at(UsesD.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum Cycle { A; static int f(int n) { return g(n); } static int g(int n) { return f(n); } static final int V = f(1); }
    @Retention(RetentionPolicy.RUNTIME) @interface DefE { Cycle a() default Cycle.A; Noter4 b() default Noter4.A; }
    enum Noter4 { A; static { note("noter4"); } }
    enum LowName { A, B; final String s = name().toLowerCase(Locale.ROOT); final int o = ordinal(); final String t = "k" + s; final int[] arr = {1, 2}; }
    @Retention(RetentionPolicy.RUNTIME) @interface DefF { LowName a() default LowName.A; Noter5 b() default Noter5.A; }
    enum Noter5 { A; static { note("noter5"); } }
    @DefF static class UsesF { }
    public static String defaultsLowName() { return at(UsesF.class.isAnnotationPresent(Deprecated.class)); }
    enum Bounds { A; static final int[] X = new int[1]; static { X[3] = 1; } }
    @Retention(RetentionPolicy.RUNTIME) @interface DefG { Bounds a() default Bounds.A; Noter6 b() default Noter6.A; }
    enum Noter6 { A; static { note("noter6"); } }
    @DefG static class UsesG { }
    public static String defaultsBounds() { try { return at(UsesG.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum Body { A { int v() { return 1; } }, B("q", 3L) { int v() { return 2; } }; String s; long l; Body() { this("z", 1L); } Body(String s, long l) { this.s = s; this.l = l; } abstract int v(); }
    @Retention(RetentionPolicy.RUNTIME) @interface DefH { Body a() default Body.A; Noter7 b() default Noter7.A; }
    enum Noter7 { A; static { note("noter7"); } }
    @DefH static class UsesH { }
    public static String defaultsBody() { return at(UsesH.class.isAnnotationPresent(Deprecated.class)); }
    // 6: reflective metafactory
    interface SamDef { Object F = give(); void run(); default int d() { return 1; } }
    interface SamBad { Object F = bad("sam"); void run(); default int d() { return 1; } }
    interface SamPlain { Object F = give(); void run(); }
    interface SamBad2 { Object F = bad("sam2"); void run(); default int d() { return 1; } }
    public static void target() { }
    static CallSite site(Class<?> sam) throws Throwable {
        MethodHandles.Lookup l = MethodHandles.lookup(); MethodType v = MethodType.methodType(void.class);
        return LambdaMetafactory.metafactory(l, "run", MethodType.methodType(sam), v, l.findStatic(Probe.class, "target", v), v);
    }
    public static String metaDefault() throws Throwable { site(SamDef.class); return at("m"); }
    public static String metaPlain() throws Throwable { site(SamPlain.class); return at("m"); }
    static String chain(Throwable t) { StringBuilder b = new StringBuilder(); for (; t != null; t = t.getCause()) b.append(t).append(" < "); return b.toString(); }
    public static String metaBad() { try { site(SamBad.class); return at("m"); } catch (Throwable t) { return at(t.getClass().getName()); } }
    public static String metaBadChain() { try { site(SamBad2.class); return at("m"); } catch (Throwable t) { return at(chain(t)); } }
    // 8: a cause whose message the runtime does not know
    static String none() { return null; }
    static Object nullText() { String s = none(); return s.length(); }
    interface Npe { Object F = nullText(); void run(); default int d() { return 1; } }
    public static String lambdaNpe() { try { Npe n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static Object neg() { return new int[-g.size()]; }
    interface Neg { Object F = neg(); void run(); default int d() { return 1; } }
    public static String lambdaNeg() { try { Neg n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static Object next() { return Collections.emptyIterator().next(); }
    interface Nse { Object F = next(); void run(); default int d() { return 1; } }
    public static String lambdaNse() { try { Nse n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static Object plainThrow() { throw new IllegalStateException(); }
    interface Ise { Object F = plainThrow(); void run(); default int d() { return 1; } }
    public static String lambdaIse() { try { Ise n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static Object cast() { Object o = g; return (Integer) o; }
    interface Cce { Object F = cast(); void run(); default int d() { return 1; } }
    public static String lambdaCce() { try { Cce n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static Object err() { throw new AssertionError(); }
    interface Err { Object F = err(); void run(); default int d() { return 1; } }
    public static String lambdaPlainError() { try { Err n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    static int deep(int n) { return deep(n + 1) + 1; }
    interface Deep { Object F = deep(0); void run(); default int d() { return 1; } }
    public static String lambdaDeep() { try { Deep n = () -> { }; return at("m"); } catch (Throwable t) { return at(t.getMessage()); } }
    // 9: what an enum's code can throw, followed on its stack
    enum SOwnParam { A(null), B(A); final Object below; SOwnParam(SOwnParam below) { this.below = below; } }
    enum NSOwnParam { A; static { note("OwnParam"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSOwnParam { SOwnParam a() default SOwnParam.A; NSOwnParam b() default NSOwnParam.A; }
    @DSOwnParam static class USOwnParam { }
    public static String shapeOwnParam() { try { return at(USOwnParam.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SOwnOther { A(null), B(A); int o; SOwnOther(SOwnOther p) { if (p != null) p.o = 3; } }
    enum NSOwnOther { A; static { note("OwnOther"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSOwnOther { SOwnOther a() default SOwnOther.A; NSOwnOther b() default NSOwnOther.A; }
    @DSOwnOther static class USOwnOther { }
    public static String shapeOwnOther() { try { return at(USOwnOther.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SChained { A(1), B(-1); int s, t; SChained(int n) { this.s = n > 0 ? 1 : 2; this.t = this.s + 1; } }
    enum NSChained { A; static { note("Chained"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSChained { SChained a() default SChained.A; NSChained b() default NSChained.A; }
    @DSChained static class USChained { }
    public static String shapeChained() { try { return at(USChained.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SMask { A(1), B(-1); boolean neg; int mask; SMask(int n) { this.neg = n < 0; this.mask = 1 << ordinal(); } }
    enum NSMask { A; static { note("Mask"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSMask { SMask a() default SMask.A; NSMask b() default NSMask.A; }
    @DSMask static class USMask { }
    public static String shapeMask() { try { return at(USMask.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SKey { A(1), B(-1); boolean neg; String key; SKey(int n) { this.neg = n < 0; this.key = name().toLowerCase(Locale.ROOT); } }
    enum NSKey { A; static { note("Key"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSKey { SKey a() default SKey.A; NSKey b() default NSKey.A; }
    @DSKey static class USKey { }
    public static String shapeKey() { try { return at(USKey.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SLocalText { A("p"), B("q"); String s; SLocalText(String s) { String v = s; this.s = v; } }
    enum NSLocalText { A; static { note("LocalText"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSLocalText { SLocalText a() default SLocalText.A; NSLocalText b() default NSLocalText.A; }
    @DSLocalText static class USLocalText { }
    public static String shapeLocalText() { try { return at(USLocalText.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SStaticOrdinal { A, B; static final int N = B.ordinal(); }
    enum NSStaticOrdinal { A; static { note("StaticOrdinal"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSStaticOrdinal { SStaticOrdinal a() default SStaticOrdinal.A; NSStaticOrdinal b() default NSStaticOrdinal.A; }
    @DSStaticOrdinal static class USStaticOrdinal { }
    public static String shapeStaticOrdinal() { try { return at(USStaticOrdinal.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SAlias { A, B; static final SAlias LAST = B; static final String K = LAST.name(); }
    enum NSAlias { A; static { note("Alias"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSAlias { SAlias a() default SAlias.A; NSAlias b() default NSAlias.A; }
    @DSAlias static class USAlias { }
    public static String shapeAlias() { try { return at(USAlias.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SLoop { A, B; static final int[] W = { 1, 2 }; static int sum; static { for (int i = 0; i < 3; i++) sum += i; } }
    enum NSLoop { A; static { note("Loop"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSLoop { SLoop a() default SLoop.A; NSLoop b() default NSLoop.A; }
    @DSLoop static class USLoop { }
    public static String shapeLoop() { try { return at(USLoop.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SSwitch { A(1), B(5); int v; SSwitch(int n) { switch (n) { case 1: v = 3; break; case 5: v = 4; break; default: v = 5; } } }
    enum NSSwitch { A; static { note("Switch"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSSwitch { SSwitch a() default SSwitch.A; NSSwitch b() default NSSwitch.A; }
    @DSSwitch static class USSwitch { }
    public static String shapeSwitch() { try { return at(USSwitch.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SWide { A(2L, 1.5), B(3L, 2.5); long l; double d; static final long[] L = { 1L, 2L }; static final double[] D = { 1, 2 }; SWide(long l, double d) { this.l = l * 2 + 1; this.d = -d / 2; } }
    enum NSWide { A; static { note("Wide"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSWide { SWide a() default SWide.A; NSWide b() default NSWide.A; }
    @DSWide static class USWide { }
    public static String shapeWide() { try { return at(USWide.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SPastEnd { A; static { new int[] { 0 }[3] = 1; } }
    enum NSPastEnd { A; static { note("PastEnd"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSPastEnd { SPastEnd a() default SPastEnd.A; NSPastEnd b() default NSPastEnd.A; }
    @DSPastEnd static class USPastEnd { }
    public static String shapePastEnd() { try { return at(USPastEnd.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SBelowZero { A; static { new int[] { 0 }[-1] = 1; } }
    enum NSBelowZero { A; static { note("BelowZero"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSBelowZero { SBelowZero a() default SBelowZero.A; NSBelowZero b() default NSBelowZero.A; }
    @DSBelowZero static class USBelowZero { }
    public static String shapeBelowZero() { try { return at(USBelowZero.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNullParam { A(null); int n; SNullParam(SNullParam p) { this.n = p.ordinal(); } }
    enum NSNullParam { A; static { note("NullParam"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNullParam { SNullParam a() default SNullParam.A; NSNullParam b() default NSNullParam.A; }
    @DSNullParam static class USNullParam { }
    public static String shapeNullParam() { try { return at(USNullParam.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNullField { A; static SNullField late; static final int N = late.ordinal(); }
    enum NSNullField { A; static { note("NullField"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNullField { SNullField a() default SNullField.A; NSNullField b() default NSNullField.A; }
    @DSNullField static class USNullField { }
    public static String shapeNullField() { try { return at(USNullField.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNotYet { A; static int n = late(); static final SNotYet LATE = A; static int late() { return LATE.ordinal(); } }
    enum NSNotYet { A; static { note("NotYet"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNotYet { SNotYet a() default SNotYet.A; NSNotYet b() default NSNotYet.A; }
    @DSNotYet static class USNotYet { }
    public static String shapeNotYet() { try { return at(USNotYet.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNullPick { A(0); String s; SNullPick(int n) { SNullPick e = n > 0 ? this : null; this.s = e.name(); } }
    enum NSNullPick { A; static { note("NullPick"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNullPick { SNullPick a() default SNullPick.A; NSNullPick b() default NSNullPick.A; }
    @DSNullPick static class USNullPick { }
    public static String shapeNullPick() { try { return at(USNullPick.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNullOther { A(null); int o; SNullOther(SNullOther p) { p.o = 3; } }
    enum NSNullOther { A; static { note("NullOther"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNullOther { SNullOther a() default SNullOther.A; NSNullOther b() default NSNullOther.A; }
    @DSNullOther static class USNullOther { }
    public static String shapeNullOther() { try { return at(USNullOther.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNullText { A(null); String s; SNullText(String t) { this.s = t.toLowerCase(); } }
    enum NSNullText { A; static { note("NullText"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNullText { SNullText a() default SNullText.A; NSNullText b() default NSNullText.A; }
    @DSNullText static class USNullText { }
    public static String shapeNullText() { try { return at(USNullText.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SLoopPast { A; static { int[] w = new int[2]; for (int i = 0; i < 3; i++) w[i] = i; } }
    enum NSLoopPast { A; static { note("LoopPast"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSLoopPast { SLoopPast a() default SLoopPast.A; NSLoopPast b() default NSLoopPast.A; }
    @DSLoopPast static class USLoopPast { }
    public static String shapeLoopPast() { try { return at(USLoopPast.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    enum SNegative { A; static final int[] X = new int[-1]; }
    enum NSNegative { A; static { note("Negative"); } }
    @Retention(RetentionPolicy.RUNTIME) @interface DSNegative { SNegative a() default SNegative.A; NSNegative b() default NSNegative.A; }
    @DSNegative static class USNegative { }
    public static String shapeNegative() { try { return at(USNegative.class.isAnnotationPresent(Deprecated.class)); } catch (Throwable t) { return at(t.getClass().getName()); } }
    // 10: a reflective metafactory call that does not link initializes nothing
    static CallSite link(MethodType factory, MethodType sam, String target, MethodType type) throws Throwable {
        MethodHandles.Lookup l = MethodHandles.lookup();
        return LambdaMetafactory.metafactory(l, "run", factory, sam, l.findStatic(Probe.class, target, type), sam);
    }
    static String linked(MethodType factory, MethodType sam, String target, MethodType type) {
        try { link(factory, sam, target, type); return at("m"); } catch (Throwable t) { return at(t.getClass().getName()); }
    }
    static MethodType type(Class<?> result, Class<?>... parameters) { return MethodType.methodType(result, parameters); }
    interface SamA { Object F = bad("samA"); void run(); default int d() { return 1; } }
    interface SamB { Object F = note("samB"); void run(); default int d() { return 1; } }
    interface SamC { Object F = bad("samC"); void run(); default int d() { return 1; } }
    interface SamD { Object F = note("samD"); int run(int n); default int d() { return 1; } }
    interface SamE { Object F = note("samE"); Object run(String s); default int d() { return 1; } }
    interface SamF { Object F = bad("samF"); void run(Object s); default int d() { return 1; } }
    interface SamG { Object F = note("samG"); void run(); default int d() { return 1; } }
    interface SamH { Object F = bad("samH"); int run(); default int d() { return 1; } }
    static class NotFace { static { note("notFace"); } }
    static void two(int a, int b) { }
    static long widened(long n) { return n; }
    static int plain(Integer n) { return n; }
    static int length(Object o) { return 1; }
    static void text(String s) { }
    static void held(List<?> l) { }
    public static String linkCount() { return linked(type(SamA.class), type(void.class), "two", type(void.class, int.class, int.class)); }
    public static String linkCaptures() { return linked(type(SamB.class, int.class, int.class), type(void.class), "two", type(void.class, int.class, int.class)); }
    public static String linkClass() { return linked(type(NotFace.class), type(void.class), "target", type(void.class)); }
    public static String linkString() { return linked(type(String.class), type(void.class), "target", type(void.class)); }
    public static String linkNarrow() { return linked(type(SamC.class, long.class, int.class), type(void.class), "two", type(void.class, int.class, int.class)); }
    public static String linkBoxed() { return linked(type(SamD.class), type(int.class, int.class), "plain", type(int.class, Integer.class)); }
    public static String linkWider() { return linked(type(SamE.class), type(Object.class, String.class), "length", type(int.class, Object.class)); }
    public static String linkSubtype() { return linked(type(SamF.class), type(void.class, Object.class), "text", type(void.class, String.class)); }
    public static String linkHeld() { return linked(type(SamG.class, List.class), type(void.class), "held", type(void.class, List.class)); }
    public static String linkVoid() { return linked(type(SamH.class), type(int.class), "target", type(void.class)); }
    // Prints `row=answer` for every row (public static String method without arguments); rows must catch what they expect.
    public static void main(String[] a) {
        for (var m : Probe.class.getDeclaredMethods()) {
            if (m.getReturnType() != String.class || m.getParameterCount() != 0 || !java.lang.reflect.Modifier.isPublic(m.getModifiers())) continue;
            if (a.length > 0 && !m.getName().equals(a[0])) continue;
            String r; try { r = (String) m.invoke(null); } catch (Throwable t) { r = "THROWN " + (t.getCause() == null ? t : t.getCause()); }
            System.out.println(m.getName() + "=" + ("" + r).replace("\n", "\\n"));
        }
    }
}
