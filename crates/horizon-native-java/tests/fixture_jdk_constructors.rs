//! What a modelled JDK constructor does before the object is ready (#767): the overridable
//! methods it calls on a jar subclass, the `toString()` of a program object given as cause
//! or detail, single classes' messages, and the arguments it rejects. `java25.txt` is
//! captured on JDK 25, one JVM per row.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost, Value};
use std::collections::BTreeMap;

const PROBE: &str = include_str!("fixtures/jdk_constructors/Probe.java");
const JAVA25: &str = include_str!("fixtures/jdk_constructors/java25.txt");

/// The rows that are not answered, and the calls each counts, once per time listed. Every
/// other row gives Java's answer and counts nothing.
const COUNTED: &[(&str, &[&str])] = &[
    (
        "weakPutSizeAsked",
        // The source's `size()` override is not run.
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/WeakHashMap#<init>(Ljava/util/Map;)V",
            "java/util/WeakHashMap#<init>(Ljava/util/Map;)V",
        ],
    ),
    (
        "weakPutSizeClaimed",
        // The source's `size()` override is not run.
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/WeakHashMap#<init>(Ljava/util/Map;)V",
            "java/util/WeakHashMap#<init>(Ljava/util/Map;)V",
        ],
    ),
    (
        "treeMapPutSizeAsked",
        // The source's `size()` override is not run.
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/TreeMap#<init>(Ljava/util/Map;)V",
            "java/util/TreeMap#<init>(Ljava/util/Map;)V",
        ],
    ),
    (
        "concurrentPutSizeAsked",
        // The source's `size()` override is not run.
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/concurrent/ConcurrentHashMap#<init>(Ljava/util/Map;)V",
            "java/util/concurrent/ConcurrentHashMap#<init>(Ljava/util/Map;)V",
        ],
    ),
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
        "unknownCharset",
        // Twice: the constructor's check of the name, and the writer family's
        // own guard of it (`io_charset_guard`).
        &[
            "java/io/OutputStreamWriter#<init>(Ljava/io/OutputStream;Ljava/lang/String;)V",
            "java/io/OutputStreamWriter#<init>(Ljava/io/OutputStream;Ljava/lang/String;)V",
        ],
    ),
    (
        "priorityNullElement",
        &["java/util/concurrent/PriorityBlockingQueue#<init>(Ljava/util/Collection;)V"],
    ),
    (
        "otherIteratorCopy",
        &[
            "java/lang/Object#toString()Ljava/lang/String;",
            "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
            "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
            "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
        ],
    ),
    (
        "unorderedCopy",
        &[
            "java/util/concurrent/ArrayBlockingQueue#<init>(IZLjava/util/Collection;)V",
            "java/util/concurrent/ArrayBlockingQueue#<init>(IZLjava/util/Collection;)V",
            "java/util/concurrent/ArrayBlockingQueue#<init>(IZLjava/util/Collection;)V",
            "java/util/concurrent/ArrayBlockingQueue#peek()Ljava/lang/Object;",
        ],
    ),
    (
        "causeSetTwice",
        &["java/lang/BootstrapMethodError#<init>(Ljava/lang/Throwable;)V"],
    ),
    (
        "saxText",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "org/xml/sax/SAXParseException#toString()Ljava/lang/String;",
        ],
    ),
    (
        "saxSubclassText",
        &["org/xml/sax/SAXParseException#toString()Ljava/lang/String;"],
    ),
    (
        "saxSuperText",
        &["org/xml/sax/SAXParseException#toString()Ljava/lang/String;"],
    ),
    (
        "skipListPutNull",
        &["java/util/concurrent/ConcurrentSkipListMap#<init>(Ljava/util/Map;)V"],
    ),
    (
        "delayOffer",
        &[
            "demo/Probe$Offering#size()I",
            "java/util/concurrent/DelayQueue#<init>(Ljava/util/Collection;)V",
        ],
    ),
    (
        "lastLinkedShowing",
        &["java/util/LinkedList#forEach(Ljava/util/function/Consumer;)V"],
    ),
    (
        "plainLinkedShowing",
        &["java/util/LinkedList#forEach(Ljava/util/function/Consumer;)V"],
    ),
    (
        "lastLinkedListing",
        &["java/util/LinkedList#forEach(Ljava/util/function/Consumer;)V"],
    ),
    (
        "plainLinkedListing",
        &["java/util/LinkedList#forEach(Ljava/util/function/Consumer;)V"],
    ),
    (
        "lastViewShowing",
        &["java/util/Collections#unmodifiableList(Ljava/util/List;)Ljava/util/List;"],
    ),
    (
        "setAddAllMeasured",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/LinkedHashSet#addAll(Ljava/util/Collection;)Z",
        ],
    ),
    (
        "skipSetPlainThenNull",
        &["java/lang/Comparable#compareTo(Ljava/lang/Object;)I"],
    ),
    (
        "skipMapHiddenNull",
        &["java/util/concurrent/ConcurrentSkipListMap#<init>(Ljava/util/Map;)V"],
    ),
    (
        "skipSetSortedCopyAdding",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/concurrent/ConcurrentSkipListSet#<init>(Ljava/util/SortedSet;)V",
        ],
    ),
    (
        "skipSetSortedCopyComparator",
        &[
            "java/lang/String#valueOf(Ljava/lang/Object;)Ljava/lang/String;",
            "java/util/concurrent/ConcurrentSkipListSet#<init>(Ljava/util/SortedSet;)V",
            "java/util/concurrent/ConcurrentSkipListSet#add(Ljava/lang/Object;)Z",
        ],
    ),
];

#[test]
fn a_modelled_constructor_checks_and_calls_what_the_jdk_does() {
    // Some rows nest more jar frames than a 2 MiB test thread holds in an
    // unoptimised build (`frame_bound.rs`).
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(check_rows)
        .unwrap()
        .join()
        .unwrap();
}

fn check_rows() {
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
                let mut times = BTreeMap::new();
                for call in *want {
                    *times.entry(call.to_string()).or_insert(0) += 1;
                }
                let want: Vec<(String, usize)> = times.into_iter().collect();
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

const UNCERTAIN: &str = include_str!("fixtures/jdk_constructors/Uncertain.java");
const INIT: &str = include_str!("fixtures/jdk_constructors/Init.java");
const UNCERTAIN_JAVA25: &str = include_str!("fixtures/jdk_constructors/uncertain.txt");

/// `(row, the call that counts it)`. A counted constructor runs no override, so an override's
/// own tally stays at zero where Java counts it.
const UNCERTAIN_ROWS: &[(&str, &str)] = &[
    (
        "linkedQueueOfClearedNull",
        "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
    ),
    (
        "arrayQueueOfClearedTwo",
        "java/util/concurrent/ArrayBlockingQueue#<init>(IZLjava/util/Collection;)V",
    ),
    (
        "arrayDequeOfClearedNull",
        "java/util/ArrayDeque#<init>(Ljava/util/Collection;)V",
    ),
    (
        "concurrentMapOfClearedNull",
        "java/util/concurrent/ConcurrentHashMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "identityCopyOfFilled",
        "java/util/IdentityHashMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "identityRefOfFilled",
        "java/util/IdentityHashMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "identityPutAllOfFilled",
        "demo/Uncertain$Id#putAll(Ljava/util/Map;)V",
    ),
    (
        "treeCopyOfFilled",
        "java/util/TreeMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "listCopyOfCleared",
        "java/util/ArrayList#<init>(Ljava/util/Collection;)V",
    ),
    (
        "errorDetailCleared",
        "java/lang/Object#toString()Ljava/lang/String;",
    ),
    (
        "linkedQueueOfViewOfCleared",
        "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
    ),
    (
        "superQueueOfViewOfCleared",
        "java/util/concurrent/LinkedBlockingQueue#<init>(Ljava/util/Collection;)V",
    ),
    (
        "arrayQueueOfViewOfCleared",
        "java/util/concurrent/ArrayBlockingQueue#<init>(IZLjava/util/Collection;)V",
    ),
    (
        "concurrentMapOfViewOfCleared",
        "java/util/concurrent/ConcurrentHashMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "identityCopyOfViewOfFilled",
        "java/util/IdentityHashMap#<init>(Ljava/util/Map;)V",
    ),
    (
        "identityRefOfViewOfFilled",
        "java/util/IdentityHashMap#<init>(Ljava/util/Map;)V",
    ),
];

/// A class omitted from the jar changes a collection, and a constructor reads it: the
/// constructor is counted, never checked against what the host still stores.
#[test]
fn a_constructor_counts_a_collection_an_omitted_class_changed() {
    let fixture = javac_fixture::Fixture::build(
        "jdk-constructors-uncertain",
        &[("demo/Uncertain.java", UNCERTAIN), ("lib/Init.java", INIT)],
    );
    let java: BTreeMap<&str, &str> = UNCERTAIN_JAVA25
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .collect();
    assert_eq!(java.len(), UNCERTAIN_ROWS.len());
    let mut failures = Vec::new();
    for &(name, counted) in UNCERTAIN_ROWS {
        // Java runs the override these rows tally; the counted constructor does not.
        let expected = match name {
            "identityCopyOfFilled"
            | "identityRefOfFilled"
            | "identityPutAllOfFilled"
            | "treeCopyOfFilled"
            | "identityCopyOfViewOfFilled"
            | "identityRefOfViewOfFilled" => "0",
            _ => java[name],
        };
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Uncertain",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let calls = host.unknown_host_calls();
        if !matches!(&answer, Ok(Value::Ref(Some(text))) if text == expected)
            || !calls.iter().any(|(call, _)| call == counted)
        {
            failures.push(format!(
                "{name}: Java={}, {answer:?}, {calls:?}",
                java[name]
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
