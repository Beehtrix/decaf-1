//! A constructor reference builds what `new` builds: the same answer and the same counted
//! calls, over a source that is whole and over one an omitted class has changed.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use std::collections::BTreeMap;

use horizon_native_java::{StdHost, Value};

const REFS: &str = include_str!("fixtures/constructor_refs/Refs.java");
const INIT: &str = include_str!("fixtures/constructor_refs/Init.java");
const JAVA25: &str = include_str!("fixtures/constructor_refs/java25.txt");
const REPLACED: &str = include_str!("fixtures/constructor_refs/Replaced.java");
const PAIR: &str = include_str!("fixtures/constructor_refs/platform/Pair.java");
const IDENTIFIER: &str = include_str!("fixtures/constructor_refs/platform/Identifier.java");
const SOUND_EVENT: &str = include_str!("fixtures/constructor_refs/platform/SoundEvent.java");

#[test]
fn a_constructor_reference_answers_and_counts_like_new() {
    let fixture = javac_fixture::Fixture::build(
        "constructor-refs",
        &[("demo/Refs.java", REFS), ("lib/Init.java", INIT)],
    );
    let java: BTreeMap<&str, &str> = JAVA25
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .collect();
    let run = |name: &str| {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Refs",
            name,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let text = match answer {
            Ok(Value::Ref(Some(text))) => text,
            other => format!("{other:?}"),
        };
        (text, host.unknown_host_calls())
    };
    let mut failures = Vec::new();
    for (&name, &expected) in &java {
        let (text, calls) = run(name);
        // A whole source answers as Java does, or is counted.
        if name.ends_with("Plain") && calls.is_empty() && text != expected {
            failures.push(format!("{name}: Java={expected}, {text}"));
        }
        // A changed source is never answered without a count.
        if name.ends_with("Cleared") && calls.is_empty() && text != expected {
            failures.push(format!("{name}: uncounted, Java={expected}, {text}"));
        }
        if name.contains("Ref") {
            let direct = run(&name.replacen("Ref", "New", 1));
            if (&text, &calls) != (&direct.0, &direct.1) {
                failures.push(format!(
                    "{name}: {text} {calls:?}\n   new: {} {:?}",
                    direct.0, direct.1
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `Pair` and `SoundEvent` are built as another value than the object `new` made. A reference
/// answers that value too, with the counts `new` has, before any accessor and through each one.
#[test]
fn a_constructor_reference_keeps_what_the_constructor_put_in_place_of_the_object() {
    let fixture = javac_fixture::Fixture::build(
        "constructor-refs-replaced",
        &[
            ("demo/Replaced.java", REPLACED),
            ("com/mojang/datafixers/util/Pair.java", PAIR),
            ("net/minecraft/resources/Identifier.java", IDENTIFIER),
            ("net/minecraft/sounds/SoundEvent.java", SOUND_EVENT),
        ],
    );
    let run = |name: &str| {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Replaced",
            name,
            "()Ljava/lang/Object;",
            None,
            &[],
            &mut host,
        );
        (format!("{answer:?}"), host.unknown_host_calls())
    };
    for (class, accessors) in [
        ("pair", ["", "First", "Second"]),
        ("sound", ["", "Location", "Range"]),
    ] {
        for accessor in accessors {
            let direct = run(&format!("{class}New{accessor}"));
            let reference = run(&format!("{class}Ref{accessor}"));
            assert!(direct.1.is_empty(), "{class}New{accessor}: {direct:?}");
            assert!(
                direct.0.starts_with("Ok("),
                "{class}New{accessor}: {direct:?}"
            );
            // The object's own key carries a serial, which the lambda before it moved: the
            // object compares by its kind, what each accessor reads by its value.
            let kind = |text: &str| text.split("key:").next().unwrap().to_owned();
            if accessor.is_empty() {
                assert_eq!(
                    (kind(&reference.0), &reference.1),
                    (kind(&direct.0), &direct.1),
                    "{class}Ref"
                );
            } else {
                assert_eq!(reference, direct, "{class}Ref{accessor}");
            }
        }
    }
}
