//! What a modelled JDK constructor does before the object is ready (#767): the overridable
//! methods it calls on a jar subclass, the `toString()` of a program object given as cause
//! or detail, single classes' messages, and the arguments it rejects. `java25.txt` is
//! captured on JDK 25, one JVM per row.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost, Value};

const PROBE: &str = include_str!("fixtures/jdk_constructors/Probe.java");
const JAVA25: &str = include_str!("fixtures/jdk_constructors/java25.txt");

/// The rows that are not answered, and the calls each counts once. Every other row gives
/// Java's answer and counts nothing.
const COUNTED: &[(&str, &[&str])] = &[
    (
        "initCauseOverridden",
        &[
            "java/lang/AssertionError#<init>(Ljava/lang/Object;)V",
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/lang/Throwable#getCause()Ljava/lang/Throwable;",
            "java/lang/Throwable#getMessage()Ljava/lang/String;",
        ],
    ),
    (
        "hashtableBoth",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/Hashtable#putAll(Ljava/util/Map;)V",
        ],
    ),
    (
        "treeSetSorted",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/TreeSet#<init>(Ljava/util/Collection;)V",
        ],
    ),
    (
        "arrayDequeAddLast",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/ArrayDeque#<init>(Ljava/util/Collection;)V",
        ],
    ),
    (
        "sortedCopy",
        &[
            "java/util/concurrent/ConcurrentSkipListMap#<init>(Ljava/util/SortedMap;)V",
            "java/util/concurrent/ConcurrentSkipListMap#size()I",
        ],
    ),
    (
        "unknownCharset",
        &["java/io/OutputStreamWriter#<init>(Ljava/io/OutputStream;Ljava/lang/String;)V"],
    ),
    (
        "priorityNullElement",
        &[
            "java/util/concurrent/PriorityBlockingQueue#<init>(Ljava/util/Collection;)V",
            "java/util/concurrent/PriorityBlockingQueue#size()I",
        ],
    ),
];

#[test]
fn a_modelled_constructor_checks_and_calls_what_the_jdk_does() {
    let fixture = javac_fixture::Fixture::build("jdk-constructors", &[("demo/Probe.java", PROBE)]);
    let mut failures = Vec::new();
    let mut counted = 0;
    for line in JAVA25.lines() {
        let (name, java) = line.split_once('=').unwrap();
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let calls = host.unknown_host_calls();
        let ran = match COUNTED.iter().find(|(row, _)| *row == name) {
            Some((_, want)) => {
                counted += 1;
                let want: Vec<(String, usize)> = want.iter().map(|c| (c.to_string(), 1)).collect();
                calls == want
                    && matches!(&answer, Ok(_) | Err(NativeError::UnknownValueUsed { .. }))
            }
            None => {
                calls.is_empty() && matches!(&answer, Ok(Value::Ref(Some(text))) if text == java)
            }
        };
        if !ran {
            failures.push(format!("{name}: Java={java}, {answer:?}, {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(counted, COUNTED.len(), "every counted row is in the oracle");
}
