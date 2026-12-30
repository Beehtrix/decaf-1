//! An opaque callee may write any array it can reach (#712). `lib.Mutator`
//! runs in the JDK oracle but is omitted from the fixture jar.

#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost, Value};
use javac_fixture::Fixture;

const PROBE: &str = include_str!("fixtures/opaque_array_writes/demo/Probe.java");
const MUTATOR: &str = include_str!("fixtures/opaque_array_writes/lib/Mutator.java");
const JAVA25: &str = include_str!("fixtures/opaque_array_writes/java25.txt");

/// The rows that count, with what the read is counted as. Every other row
/// answers Java's text and counts only its `Mutator` calls.
const COUNTED: &[(&str, &str)] = &[
    ("objectArgument", "java/lang/reflect/Array#get("),
    ("intArgument", "java/lang/reflect/Array#getInt("),
    ("objectStatic", "java/lang/reflect/Array#get("),
    ("intStatic", "java/lang/reflect/Array#getInt("),
    ("booleanElement", "java/lang/reflect/Array#getBoolean("),
    ("byteElement", "java/lang/reflect/Array#getByte("),
    ("charElement", "java/lang/reflect/Array#getChar("),
    ("shortElement", "java/lang/reflect/Array#getShort("),
    ("longElement", "java/lang/reflect/Array#getLong("),
    ("floatElement", "java/lang/reflect/Array#getFloat("),
    ("doubleElement", "java/lang/reflect/Array#getDouble("),
    // The callee may as well have replaced the inner array.
    ("innerWritten", "java/lang/reflect/Array#get("),
    ("innerReplaced", "java/lang/reflect/Array#get("),
    ("innerHeld", "java/lang/reflect/Array#getInt("),
    ("inRecord", "java/lang/reflect/Array#getInt("),
    ("inList", "#get("),
    ("inMap", "#get("),
    ("inField", "java/lang/reflect/Array#getInt("),
    ("inLambda", "java/lang/reflect/Array#getInt("),
    ("asListAfter", "java/util/List#get("),
    ("asListBefore", "java/util/List#get("),
    ("asListPassed", "java/lang/reflect/Array#get("),
    ("cloned", "java/lang/reflect/Array#getInt("),
    ("copiedOf", "java/lang/reflect/Array#getInt("),
    ("copiedRange", "java/lang/reflect/Array#get("),
    ("arraycopied", "java/lang/reflect/Array#getInt("),
    ("arraycopiedBytes", "java/lang/reflect/Array#getByte("),
    ("copiedByHand", "java/lang/reflect/Array#getByte("),
    ("streamed", "java/util/Arrays#stream("),
    ("streamedBefore", "java/util/stream/Stream#findFirst("),
    ("printed", "java/util/Arrays#toString("),
    ("printedDeep", "java/util/Arrays#deepToString("),
    ("hashed", "java/util/Arrays#hashCode("),
    ("equalArrays", "java/util/Arrays#equals("),
    ("valueOfChars", "java/lang/String#valueOf("),
    ("stringOfChars", "java/lang/String#<init>("),
    ("stringOfBytes", "java/lang/String#<init>("),
    ("appended", "java/lang/StringBuilder#append("),
    ("formatted", "java/lang/String#format("),
    ("reflected", "java/lang/reflect/Array#get("),
    ("reflectiveWrite", "java/lang/reflect/Array#getInt("),
    ("forEach", "java/lang/reflect/Array#getInt("),
    ("listOf", "java/util/List#of("),
    ("sorted", "java/util/Arrays#sort("),
    ("partlyStored", "java/lang/reflect/Array#getInt("),
    ("writtenAgain", "java/lang/reflect/Array#getInt("),
    ("beyondBound", "java/lang/reflect/Array#getInt("),
    ("comparedIdentity", "java/lang/reflect/Array#get("),
    ("comparedNull", "java/lang/reflect/Array#get("),
    ("typeTest", "java/lang/reflect/Array#get("),
    ("branched", "java/lang/reflect/Array#getBoolean("),
    ("switched", "java/lang/reflect/Array#getInt("),
    ("doubledStore", "java/lang/reflect/Array#getDouble("),
    ("viewContains", "java/util/List#contains("),
    ("viewText", "java/util/List#toString("),
    ("viewIterated", "java/util/Iterator#next("),
    ("unmodifiableView", "java/util/List#get("),
    ("subListView", "java/util/List#get("),
    ("copiedView", "java/util/ArrayList#get("),
    ("viewWrittenAfter", "java/lang/reflect/Array#get("),
    ("joined", "java/lang/String#join("),
    ("addedAll", "java/util/Collections#addAll("),
    ("inputStream", "java/io/ByteArrayInputStream#read("),
    ("bufferedStream", "java/io/ByteArrayInputStream#read("),
    ("keptStored", "java/lang/reflect/Array#getInt("),
    ("keptBytes", "java/lang/reflect/Array#getByte("),
    ("keptStrings", "java/lang/reflect/Array#get("),
    ("keptFilled", "java/lang/reflect/Array#getInt("),
    ("keptCopiedInto", "java/lang/reflect/Array#getInt("),
    ("keptTwice", "java/lang/reflect/Array#getInt("),
    ("keptElement", "java/lang/reflect/Array#getInt("),
    ("methodReferenceStream", "java/lang/reflect/Array#getInt("),
    ("mappedStream", "java/lang/reflect/Array#getInt("),
    ("mapperCapture", "java/lang/reflect/Array#getInt("),
    ("throwableCause", "java/lang/reflect/Array#getInt("),
    ("throwableSuppressed", "java/lang/reflect/Array#getInt("),
    ("causeList", "java/util/List#get("),
    ("builderLength", "java/lang/StringBuilder#length()"),
    ("stringLength", "java/lang/String#length()"),
    ("privateTableReturned", "java/lang/reflect/Array#getInt("),
    ("privateTablePassed", "java/lang/reflect/Array#getInt("),
    ("privateTableCaptured", "java/lang/reflect/Array#getInt("),
    ("privateTableListed", "java/lang/reflect/Array#get("),
    ("privateTableRow", "java/lang/reflect/Array#getInt("),
    // The callee writes the table through a callback it was given.
    ("privateTableStored", "java/lang/reflect/Array#getInt("),
    ("privateTableFilled", "java/lang/reflect/Array#getInt("),
    ("privateTableSorted", "java/lang/reflect/Array#getInt("),
    ("privateTableCopiedInto", "java/lang/reflect/Array#getInt("),
    ("privateTableAliased", "java/lang/reflect/Array#get("),
    ("copyOfNarrow", "java/util/Arrays#copyOf("),
    ("rangeNarrow", "java/util/Arrays#copyOfRange("),
    ("ownValueOf", "java/lang/reflect/Array#getInt("),
    ("ownAppend", "java/lang/reflect/Array#getInt("),
    ("ownToString", "java/lang/reflect/Array#get("),
    ("newStringHand", "java/lang/String#<init>("),
    ("valueOfHand", "java/lang/String#valueOf("),
    ("sumHand", "java/util/stream/IntStream#of("),
    ("longHand", "java/util/stream/LongStream#of("),
    ("selfStore", "java/lang/reflect/Array#getInt("),
    ("selfStoreText", "java/lang/String#<init>("),
    ("handOverwritten", "java/lang/reflect/Array#getChar("),
    ("intOfLazy", "java/util/stream/IntStream#findFirst("),
    ("longOfLazy", "java/util/stream/LongStream#sum("),
    ("intOfMapped", "java/util/stream/IntStream#sum("),
    ("bound", "java/lang/reflect/Array#getInt("),
    ("inserted", "java/lang/reflect/Array#getInt("),
    ("arrayedHandle", "java/lang/reflect/Array#getInt("),
    ("listedHandle", "java/lang/reflect/Array#getInt("),
    ("built", "java/lang/reflect/Array#getInt("),
    ("supplied", "java/lang/reflect/Array#getInt("),
    ("combined", "java/lang/reflect/Array#getInt("),
    ("accumulated", "java/lang/reflect/Array#getInt("),
    ("finished", "java/lang/reflect/Array#getInt("),
    ("stagedIterator", "java/lang/reflect/Array#getInt("),
    ("stagedIteratorCapture", "java/lang/reflect/Array#getInt("),
    ("stagedIteratorPulled", "java/lang/reflect/Array#getInt("),
    ("cloneThenPassed", "java/lang/reflect/Array#getInt("),
    // The `String` is counted; the array it could not write stays exact.
    ("inertCharset", "java/lang/String#<init>("),
    // A constructor no model answers is an opaque call like any other (#720).
    ("constructedInt", "java/lang/reflect/Array#getInt("),
    ("constructedObject", "java/lang/reflect/Array#get("),
];

/// Rows that use an element the callee may have written: the use is refused
/// with the callee's name, with nothing further to count.
const REFUSED: &[&str] = &["viewSetOld"];

/// Rows whose own JDK value is counted while the array stays readable: it
/// holds nothing of the jar's, so printing it can write no array.
const JDK_VALUES: &[&str] = &[
    "jdkBigInteger",
    "jdkDate",
    "jdkInstant",
    "jdkAppend",
    "jdkUriHash",
];

#[test]
fn arrays_an_opaque_callee_reaches_count_when_read() {
    let fixture = Fixture::build(
        "opaque-array-writes",
        &[("demo/Probe.java", PROBE), ("lib/Mutator.java", MUTATOR)],
    );
    let mut failures = Vec::new();
    let mut rows = 0;
    for line in JAVA25.lines() {
        rows += 1;
        let (method, java) = line.split_once('=').unwrap();
        let mut host = fixture.jar.seed_host(StdHost::new());
        let actual = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            method,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let unknown = host.unknown_host_calls();
        eprintln!("{method}: Java={java}, Decaf={actual:?}, counted={unknown:?}");
        let exact = matches!(&actual, Ok(Value::Ref(Some(text))) if text == java);
        let beyond_mutator: Vec<_> = unknown
            .iter()
            .filter(|(call, _)| !call.starts_with("lib/Mutator#"))
            .collect();
        if REFUSED.contains(&method) {
            if !matches!(&actual, Err(NativeError::UnknownValueUsed { .. })) {
                failures.push(format!("{method}: want a refusal, got {actual:?}"));
            }
            continue;
        }
        match COUNTED.iter().find(|(name, _)| *name == method) {
            Some((_, read)) => {
                // Counted at the read, and never a different plain answer.
                let wrong = matches!(&actual, Ok(Value::Ref(Some(text)))
                    if text != java && !text.contains('@') && !text.starts_with('['));
                if wrong || !beyond_mutator.iter().any(|(call, _)| call.contains(read)) {
                    failures.push(format!(
                        "{method}: want a counted {read}, got {actual:?} (Java {java}), {unknown:?}"
                    ));
                }
            }
            None => {
                let counted = !beyond_mutator.is_empty() && !JDK_VALUES.contains(&method);
                if !exact || counted {
                    failures.push(format!(
                        "{method}: want exact {java}, got {actual:?}, {unknown:?}"
                    ));
                }
            }
        }
    }
    assert!(rows > COUNTED.len(), "{rows}");
    assert!(
        failures.is_empty(),
        "{} of {rows} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
