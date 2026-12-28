//! An opaque callee may move a buffer or reconfigure a coder it can reach. `lib.Mover` runs in the
//! JDK oracle and is left out of the fixture jar.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};
use javac_fixture::Fixture;

const PROBE: &str = include_str!("fixtures/coder_opaque_calls/demo/Probe.java");
const MOVER: &str = include_str!("fixtures/coder_opaque_calls/lib/Mover.java");
const JAVA25: &str = include_str!("fixtures/coder_opaque_calls/java25.txt");

/// The rows Java answers the same whatever the callee did: exact, with only `Mover` counted.
const EXACT: &[&str] = &[
    "fixedOfBuffer",
    "fixedOfChars",
    "fixedOfEncoder",
    "fixedOfDecoder",
    "unreached",
    "madeAfter",
];

#[test]
fn state_an_opaque_callee_can_change_is_counted_when_read() {
    let fixture = Fixture::build(
        "coder-opaque-calls",
        &[("demo/Probe.java", PROBE), ("lib/Mover.java", MOVER)],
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
            .filter(|call| !call.starts_with("lib/Mover#"))
            .collect();
        let exact = matches!(&answer, Ok(Value::Ref(Some(text))) if text == java);
        let right = if EXACT.contains(&row) {
            exact && counted.is_empty()
        } else {
            counted.iter().any(|call| call.starts_with("java/nio/"))
        };
        eprintln!("{row}: Java={java}, decaf={answer:?}, counted={counted:?}");
        if !right {
            failures.push(format!("{row}: Java {java}, got {answer:?}, {counted:?}"));
        }
    }
    assert_eq!(JAVA25.lines().count(), 31);
    assert!(failures.is_empty(), "{failures:#?}");
}
