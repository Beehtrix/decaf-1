package demo;

import java.util.ArrayList;
import java.util.Collection;
import java.util.Collections;
import java.util.Iterator;
import java.util.LinkedList;
import java.util.List;

/** Writes through {@code List.reversed()}, and the reads of a reversed LinkedList. */
public final class Probe {
    record Pos(int x, int y) {}

    interface Body {
        Object run(List<String> list, List<String> view);
    }

    private static List<String> letters() {
        return new ArrayList<>(List.of("b", "a", "c", "a"));
    }

    private static List<String> linked() {
        return new LinkedList<>(List.of("b", "a", "c", "a"));
    }

    private static String on(List<String> list, Body body) {
        List<String> view = list.reversed();
        String answer;
        try {
            answer = String.valueOf(body.run(list, view));
        } catch (RuntimeException e) {
            answer = "!" + e.getClass().getSimpleName();
        }
        return answer + " " + list + " " + view;
    }

    /** The body over an ArrayList, a LinkedList, a subList of each, and a synchronizedList. */
    private static String each(Body body) {
        return on(letters(), body)
                + "; " + on(linked(), body)
                + "; " + on(new ArrayList<>(List.of("b", "a", "c", "a", "z")).subList(0, 4), body)
                + "; " + on(new LinkedList<>(List.of("b", "a", "c", "a", "z")).subList(0, 4), body)
                + "; " + on(Collections.synchronizedList(letters()), body);
    }

    private static List<String> parent(Body body) {
        List<String> whole = new ArrayList<>(List.of("b", "a", "c", "a", "z"));
        on(whole.subList(0, 4), body);
        return whole;
    }

    public static String removeIf() {
        return each((o, r) -> r.removeIf("a"::equals));
    }

    public static String removeIfNone() {
        return each((o, r) -> r.removeIf("z"::equals));
    }

    public static String removeIfOrder() {
        return each((o, r) -> {
            StringBuilder seen = new StringBuilder();
            r.removeIf(x -> {
                seen.append(x);
                return false;
            });
            r.subList(0, 3).removeIf(x -> {
                seen.append(x);
                return false;
            });
            return seen;
        });
    }

    public static String removeIfThrows() {
        return each((o, r) -> {
            int[] calls = {0};
            return r.removeIf(x -> {
                if (calls[0]++ == 2) {
                    throw new IllegalStateException();
                }
                return true;
            });
        });
    }

    public static String reverse() {
        return each((o, r) -> {
            Collections.reverse(r);
            return "";
        });
    }

    public static String subSet() {
        return each((o, r) -> r.subList(1, 3).set(0, "W"));
    }

    public static String subAdd() {
        return each((o, r) -> r.subList(1, 3).add("W"));
    }

    public static String subClear() {
        return each((o, r) -> {
            r.subList(0, 2).clear();
            return "";
        });
    }

    public static String subSub() {
        return each((o, r) -> {
            r.subList(0, 3).subList(1, 2).add("Z");
            return "";
        });
    }

    public static String subListOfSubList() {
        return "" + parent((o, r) -> r.subList(0, 2).add("W"));
    }

    public static String add() {
        return each((o, r) -> r.add("n")) + " " + parent((o, r) -> r.add("n"));
    }

    public static String ends() {
        Body body = (o, r) -> {
            r.addFirst("f");
            r.addLast("l");
            return r.removeFirst() + r.removeLast() + r.removeFirst();
        };
        return each(body) + " " + parent(body);
    }

    public static String clear() {
        Body body = (o, r) -> {
            r.clear();
            return r.size();
        };
        return each(body) + " " + parent(body);
    }

    public static String sort() {
        Body body = (o, r) -> {
            r.sort((x, y) -> x.compareTo(y));
            return "";
        };
        return on(letters(), body) + "; " + on(linked(), body);
    }

    public static String sortSubListView() {
        return "" + parent((o, r) -> {
            r.subList(0, 3).sort(null);
            return "";
        });
    }

    public static String collectionSort() {
        Body body = (o, r) -> {
            Collections.sort(r);
            return "";
        };
        return on(letters(), body) + "; " + on(linked(), body);
    }

    public static String asCollection() {
        return each((o, r) -> {
            Collection<String> c = r;
            c.add("n");
            c.removeIf("b"::equals);
            return c.size();
        });
    }

    private static String records(List<Pos> list) {
        List<Pos> view = list.reversed();
        Pos p = new Pos(1, 2);
        String reads = view.contains(p) + " " + view.indexOf(p) + " " + view.lastIndexOf(p) + " "
                + view.containsAll(List.of(p)) + " "
                + view.equals(List.of(new Pos(1, 2), new Pos(0, 0), new Pos(1, 2))) + " "
                + view.subList(0, 2).contains(p);
        boolean removed = view.remove(p);
        boolean batch = view.removeAll(List.of(new Pos(0, 0)));
        return reads + " " + removed + " " + batch + " " + list.size() + " " + view.size();
    }

    public static String linkedRecords() {
        return records(new LinkedList<>(List.of(new Pos(1, 2), new Pos(0, 0), new Pos(1, 2))));
    }

    public static String arrayRecords() {
        return records(new ArrayList<>(List.of(new Pos(1, 2), new Pos(0, 0), new Pos(1, 2))));
    }

    public static String retainRecords() {
        List<Pos> list = new ArrayList<>(List.of(new Pos(0, 0), new Pos(1, 2)));
        boolean changed = list.reversed().retainAll(List.of(new Pos(1, 2)));
        return changed + " " + list.size() + " " + list.get(0).x();
    }

    public static String linkedEquals() {
        return "" + linked().reversed().equals(List.of("a", "c", "a", "b"))
                + linked().reversed().contains("c") + linked().reversed().indexOf("a");
    }

    private static String refused(List<String> list) {
        StringBuilder out = new StringBuilder();
        List<String> view = list.reversed();
        Runnable[] writes = {
            () -> view.removeIf("a"::equals),
            () -> view.removeIf("q"::equals),
            () -> Collections.reverse(view),
            () -> view.add("n"),
            () -> view.removeFirst(),
            () -> view.sort(null),
            () -> view.replaceAll(x -> x),
            () -> view.subList(0, 1).clear(),
            () -> view.subList(0, 2).set(0, "s"),
            () -> view.remove("q"),
        };
        for (Runnable write : writes) {
            try {
                write.run();
                out.append('.');
            } catch (RuntimeException e) {
                out.append(e.getClass().getSimpleName().charAt(0));
            }
        }
        return out + " " + list;
    }

    public static String immutableView() {
        return refused(List.of("b", "a", "c"));
    }

    public static String emptyImmutableView() {
        return refused(List.of());
    }

    private static String comodification(Body body) {
        return each((o, r) -> {
            Iterator<String> i = o.iterator();
            i.next();
            body.run(o, r);
            return i.next();
        });
    }

    private static String viewComodification(Body body) {
        return each((o, r) -> {
            Iterator<String> i = r.iterator();
            i.next();
            body.run(o, r);
            return i.next();
        });
    }

    public static String cmeListAdd() {
        return comodification((o, r) -> r.add("n"));
    }

    public static String cmeListRemoveIf() {
        return comodification((o, r) -> r.removeIf("a"::equals));
    }

    public static String cmeViewAdd() {
        return viewComodification((o, r) -> o.add("n"));
    }

    public static String cmeViewOwnAdd() {
        return viewComodification((o, r) -> r.add("n"));
    }

    public static String cmeViewSet() {
        return viewComodification((o, r) -> o.set(2, "s"));
    }

    public static String cmeViewSubList() {
        return each((o, r) -> {
            List<String> s = r.subList(0, 2);
            o.add("n");
            return s.size();
        });
    }

    public static String cmeSort() {
        return comodification((o, r) -> {
            Collections.sort(r);
            return null;
        });
    }

    public static String forEachAdding() {
        StringBuilder out = new StringBuilder();
        for (int at = 0; at < 4; at++) {
            List<String> list = letters();
            int[] calls = {0};
            int when = at;
            try {
                list.reversed().forEach(x -> {
                    if (calls[0]++ == when) {
                        list.add("z");
                    }
                });
                out.append(calls[0]);
            } catch (RuntimeException e) {
                out.append('!').append(calls[0]);
            }
        }
        return out.toString();
    }

    /** A control: the list's own members, and a view read without writes. */
    public static String controls() {
        List<String> list = letters();
        List<String> view = list.reversed();
        list.add("d");
        list.removeIf("b"::equals);
        return view + " " + view.get(0) + view.indexOf("a") + view.contains("c") + " " + list;
    }

    private static List<List<String>> mutable() {
        return List.of(
                letters(),
                linked(),
                letters().subList(0, 4),
                linked().subList(0, 4),
                Collections.synchronizedList(letters()));
    }

    /** {@code forEach} of a view's {@code subList}: a change at the last element ends quietly. */
    public static String subListForEachLast() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : mutable()) {
            List<String> part = list.reversed().subList(0, 2);
            part.forEach(x -> {
                if (x.equals("b")) {
                    list.add("z");
                }
            });
            out.append(list);
        }
        return out.toString();
    }

    public static String subListRemoveIfOrder() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : mutable()) {
            List<String> part = list.reversed().subList(0, 3);
            try {
                part.removeIf(x -> {
                    out.append(x);
                    if (x.equals("b")) {
                        throw new IllegalStateException();
                    }
                    return true;
                });
            } catch (IllegalStateException e) {
                out.append('!');
            }
            out.append(list);
            part = list.reversed().subList(0, list.size());
            part.removeIf(x -> {
                out.append(x);
                return x.equals("b");
            });
            part.reversed().removeIf(x -> {
                out.append(x);
                return false;
            });
            out.append(list).append(part).append(';');
        }
        return out.toString();
    }

    public static String subListIndexedWrites() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : mutable()) {
            List<String> part = list.reversed().subList(0, 2);
            out.append(part.set(0, "s"));
            part.add(1, "t");
            out.append(part.remove(0)).append(part.remove("t")).append(part.remove("zz"));
            part.addAll(List.of("p", "q"));
            part.addAll(0, List.of("u", "v"));
            out.append(part.removeAll(List.of("p"))).append(part.retainAll(List.of("q", "u", "v")));
            out.append(list).append(part).append(list.reversed()).append(';');
        }
        return out.toString();
    }

    private static String run(Runnable action) {
        try {
            action.run();
            return "ok,";
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + ",";
        }
    }

    public static String viewIndexFailures() {
        List<String> view = letters().reversed();
        StringBuilder out = new StringBuilder();
        for (int i : new int[] {-1, 4}) {
            for (Runnable action : List.<Runnable>of(() -> view.set(i, "x"), () -> view.remove(i))) {
                try {
                    action.run();
                } catch (IndexOutOfBoundsException e) {
                    out.append(e.getMessage()).append(';');
                }
            }
        }
        return out.toString();
    }

    /** Writes that find nothing to change in a view of an unchangeable list. */
    public static String fixedViewNoOps() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(
                Collections.<String>emptyList(), Collections.singletonList("a"), List.<String>of(), List.of("a"))) {
            List<String> view = list.reversed();
            List<String> none = view.subList(0, 0);
            out.append(run(() -> view.removeIf(x -> false)));
            out.append(run(() -> none.clear()));
            out.append(run(() -> none.removeIf(x -> true)));
            out.append(run(() -> none.sort(null)));
            out.append(run(() -> view.sort(null)));
            out.append(run(() -> view.subList(0, view.size()).clear()));
            out.append(view).append(list).append(';');
        }
        return out.toString();
    }

    /** A predicate that shortens its list reads a null past the new end. */
    public static String removeIfShrinks() {
        StringBuilder out = new StringBuilder();
        List<String> list = letters();
        for (List<String> target : List.of(list.reversed(), list.reversed().subList(0, 2))) {
            int[] calls = {0};
            try {
                target.removeIf(x -> {
                    out.append(x);
                    if (calls[0]++ == 0) {
                        list.remove(list.size() - 1);
                    }
                    return false;
                });
            } catch (RuntimeException e) {
                out.append(e.getClass().getSimpleName());
            }
            out.append(list).append(';');
        }
        return out.toString();
    }

    public static String forEachRemovingLast() {
        StringBuilder out = new StringBuilder();
        LinkedList<String> linked = new LinkedList<>(letters());
        linked.forEach(x -> {
            if (x.equals("c")) {
                linked.removeLast();
            }
        });
        out.append(linked);
        return out.toString();
    }

    /** Removals from a list that cannot change compare by {@code equals} before they throw. */
    public static String fixedRemovals() {
        StringBuilder out = new StringBuilder();
        List<List<Object>> pairs = List.of(
                List.of(new Pos(1, 2), new Pos(1, 2)),
                List.of(new java.util.UUID(1, 2), new java.util.UUID(1, 2)),
                List.of(1000, 1000),
                List.of(5, 5L),
                List.of(List.of("a"), List.of("a")));
        for (List<Object> pair : pairs) {
            List<Object> single = Collections.singletonList(pair.get(0));
            Object other = pair.get(1);
            for (List<Object> list : List.of(
                    single, single.subList(0, 1), single.reversed(), single.reversed().subList(0, 1),
                    single.reversed().subList(0, 1).reversed())) {
                out.append(run(() -> out.append(list.remove(other))));
                out.append(run(() -> out.append(list.remove("absent"))));
                out.append(run(() -> out.append(list.removeAll(List.of(other)))));
                out.append(run(() -> out.append(list.retainAll(List.of(other)))));
            }
            out.append(';');
        }
        List<String> none = Collections.<String>emptyList().subList(0, 0);
        List<String> noneReversed = Collections.<String>emptyList().reversed().subList(0, 0);
        out.append(run(() -> none.replaceAll(x -> x + "!")));
        out.append(run(() -> noneReversed.replaceAll(x -> x + "!")));
        out.append(run(() -> none.removeAll(null)));
        return out.toString();
    }

    private static String removeIfChanging(List<String> target, Runnable change) {
        StringBuilder out = new StringBuilder();
        int[] calls = {0};
        try {
            out.append(target.removeIf(x -> {
                out.append(x);
                if (++calls[0] == 3) {
                    change.run();
                }
                return x.equals("a");
            }));
        } catch (RuntimeException e) {
            out.append(e.getClass().getSimpleName());
        }
        return out.toString();
    }

    /** A predicate that grows an ArrayList past its array, then shrinks it. */
    public static String removeIfGrowsThenShrinks() {
        StringBuilder out = new StringBuilder();
        for (int view = 0; view < 3; view++) {
            List<String> list = letters();
            List<String> target = view == 0 ? list : view == 1 ? list.reversed() : list.subList(0, 4);
            out.append(removeIfChanging(target, () -> {
                list.add("g");
                list.remove(0);
                list.remove(0);
            }));
            out.append(list).append(';');
        }
        return out.toString();
    }

    /** A predicate that writes to its own subList of a subList. */
    public static String removeIfNested() {
        StringBuilder out = new StringBuilder();
        for (int view = 0; view < 2; view++) {
            List<String> list = new LinkedList<>(List.of("w", "y", "b", "a", "c", "a", "z", "x"));
            List<String> nested = list.subList(1, 7).subList(1, 5);
            out.append(removeIfChanging(view == 0 ? nested : nested.reversed(), () -> nested.remove(0)));
            out.append(nested).append(list).append(';');
        }
        return out.toString();
    }

    private interface Step {
        Object run() throws Exception;
    }

    private static String answer(Step step) {
        try {
            return String.valueOf(step.run());
        } catch (Exception e) {
            return "!" + e.getClass().getSimpleName() + ":" + e.getMessage();
        }
    }

    private static ArrayList<String> abcd() {
        return new ArrayList<>(List.of("a", "b", "c", "d"));
    }

    private static LinkedList<String> chain() {
        return new LinkedList<>(List.of("a", "b", "c", "d"));
    }

    /** A stale subList of a view fails before it looks at any argument. */
    public static String staleViewSubList() {
        StringBuilder out = new StringBuilder();
        for (int kind = 0; kind < 2; kind++) {
            List<String> list = abcd();
            List<String> view = list.reversed();
            List<String> part = kind == 0 ? view.subList(0, 2) : list.subList(0, 3).reversed();
            list.add("e");
            out.append(answer(() -> part.get(9))).append(answer(() -> part.set(9, "z")))
                    .append(answer(() -> part.remove(9)))
                    .append(answer(() -> { part.add(9, "z"); return ""; }))
                    .append(answer(() -> part.addAll(0, List.of())))
                    .append(answer(() -> part.addAll(List.of())))
                    .append(answer(() -> part.equals(part))).append(';');
        }
        return out.toString();
    }

    /** `clear` of an empty list moves its counter; of an empty LinkedList subList not. */
    public static String clearOfEmpty() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(new ArrayList<String>(), new LinkedList<String>())) {
            List<String> part = list.subList(0, 0);
            list.reversed().clear();
            out.append(answer(() -> part.size())).append(';');
        }
        for (List<String> list : List.of(abcd(), chain())) {
            List<String> part = list.subList(0, 0);
            list.reversed().subList(1, 1).clear();
            out.append(answer(() -> part.size())).append(';');
        }
        return out.toString();
    }

    public static String setSeenBySubList() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(abcd(), chain())) {
            List<String> part = list.subList(0, 4);
            part.forEach(e -> {
                out.append(e);
                list.reversed().set(0, "Z");
            });
            var walk = part.listIterator();
            walk.next();
            list.reversed().set(2, "Y");
            out.append(walk.next()).append(part).append(list).append(';');
        }
        return out.toString();
    }

    public static String viewClasses() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(
                abcd(), chain(), Collections.synchronizedList(abcd()),
                Collections.synchronizedList(chain()), new java.util.Vector<>(abcd()).subList(0, 3))) {
            Object whole = list.reversed();
            Object part = list.subList(0, 2).reversed();
            Object inner = list.reversed().subList(0, 2);
            for (Object each : new Object[] {whole, part, inner}) {
                out.append(each.getClass().getName())
                        .append(each instanceof java.util.RandomAccess)
                        .append(' ');
            }
        }
        out.append((Object) chain().reversed() instanceof java.io.Externalizable);
        return out.toString();
    }

    public static String nullCallbacks() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(
                abcd(), chain(), new ArrayList<String>(), abcd().subList(1, 3),
                List.of("a"), Collections.singletonList("a"), List.<String>of())) {
            out.append(answer(() -> { list.reversed().forEach(null); return ""; })).append(';');
        }
        out.append(answer(() -> { abcd().forEach(null); return ""; }));
        out.append(answer(() -> { chain().forEach(null); return ""; }));
        return out.toString();
    }

    public static String singletonSubList() {
        List<String> part = Collections.singletonList("a").subList(0, 1);
        return answer(() -> part.removeIf(null))
                + answer(() -> { part.replaceAll(null); return ""; })
                + answer(() -> part.remove(1))
                + answer(() -> part.set(-1, "z"))
                + answer(() -> { part.add(2, "z"); return ""; })
                + answer(() -> part.remove(0));
    }

    public static String linkedEnds() {
        StringBuilder out = new StringBuilder();
        for (List<String> list : List.of(chain(), new LinkedList<String>())) {
            LinkedList<String> view = (LinkedList<String>) list.reversed();
            out.append(view.peek()).append(view.peekFirst()).append(view.peekLast())
                    .append(answer(view::element)).append(list).append(view.size()).append(';');
        }
        return out.toString();
    }

    record Key(String text, int tag, StringBuilder log) implements Comparable<Key> {
        public int compareTo(Key other) {
            log.append(text).append(other.text).append(tag).append(other.tag).append(' ');
            return text.compareTo(other.text);
        }

        @Override
        public String toString() {
            return text + tag;
        }
    }

    public static String sortByNaturalOrder() {
        StringBuilder out = new StringBuilder();
        for (int kind = 0; kind < 2; kind++) {
            StringBuilder log = new StringBuilder();
            List<Key> keys = List.of(
                    new Key("b", 1, log), new Key("a", 2, log), new Key("b", 3, log), new Key("a", 4, log));
            List<Key> list = kind == 0 ? new ArrayList<>(keys) : new LinkedList<>(keys);
            Collections.sort(list.reversed());
            out.append(list).append(log).append(';');
        }
        return out.toString();
    }

    /** A view's hash loop has no check after its last element. */
    public static String hashWhileGrowing() {
        StringBuilder out = new StringBuilder();
        for (List<Object> list : List.of(new ArrayList<Object>(), new LinkedList<Object>())) {
            list.add(new Object() {
                @Override
                public int hashCode() {
                    list.add("late");
                    return 1;
                }
            });
            list.add("x");
            out.append(answer(() -> list.reversed().hashCode())).append(list.size()).append(';');
        }
        return out.toString();
    }

    private static String removing(List<String> list, Runnable change) {
        StringBuilder seen = new StringBuilder();
        int[] calls = {0};
        String result = answer(() -> list.removeIf(e -> {
            seen.append(e);
            if (calls[0]++ == 0) {
                change.run();
            }
            return false;
        }));
        return result + seen + list;
    }

    /** The list only shrank, so it is still in its array. */
    public static String removeIfRemovalsOnly() {
        List<String> list = abcd();
        List<String> other = new ArrayList<>(List.of("a", "b", "c", "d"));
        return removing(list, () -> list.remove(1))
                + removing(other, () -> {
                    other.remove(0);
                    other.add("e");
                });
    }

    /** Counted: the predicate may have moved the list to another array. */
    public static String removeIfSetThenGrow() {
        List<String> list = abcd();
        return removing(list, () -> {
            list.set(1, "Z");
            list.add("x");
        });
    }

    public static String removeIfGrowThenRemove() {
        List<String> list = new ArrayList<>();
        list.addAll(List.of("a", "b", "c"));
        return removing(list, () -> {
            list.add("x");
            list.remove(0);
        });
    }

    public static String removeIfTrim() {
        ArrayList<String> list = abcd();
        return removing(list, () -> {
            list.remove(0);
            list.trimToSize();
        });
    }

    /** A switch asks a synchronized list, and its view, what it is. */
    public static String synchronizedSwitch() {
        StringBuilder out = new StringBuilder();
        for (Object o : new Object[] {
            Collections.synchronizedList(linked()),
            Collections.synchronizedList(linked()).reversed(),
            Collections.synchronizedList(letters()),
        }) {
            out.append(switch (o) {
                case java.util.Deque<?> d -> "deque;";
                case List<?> l -> "list;";
                default -> "other;";
            });
            out.append(switch (o) {
                case LinkedList<?> l -> "linked;";
                case Iterable<?> i -> "iterable;";
                default -> "other;";
            });
        }
        return out.toString();
    }

    /** Nothing to take from an empty view. */
    public static String emptyViewTakes() {
        var view = new LinkedList<String>().reversed();
        String out = "" + view.poll() + view.pollFirst() + view.pollLast();
        try {
            view.pop();
        } catch (java.util.NoSuchElementException e) {
            out += e.getMessage();
        }
        return out + view;
    }

    /** Nothing to look for, so a stale view is not asked. */
    public static String staleViewContainsNothing() {
        List<String> list = abcd();
        List<String> view = list.subList(0, 3).reversed();
        list.add("e");
        return "" + view.containsAll(List.of());
    }

    static List<String> mixed() {
        return new ArrayList<>(List.of("c", "a", "b", "d"));
    }

    public static String syncRevReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed());
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevSubRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().subList(0, 3));
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubRevRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(0, 3).reversed());
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncTwiceRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.synchronizedList(al.reversed()));
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncRevRevRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.reversed().reversed());
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodSwap() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            Collections.swap(l, 0, 1);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodFill() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            Collections.fill(l, "z");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodListSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            l.sort(null);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodReplaceAll() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            l.replaceAll(x -> x + "1");
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodRemoveIf() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al.reversed()));
        try {
            l.removeIf(x -> x.equals("b"));
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncPlainReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al);
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncPlainSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al);
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncPlainSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al);
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOfReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(List.of("c", "a", "b"));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOfSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(List.of("c", "a", "b"));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOfSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(List.of("c", "a", "b"));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodPlainReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodPlainSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncUnmodPlainSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.unmodifiableList(al));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(1, 3));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(1, 3));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncSubSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(al.subList(1, 3));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncLinkedReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(new LinkedList<>(al));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncLinkedSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(new LinkedList<>(al));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncLinkedSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(new LinkedList<>(al));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncArraysAsReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(java.util.Arrays.asList("c", "a", "b"));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncArraysAsSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(java.util.Arrays.asList("c", "a", "b"));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncArraysAsSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(java.util.Arrays.asList("c", "a", "b"));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOneReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.singletonList("a"));
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOneSort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.singletonList("a"));
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncOneSortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.singletonList("a"));
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncEmptyReverse() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.emptyList());
        try {
            Collections.reverse(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncEmptySort() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.emptyList());
        try {
            Collections.sort(l);
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static String syncEmptySortBy() {
        List<String> al = mixed();
        List<String> l = Collections.synchronizedList(Collections.emptyList());
        try {
            Collections.sort(l, java.util.Comparator.reverseOrder());
        } catch (RuntimeException e) {
            return e.getClass().getSimpleName() + al;
        }
        return "" + al + l;
    }

    public static void main(String[] args) throws Exception {
        for (var m : Probe.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(m.getModifiers()) && m.getParameterCount() == 0) {
                System.out.println(m.getName() + "=" + m.invoke(null));
            }
        }
    }
}
