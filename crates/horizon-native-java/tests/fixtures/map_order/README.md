# The order of the maps that are no `HashMap`

`java25.txt` and `src/hash_table_sequences_java25.txt` are raw output of JDK 25. From this directory:

```sh
javac --release 21 -d /tmp/map_order demo/Probe.java
java -cp /tmp/map_order demo.Probe $(grep -oP 'public static String \K\w+(?=\(\))' demo/Probe.java) > java25.txt
java Sequences.java 5 640 > ../../../src/hash_table_sequences_java25.txt
```

`Sequences.java SEED COUNT` makes random maps and prints one line each: the class, how it was made,
what was done to it, and `=` with its keys in the order Java walks them. `src/hash_table_tests.rs`
replays the lines. How a map was made: `n` no arguments, `i:capacity`, `f:capacity:load`,
`c:capacity:load:writers`. What was done: `+`, `i`, `a`, `m`, `c` with `key:hash` (`put`,
`putIfAbsent`, `computeIfAbsent`, `merge`, `compute`), `-key` a removal, `x` `clear()`, `P` a
`putAll` of `key:hash;` entries, `C` its copy constructor, `L` `clone()`.
