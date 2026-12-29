//! Which class a static access, an annotation query or a lambda initializes, against JDK 25
//! (`fixtures/static_init_review/README.md`). A row is exact, or it counts what the runtime
//! cannot know; it never answers something else without a count.
#[path = "support/javac_fixture.rs"]
mod javac_fixture;

use horizon_native_java::{NativeError, StdHost, Value};

const PROBE: &str = include_str!("fixtures/static_init_review/Probe.java");
const JAR: &str = include_str!("fixtures/static_init_review/PA.java");
const OMITTED: &str = include_str!("fixtures/static_init_review/L.java");
const JAVA25: &str = include_str!("fixtures/static_init_review/java25.txt");

const METAFACTORY: &str = "java/lang/invoke/LambdaMetafactory#metafactory(\
    Ljava/lang/invoke/MethodHandles$Lookup;Ljava/lang/String;Ljava/lang/invoke/MethodType;\
    Ljava/lang/invoke/MethodType;Ljava/lang/invoke/MethodHandle;Ljava/lang/invoke/MethodType;)\
    Ljava/lang/invoke/CallSite;";

/// The rows that are counted, with the call that must be among the counted ones.
const COUNTED: &[(&str, &str)] = &[
    // The omitted interface is searched before the superclass.
    ("hiddenProtected", "demo/pa/PA$Child#FLjava/lang/Object;"),
    ("hiddenPackage", "demo/pa/PA$PkChild#FLjava/lang/Object;"),
    ("protectedFromSub", "lib/L$EmptyB#<clinit>()V"),
    // The field is an omitted supertype's; the jar class itself is not initialized.
    (
        "inheritedInterfaceField",
        "demo/Probe$FieldsChild#FLjava/lang/Object;",
    ),
    ("superThrows", "demo/Probe$Q#FLjava/lang/Object;"),
    ("putInherited", "demo/Probe$PutSub#XI"),
    // The order of two defaults can be seen.
    ("defaultsOmitted", "demo/Probe$DefA#<defaults>()V"),
    ("defaultsFace", "demo/Probe$DefB#<defaults>()V"),
    ("defaultsLowNull", "demo/Probe$DefD#<defaults>()V"),
    ("defaultsBounds", "demo/Probe$DefG#<defaults>()V"),
    // An omitted annotation interface or superclass may name enums.
    ("omittedAnnotation", "lib/L$OmAnn#<defaults>()V"),
    ("omittedOnField", "lib/L$OmAnn4#<defaults>()V"),
    ("omittedSuper", "lib/L$OmSuper#<annotations>()V"),
    ("omittedSuperGet", "lib/L$OmSuper#<annotations>()V"),
    (
        "metaBadChain",
        "java/lang/Throwable#getCause()Ljava/lang/Throwable;",
    ),
    (
        "lambdaDeep",
        "java/lang/StackOverflowError#<frame-bound:12>()V",
    ),
    // The enum's code can throw, or is not followed that far.
    ("shapeOwnOther", "demo/Probe$DSOwnOther#<defaults>()V"),
    ("shapePastEnd", "demo/Probe$DSPastEnd#<defaults>()V"),
    ("shapeBelowZero", "demo/Probe$DSBelowZero#<defaults>()V"),
    ("shapeNullParam", "demo/Probe$DSNullParam#<defaults>()V"),
    ("shapeNullField", "demo/Probe$DSNullField#<defaults>()V"),
    ("shapeNotYet", "demo/Probe$DSNotYet#<defaults>()V"),
    ("shapeNullPick", "demo/Probe$DSNullPick#<defaults>()V"),
    ("shapeNullOther", "demo/Probe$DSNullOther#<defaults>()V"),
    ("shapeNullText", "demo/Probe$DSNullText#<defaults>()V"),
    ("shapeLoopPast", "demo/Probe$DSLoopPast#<defaults>()V"),
    ("shapeNegative", "demo/Probe$DSNegative#<defaults>()V"),
    // Java throws a `LambdaConversionException`.
    ("linkCount", METAFACTORY),
    ("linkClass", METAFACTORY),
    ("linkString", METAFACTORY),
    ("linkNarrow", METAFACTORY),
    ("linkSubtype", METAFACTORY),
    ("linkVoid", METAFACTORY),
];

#[test]
fn initialization_follows_jdk_25_or_is_counted() {
    let fixture = javac_fixture::Fixture::build(
        "static-init-review",
        &[
            ("demo/Probe.java", PROBE),
            ("demo/pa/PA.java", JAR),
            ("lib/L.java", OMITTED),
        ],
    );
    let mut failures = Vec::new();
    let mut seen = 0;
    for (row, java) in JAVA25.lines().map(|line| line.split_once('=').unwrap()) {
        let mut host = fixture.jar.seed_host(StdHost::new());
        let answer = fixture.jar.invoke_method_with_args(
            "demo/Probe",
            row,
            "()Ljava/lang/String;",
            None,
            &[],
            &mut host,
        );
        let calls = host.unknown_host_calls();
        let good = match COUNTED.iter().find(|(name, _)| *name == row) {
            Some((_, call)) => {
                seen += 1;
                matches!(&answer, Ok(_) | Err(NativeError::UnknownValueUsed { .. }))
                    && calls.iter().any(|(counted, _)| counted == call)
            }
            None => {
                calls.is_empty() && matches!(&answer, Ok(Value::Ref(Some(text))) if text == java)
            }
        };
        if !good {
            failures.push(format!("{row}: Java {java}, {answer:?}, {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(seen, COUNTED.len());
}
