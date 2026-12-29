//! `ConcurrentSkipListMap` and `ConcurrentSkipListSet` against JDK 25: order, `null`, bulk
//! operations, views, iterators and callbacks that change the list while it is walked; and what
//! `TreeMap` and `TreeSet` share with them (`remove(key, value)`, `equals`, a comparator class).
//! A row is answered exactly, or it is listed in `counted.txt` and counted.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{StdHost, Value};
use javac_fixture::Fixture;

const JAVA25: &str = include_str!("fixtures/skip_lists/java25.txt");
const COUNTED: &str = include_str!("fixtures/skip_lists/counted.txt");
const SOURCES: &[(&str, &str)] = &[
    (
        "demo/Members.java",
        include_str!("fixtures/skip_lists/demo/Members.java"),
    ),
    (
        "demo/Views.java",
        include_str!("fixtures/skip_lists/demo/Views.java"),
    ),
    (
        "demo/Reference.java",
        include_str!("fixtures/skip_lists/demo/Reference.java"),
    ),
    (
        "demo/Trees.java",
        include_str!("fixtures/skip_lists/demo/Trees.java"),
    ),
    (
        "demo/Equality.java",
        include_str!("fixtures/skip_lists/demo/Equality.java"),
    ),
    (
        "demo/Walks.java",
        include_str!("fixtures/skip_lists/demo/Walks.java"),
    ),
    (
        "demo/Others.java",
        include_str!("fixtures/skip_lists/demo/Others.java"),
    ),
];

struct Answer {
    text: Option<String>,
    counted: Vec<String>,
    shown: String,
}

fn run(fixture: &Fixture, row: &str) -> Answer {
    let mut host = fixture.jar.seed_host(StdHost::new());
    let at: Vec<&str> = row.split('.').collect();
    let (descriptor, args) = match at[..] {
        [_, kind, seed] => (
            "(II)Ljava/lang/String;",
            vec![
                Value::Int(kind.parse().unwrap()),
                Value::Int(seed.parse().unwrap()),
            ],
        ),
        _ => ("()Ljava/lang/String;", Vec::new()),
    };
    let method = if args.is_empty() { at[1] } else { "run" };
    let answer = fixture.jar.invoke_method_with_args(
        &format!("demo/{}", at[0]),
        method,
        descriptor,
        None,
        &args,
        &mut host,
    );
    Answer {
        shown: format!("{answer:?}"),
        text: match answer {
            Ok(Value::Ref(Some(text))) => Some(text.replace('\\', "\\\\").replace('\n', "\\n")),
            _ => None,
        },
        counted: host
            .unknown_host_calls()
            .into_iter()
            .map(|(call, _)| call)
            .collect(),
    }
}

fn check(rows: &[(&str, &str)], failure: impl Fn(&str, &str, &Answer) -> bool) {
    let fixture = Fixture::build("skip-lists", SOURCES);
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, java)| {
            let answer = run(&fixture, row);
            failure(row, java, &answer).then(|| {
                format!(
                    "{row}:\n  Java  {java}\n  decaf {} {:?}",
                    answer.shown, answer.counted
                )
            })
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn rows(walks: bool) -> Vec<(&'static str, &'static str)> {
    JAVA25
        .lines()
        .map(|line| line.split_once('=').unwrap())
        .filter(|(row, _)| row.starts_with("Walks.") == walks)
        .collect()
}

/// A debug build's interpreter frames are large. On the default 2 MiB test thread a row that
/// compares keys inside a lambda sits at the frame bound (`frame_bound.rs`), and with the
/// default debuginfo, as CI builds, the host call below the last admitted frame overflowed the
/// thread. The rows run on a roomy thread, as `fixture_callbacks_rc261` does.
fn roomy(rows: fn()) {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(rows)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn members_and_views_answer_as_jdk_25() {
    roomy(members_and_views);
}

fn members_and_views() {
    let counted: Vec<&str> = COUNTED.lines().collect();
    let rows = rows(false);
    assert_eq!((rows.len(), counted.len()), (634, 152));
    check(&rows, |row, java, answer| {
        if counted.contains(&row) {
            answer.counted.is_empty()
        } else {
            answer.text.as_deref() != Some(java) || !answer.counted.is_empty()
        }
    });
}

/// Callbacks and loops that put and remove keys at random. Where the walk goes on from a key
/// that was removed while another was inserted is not known, and counted: never a wrong answer.
#[test]
fn walks_over_a_changing_list_answer_as_jdk_25_or_count() {
    roomy(walks_over_a_changing_list);
}

fn walks_over_a_changing_list() {
    let rows = rows(true);
    let counted = std::cell::Cell::new(0);
    check(&rows, |_, java, answer| {
        if answer.counted.is_empty() {
            return answer.text.as_deref() != Some(java);
        }
        counted.set(counted.get() + 1);
        false
    });
    assert_eq!((rows.len(), counted.get()), (760, 59));
}
