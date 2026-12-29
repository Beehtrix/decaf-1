//! A constructor no model answers is a counted call (#720): it taints what it can reach,
//! as an opaque method does. `Object.<init>` and the other JDK constructors without
//! parameters that `src/pure_jdk.rs` measured stay exact, where the class compares by identity. One given only plain values or
//! primitive arrays is counted but changes nothing else. `lib/Sink` is left out of the
//! probe jar. `java25.txt` is captured on JDK 25, one JVM per row.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost, Value};

const PROBE: &str = include_str!("fixtures/opaque_constructors/Probe.java");
const SINK: &str = include_str!("fixtures/opaque_constructors/Sink.java");
const JAVA25: &str = include_str!("fixtures/opaque_constructors/java25.txt");
const SIZE: &str = "java/util/List#size()I";

/// What a row must show besides its oracle line. The named calls are all it may count.
enum Expect {
    /// Java's answer, with these calls counted.
    Exact(&'static [&'static str]),
    /// These calls counted; the answer is not Java's.
    Counted(&'static [&'static str]),
}
use Expect::{Counted, Exact};

const ROWS: &[(&str, Expect)] = &[
    (
        "argument",
        Counted(&[SIZE, "lib/Sink#<init>(Ljava/util/List;)V"]),
    ),
    (
        "nested",
        Counted(&[SIZE, "lib/Sink#<init>(Ljava/util/Map;)V"]),
    ),
    ("programStatic", Counted(&[SIZE, "lib/Sink#<init>()V"])),
    (
        "keptThenFlushed",
        Counted(&[
            SIZE,
            "lib/Sink#<init>(Ljava/lang/Object;Z)V",
            "lib/Sink#flush()V",
        ]),
    ),
    (
        "throwing",
        Counted(&[SIZE, "lib/Sink#<init>(Ljava/util/List;I)V"]),
    ),
    (
        "superArgument",
        Counted(&[SIZE, "lib/Sink$Base#<init>(Ljava/util/List;)V"]),
    ),
    (
        "superCallsOverride",
        Counted(&[SIZE, "lib/Sink$Base#<init>()V"]),
    ),
    (
        "anonymousSuper",
        Counted(&[SIZE, "lib/Sink$Base#<init>(Ljava/util/List;)V"]),
    ),
    (
        "capturedByAnonymous",
        Counted(&[SIZE, "lib/Sink$Base#<init>()V"]),
    ),
    (
        "superField",
        Counted(&[
            "demo/Probe$Titled#titleLjava/lang/String;",
            "lib/Sink$Named#<init>()V",
        ]),
    ),
    (
        "constructorReference",
        Counted(&[SIZE, "lib/Sink#<init>(Ljava/util/List;)V"]),
    ),
    ("supplierReference", Counted(&[SIZE, "lib/Sink#<init>()V"])),
    (
        "streamReference",
        Counted(&[SIZE, "lib/Sink#<init>(Ljava/util/List;)V"]),
    ),
    (
        "reflective",
        Counted(&[
            "java/lang/reflect/Constructor#newInstance([Ljava/lang/Object;)Ljava/lang/Object;",
            SIZE,
        ]),
    ),
    (
        "unrelatedLocal",
        Exact(&["lib/Sink#<init>(Ljava/util/List;)V"]),
    ),
    (
        "textArgument",
        Exact(&["lib/Sink#<init>(Ljava/lang/String;)V"]),
    ),
    ("plainObject", Exact(&[])),
    ("plainClass", Exact(&[])),
    ("plainRecord", Exact(&[])),
    ("plainEnum", Exact(&[])),
    ("plainThrowable", Exact(&[])),
    ("abstractList", Exact(&[])),
    ("jdkNoArguments", Exact(&[])),
    (
        "jdkPlainValues",
        Exact(&["java/text/FieldPosition#<init>(I)V"]),
    ),
    (
        "jdkRejectsValue",
        Counted(&[
            "java/text/SimpleDateFormat#<init>(Ljava/lang/String;)V",
            "java/util/concurrent/Semaphore#<init>(I)V",
        ]),
    ),
    (
        "jdkKeepsList",
        Counted(&[
            "java/lang/ProcessBuilder#<init>(Ljava/util/List;)V",
            "java/lang/ProcessBuilder#command()Ljava/util/List;",
        ]),
    ),
    (
        "jdkCallsOverride",
        Counted(&[SIZE, "java/util/Random#<init>()V"]),
    ),
    (
        "jdkPrimitiveArray",
        Exact(&["javax/crypto/spec/SecretKeySpec#<init>([BLjava/lang/String;)V"]),
    ),
    ("jdkLogFormatter", Exact(&[])),
    ("jdkBox", Counted(&["java/lang/Integer#<init>(I)V"])),
    ("jdkJoinerPlain", Exact(&[])),
    (
        "jdkJoinerBuilder",
        Counted(&[
            SIZE,
            "java/util/StringJoiner#<init>(Ljava/lang/CharSequence;)V",
        ]),
    ),
    (
        "jdkJoinerNull",
        Counted(&["java/util/StringJoiner#<init>(Ljava/lang/CharSequence;)V"]),
    ),
    (
        "jdkEvent",
        Exact(&["java/util/EventObject#<init>(Ljava/lang/Object;)V"]),
    ),
    (
        "jdkEventNull",
        Counted(&["java/util/EventObject#<init>(Ljava/lang/Object;)V"]),
    ),
    ("jdkDate", Exact(&["java/util/Date#<init>(J)V"])),
    (
        "jdkEventText",
        Counted(&[
            SIZE,
            "java/util/EventObject#<init>(Ljava/lang/Object;)V",
            "java/util/EventObject#toString()Ljava/lang/String;",
        ]),
    ),
    (
        "jdkValueKeys",
        Counted(&[
            "java/util/BitSet#<init>()V",
            "java/util/BitSet#<init>()V",
            "java/util/BitSet#equals(Ljava/lang/Object;)Z",
        ]),
    ),
    (
        "jdkValueSuper",
        Counted(&[
            "java/util/BitSet#<init>()V",
            "java/util/BitSet#<init>()V",
            "java/util/BitSet#equals(Ljava/lang/Object;)Z",
        ]),
    ),
    (
        "jdkSuperCallsBack",
        Counted(&[
            SIZE,
            "javax/net/ssl/SSLParameters#<init>([Ljava/lang/String;)V",
        ]),
    ),
    ("jdkIdentitySuper", Exact(&[])),
];

#[test]
fn an_unmodelled_constructor_is_a_counted_opaque_call() {
    let fixture = javac_fixture::Fixture::build(
        "opaque-constructors",
        &[("demo/Probe.java", PROBE), ("lib/Sink.java", SINK)],
    );
    let oracle: Vec<(&str, &str)> = JAVA25
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .collect();
    let names: Vec<&str> = ROWS.iter().map(|(name, _)| *name).collect();
    assert_eq!(
        oracle.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        names
    );
    let mut failures = Vec::new();
    for ((name, expect), (_, java)) in ROWS.iter().zip(oracle) {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let mut calls = host.unknown_host_calls();
        // Whether `new` also counts the initializer of an omitted class is another matter (#760).
        calls.retain(|(call, _)| !(call.starts_with("lib/") && call.ends_with("#<clinit>()V")));
        calls.sort();
        let (Exact(want) | Counted(want)) = expect;
        let mut times = std::collections::BTreeMap::new();
        for call in *want {
            *times.entry(call.to_string()).or_insert(0) += 1;
        }
        let want: Vec<(String, usize)> = times.into_iter().collect();
        let ran = match expect {
            Exact(_) => matches!(&answer, Ok(Value::Ref(Some(text))) if text == java),
            Counted(_) => matches!(&answer, Ok(_) | Err(NativeError::UnknownValueUsed { .. })),
        };
        if !ran || calls != want {
            failures.push(format!("{name}: Java={java}, {answer:?}, {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Only so many `Properties` builders are recorded. The constructors that take one past
/// that number are still the model's: they are not counted.
#[test]
fn an_item_past_the_recorded_builders_is_not_an_opaque_call() {
    let fixture = javac_fixture::Fixture::build(
        "many-items",
        &[
            (
                "net/minecraft/world/item/Item.java",
                "package net.minecraft.world.item; public class Item { public Item(Properties p) {} public static class Properties {} }",
            ),
            (
                "net/minecraft/world/level/block/Block.java",
                "package net.minecraft.world.level.block; public class Block {}",
            ),
            (
                "net/minecraft/world/item/BlockItem.java",
                "package net.minecraft.world.item; import net.minecraft.world.level.block.Block; public class BlockItem extends Item { public BlockItem(Block b, Properties p) { super(p); } }",
            ),
            (
                "demo/Many.java",
                "package demo; import net.minecraft.world.item.*; public class Many { public static int make() { int n = 0; for (; n < 600; n++) { new Item(new Item.Properties()); new BlockItem(null, new Item.Properties()); } return n; } }",
            ),
        ],
    );
    let mut host = fixture.jar.seed_host(StdHost::new());
    let made =
        fixture
            .jar
            .invoke_method_with_args("demo/Many", "make", "()I", None, &[], &mut host);
    assert!(matches!(made, Ok(Value::Int(600))), "{made:?}");
    assert_eq!(host.unknown_host_calls(), []);
}
