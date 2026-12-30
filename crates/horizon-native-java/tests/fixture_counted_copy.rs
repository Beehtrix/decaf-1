//! Java 25 oracle for lists built by a copy constructor over a source the model
//! does not know (issue #745): each row is Java's answer, a refusal naming the
//! producing call, or a counted call. None ends in an internal error.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost};

const PROBE: &str = include_str!("fixtures/counted_copy/demo/Probe.java");

const JAVA25: &str = include_str!("fixtures/counted_copy/java25.txt");

// Signatures of gson-2.14.0, so that only `demo/` ships and the host's model runs.
const GSON: &str = r#"package com.google.gson;
public final class Gson {
 public Gson(){throw new AssertionError();}
 public String toJson(Object src){throw new AssertionError();}
 public JsonElement toJsonTree(Object src){throw new AssertionError();}
}"#;
const ELEMENT: &str = "package com.google.gson; public abstract class JsonElement {}";

fn fixture() -> javac_fixture::Fixture {
    javac_fixture::Fixture::build(
        "counted-copy",
        &[
            ("com/google/gson/Gson.java", GSON),
            ("com/google/gson/JsonElement.java", ELEMENT),
            ("demo/Probe.java", PROBE),
        ],
    )
}

fn expected(name: &str) -> &str {
    JAVA25
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or_else(|| panic!("missing oracle line {name}"))
}

fn run(
    fixture: &javac_fixture::Fixture,
    host: &mut StdHost,
    method: &str,
) -> Result<horizon_native_java::Value, NativeError> {
    fixture.jar.invoke_method_with_args(
        "demo/Probe",
        method,
        "()Ljava/lang/String;",
        None,
        &[],
        host,
    )
}

/// Rows that read nothing unknown: never used, or emptied by `clear()`.
#[test]
fn an_unread_or_cleared_copy_answers_as_java() {
    let fixture = fixture();
    for method in [
        "listNotUsed",
        "identityNotUsed",
        "identityAndPassing",
        "otherListsNotUsed",
        "clearedIsEmpty",
        "clearedThenWritten",
        "clearedThroughView",
        "clearedLinkedList",
        "clearedVector",
        "appendedThenCleared",
        "clearedCopyOnWrite",
        "clearedSubclass",
        "overridingSubclass",
        "unmodifiableListMutators",
        "unmodifiableMapMutators",
        "unmodifiableKnownMutators",
        "searchArrayList",
        "searchLinkedList",
        "searchVector",
        "searchCopyOnWrite",
        "searchArrayDeque",
        "searchImmutable",
        "searchPastNull",
        "searchKnownList",
        "equalsItself",
        "refOverridingSize",
        "refClearThenSize",
        "refKnownList",
        "copyOfCopyCleared",
        "storedByReference",
        "comparedByIdentity",
        "answersWithoutContents",
        "addAllThroughView",
        "searchPastValues",
        "syncUnmodifiableMutators",
        "syncUnmodifiableKept",
        "addAllCaughtHere",
        "bulkNull",
        "clearedVectorSubclass",
        "clearedGson",
        "syncOverridingAdd",
        "twiceSyncOverridingAdd",
    ] {
        assert_eq!(fixture.text(method), expected(method), "{method}");
    }
}

#[test]
fn a_read_of_unknown_contents_refuses_naming_the_producing_call() {
    let fixture = fixture();
    for (method, producer) in [
        ("listSize", "synchronizedCollection"),
        ("listGet", "synchronizedCollection"),
        ("hashSetSource", "synchronizedCollection"),
        ("checkedSize", "checkedCollection"),
        ("identityKeySet", "keySet"),
        ("identityValues", "values"),
        ("identitySyncSize", "synchronizedCollection"),
        ("identitySyncToArray", "synchronizedCollection"),
        ("identitySyncAddAll", "synchronizedCollection"),
        ("linkedSize", "synchronizedCollection"),
        ("linkedPeek", "synchronizedCollection"),
        ("vectorElement", "synchronizedCollection"),
        ("vectorCapacity", "synchronizedCollection"),
        ("copyOnWriteSize", "synchronizedCollection"),
        ("subclassSize", "synchronizedCollection"),
        ("subclassOwnRead", "synchronizedCollection"),
        ("isEmpty", "synchronizedCollection"),
        ("forEachLoop", "synchronizedCollection"),
        ("forEachCall", "synchronizedCollection"),
        ("stream", "synchronizedCollection"),
        ("contains", "synchronizedCollection"),
        ("toStringOf", "synchronizedCollection"),
        ("hashCodeOf", "synchronizedCollection"),
        ("equalsOf", "synchronizedCollection"),
        ("removeElement", "synchronizedCollection"),
        ("setAt", "synchronizedCollection"),
        ("addAt", "synchronizedCollection"),
        ("subList", "synchronizedCollection"),
        ("catchesIndex", "synchronizedCollection"),
        ("addThenSize", "synchronizedCollection"),
        ("addThenGet", "synchronizedCollection"),
        ("viewOfCopy", "synchronizedCollection"),
        ("readByJarCode", "synchronizedCollection"),
        ("hashSetCopy", "synchronizedCollection"),
        ("treeSetCopy", "synchronizedCollection"),
        ("arrayDequeCopy", "synchronizedCollection"),
        ("priorityQueueCopy", "synchronizedCollection"),
        ("hashMapCopy", "checkedMap"),
        ("treeMapCopy", "checkedMap"),
        ("addAllInto", "synchronizedCollection"),
        ("putAllInto", "checkedMap"),
        ("refSize", "synchronizedCollection"),
        ("refContains", "synchronizedCollection"),
        ("refToString", "synchronizedCollection"),
        ("refForEach", "synchronizedCollection"),
        ("unboundRefSize", "synchronizedCollection"),
        ("unmodifiableViewSize", "synchronizedCollection"),
        ("copyOfCopy", "synchronizedCollection"),
        ("addCopyTo", "synchronizedCollection"),
        ("searchPastList", "synchronizedCollection"),
        ("otherListCompared", "synchronizedCollection"),
        ("containerText", "synchronizedCollection"),
        ("linkedCopyOfCopy", "synchronizedCollection"),
        ("vectorCopyOfCopy", "synchronizedCollection"),
        ("copyOnWriteCopyOfCopy", "synchronizedCollection"),
        ("priorityQueueOfCopy", "synchronizedCollection"),
        ("blockingQueueOfCopy", "synchronizedCollection"),
        ("queueNotRead", "synchronizedCollection"),
        ("addAllOverridingAdd", "synchronizedCollection"),
        ("addAllOverridingThroughView", "synchronizedCollection"),
        ("refSyncOverridingAdd", "synchronizedCollection"),
        ("addFirstCallingOwnAdd", "synchronizedCollection"),
        ("bulkJarCollection", "synchronizedCollection"),
        ("bulkUnknownSource", "synchronizedCollection"),
        ("concatCopy", "synchronizedCollection"),
        ("gsonText", "synchronizedCollection"),
        ("gsonTree", "synchronizedCollection"),
        ("gsonNested", "synchronizedCollection"),
        ("gsonSubclass", "synchronizedCollection"),
        ("gsonView", "synchronizedCollection"),
        ("syncUnmodifiableKeptSize", "synchronizedCollection"),
        ("drainedContains", "synchronizedCollection"),
        ("drainedAdd", "synchronizedCollection"),
        ("drainedAddFirst", "synchronizedCollection"),
        ("drainedRemove", "synchronizedCollection"),
        ("drainedView", "synchronizedCollection"),
    ] {
        let mut host = fixture.jar.seed_host(StdHost::new());
        match run(&fixture, &mut host, method) {
            Err(NativeError::UnknownValueUsed { call }) => {
                assert_eq!(call.name, producer, "{method}");
            }
            other => panic!("{method}: expected a refusal naming {producer}, got {other:?}"),
        }
    }
}

/// The part of fastutil's list the program below calls.
const FASTUTIL: &str = "package it.unimi.dsi.fastutil.objects;
public class ObjectArrayList<K> extends java.util.AbstractList<K> {
  public ObjectArrayList(java.util.Collection<? extends K> c) {}
  public boolean add(K k) { return true; }
  public K get(int index) { return null; }
  public int size() { return 0; }
}";

/// JDK 25 with fastutil 8.5.18: `size` is 3, `text` is `[b, a]`.
const FASTUTIL_COPY: &str = r#"package demo;
import it.unimi.dsi.fastutil.objects.ObjectArrayList;
import java.util.*;
public class Fast {
  static List<Object> copy() { return new ArrayList<>(Collections.synchronizedCollection(new ArrayList<>(List.of("b", "a")))); }
  public static String size() { ObjectArrayList<Object> l = new ObjectArrayList<>(copy()); l.add("z"); return "" + l.size(); }
  public static String text() { return "" + new ObjectArrayList<>(copy()); }
}
"#;

#[test]
fn a_fastutil_copy_of_unknown_contents_is_refused() {
    let fixture = javac_fixture::Fixture::build(
        "counted-copy-fastutil",
        &[
            (
                "it/unimi/dsi/fastutil/objects/ObjectArrayList.java",
                FASTUTIL,
            ),
            ("demo/Fast.java", FASTUTIL_COPY),
        ],
    );
    for method in ["size", "text"] {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Fast",
            method,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        assert!(
            matches!(&answer, Err(NativeError::UnknownValueUsed { call }) if call.name == "synchronizedCollection"),
            "{method}: {answer:?}"
        );
    }
}

/// Storing, passing and identity comparisons read no contents: only the copy
/// constructor and the call that produced its source are counted.
#[test]
fn handling_an_unknown_list_is_not_counted() {
    let fixture = fixture();
    for method in [
        "storedByReference",
        "comparedByIdentity",
        "identityAndPassing",
        "equalsItself",
        "searchArrayList",
    ] {
        let mut host = fixture.jar.seed_host(StdHost::new());
        run(&fixture, &mut host, method).unwrap_or_else(|error| panic!("{method}: {error}"));
        let calls = host.unknown_host_calls();
        let counted: usize = calls.iter().map(|(_, times)| *times).sum();
        assert_eq!(counted, 2, "{method}: {calls:?}");
    }
}

/// A set built from the unknown list is counted, on top of the calls that
/// produced it.
#[test]
fn a_set_of_unknown_contents_is_counted() {
    let fixture = fixture();
    let mut host = fixture.jar.seed_host(StdHost::new());
    run(&fixture, &mut host, "setOfCopy").unwrap_or_else(|error| panic!("setOfCopy: {error}"));
    let calls = host.unknown_host_calls();
    let counted = "java/util/HashSet#<init>(Ljava/util/Collection;)V";
    assert!(
        calls.iter().any(|(call, _)| call == counted),
        "{counted} not counted in {calls:?}"
    );
}
