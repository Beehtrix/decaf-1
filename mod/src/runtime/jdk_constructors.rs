//! What a modelled JDK constructor does before the object is ready: the
//! arguments it rejects, the text and cause a throwable takes from them, and
//! the overridable methods it calls on the object under construction (#767).
//!
//! The host's models start the object; they saw neither a jar subclass's
//! overrides nor a program object's `toString()`, and accepted any argument.
//! Three tables hold what differs from that, each measured by running every
//! public constructor on JDK 25 with ordinary and edge arguments:
//!
//! - [`CHECKS`]: rejected arguments, in the order the constructor looks at them;
//! - [`THROWABLES`]: message and cause where they are not the plain ones
//!   ([`Shape::Plain`]); a JDK throwable the measurement found different and
//!   that has no row it can be answered from is [`Shape::Counted`];
//! - [`FILLS`]: constructors that copy their argument through a method a
//!   subclass can override.
//!
//! [`Runtime::construct_jdk`] applies them to `new`, `super(..)` and
//! constructor references alike.

use super::*;
use jdk_call::{Site, throw};

const NPE: &str = "java/lang/NullPointerException";
const IAE: &str = "java/lang/IllegalArgumentException";
const COLLECTION: &str = "(Ljava/util/Collection;)V";
const MAP: &str = "(Ljava/util/Map;)V";
const SORTED_MAP: &str = "(Ljava/util/SortedMap;)V";
const SORTED_SET: &str = "(Ljava/util/SortedSet;)V";

/// One argument a constructor rejects.
struct Check {
    parameter: usize,
    rejects: Rejects,
    throws: &'static str,
    /// The exception's message; `{}` is the rejected value.
    message: Option<&'static str>,
}

enum Rejects {
    Null,
    /// An `int` below this one.
    Below(i32),
    /// A `float` that is not greater than zero.
    NotPositive,
    /// The name of no charset, on any JVM.
    CharsetName,
    /// A collection that holds a `null`.
    NullElement,
    /// A collection with a `null` before the element that is one too many for
    /// the `int` parameter named here, that element included.
    NullWithin(usize),
    /// A collection with more elements than the `int` parameter named here.
    Overflows(usize),
    /// A map with a null key or value.
    NullEntry,
}

impl Check {
    fn thrown(&self, args: &[Value]) -> NativeError {
        let shown = match &args[self.parameter] {
            Value::Int(value) => value.to_string(),
            Value::Float(value) => format_java_float32(*value),
            Value::Ref(Some(text)) => text.clone(),
            _ => String::new(),
        };
        throw(
            self.throws,
            self.message.map(|message| message.replace("{}", &shown)),
        )
    }
}

const fn null(parameter: usize) -> Check {
    Check {
        parameter,
        rejects: Rejects::Null,
        throws: NPE,
        message: None,
    }
}

const fn null_text(parameter: usize, message: &'static str) -> Check {
    Check {
        parameter,
        rejects: Rejects::Null,
        throws: NPE,
        message: Some(message),
    }
}

const fn null_element(parameter: usize) -> Check {
    Check {
        parameter,
        rejects: Rejects::NullElement,
        throws: NPE,
        message: None,
    }
}

const fn null_entry(parameter: usize) -> Check {
    Check {
        parameter,
        rejects: Rejects::NullEntry,
        throws: NPE,
        message: None,
    }
}

const fn charset_name(parameter: usize) -> Check {
    Check {
        parameter,
        rejects: Rejects::CharsetName,
        throws: "java/io/UnsupportedEncodingException",
        message: Some("{}"),
    }
}

const fn below(parameter: usize, least: i32, message: Option<&'static str>) -> Check {
    Check {
        parameter,
        rejects: Rejects::Below(least),
        throws: IAE,
        message,
    }
}

const fn not_positive(parameter: usize, message: Option<&'static str>) -> Check {
    Check {
        parameter,
        rejects: Rejects::NotPositive,
        throws: IAE,
        message,
    }
}

const COLLECTION_SIZE: &str = r#"Cannot invoke "java.util.Collection.size()" because "c" is null"#;
const COLLECTION_ARRAY: &str =
    r#"Cannot invoke "java.util.Collection.toArray()" because "c" is null"#;
const COLLECTION_ITERATOR: &str =
    r#"Cannot invoke "java.util.Collection.iterator()" because "c" is null"#;
const COLLECTION_CLASS: &str =
    r#"Cannot invoke "java.util.Collection.getClass()" because "c" is null"#;
const MAP_SIZE: &str = r#"Cannot invoke "java.util.Map.size()" because "m" is null"#;
const MAP_COMPARATOR: &str =
    r#"Cannot invoke "java.util.SortedMap.comparator()" because "m" is null"#;
const SET_COMPARATOR: &str =
    r#"Cannot invoke "java.util.SortedSet.comparator()" because "s" is null"#;
const ENTRY_KEY: &str = r#"Cannot invoke "java.util.Map$Entry.getKey()" because "entry" is null"#;
const BUFFER: Option<&str> = Some("Buffer size <= 0");
const ARRAY_QUEUE: &str = "java/util/concurrent/ArrayBlockingQueue";
const QUEUE_COPY: &str = "(IZLjava/util/Collection;)V";
const NO_STREAM: &str = "Null output stream";
const HASHTABLE_CAPACITY: Option<&str> = Some("Illegal Capacity: {}");
const WEAK_CAPACITY: Option<&str> = Some("Illegal Initial Capacity: {}");

/// The rejected arguments: class, descriptor, checks in the JDK's order.
const CHECKS: &[(&str, &str, &[Check])] = &[
    (
        "java/io/BufferedInputStream",
        "(Ljava/io/InputStream;I)V",
        &[below(1, 1, BUFFER)],
    ),
    (
        "java/io/BufferedReader",
        "(Ljava/io/Reader;I)V",
        &[null(0), below(1, 1, BUFFER)],
    ),
    ("java/io/BufferedWriter", "(Ljava/io/Writer;)V", &[null(0)]),
    (
        "java/io/BufferedWriter",
        "(Ljava/io/Writer;I)V",
        &[null(0), below(1, 1, BUFFER)],
    ),
    (
        "java/io/ByteArrayOutputStream",
        "(I)V",
        &[below(0, 0, Some("Negative initial size: {}"))],
    ),
    ("java/io/File", "(Ljava/lang/String;)V", &[null(0)]),
    (
        "java/io/InputStreamReader",
        "(Ljava/io/InputStream;Ljava/lang/String;)V",
        &[null(0), null_text(1, "charsetName"), charset_name(1)],
    ),
    (
        "java/io/InputStreamReader",
        "(Ljava/io/InputStream;Ljava/nio/charset/Charset;)V",
        &[null(0), null_text(1, "charset")],
    ),
    (
        "java/io/InputStreamReader",
        "(Ljava/io/InputStream;Ljava/nio/charset/CharsetDecoder;)V",
        &[null(0), null_text(1, "charset decoder")],
    ),
    (
        "java/io/OutputStreamWriter",
        "(Ljava/io/OutputStream;)V",
        &[null(0)],
    ),
    (
        "java/io/OutputStreamWriter",
        "(Ljava/io/OutputStream;Ljava/lang/String;)V",
        &[null(0), null_text(1, "charsetName"), charset_name(1)],
    ),
    (
        "java/io/OutputStreamWriter",
        "(Ljava/io/OutputStream;Ljava/nio/charset/Charset;)V",
        &[null(0), null_text(1, "charset")],
    ),
    (
        "java/io/OutputStreamWriter",
        "(Ljava/io/OutputStream;Ljava/nio/charset/CharsetEncoder;)V",
        &[null(0), null_text(1, "charset encoder")],
    ),
    (
        "java/io/PrintStream",
        "(Ljava/io/OutputStream;)V",
        &[null_text(0, NO_STREAM)],
    ),
    (
        "java/io/PrintStream",
        "(Ljava/io/OutputStream;Z)V",
        &[null_text(0, NO_STREAM)],
    ),
    (
        "java/io/PrintStream",
        "(Ljava/io/OutputStream;ZLjava/lang/String;)V",
        &[
            null_text(0, NO_STREAM),
            null_text(2, "charsetName"),
            charset_name(2),
        ],
    ),
    (
        "java/io/PrintStream",
        "(Ljava/io/OutputStream;ZLjava/nio/charset/Charset;)V",
        &[null_text(2, "charset")],
    ),
    (
        "java/io/PrintWriter",
        "(Ljava/io/OutputStream;)V",
        &[null(0)],
    ),
    (
        "java/io/PrintWriter",
        "(Ljava/io/OutputStream;Z)V",
        &[null(0)],
    ),
    (
        "java/io/PrintWriter",
        "(Ljava/io/OutputStream;ZLjava/nio/charset/Charset;)V",
        &[null(0), null_text(2, "charset")],
    ),
    ("java/io/PrintWriter", "(Ljava/io/Writer;)V", &[null(0)]),
    ("java/io/PrintWriter", "(Ljava/io/Writer;Z)V", &[null(0)]),
    (
        "java/io/File",
        "(Ljava/lang/String;Ljava/lang/String;)V",
        &[null(1)],
    ),
    (
        "java/io/File",
        "(Ljava/io/File;Ljava/lang/String;)V",
        &[null(1)],
    ),
    (
        "java/io/PushbackInputStream",
        "(Ljava/io/InputStream;I)V",
        &[below(1, 1, Some("size <= 0"))],
    ),
    ("java/io/StringReader", "(Ljava/lang/String;)V", &[null(0)]),
    (
        "java/io/StringWriter",
        "(I)V",
        &[below(0, 0, Some("Negative buffer size"))],
    ),
    (
        "java/math/BigDecimal",
        "(Ljava/lang/String;)V",
        &[null_text(
            0,
            r#"Cannot invoke "String.toCharArray()" because "val" is null"#,
        )],
    ),
    (
        "java/util/AbstractMap$SimpleEntry",
        "(Ljava/util/Map$Entry;)V",
        &[null_text(0, ENTRY_KEY)],
    ),
    (
        "java/util/AbstractMap$SimpleImmutableEntry",
        "(Ljava/util/Map$Entry;)V",
        &[null_text(0, ENTRY_KEY)],
    ),
    (
        "java/util/ArrayDeque",
        COLLECTION,
        &[null_text(0, COLLECTION_SIZE)],
    ),
    (
        "java/util/ArrayList",
        COLLECTION,
        &[null_text(0, COLLECTION_ARRAY)],
    ),
    ("java/util/HashMap", MAP, &[null_text(0, MAP_SIZE)]),
    (
        "java/util/HashSet",
        COLLECTION,
        &[null_text(0, COLLECTION_SIZE)],
    ),
    (
        "java/util/Hashtable",
        "(I)V",
        &[below(0, 0, HASHTABLE_CAPACITY)],
    ),
    (
        "java/util/Hashtable",
        "(IF)V",
        &[
            below(0, 0, HASHTABLE_CAPACITY),
            not_positive(1, Some("Illegal Load: {}")),
        ],
    ),
    (
        "java/util/Hashtable",
        MAP,
        &[null_text(
            0,
            r#"Cannot invoke "java.util.Map.size()" because "t" is null"#,
        )],
    ),
    (
        "java/util/IdentityHashMap",
        "(I)V",
        &[below(0, 0, Some("expectedMaxSize is negative: {}"))],
    ),
    ("java/util/IdentityHashMap", MAP, &[null_text(0, MAP_SIZE)]),
    ("java/util/LinkedHashMap", MAP, &[null_text(0, MAP_SIZE)]),
    (
        "java/util/LinkedHashSet",
        COLLECTION,
        &[null_text(0, COLLECTION_SIZE)],
    ),
    (
        "java/util/LinkedList",
        COLLECTION,
        &[null_text(0, COLLECTION_ARRAY)],
    ),
    (
        "java/util/PriorityQueue",
        COLLECTION,
        &[null_text(0, COLLECTION_ARRAY)],
    ),
    (
        "java/util/PriorityQueue",
        "(Ljava/util/PriorityQueue;)V",
        &[null_text(
            0,
            r#"Cannot invoke "java.util.PriorityQueue.comparator()" because "c" is null"#,
        )],
    ),
    (
        "java/util/PriorityQueue",
        SORTED_SET,
        &[null_text(
            0,
            r#"Cannot invoke "java.util.SortedSet.comparator()" because "c" is null"#,
        )],
    ),
    ("java/util/Properties", "(I)V", &[below(0, 0, None)]),
    (
        "java/util/TreeMap",
        MAP,
        &[null_text(
            0,
            r#"Cannot invoke "java.util.Map.size()" because "map" is null"#,
        )],
    ),
    (
        "java/util/TreeMap",
        SORTED_MAP,
        &[null_text(0, MAP_COMPARATOR)],
    ),
    (
        "java/util/TreeSet",
        COLLECTION,
        &[null_text(0, COLLECTION_SIZE)],
    ),
    (
        "java/util/TreeSet",
        SORTED_SET,
        &[null_text(0, SET_COMPARATOR)],
    ),
    (
        "java/util/Vector",
        COLLECTION,
        &[null_text(0, COLLECTION_ARRAY)],
    ),
    (
        "java/util/Vector",
        "(II)V",
        &[below(0, 0, HASHTABLE_CAPACITY)],
    ),
    (
        "java/util/WeakHashMap",
        "(I)V",
        &[below(0, 0, WEAK_CAPACITY)],
    ),
    (
        "java/util/WeakHashMap",
        "(IF)V",
        &[
            below(0, 0, WEAK_CAPACITY),
            not_positive(1, Some("Illegal Load factor: {}")),
        ],
    ),
    ("java/util/WeakHashMap", MAP, &[null_text(0, MAP_SIZE)]),
    (
        "java/util/concurrent/ArrayBlockingQueue",
        "(I)V",
        &[below(0, 1, None)],
    ),
    (
        "java/util/concurrent/ArrayBlockingQueue",
        "(IZ)V",
        &[below(0, 1, None)],
    ),
    (
        ARRAY_QUEUE,
        QUEUE_COPY,
        &[
            below(0, 1, None),
            null_text(2, COLLECTION_ITERATOR),
            Check {
                parameter: 2,
                rejects: Rejects::NullWithin(0),
                throws: NPE,
                message: None,
            },
            Check {
                parameter: 2,
                rejects: Rejects::Overflows(0),
                throws: IAE,
                message: None,
            },
        ],
    ),
    (
        "java/util/concurrent/ConcurrentHashMap",
        "(I)V",
        &[below(0, 0, None)],
    ),
    (
        "java/util/concurrent/ConcurrentHashMap",
        "(IF)V",
        &[below(0, 0, None), not_positive(1, None)],
    ),
    (
        "java/util/concurrent/ConcurrentHashMap",
        "(IFI)V",
        &[below(0, 0, None), not_positive(1, None), below(2, 1, None)],
    ),
    (
        "java/util/concurrent/ConcurrentHashMap",
        MAP,
        &[null_text(0, MAP_SIZE), null_entry(0)],
    ),
    (
        "java/util/concurrent/ConcurrentLinkedDeque",
        COLLECTION,
        &[null_text(0, COLLECTION_ITERATOR)],
    ),
    (
        "java/util/concurrent/ConcurrentLinkedQueue",
        COLLECTION,
        &[null_text(0, COLLECTION_ITERATOR)],
    ),
    (
        "java/util/concurrent/ConcurrentSkipListMap",
        MAP,
        &[
            null_text(
                0,
                r#"Cannot invoke "java.util.Map.entrySet()" because "m" is null"#,
            ),
            null_entry(0),
        ],
    ),
    (
        "java/util/concurrent/ConcurrentSkipListMap",
        SORTED_MAP,
        &[null_text(0, MAP_COMPARATOR)],
    ),
    (
        "java/util/concurrent/ConcurrentSkipListSet",
        COLLECTION,
        &[null_text(0, COLLECTION_ITERATOR), null_element(0)],
    ),
    (
        "java/util/concurrent/ConcurrentSkipListSet",
        SORTED_SET,
        &[null_text(0, SET_COMPARATOR)],
    ),
    (
        "java/util/concurrent/CopyOnWriteArrayList",
        COLLECTION,
        &[null_text(0, COLLECTION_CLASS)],
    ),
    (
        "java/util/concurrent/CopyOnWriteArrayList",
        "([Ljava/lang/Object;)V",
        &[null_text(
            0,
            r#"Cannot read the array length because "toCopyIn" is null"#,
        )],
    ),
    (
        "java/util/concurrent/CopyOnWriteArraySet",
        COLLECTION,
        &[null_text(0, COLLECTION_CLASS)],
    ),
    (
        "java/util/concurrent/DelayQueue",
        COLLECTION,
        &[null(0), null_element(0)],
    ),
    (
        "java/util/concurrent/LinkedBlockingDeque",
        "(I)V",
        &[below(0, 1, None)],
    ),
    (
        "java/util/concurrent/LinkedBlockingDeque",
        COLLECTION,
        &[null_text(0, COLLECTION_ITERATOR), null_element(0)],
    ),
    (
        "java/util/concurrent/LinkedBlockingQueue",
        "(I)V",
        &[below(0, 1, None)],
    ),
    (
        "java/util/concurrent/LinkedBlockingQueue",
        COLLECTION,
        &[null_text(0, COLLECTION_ITERATOR), null_element(0)],
    ),
    (
        "java/util/concurrent/PriorityBlockingQueue",
        "(I)V",
        &[below(0, 1, None)],
    ),
    (
        "java/util/concurrent/PriorityBlockingQueue",
        "(ILjava/util/Comparator;)V",
        &[below(0, 1, None)],
    ),
    (
        "java/util/concurrent/PriorityBlockingQueue",
        COLLECTION,
        &[null_text(0, COLLECTION_ARRAY)],
    ),
];

/// A member the JDK calls on the object under construction.
type Member = (&'static str, &'static str);

const ADD: Member = ("add", "(Ljava/lang/Object;)Z");
const ADD_ALL: Member = ("addAll", "(Ljava/util/Collection;)Z");
const ADD_ALL_AT: Member = ("addAll", "(ILjava/util/Collection;)Z");
const ADD_LAST: Member = ("addLast", "(Ljava/lang/Object;)V");
const PUT: Member = (
    "put",
    "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
);
const PUT_ALL: Member = ("putAll", "(Ljava/util/Map;)V");

/// A constructor that copies its argument through overridable methods.
struct Fill {
    owner: &'static str,
    descriptor: &'static str,
    /// What the constructor calls with its argument.
    all: Member,
    /// What the JDK's own `all` calls in turn.
    each: Option<Member>,
    /// Whether nothing looks at the argument before `all` is called.
    late_null: bool,
}

const fn fill(
    owner: &'static str,
    descriptor: &'static str,
    all: Member,
    each: Option<Member>,
    late_null: bool,
) -> Fill {
    Fill {
        owner,
        descriptor,
        all,
        each,
        late_null,
    }
}

const FILLS: &[Fill] = &[
    fill("java/util/ArrayDeque", COLLECTION, ADD_LAST, None, false),
    fill("java/util/HashSet", COLLECTION, ADD_ALL, Some(ADD), false),
    fill(
        "java/util/LinkedHashSet",
        COLLECTION,
        ADD_ALL,
        Some(ADD),
        false,
    ),
    fill(
        "java/util/LinkedList",
        COLLECTION,
        ADD_ALL,
        Some(ADD_ALL_AT),
        true,
    ),
    fill("java/util/TreeSet", COLLECTION, ADD_ALL, Some(ADD), true),
    fill("java/util/TreeSet", SORTED_SET, ADD_ALL, None, false),
    fill("java/util/Hashtable", MAP, PUT_ALL, Some(PUT), false),
    fill("java/util/IdentityHashMap", MAP, PUT_ALL, Some(PUT), false),
    fill("java/util/TreeMap", MAP, PUT_ALL, Some(PUT), true),
    fill("java/util/WeakHashMap", MAP, PUT_ALL, Some(PUT), false),
    fill(
        "java/util/concurrent/ConcurrentHashMap",
        MAP,
        PUT_ALL,
        None,
        false,
    ),
    fill(
        "java/util/concurrent/ConcurrentSkipListMap",
        MAP,
        PUT_ALL,
        Some(PUT),
        true,
    ),
    fill(
        "java/util/concurrent/ConcurrentSkipListSet",
        COLLECTION,
        ADD_ALL,
        Some(ADD),
        true,
    ),
    fill(
        "java/util/concurrent/DelayQueue",
        COLLECTION,
        ADD_ALL,
        Some(ADD),
        true,
    ),
    fill(
        "java/util/concurrent/LinkedBlockingDeque",
        COLLECTION,
        ADD_ALL,
        None,
        true,
    ),
];

/// `DelayQueue(Collection)` adds each element through `add`, which calls the
/// overridable `offer`; the host's model runs neither.
const DELAY_QUEUE: &str = "java/util/concurrent/DelayQueue";
const OFFER: Member = ("offer", "(Ljava/util/concurrent/Delayed;)Z");

/// Constructors whose model does not hold what Java's object does: the
/// sorted copies (elements and comparator).
const UNHELD: &[(&str, &str)] = &[
    ("java/util/concurrent/ConcurrentSkipListMap", SORTED_MAP),
    ("java/util/concurrent/ConcurrentSkipListSet", SORTED_SET),
];

/// The message and cause a throwable's constructor leaves.
#[derive(Clone, Copy)]
enum Shape {
    /// `Throwable`'s own constructors: the `String` is the message, the
    /// `Throwable` the cause, and a cause alone gives `cause.toString()`.
    Plain,
    /// [`Shape::Plain`] when these arguments are not null, nor empty with
    /// others beside them.
    PlainIf(&'static [usize]),
    /// No message; the argument with this index is the cause.
    CauseOnly(usize),
    /// The arguments with these indices.
    Given { message: usize, cause: usize },
    /// [`Shape::Plain`], unless the locator is a program object: the
    /// constructor calls its getters.
    Locator,
    /// `Throwable(Throwable)` for a narrower parameter that must not be null.
    CauseText,
    /// This text, `{n}` being argument `n` as string concatenation prints it,
    /// and the cause's index. A `null` among `required` throws.
    Text {
        text: &'static str,
        cause: Option<usize>,
        required: &'static [usize],
    },
    /// `AssertionError(Object)`: `String.valueOf`, and the cause when it is a
    /// `Throwable`.
    Detail,
    /// `FileSystemException(file, other, reason)`.
    FileSystem,
    /// `reason[ at index i]: input` (`URISyntaxException`).
    AtIndex,
    /// Measured to differ from [`Shape::Plain`], in a way no row describes.
    Counted,
}

const fn text(text: &'static str, required: &'static [usize]) -> Shape {
    Shape::Text {
        text,
        cause: None,
        required,
    }
}

const STRING: &str = "(Ljava/lang/String;)V";
const STRING2: &str = "(Ljava/lang/String;Ljava/lang/String;)V";
const STRING3: &str = "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V";
const STRING2_INT: &str = "(Ljava/lang/String;Ljava/lang/String;I)V";
const CAUSE: &str = "(Ljava/lang/Throwable;)V";
const CAUSE_STRING: &str = "(Ljava/lang/Throwable;Ljava/lang/String;)V";
const STRING_CAUSE: &str = "(Ljava/lang/String;Ljava/lang/Throwable;)V";
const FULL: &str = "(Ljava/lang/String;Ljava/lang/Throwable;ZZ)V";
const IO_CAUSE: &str = "(Ljava/io/IOException;)V";

/// The throwables whose constructors are not [`Shape::Plain`].
const THROWABLES: &[(&str, &str, Shape)] = &[
    (
        "java/lang/ArrayIndexOutOfBoundsException",
        "(I)V",
        text("Array index out of range: {0}", &[]),
    ),
    ("java/lang/AssertionError", "(C)V", text("{0}", &[])),
    ("java/lang/AssertionError", "(D)V", text("{0}", &[])),
    ("java/lang/AssertionError", "(F)V", text("{0}", &[])),
    ("java/lang/AssertionError", "(I)V", text("{0}", &[])),
    ("java/lang/AssertionError", "(J)V", text("{0}", &[])),
    ("java/lang/AssertionError", "(Z)V", text("{0}", &[])),
    (
        "java/lang/AssertionError",
        "(Ljava/lang/Object;)V",
        Shape::Detail,
    ),
    (
        "java/lang/ExceptionInInitializerError",
        CAUSE,
        Shape::CauseOnly(0),
    ),
    (
        "java/lang/IndexOutOfBoundsException",
        "(I)V",
        text("Index out of range: {0}", &[]),
    ),
    (
        "java/lang/IndexOutOfBoundsException",
        "(J)V",
        text("Index out of range: {0}", &[]),
    ),
    (
        "java/lang/StringIndexOutOfBoundsException",
        "(I)V",
        text("String index out of range: {0}", &[]),
    ),
    (
        "java/lang/TypeNotPresentException",
        STRING_CAUSE,
        Shape::Text {
            text: "Type {0} not present",
            cause: Some(1),
            required: &[],
        },
    ),
    (
        "java/lang/reflect/InvocationTargetException",
        CAUSE,
        Shape::CauseOnly(0),
    ),
    (
        "java/lang/reflect/InvocationTargetException",
        CAUSE_STRING,
        Shape::Given {
            message: 1,
            cause: 0,
        },
    ),
    (
        "java/lang/reflect/UndeclaredThrowableException",
        CAUSE,
        Shape::CauseOnly(0),
    ),
    (
        "java/lang/reflect/UndeclaredThrowableException",
        CAUSE_STRING,
        Shape::Given {
            message: 1,
            cause: 0,
        },
    ),
    ("java/io/UncheckedIOException", IO_CAUSE, Shape::CauseText),
    (
        "java/io/UncheckedIOException",
        "(Ljava/lang/String;Ljava/io/IOException;)V",
        Shape::Given {
            message: 0,
            cause: 1,
        },
    ),
    ("java/net/URISyntaxException", STRING2, Shape::AtIndex),
    ("java/net/URISyntaxException", STRING2_INT, Shape::AtIndex),
    (
        "java/nio/charset/IllegalCharsetNameException",
        STRING,
        text("{0}", &[]),
    ),
    (
        "java/nio/charset/UnsupportedCharsetException",
        STRING,
        text("{0}", &[]),
    ),
    (
        "java/nio/charset/MalformedInputException",
        "(I)V",
        text("Input length = {0}", &[]),
    ),
    (
        "java/nio/charset/UnmappableCharacterException",
        "(I)V",
        text("Input length = {0}", &[]),
    ),
    (
        "java/nio/file/AccessDeniedException",
        STRING3,
        Shape::FileSystem,
    ),
    (
        "java/nio/file/AtomicMoveNotSupportedException",
        STRING3,
        Shape::FileSystem,
    ),
    (
        "java/nio/file/DirectoryIteratorException",
        IO_CAUSE,
        Shape::CauseText,
    ),
    (
        "java/nio/file/FileAlreadyExistsException",
        STRING3,
        Shape::FileSystem,
    ),
    (
        "java/nio/file/FileSystemException",
        STRING3,
        Shape::FileSystem,
    ),
    (
        "java/nio/file/InvalidPathException",
        STRING2,
        Shape::AtIndex,
    ),
    (
        "java/nio/file/InvalidPathException",
        STRING2_INT,
        Shape::AtIndex,
    ),
    (
        "java/nio/file/NoSuchFileException",
        STRING3,
        Shape::FileSystem,
    ),
    ("java/nio/file/NotLinkException", STRING3, Shape::FileSystem),
    (
        "java/nio/file/attribute/UserPrincipalNotFoundException",
        STRING,
        Shape::Counted,
    ),
    (
        "javax/management/modelmbean/XMLParseException",
        "()V",
        text("XML Parse Exception.", &[]),
    ),
    (
        "javax/management/modelmbean/XMLParseException",
        STRING,
        text("XML Parse Exception: {0}", &[]),
    ),
    (
        "org/xml/sax/SAXParseException",
        "(Ljava/lang/String;Lorg/xml/sax/Locator;)V",
        Shape::Locator,
    ),
    (
        "java/util/DuplicateFormatFlagsException",
        STRING,
        text("Flags = '{0}'", &[0]),
    ),
    (
        "java/util/FormatFlagsConversionMismatchException",
        "(Ljava/lang/String;C)V",
        text("Conversion = {1}, Flags = {0}", &[0]),
    ),
    (
        "java/util/IllegalFormatFlagsException",
        STRING,
        text("Flags = '{0}'", &[0]),
    ),
    (
        "java/util/IllegalFormatPrecisionException",
        "(I)V",
        text("{0}", &[]),
    ),
    (
        "java/util/IllegalFormatWidthException",
        "(I)V",
        text("{0}", &[]),
    ),
    (
        "java/util/MissingFormatArgumentException",
        STRING,
        text("Format specifier '{0}'", &[0]),
    ),
    (
        "java/util/MissingFormatWidthException",
        STRING,
        text("{0}", &[0]),
    ),
    (
        "java/util/UnknownFormatConversionException",
        STRING,
        text("Conversion = '{0}'", &[0]),
    ),
    (
        "java/util/UnknownFormatFlagsException",
        STRING,
        text("Flags = {0}", &[0]),
    ),
    // Plain, although their parameters are not `Throwable`'s.
    (
        "java/net/HttpRetryException",
        "(Ljava/lang/String;I)V",
        Shape::Plain,
    ),
    (
        "java/net/HttpRetryException",
        "(Ljava/lang/String;ILjava/lang/String;)V",
        Shape::Plain,
    ),
    (
        "java/text/ParseException",
        "(Ljava/lang/String;I)V",
        Shape::Plain,
    ),
    ("java/util/MissingResourceException", STRING3, Shape::Plain),
    ("java/rmi/RMISecurityException", STRING2, Shape::Plain),
    (
        "java/time/format/DateTimeParseException",
        "(Ljava/lang/String;Ljava/lang/CharSequence;I)V",
        Shape::PlainIf(&[1]),
    ),
    (
        "java/time/format/DateTimeParseException",
        "(Ljava/lang/String;Ljava/lang/CharSequence;ILjava/lang/Throwable;)V",
        Shape::PlainIf(&[1]),
    ),
    (
        "java/beans/PropertyVetoException",
        "(Ljava/lang/String;Ljava/beans/PropertyChangeEvent;)V",
        Shape::Plain,
    ),
    (
        "javax/imageio/metadata/IIOInvalidTreeException",
        "(Ljava/lang/String;Lorg/w3c/dom/Node;)V",
        Shape::Plain,
    ),
    (
        "javax/imageio/metadata/IIOInvalidTreeException",
        "(Ljava/lang/String;Ljava/lang/Throwable;Lorg/w3c/dom/Node;)V",
        Shape::Plain,
    ),
    (
        "javax/xml/transform/TransformerConfigurationException",
        "()V",
        text("Configuration Error", &[]),
    ),
    (
        "javax/xml/transform/TransformerFactoryConfigurationError",
        STRING,
        Shape::Plain,
    ),
    (
        "javax/swing/text/BadLocationException",
        "(Ljava/lang/String;I)V",
        Shape::Plain,
    ),
    ("javax/transaction/xa/XAException", "(I)V", Shape::Plain),
    // Outside `java.base`, with `Throwable`'s parameters.
    (
        "java/awt/dnd/InvalidDnDOperationException",
        "()V",
        Shape::Counted,
    ),
    ("java/rmi/RemoteException", STRING_CAUSE, Shape::Counted),
    (
        "javax/management/BadStringOperationException",
        STRING,
        Shape::Counted,
    ),
    (
        "javax/management/modelmbean/InvalidTargetObjectTypeException",
        "()V",
        Shape::Counted,
    ),
    (
        "javax/management/modelmbean/InvalidTargetObjectTypeException",
        STRING,
        Shape::Counted,
    ),
    ("javax/naming/LinkException", "()V", Shape::Counted),
    ("javax/naming/LinkException", STRING, Shape::Counted),
    ("javax/naming/LinkLoopException", "()V", Shape::Counted),
    ("javax/naming/LinkLoopException", STRING, Shape::Counted),
    ("javax/naming/MalformedLinkException", "()V", Shape::Counted),
    (
        "javax/naming/MalformedLinkException",
        STRING,
        Shape::Counted,
    ),
    (
        "javax/security/sasl/AuthenticationException",
        STRING_CAUSE,
        Shape::Counted,
    ),
    (
        "javax/security/sasl/SaslException",
        STRING_CAUSE,
        Shape::Counted,
    ),
];

/// JDK packages whose throwables treat a missing first argument their own way.
const FIRST_GIVEN: &[&str] = &["javax/xml/transform/", "javax/xml/xpath/"];

/// Whether a constructor hands its cause to the overridable `initCause`.
fn calls_init_cause(class: &str, descriptor: &str) -> bool {
    match class {
        "java/lang/BootstrapMethodError" | "java/util/InvalidPropertiesFormatException" => {
            descriptor == CAUSE
        }
        "java/lang/ExceptionInInitializerError" => descriptor == "()V",
        "java/sql/SQLClientInfoException"
        | "javax/imageio/IIOException"
        | "javax/imageio/metadata/IIOInvalidTreeException" => {
            descriptor.contains("Ljava/lang/Throwable;")
        }
        // Not `RemoteException`'s subclasses.
        "java/rmi/AlreadyBoundException"
        | "java/rmi/NotBoundException"
        | "java/rmi/RMISecurityException"
        | "java/rmi/server/ServerNotActiveException" => false,
        _ => class.starts_with("java/rmi/"),
    }
}

/// Constructors that compute the text of their cause or detail in the
/// argument of `super(..)`, before the stack is filled in. The others take it
/// after `fillInStackTrace()`.
const TEXT_BEFORE_STACK: &[(&str, &str)] = &[
    ("java/lang/AssertionError", "(Ljava/lang/Object;)V"),
    ("java/lang/BootstrapMethodError", CAUSE),
    ("java/security/cert/CertPathValidatorException", CAUSE),
    ("java/sql/BatchUpdateException", CAUSE),
    (
        "java/sql/BatchUpdateException",
        "([ILjava/lang/Throwable;)V",
    ),
    (
        "java/sql/SQLClientInfoException",
        "(Ljava/util/Map;Ljava/lang/Throwable;)V",
    ),
    ("java/util/InvalidPropertiesFormatException", CAUSE),
    ("javax/xml/crypto/KeySelectorException", CAUSE),
    ("javax/xml/crypto/MarshalException", CAUSE),
    ("javax/xml/crypto/NoSuchMechanismException", CAUSE),
    ("javax/xml/crypto/URIReferenceException", CAUSE),
    ("javax/xml/crypto/dsig/TransformException", CAUSE),
    ("javax/xml/crypto/dsig/XMLSignatureException", CAUSE),
    (
        "javax/xml/parsers/FactoryConfigurationError",
        "(Ljava/lang/Exception;)V",
    ),
    (
        "javax/xml/transform/TransformerConfigurationException",
        CAUSE,
    ),
    ("javax/xml/transform/TransformerException", CAUSE),
    (
        "javax/xml/transform/TransformerFactoryConfigurationError",
        "(Ljava/lang/Exception;)V",
    ),
];

/// Throwables (a class, or a package ending in `/`) whose constructors without
/// a cause parameter still set the cause to null, over one that
/// `fillInStackTrace()` set.
const NULLS_CAUSE: &[&str] = &[
    "java/lang/ClassNotFoundException",
    "java/lang/ExceptionInInitializerError",
    "java/security/cert/CertPathValidatorException",
    "javax/management/remote/JMXProviderException",
    "javax/naming/",
    "javax/xml/crypto/",
    "javax/xml/parsers/FactoryConfigurationError",
    "javax/xml/stream/FactoryConfigurationError",
    "javax/xml/transform/",
];

fn nulls_cause(class: &str) -> bool {
    NULLS_CAUSE
        .iter()
        .any(|name| class == *name || (name.ends_with('/') && class.starts_with(name)))
}

/// `Charset.checkName`: ASCII letters and digits anywhere, and `-`, `+`, `:`,
/// `_` and `.` after the first char; never empty.
pub(crate) fn legal_charset_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().enumerate().all(|(i, c)| {
            c.is_ascii_alphanumeric() || (i > 0 && matches!(c, '-' | '+' | ':' | '_' | '.'))
        })
}

fn is_jdk(class: &str) -> bool {
    [
        "java/",
        "javax/",
        "org/ietf/jgss/",
        "org/w3c/dom/",
        "org/xml/sax/",
    ]
    .iter()
    .any(|package| class.starts_with(package))
}

/// The shape of a throwable's constructor. `None` for a library's, which the
/// host's reading by parameter type answers as before.
fn shape_of(class: &str, descriptor: &str) -> Option<Shape> {
    if let Some((.., shape)) = THROWABLES
        .iter()
        .find(|(owner, parameters, _)| *owner == class && *parameters == descriptor)
    {
        return Some(*shape);
    }
    let plain = matches!(descriptor, "()V" | STRING | CAUSE | STRING_CAUSE | FULL);
    if !is_jdk(class) {
        return plain.then_some(Shape::Plain);
    }
    if FIRST_GIVEN.iter().any(|package| class.starts_with(package)) {
        return Some(match descriptor {
            "()V" => Shape::Plain,
            CAUSE => Shape::PlainIf(&[0]),
            _ if descriptor.starts_with("(Ljava/lang/String;") => Shape::PlainIf(&[0]),
            _ => Shape::Counted,
        });
    }
    // `java.sql` puts states, codes and update counts between the reason and
    // the cause; a SAX exception given another one takes text from it.
    let plain = plain
        || class.starts_with("java/sql/")
        || (class.starts_with("org/xml/sax/") && !descriptor.contains("Ljava/lang/Exception;"));
    Some(if plain { Shape::Plain } else { Shape::Counted })
}

impl<H: Host> Runtime<'_, H> {
    /// `invokespecial <init>` of a JDK class on `receiver`: the exception the
    /// arguments cause, or the finished object where the host's model alone
    /// would not build Java's. `None` leaves the call to that model.
    #[inline(never)]
    pub(crate) fn construct_jdk(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        if is_throwable_owner(&r.owner) {
            if self.has_class(&r.owner) {
                return Ok(None);
            }
            return self.construct_throwable(r, receiver, args);
        }
        if r.descriptor == "()V" || !r.owner.starts_with("java/") {
            return Ok(None);
        }
        // A collection a counted call may have changed is not what the host stores of it:
        // it can be neither checked nor handed to an override.
        if args.iter().any(|arg| self.collection_uncertain(arg)) {
            if let Some(answer) =
                self.count_if_uncertain_identity_operand(r, 0xb7, Some(receiver), args)?
            {
                return Ok(Some(answer));
            }
            return self.count_and_continue(r);
        }
        let called = |owner: &str, descriptor: &str| owner == r.owner && descriptor == r.descriptor;
        // The host's storage of a hash collection is read below: in its order
        // first, and whether that order is one a run would repeat.
        for arg in args {
            self.refresh_set_from_map(arg)?;
        }
        let unordered = self.order_arguments(args)?;
        // The method the constructor's copy reaches first that a jar overrides.
        let mut through = None;
        if let Some(fill) = FILLS
            .iter()
            .find(|fill| called(fill.owner, fill.descriptor))
        {
            for method in [Some(fill.all), fill.each].into_iter().flatten() {
                // `ArrayDeque`'s copy is its source's own `forEach`: what a
                // program's source hands over is not what the host stores of it.
                if (method == ADD_LAST && self.is_program_object(&args[0]))
                    || self.overrides(&r.owner, method, receiver)?
                {
                    through = Some((fill, method));
                    break;
                }
            }
        }
        if called(DELAY_QUEUE, COLLECTION)
            && args[0] != Value::Ref(None)
            && self.overrides(DELAY_QUEUE, OFFER, receiver)?
        {
            return self.count_and_continue(r);
        }
        // An override handed the argument itself checks it.
        let handed = through.is_some_and(|(fill, method)| {
            fill.late_null && (method == fill.all || method == ADD_ALL_AT)
        });
        if !handed
            && let Some((.., checks)) = CHECKS
                .iter()
                .find(|(owner, parameters, _)| called(owner, parameters))
        {
            for check in *checks {
                // An override sees each element before it is checked.
                if through.is_some()
                    && matches!(check.rejects, Rejects::NullElement | Rejects::NullEntry)
                {
                    continue;
                }
                match self.rejected(check, args, unordered)? {
                    Some(true) => return Err(check.thrown(args)),
                    Some(false) => {}
                    None => return self.count_and_continue(r),
                }
            }
        }
        // Counted: the order of a null among a priority queue's elements decides
        // which comparison fails, and so the message.
        if (called("java/util/concurrent/PriorityBlockingQueue", COLLECTION)
            && (self.overrides_iterator(&args[0])
                // A single `null` compares nothing: its exception is exact.
                || (self.holds_null(&args[0])
                    && self.collection_elements(&args[0])?.len() > 1)))
            // An override may pass a null on to `super.put` or `super.putAll`,
            // which the host stores.
            || (through.is_some()
                && (called("java/util/Hashtable", MAP)
                    || called("java/util/concurrent/ConcurrentHashMap", MAP)
                    || called("java/util/concurrent/ConcurrentSkipListMap", MAP))
                && self.holds_null(&args[0]))
        {
            return self.count_and_continue(r);
        }
        // These bodies ask a map source for its `size()`, which the host's copy
        // does not: an override of it would not run.
        if through.is_some()
            && matches!(
                r.owner.as_str(),
                "java/util/IdentityHashMap"
                    | "java/util/TreeMap"
                    | "java/util/WeakHashMap"
                    | "java/util/concurrent/ConcurrentHashMap"
            )
            && self.overrides_hook(&args[0], "size")
        {
            return self.count_and_continue(r);
        }
        if let Some((_, method)) = through
            && !(matches!(method, ADD | PUT) && self.copies_in_order(&r.owner, &args[0])?)
        {
            // The override would see the elements in an order no run repeats.
            if unordered && matches!(method, ADD | PUT | ADD_LAST) {
                return self.count_and_continue(r);
            }
            return self.fill_through(r, receiver, method, &args[0]);
        }
        if UNHELD
            .iter()
            .any(|(owner, parameters)| called(owner, parameters))
        {
            return self.count_and_continue(r);
        }
        // The queue model builds it (`blocking_queue.rs`) and counts a source it
        // does not hold. An order no run repeats is counted here.
        if called(ARRAY_QUEUE, QUEUE_COPY) && unordered {
            return self.count_and_continue(r);
        }
        Ok(None)
    }

    fn holds_null(&self, collection: &Value) -> bool {
        self.host_collection_kind(collection).is_some()
            && self
                .collection_elements(collection)
                .is_ok_and(|elements| elements.contains(&Value::Ref(None)))
    }

    /// Whether a jar class made `value`, so that its methods can tell that
    /// they ran.
    fn is_program_object(&self, value: &Value) -> bool {
        jar_object::object_class(value).is_some_and(|class| self.has_class(class))
    }

    /// Whether a jar collection iterates something else than the host's
    /// storage of it.
    fn overrides_iterator(&self, source: &Value) -> bool {
        self.overrides_hook(source, "iterator")
    }

    /// Whether a jar collection or map declares its own method `name`.
    fn overrides_hook(&self, source: &Value, name: &str) -> bool {
        self.concrete_subclass_hooks(source)
            .is_some_and(|(_, hooks)| hooks.iter().any(|hook| hook == name))
    }

    /// `putAll` of `source` through the receiver's `put`. `IdentityHashMap`
    /// and `WeakHashMap` ask an empty one for its size only.
    pub(crate) fn put_all_each(
        &mut self,
        owner: &str,
        receiver: &Value,
        source: &Value,
    ) -> Result<Value, NativeError> {
        if matches!(owner, "java/util/IdentityHashMap" | "java/util/WeakHashMap")
            && self.holds_nothing(source)
        {
            return Ok(Value::Void);
        }
        self.put_each(owner, receiver, source)
    }

    /// Whether a host collection is empty and no jar override could say
    /// otherwise.
    fn holds_nothing(&self, source: &Value) -> bool {
        self.host_collection_kind(source).is_some()
            && !self
                .concrete_subclass_hooks(source)
                .is_some_and(|(_, hooks)| {
                    hooks.iter().any(|hook| hook == "size" || hook == "isEmpty")
                })
            && self
                .collection_elements(source)
                .is_ok_and(|elements| elements.is_empty())
    }

    /// Whether the jar class of `receiver` overrides `owner`'s `method`.
    fn overrides(
        &self,
        owner: &str,
        (name, descriptor): Member,
        receiver: &Value,
    ) -> Result<bool, NativeError> {
        let method = MethodRef {
            owner: owner.to_owned(),
            name: name.to_owned(),
            descriptor: descriptor.to_owned(),
        };
        self.jvm_selected_jar_body(&method, 0xb6, Some(receiver))
            .map(|body| body.is_some())
    }

    /// Whether `check` rejects these arguments, `None` when only the JVM's
    /// own tables could tell.
    fn rejected(
        &self,
        check: &Check,
        args: &[Value],
        unordered: bool,
    ) -> Result<Option<bool>, NativeError> {
        let Some(value) = args.get(check.parameter) else {
            return Ok(Some(false));
        };
        Ok(Some(match (&check.rejects, value) {
            (Rejects::Null, value) => *value == Value::Ref(None),
            (Rejects::Below(least), Value::Int(value)) => value < least,
            (Rejects::NotPositive, Value::Float(value)) => *value <= 0.0 || value.is_nan(),
            (Rejects::CharsetName, Value::Ref(Some(name))) => {
                if jdk_model::canonical_charset(name).is_some() {
                    false
                } else if self.is_counted_string(value) || legal_charset_name(name) {
                    // JDK 25 has many more charsets than the model knows.
                    return Ok(None);
                } else {
                    true
                }
            }
            (Rejects::NullElement, value) => {
                if self.overrides_iterator(value) {
                    return Ok(None);
                }
                self.holds_null(value)
            }
            (Rejects::NullEntry, value) => self.holds_null(value),
            (Rejects::NullWithin(capacity) | Rejects::Overflows(capacity), value) => {
                let (Some(Value::Int(capacity)), Some(_)) =
                    (args.get(*capacity), self.host_collection_kind(value))
                else {
                    return Ok(Some(false));
                };
                if self.overrides_iterator(value) {
                    return Ok(None);
                }
                let capacity = usize::try_from(*capacity).unwrap_or(0);
                let elements = self.collection_elements(value)?;
                // Which of the two is met first depends on the order.
                if unordered && elements.len() > capacity && elements.contains(&Value::Ref(None)) {
                    return Ok(None);
                }
                if matches!(check.rejects, Rejects::Overflows(_)) {
                    elements.len() > capacity
                } else {
                    elements
                        .iter()
                        .take(capacity + 1)
                        .any(|element| *element == Value::Ref(None))
                }
            }
            _ => false,
        }))
    }

    /// `source.size()`, a program's override included.
    fn copy_source_size(&mut self, source: &Value) -> Result<i32, NativeError> {
        self.asked_size("java/util/Collection", source)
    }

    fn map_source_size(&mut self, source: &Value) -> Result<i32, NativeError> {
        self.asked_size("java/util/Map", source)
    }

    fn asked_size(&mut self, interface: &str, source: &Value) -> Result<i32, NativeError> {
        let size = self.call_virtual(Site::Interface, interface, "size", "()I", source, &[])?;
        match size {
            Value::Int(size) => Ok(size),
            _ => Err(NativeError::Metadata("size() gave no int".into())),
        }
    }

    /// Whether `ArrayDeque(source)` runs the JDK's body, not the host's copy:
    /// the deque overrides `addLast`, or a program object is the source.
    pub(crate) fn fills_through_add_last(&self, deque: &Value, source: &Value) -> bool {
        self.is_program_object(source)
            || self
                .overrides("java/util/ArrayDeque", ADD_LAST, deque)
                .unwrap_or(false)
    }

    /// Whether `TreeSet(Collection)`/`TreeMap(Map)` copies `source` as it
    /// stands, calling no `add` or `put`: it is sorted the way the new
    /// collection is, by natural order.
    fn copies_in_order(&mut self, owner: &str, source: &Value) -> Result<bool, NativeError> {
        let sorted = match owner {
            "java/util/TreeSet" => "java/util/SortedSet",
            "java/util/TreeMap" => "java/util/SortedMap",
            _ => return Ok(false),
        };
        // An empty source is copied without a look at its comparator.
        if self.host_collection_kind(source).is_none() || self.holds_nothing(source) {
            return Ok(false);
        }
        // A sorted map's `keySet()` is a sorted set, in the map's order.
        let keys_of = expect_ref(source)
            .filter(|view| self.host.view_copy_kind(view).as_deref() == Some("keySet"))
            .and_then(|view| self.host.view_copy_source(view))
            .map(|map| jar_object::stored_value(&map));
        let (source, sorted) = match &keys_of {
            Some(map) => (map, "java/util/SortedMap"),
            None => (source, sorted),
        };
        if !self.java_instance_of(source, sorted)? {
            return Ok(false);
        }
        let comparator = self.call_virtual(
            Site::Interface,
            sorted,
            "comparator",
            "()Ljava/util/Comparator;",
            source,
            &[],
        )?;
        Ok(comparator == Value::Ref(None))
    }

    /// The object empty, then what the JDK's body runs from `method`, the
    /// first call a jar overrides (`addLast`: also for a program's source).
    fn fill_through(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        method: Member,
        source: &Value,
    ) -> Result<Option<Value>, NativeError> {
        let owner = r.owner.as_str();
        let null = *source == Value::Ref(None);
        // `ArrayDeque` only asks its source for `size` and `forEach`, which
        // run on a program object of any shape.
        let runs_source = method == ADD_LAST && self.is_program_object(source);
        if !null && !runs_source && self.host_collection_kind(source).is_none() {
            // A source that may hold no elements the host knows.
            return self.count_and_continue(r);
        }
        if matches!(owner, "java/util/HashSet" | "java/util/LinkedHashSet") {
            let size = self.copy_source_size(source)?;
            let size = usize::try_from(size).unwrap_or(0).max(12);
            let capacity = hash_table::capacity_for(size).min(i64::from(i32::MAX)) as i32;
            self.call_constructor(owner, "(I)V", receiver, &[Value::Int(capacity)])?;
        } else if method == ADD_LAST {
            let size = self.copy_source_size(source)?;
            self.call_constructor(owner, "(I)V", receiver, &[Value::Int(size)])?;
        } else if owner == "java/util/TreeSet" && r.descriptor == SORTED_SET {
            // `this(s.comparator())`.
            let comparator = self.call_virtual(
                Site::Interface,
                "java/util/SortedSet",
                "comparator",
                "()Ljava/util/Comparator;",
                source,
                &[],
            )?;
            self.call_constructor(owner, "(Ljava/util/Comparator;)V", receiver, &[comparator])?;
        } else if matches!(
            owner,
            "java/util/Hashtable"
                | "java/util/WeakHashMap"
                | "java/util/concurrent/ConcurrentHashMap"
        ) {
            // The order of a walk depends on the bins the JDK starts with.
            let size = self.map_source_size(source)?;
            let capacity = match owner {
                // `Math.max(2 * size, 11)`, which wraps.
                "java/util/Hashtable" => size.wrapping_mul(2).max(11),
                // `Math.max(ceil(size / 0.75), 16)`.
                "java/util/WeakHashMap" => ((size.clamp(0, 1 << 28) * 4 + 2) / 3).max(16),
                _ => size.max(0),
            };
            // Java runs out of memory on tables not far above this one.
            if capacity > 1 << 25 {
                return self.count_and_continue(r);
            }
            self.call_constructor(owner, "(I)V", receiver, &[Value::Int(capacity)])?;
        } else {
            self.call_constructor(owner, "()V", receiver, &[])?;
        }
        match method {
            ADD => self.add_each(owner, receiver, source)?,
            PUT => self.put_all_each(owner, receiver, source)?,
            ADD_LAST => {
                // `c.forEach(this::addLast)`.
                let add_last = crate::runtime::callback_marker::lambda(
                    "java/util/ArrayDeque#<init>",
                    0,
                    "java/util/function/Consumer",
                    Some(MethodRef {
                        owner: owner.to_owned(),
                        name: method.0.to_owned(),
                        descriptor: method.1.to_owned(),
                    }),
                    // `invokevirtual`.
                    Some(5),
                    vec![receiver.clone()],
                    true,
                );
                self.call_virtual(
                    Site::Interface,
                    "java/lang/Iterable",
                    "forEach",
                    "(Ljava/util/function/Consumer;)V",
                    source,
                    &[add_last],
                )?
            }
            ADD_ALL_AT => self.call_virtual(
                Site::Virtual,
                owner,
                method.0,
                method.1,
                receiver,
                &[Value::Int(0), source.clone()],
            )?,
            (name, descriptor) => self.call_virtual(
                Site::Virtual,
                owner,
                name,
                descriptor,
                receiver,
                std::slice::from_ref(source),
            )?,
        };
        Ok(Some(Value::Void))
    }

    /// A throwable's constructor: `fillInStackTrace()`, then the message and
    /// the cause.
    fn construct_throwable(
        &mut self,
        r: &MethodRef,
        receiver: &Value,
        args: &[Value],
    ) -> Result<Option<Value>, NativeError> {
        let Some(shape) = shape_of(&r.owner, &r.descriptor) else {
            return Ok(None);
        };
        let Some(marker) = jar_object::instance_key(receiver).map(str::to_owned) else {
            return Ok(None);
        };
        let null = |index: usize| args.get(index) == Some(&Value::Ref(None));
        // `UncheckedIOException` looks at its cause before anything else.
        let unmeasured = match shape {
            Shape::Counted => true,
            Shape::PlainIf(given) => given.iter().any(|index| {
                null(*index)
                    || (args.len() > 1 && args.get(*index) == Some(&Value::Ref(Some("".into()))))
            }),
            Shape::CauseText if null(0) => return Err(throw(NPE, None)),
            Shape::Given { cause, .. }
                if r.owner == "java/io/UncheckedIOException" && null(cause) =>
            {
                return Err(throw(NPE, None));
            }
            Shape::Locator => args
                .get(1)
                .is_some_and(|locator| self.is_program_object(locator)),
            _ => false,
        };
        if unmeasured {
            return self.host.unknown_operand_call(r).map(|_| Some(Value::Void));
        }
        let writable = r.descriptor != FULL || args.get(3) != Some(&Value::Int(0));
        let fill = ("fillInStackTrace", "()Ljava/lang/Throwable;");
        let fills = writable && self.overrides(&r.owner, fill, receiver)?;
        let init_cause = ("initCause", "(Ljava/lang/Throwable;)Ljava/lang/Throwable;");
        // Whether a library's constructor asks for a stack is its own, and a
        // cause that goes through a jar's `initCause` ends where that puts it.
        if (fills && !is_jdk(&r.owner))
            || ((calls_init_cause(&r.owner, &r.descriptor)
                || (matches!(shape, Shape::Detail)
                    && self.java_instance_of(&args[0], "java/lang/Throwable")?))
                && self.overrides(&r.owner, init_cause, receiver)?)
        {
            return self.host.unknown_operand_call(r).map(|_| Some(Value::Void));
        }
        let given = |index: usize| args.get(index).cloned().unwrap_or(Value::Ref(None));
        let parameters = descriptor_arguments(&r.descriptor);
        // The text `super(..)` is given, where it is computed first.
        let early = if TEXT_BEFORE_STACK
            .iter()
            .any(|(owner, descriptor)| *owner == r.owner && *descriptor == r.descriptor)
        {
            let source = parameters
                .iter()
                .position(|parameter| {
                    matches!(
                        parameter.as_str(),
                        "Ljava/lang/Object;" | "Ljava/lang/Throwable;" | "Ljava/lang/Exception;"
                    )
                })
                .map_or(Value::Ref(None), given);
            Some(self.object_text(&source)?)
        } else {
            None
        };
        // An override reads the object as it is now: no message, no cause.
        self.host.record_throwable(&marker, None);
        if self.host.throwable_message(&marker).is_none() {
            // A host that keeps no throwables answers for itself.
            return Ok(None);
        }
        if fills {
            self.call_virtual(Site::Virtual, &r.owner, fill.0, fill.1, receiver, &[])?;
        }
        // `initCause` inside the override: the host has a cause to keep.
        let set_by_fill = fills
            .then(|| self.host.recorded_throwable_cause(&marker))
            .flatten();
        let required: &[usize] = match shape {
            Shape::AtIndex => &[0, 1],
            Shape::Text { required, .. } => required,
            _ => &[],
        };
        if required.iter().any(|index| null(*index)) {
            return Err(throw(NPE, None));
        }
        // `URISyntaxException(input, reason, index)` with an index below -1.
        if matches!(shape, Shape::AtIndex)
            && matches!(args.get(2), Some(Value::Int(index)) if *index < -1)
        {
            return Err(throw(IAE, None));
        }
        // The cause the constructor assigns, `None` where it leaves the field.
        let (message, cause) = match shape {
            Shape::Plain | Shape::PlainIf(_) | Shape::Locator => {
                // `DateTimeParseException` keeps `parsedData.toString()`.
                if let Some(index) = parameters
                    .iter()
                    .position(|parameter| parameter == "Ljava/lang/CharSequence;")
                    && self.is_program_object(&given(index))
                {
                    self.object_text(&given(index))?;
                }
                let cause = parameters
                    .iter()
                    .position(|parameter| parameter == "Ljava/lang/Throwable;")
                    .map(given);
                let message = if parameters
                    .first()
                    .is_some_and(|first| first == "Ljava/lang/String;")
                {
                    given(0)
                } else if let Some(text) = early {
                    text
                } else {
                    self.object_text(cause.as_ref().unwrap_or(&Value::Ref(None)))?
                };
                (message, cause)
            }
            Shape::CauseOnly(cause) => (Value::Ref(None), Some(given(cause))),
            Shape::Given { message, cause } => (given(message), Some(given(cause))),
            Shape::CauseText => {
                let text = match early {
                    Some(text) => text,
                    None => self.object_text(&given(0))?,
                };
                (text, Some(given(0)))
            }
            Shape::Detail => {
                let detail = given(0);
                let message = match early {
                    _ if detail == Value::Ref(None) => Value::Ref(Some("null".into())),
                    Some(text) => text,
                    None => self.object_text(&detail)?,
                };
                let cause = self
                    .java_instance_of(&detail, "java/lang/Throwable")?
                    .then_some(detail);
                (message, cause)
            }
            Shape::Text { text, cause, .. } => {
                // One pass over the template: an argument may hold braces.
                let mut message = String::new();
                for (at, piece) in text.split(['{', '}']).enumerate() {
                    match piece.parse::<usize>() {
                        Ok(index) if at % 2 == 1 => message.push_str(&java_value_text(
                            &mut *self.host,
                            &args[index],
                            &parameters[index],
                        )?),
                        _ => message.push_str(piece),
                    }
                }
                (Value::Ref(Some(message)), cause.map(given))
            }
            Shape::FileSystem => (file_system_message(args), None),
            Shape::AtIndex => (at_index_message(args), None),
            Shape::Counted => unreachable!("answered above"),
        };
        refuse_unknown_value(&message)?;
        let message = match message {
            Value::Ref(text) => text,
            // A text the runtime cannot name.
            _ => return self.host.unknown_operand_call(r).map(|_| Some(Value::Void)),
        };
        // `initCause` over a cause the override already set throws on Java, and
        // a SAX exception without a message takes its cause's.
        if set_by_fill.is_some()
            && (calls_init_cause(&r.owner, &r.descriptor)
                || (matches!(shape, Shape::Detail) && cause.is_some())
                || (message.is_none() && r.owner.starts_with("org/xml/sax/")))
        {
            return self.host.unknown_operand_call(r).map(|_| Some(Value::Void));
        }
        self.host.record_throwable(&marker, message);
        // `record_throwable` dropped what the override's `initCause` stored.
        let cause = cause.unwrap_or_else(|| {
            set_by_fill
                .filter(|_| !nulls_cause(&r.owner))
                .unwrap_or(Value::Ref(None))
        });
        self.host.record_throwable_cause(&marker, cause);
        Ok(Some(Value::Void))
    }

    /// `object.toString()`, or null for a null object.
    fn object_text(&mut self, object: &Value) -> Result<Value, NativeError> {
        if *object == Value::Ref(None) {
            return Ok(Value::Ref(None));
        }
        self.call_virtual(
            Site::Virtual,
            "java/lang/Object",
            "toString",
            "()Ljava/lang/String;",
            object,
            &[],
        )
    }
}

fn string(value: Option<&Value>) -> Option<&str> {
    match value {
        Some(Value::Ref(Some(text))) => Some(text),
        _ => None,
    }
}

/// `FileSystemException.getMessage()`: `file[ -> other][: reason]`, null
/// when neither the file nor the other file is given.
fn file_system_message(args: &[Value]) -> Value {
    let (file, other, reason) = (
        string(args.first()),
        string(args.get(1)),
        string(args.get(2)),
    );
    if file.is_none() && other.is_none() {
        return Value::Ref(reason.map(str::to_owned));
    }
    let mut message = file.unwrap_or_default().to_owned();
    if let Some(other) = other {
        message.push_str(" -> ");
        message.push_str(other);
    }
    if let Some(reason) = reason {
        message.push_str(": ");
        message.push_str(reason);
    }
    Value::Ref(Some(message))
}

/// `reason[ at index i]: input` for `(input, reason[, index])`.
fn at_index_message(args: &[Value]) -> Value {
    let input = string(args.first()).unwrap_or_default();
    let reason = string(args.get(1)).unwrap_or_default();
    Value::Ref(Some(match args.get(2) {
        Some(Value::Int(index)) if *index >= 0 => format!("{reason} at index {index}: {input}"),
        _ => format!("{reason}: {input}"),
    }))
}
