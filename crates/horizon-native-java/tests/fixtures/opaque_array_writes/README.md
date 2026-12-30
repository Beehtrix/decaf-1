# Arrays an opaque callee writes (#712)

`demo/Probe.java` hands arrays to `lib/Mutator.java`, which the jar decaf runs
leaves out, and reads them afterwards. `java25.txt` is what OpenJDK 25 returns
for each method with `Mutator` present, in source order.

A row either answers exactly that text with nothing counted but the call to
`Mutator`, or counts at the read. The `privateTable` rows cover `private
static final` arrays: one that never leaves `Probe` stays exact after an opaque
call, one that does, or that a method other than the class initializer writes,
is counted; `tests/fixture_opaque_array_writes.rs` says
which. To regenerate, compile both sources with a `Main` that prints
`name=Probe.name()` for every `public static String` method of `Probe`.
