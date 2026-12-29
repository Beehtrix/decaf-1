//! `ConcurrentHashMap`, `Hashtable`, `WeakHashMap` and `Properties` are walked in the order of
//! their own tables. Every row of `java25.txt` is JDK 25's; one whose order Java itself does not
//! fix, or draws from a tree bin, is counted.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};
use javac_fixture::Fixture;

const PROBE: &str = include_str!("fixtures/map_order/demo/Probe.java");
const JAVA25: &str = include_str!("fixtures/map_order/java25.txt");
const MAPS: &str = include_str!("fixtures/map_order/com/google/common/collect/Maps.java");
/// Counted rows besides those named `counted*`: a key of an identity hash or a
/// tree bin leaves their order unknown, or may have resized the table.
const COUNTED: &[&str] = &[
    "idLastRun",
    "idEnumLastRun",
    "idHashMapFullBin",
    "idFullBin",
    "idReplaceInFullBin",
    "wrapEnumCopy",
    "wrapEnumText",
    "wrapSetCopy",
    "wrapHashMapForEach",
    "guavaTree",
    "propsDefaultsTree",
    "propsKeySet",
    "propsValues",
    "propsKeySetCopy",
    "propsEmptyKeys",
    "propsKeySetLater",
    "propsEmptyEntriesLater",
    "idKeyChurnFull",
];

#[test]
fn the_maps_are_walked_in_the_order_of_their_tables() {
    let fixture = Fixture::build(
        "map-order",
        &[
            ("demo/Probe.java", PROBE),
            ("com/google/common/collect/Maps.java", MAPS),
        ],
    );
    let mut failures = Vec::new();
    for line in JAVA25.lines() {
        let (row, java) = line.split_once('=').unwrap();
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            row,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let counted: Vec<String> = host
            .unknown_host_calls()
            .into_iter()
            .map(|(call, _)| call)
            .collect();
        let exact = matches!(&answer, Ok(Value::Ref(Some(text))) if text == java);
        let right = if row.starts_with("counted") || COUNTED.contains(&row) {
            !counted.is_empty()
        } else {
            exact && counted.is_empty()
        };
        if !right {
            failures.push(format!(
                "{row}:\n  Java  {java}\n  decaf {answer:?} {counted:?}"
            ));
        }
    }
    assert_eq!(JAVA25.lines().count(), 101);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
