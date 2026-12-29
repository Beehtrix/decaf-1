//! The bounded and concurrent queues, and `PriorityBlockingQueue`, against JDK 25: capacity,
//! `null`, `equals`, `drainTo` and exceptions. Every row of `java25.txt` is JDK 25's; `counted`
//! rows wait, or run a method a subclass overrides, and are counted.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};
use javac_fixture::Fixture;

const PROBE: &str = include_str!("fixtures/blocking_queues/demo/Probe.java");
const JAVA25: &str = include_str!("fixtures/blocking_queues/java25.txt");

#[test]
fn the_queues_answer_as_jdk_25() {
    let fixture = Fixture::build("blocking-queues", &[("demo/Probe.java", PROBE)]);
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
        let right = if row.starts_with("counted") {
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
    assert_eq!(JAVA25.lines().count(), 81);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
