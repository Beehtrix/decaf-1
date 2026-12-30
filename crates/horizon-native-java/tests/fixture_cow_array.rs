//! `new CopyOnWriteArrayList<>(array)` holds the array's elements.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};

const COW: &str = include_str!("fixtures/cow_array/Cow.java");
const INIT: &str = include_str!("fixtures/cow_array/Init.java");
const JAVA25: &str = include_str!("fixtures/cow_array/java25.txt");

/// Rows the runtime does not answer: the list is read after an omitted class changed its source.
const COUNTED: [&str; 2] = ["listChanged", "listChangedReference"];

const CONSTRUCTOR: &str = "java/util/concurrent/CopyOnWriteArrayList#<init>([Ljava/lang/Object;)V";

#[test]
fn a_copy_on_write_list_holds_the_elements_of_its_array() {
    let fixture = javac_fixture::Fixture::build(
        "cow-array",
        &[("demo/Cow.java", COW), ("lib/Init.java", INIT)],
    );
    let mut failures = Vec::new();
    for (name, expected) in JAVA25.lines().map(|line| line.split_once('=').unwrap()) {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Cow",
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
            // The constructor itself is counted, once: the omitted call alone
            // already leaves the list of calls nonempty.
            let constructed = calls
                .iter()
                .any(|(call, count)| call == CONSTRUCTOR && *count == 1);
            if !constructed {
                failures.push(format!("{name}: constructor not counted once, {calls:?}"));
            }
        } else if text != expected {
            failures.push(format!("{name}: Java={expected}, {text} {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
