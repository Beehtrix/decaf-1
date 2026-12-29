package demo;

import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;

public class Cow {
    static class Names extends CopyOnWriteArrayList<String> {
        Names(String[] source) {
            super(source);
        }
    }

    record Id(int n) {
    }

    enum Color {
        RED
    }

    public static String listDirect() {
        try {
            String[] source = {"b", "a"}; return "" + new CopyOnWriteArrayList<>(source);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listEmpty() {
        try {
            return "" + new CopyOnWriteArrayList<>(new String[0]);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listNulls() {
        try {
            return "" + new CopyOnWriteArrayList<>(new String[] {null, "a", "a"});
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listNullArray() {
        try {
            return "" + new CopyOnWriteArrayList<String>((String[]) null);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listCopies() {
        try {
            String[] source = {"b", "a"}; List<String> made = new CopyOnWriteArrayList<>(source); source[0] = "x"; made.add("z"); return made + " " + made.size() + " " + made.get(0) + " " + source[0];
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listReads() {
        try {
            String[] source = {"b", "a"}; List<String> made = new CopyOnWriteArrayList<>(source); return made.contains("a") + " " + made.indexOf("a") + " " + made.equals(List.of("b", "a")) + " " + made.hashCode() + " " + made.isEmpty();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listBoxed() {
        try {
            Integer[] source = {3, 1}; List<Integer> made = new CopyOnWriteArrayList<>(source); made.add(2); made.sort(null); return "" + made;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listReference() {
        try {
            String[] source = {"b", "a"}; Function<String[], List<String>> make = CopyOnWriteArrayList::new; return "" + make.apply(source);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listSubclass() {
        try {
            String[] source = {"b", "a"}; Names made = new Names(source); made.add("c"); return made + " " + made.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listIterates() {
        try {
            String[] source = {"b", "a"}; List<String> made = new CopyOnWriteArrayList<>(source); String seen = ""; for (String name : made) { seen += name; made.add("n"); } return seen + " " + made.size();
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listChanged() {
        try {
            String[] source = {"b", "a"}; lib.Init.change(source); return "" + new CopyOnWriteArrayList<>(source);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listChangedReference() {
        try {
            String[] source = {"b", "a"}; lib.Init.change(source); Function<String[], List<String>> make = CopyOnWriteArrayList::new; return "" + make.apply(source);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listRecords() {
        try {
            Id[] source = {new Id(1), new Id(2)}; List<Id> made = new CopyOnWriteArrayList<>(source); return made + " " + made.contains(new Id(2)) + made.indexOf(new Id(2)) + made.remove(new Id(1)) + made;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listObjects() {
        try {
            Object[] source = {"a", 1, null}; List<Object> made = new CopyOnWriteArrayList<>(source); return made + " " + made.size() + made.get(1);
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listPrimitiveArrays() {
        try {
            int[][] source = {{1}, {2, 3}}; List<int[]> made = new CopyOnWriteArrayList<>(source); source[0][0] = 9; return made.size() + " " + made.get(0)[0] + made.get(1)[1];
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listValuesArray() {
        try {
            Color[] source = Color.values(); List<Color> made = new CopyOnWriteArrayList<>(source); return "" + made;
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listNullReference() {
        try {
            Function<String[], List<String>> make = CopyOnWriteArrayList::new; try { return "" + make.apply(null); } catch (NullPointerException e) { return "NPE"; }
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listChangedUnread() {
        try {
            String[] source = {"a"}; lib.Init.change(source); new CopyOnWriteArrayList<>(source); return "ok";
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static String listChangedUnreadReference() {
        try {
            String[] source = {"a"}; lib.Init.change(source); Function<String[], List<String>> make = CopyOnWriteArrayList::new; make.apply(source); return "ok";
        } catch (Exception e) {
            return e.getClass().getName() + ": " + e.getMessage();
        }
    }

    public static void main(String[] args) {
        System.out.println("listDirect=" + listDirect());
        System.out.println("listEmpty=" + listEmpty());
        System.out.println("listNulls=" + listNulls());
        System.out.println("listNullArray=" + listNullArray());
        System.out.println("listCopies=" + listCopies());
        System.out.println("listReads=" + listReads());
        System.out.println("listBoxed=" + listBoxed());
        System.out.println("listReference=" + listReference());
        System.out.println("listSubclass=" + listSubclass());
        System.out.println("listIterates=" + listIterates());
        System.out.println("listChanged=" + listChanged());
        System.out.println("listChangedReference=" + listChangedReference());
        System.out.println("listRecords=" + listRecords());
        System.out.println("listObjects=" + listObjects());
        System.out.println("listPrimitiveArrays=" + listPrimitiveArrays());
        System.out.println("listValuesArray=" + listValuesArray());
        System.out.println("listNullReference=" + listNullReference());
        System.out.println("listChangedUnread=" + listChangedUnread());
        System.out.println("listChangedUnreadReference=" + listChangedUnreadReference());
    }
}
