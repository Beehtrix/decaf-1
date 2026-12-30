//! A fastutil map made from another map holds its entries.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};

const COPY: &str = include_str!("fixtures/fastutil_map_copy/Copy.java");
const INIT: &str = include_str!("fixtures/fastutil_map_copy/Init.java");
const JAVA25: &str = include_str!("fixtures/fastutil_map_copy/java25.txt");

const STUBS: [(&str, &str); 11] = [
    (
        "it/unimi/dsi/fastutil/objects/ObjectOpenCustomHashSet.java",
        include_str!("fixtures/fastutil_map_copy/platform/ObjectOpenCustomHashSet.java"),
    ),
    (
        "it/unimi/dsi/fastutil/Hash.java",
        include_str!("fixtures/fastutil_map_copy/platform/Hash.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectOpenCustomHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectOpenCustomHashMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectOpenHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectOpenHashMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectLinkedOpenHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectLinkedOpenHashMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectRBTreeMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectRBTreeMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2ObjectArrayMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2ObjectArrayMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Object2IntOpenHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Object2IntOpenHashMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/objects/Reference2ObjectOpenHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Reference2ObjectOpenHashMap.java"),
    ),
    (
        "it/unimi/dsi/fastutil/ints/Int2ObjectOpenHashMap.java",
        include_str!("fixtures/fastutil_map_copy/platform/Int2ObjectOpenHashMap.java"),
    ),
];

/// Rows the runtime does not answer: a map built from two arrays, a `null`
/// map, a map an omitted class changed or a sorted map, a `Reference` map, a
/// subclass whose own `put` Java would call, a source that fills itself as it
/// is read, and a comparator or hash strategy that would stay with the
/// collection, however few entries it is given.
const COUNTED: [&str; 15] = [
    "comparatorArrays",
    "comparatorOnly",
    "strategyOnly",
    "strategySet",
    "emptyComparatorSource",
    "emptySkipListSource",
    "emptyStrategySource",
    "emptyStrategyArrays",
    "arrays",
    "fromNull",
    "changedSource",
    "subclass",
    "sortedSource",
    "referenceMap",
    "lazySource",
];

#[test]
fn a_fastutil_map_copy_holds_the_entries_of_its_source() {
    let mut sources = vec![("demo/Copy.java", COPY), ("lib/Init.java", INIT)];
    sources.extend(STUBS);
    let fixture = javac_fixture::Fixture::build("fastutil-map-copy", &sources);
    let mut failures = Vec::new();
    for (name, expected) in JAVA25.lines().map(|line| line.split_once('=').unwrap()) {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Copy",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let calls = host.unknown_host_calls();
        let text = match answer {
            Ok(Value::Ref(Some(text))) => text,
            other => format!("{other:?}"),
        };
        if COUNTED.contains(&name) {
            // The constructor itself is counted, not only the omitted call.
            if !calls.iter().any(|(call, _)| {
                // A source that fills itself is counted by the copy, as `putAll` is.
                (call.starts_with("it/unimi/") && call.contains("#<init>("))
                    || (name == "lazySource" && call.contains("#putAll("))
            }) {
                failures.push(format!("{name}: constructor uncounted, {text} {calls:?}"));
            }
        } else if text != expected || !calls.is_empty() {
            failures.push(format!("{name}: Java={expected}, {text} {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
