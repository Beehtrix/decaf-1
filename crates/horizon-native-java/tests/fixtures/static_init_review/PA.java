package demo.pa;
public class PA {
    public static class Parent { protected static Object F = "parent"; }
    public static class Child extends Parent implements lib.L.HidesP { }
    public static class PubParent { public static Object F = "pub"; }
    public static class PubChild extends PubParent implements lib.L.EmptyA { }
    public static class PkParent { static Object F = "pk"; }
    public static class PkChild extends PkParent implements lib.L.HidesK { }
    public static class SubParent { protected static Object F = "sub"; }
    public static class SubChild extends SubParent implements lib.L.EmptyB { }
}
