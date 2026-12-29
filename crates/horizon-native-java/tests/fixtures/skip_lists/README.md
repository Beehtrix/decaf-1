# Skip lists

`ConcurrentSkipListMap` and `ConcurrentSkipListSet`, and what `TreeMap` and `TreeSet` share with
them. Every row of `java25.txt` is what JDK 25 prints; `counted.txt` lists the rows decaf counts.

- `Members`: single calls, `null`, constructors, callbacks, views, iterators, streams.
- `Views`: navigation, bulk operations and the views written by a second author.
- `Reference`: long walks over integer and string keys, `null` everywhere.
- `Trees`: `TreeMap`/`TreeSet` rows (`remove(key, value)`, `replace`, `set::add`, a comparator
  class).
- `Equality`: `equals` between maps with the same, different and no comparators, with the order of
  the values' own `equals` calls.
- `Others`: `equals` of the sets and views, `values()` and `entrySet()` lookups, unmodifiable
  views, sorted arguments of `retainAll`, comparators that write and ones that only answer,
  `equals` that writes, and the calls of a comparator on a list that has held one key and on
  lists copied from a sorted map.
- `Walks`: `run(kind, seed)`: 19 walks (`forEach`, `replaceAll`, `compute`, `merge`, `removeIf`,
  iterators...) whose callback puts and removes keys at random. Rows are `Walks.kind.seed`.

Regenerate, with a JDK 25, from this directory:

```
javac --release 21 -d out demo/*.java
cut -d= -f1 java25.txt > rows.txt
java -cp out demo.Main < rows.txt > java25.txt
```

`Others.orDef`, `Others.countTwo` and the `Others.vary*` rows are counted because how often a
skip list asks its comparator depends on the levels it drew. `orDef` and `countTwo` print that
number, so a new run may differ on them: keep the lines as they are. Every other row is stable.
The two `Others.varyCopyPoll*` rows are not counted, despite their names: a copy of a sorted map
of three keys at most has drawn no levels.

The output is the same with `-XX:+UnlockExperimentalVMOptions -XX:hashCode=0` and `=5`.
