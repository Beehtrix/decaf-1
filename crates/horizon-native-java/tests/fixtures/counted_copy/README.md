# A list built by a copy constructor over an unknown source

Issue #745. `new ArrayList<>(x)` with `x` the result of a counted call (`Collections.synchronizedCollection(..)`,
`checkedCollection(..)`, `IdentityHashMap.keySet()`, ...) is counted, and the list it builds holds contents no model
knows. It used to get no collection state at all, so its first use ended in an internal `Metadata` error.

`demo/Probe.java` is the only class the test ships. Each public static `String` method is one row, `name=<result>`;
`main` prints every row, and `java25.txt` is that raw output, unedited.

The unknown list has no collection row (`src/unknown_contents.rs`). `tests/fixture_counted_copy.rs` sorts the rows:

- answered exactly as Java, because nothing reads the contents: storing and passing the list, identity comparisons
  (`c.equals(c)`, `equals` of anything that is no `List`), appends at an end, `addAll` of a known collection, the mutators
  an unmodifiable view anywhere in the chain
  of views rejects, `null` given to a bulk method, a jar subclass's own override (also behind a synchronized view), a search that reaches the same list before another
  list, and everything after `clear()`;
- refused with `UnknownValueUsed` naming the producing call: a read of the contents, called directly, through a method
  reference or through a view, by a model given the list (Gson, a queue's copy constructor, `Collections.addAll` on a
  jar class with its own `add`, an append that would skip a jar class's own method (a method reference through a
  synchronized view, `addFirst` over an overridden `add(int, E)`), a bulk method given a collection the host holds no elements for), on a list copied from it, or a comparison with another list;
- counted: a set built from it (`new HashSet<>(copy)`).

The lists affected are `ArrayList`, `LinkedList`, `Vector`, `CopyOnWriteArrayList` and jar subclasses of them.

```sh
cd crates/horizon-native-java/tests/fixtures/counted_copy
J=/usr/lib/jvm/java-25-openjdk/bin   # openjdk 25.0.5.1
G=gson-2.14.0.jar                    # com.google.code.gson:gson:2.14.0
$J/javac --release 21 -cp $G -d classes demo/Probe.java
$J/java -XX:ActiveProcessorCount=1 -Xmx512m -cp classes:$G demo.Probe > java25.txt
rm -r classes
```
