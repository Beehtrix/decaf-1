//! Which overridable methods the JDK's own `java.io` methods call on their receiver.
//!
//! `PrintWriter.println(String)` prints through `print(String)`, `BufferedWriter.append` through
//! `write(String)`, `BufferedReader.lines()` through `readLine()`. The models write or read the
//! text themselves, so for a program subclass that overrides one of those methods, the inherited
//! call would miss the program's code: [`Runtime::io_inherited_call_runs_override`] finds it, and
//! the call is counted.

use super::*;

/// JDK class, the methods called on it, the methods those then call on the same object. Recorded
/// on JDK 25 with subclasses that log every overridable method (`tests/fixtures/utf16_writer_bom`,
/// "Program subclasses"). Names carry their parameters only: an override may narrow the result.
const SELF_CALLS: &[(&str, &str, &str)] = &[
    ("java/io/PrintWriter", "append(C) print(C)", "write(I)"),
    (
        "java/io/PrintWriter",
        "append(Ljava/lang/CharSequence;) print(D) print(F) print(I) print(J) print(Ljava/lang/Object;) print(Ljava/lang/String;) print(Z)",
        "write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;) write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    ("java/io/PrintWriter", "checkError()", "flush()"),
    (
        "java/io/PrintWriter",
        "format(Ljava/lang/String;[Ljava/lang/Object;) format(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    ("java/io/PrintWriter", "print([C)", "write([C) write([CII)"),
    (
        "java/io/PrintWriter",
        "printf(Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) format(Ljava/lang/String;[Ljava/lang/Object;) write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "printf(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) format(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;) write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(C)",
        "print(C) println() write(I)",
    ),
    (
        "java/io/PrintWriter",
        "println(D)",
        "print(D) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(F)",
        "print(F) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(I)",
        "print(I) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(J)",
        "print(J) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(Ljava/lang/Object;) println(Ljava/lang/String;)",
        "print(Ljava/lang/String;) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println(Z)",
        "print(Z) println() write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/PrintWriter",
        "println([C)",
        "print([C) println() write([C) write([CII)",
    ),
    (
        "java/io/PrintWriter",
        "write(Ljava/lang/String;)",
        "write(Ljava/lang/String;II)",
    ),
    ("java/io/PrintWriter", "write([C)", "write([CII)"),
    (
        "java/io/PrintStream",
        "append(C) println(C)",
        "print(C) write([BII)",
    ),
    (
        "java/io/PrintStream",
        "append(Ljava/lang/CharSequence;) println(Ljava/lang/Object;) println(Ljava/lang/String;)",
        "print(Ljava/lang/String;) write([BII)",
    ),
    (
        "java/io/PrintStream",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;) print(Ljava/lang/String;) write([BII)",
    ),
    ("java/io/PrintStream", "checkError()", "flush()"),
    ("java/io/PrintStream", "close()", "close() flush()"),
    (
        "java/io/PrintStream",
        "format(Ljava/lang/String;[Ljava/lang/Object;) format(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) print(Ljava/lang/String;) write([BII)",
    ),
    (
        "java/io/PrintStream",
        "print(C) print(D) print(F) print(I) print(J) print(Ljava/lang/Object;) print(Ljava/lang/String;) print(Z) print([C) println() write([B) writeBytes([B)",
        "write([BII)",
    ),
    (
        "java/io/PrintStream",
        "printf(Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) format(Ljava/lang/String;[Ljava/lang/Object;) print(Ljava/lang/String;) write([BII)",
    ),
    (
        "java/io/PrintStream",
        "printf(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;)",
        "append(Ljava/lang/CharSequence;) append(Ljava/lang/CharSequence;II) format(Ljava/util/Locale;Ljava/lang/String;[Ljava/lang/Object;) print(Ljava/lang/String;) write([BII)",
    ),
    ("java/io/PrintStream", "println(D)", "print(D) write([BII)"),
    ("java/io/PrintStream", "println(F)", "print(F) write([BII)"),
    ("java/io/PrintStream", "println(I)", "print(I) write([BII)"),
    ("java/io/PrintStream", "println(J)", "print(J) write([BII)"),
    ("java/io/PrintStream", "println(Z)", "print(Z) write([BII)"),
    (
        "java/io/PrintStream",
        "println([C)",
        "print([C) write([BII)",
    ),
    ("java/io/BufferedWriter", "append(C)", "write(I)"),
    (
        "java/io/BufferedWriter",
        "append(Ljava/lang/CharSequence;) newLine()",
        "write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/BufferedWriter",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;) write(Ljava/lang/String;) write(Ljava/lang/String;II)",
    ),
    (
        "java/io/BufferedWriter",
        "write(Ljava/lang/String;)",
        "write(Ljava/lang/String;II)",
    ),
    ("java/io/BufferedWriter", "write([C)", "write([CII)"),
    ("java/io/OutputStreamWriter", "append(C)", "write(I)"),
    (
        "java/io/OutputStreamWriter",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;)",
    ),
    (
        "java/io/OutputStreamWriter",
        "write(Ljava/lang/String;)",
        "write(Ljava/lang/String;II)",
    ),
    ("java/io/OutputStreamWriter", "write([C)", "write([CII)"),
    ("java/io/FileWriter", "append(C)", "write(I)"),
    (
        "java/io/FileWriter",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;)",
    ),
    (
        "java/io/FileWriter",
        "write(Ljava/lang/String;)",
        "write(Ljava/lang/String;II)",
    ),
    ("java/io/FileWriter", "write([C)", "write([CII)"),
    ("java/io/StringWriter", "append(C)", "write(I)"),
    (
        "java/io/StringWriter",
        "append(Ljava/lang/CharSequence;)",
        "write(Ljava/lang/String;)",
    ),
    (
        "java/io/StringWriter",
        "append(Ljava/lang/CharSequence;II)",
        "append(Ljava/lang/CharSequence;) write(Ljava/lang/String;)",
    ),
    ("java/io/StringWriter", "write([C)", "write([CII)"),
    (
        "java/io/ByteArrayOutputStream",
        "write([B) writeBytes([B)",
        "write([BII)",
    ),
    ("java/io/BufferedReader", "lines()", "readLine()"),
    (
        "java/io/BufferedReader",
        "read(Ljava/nio/CharBuffer;) read([C) readAllAsString() readAllLines() transferTo(Ljava/io/Writer;)",
        "read([CII)",
    ),
    (
        "java/io/InputStreamReader",
        "read([C) readAllAsString() readAllLines() skip(J) transferTo(Ljava/io/Writer;)",
        "read([CII)",
    ),
    (
        "java/io/FileReader",
        "read([C) readAllAsString() readAllLines() skip(J) transferTo(Ljava/io/Writer;)",
        "read([CII)",
    ),
    (
        "java/io/StringReader",
        "read(Ljava/nio/CharBuffer;) read([C) readAllAsString() readAllLines() transferTo(Ljava/io/Writer;)",
        "read([CII)",
    ),
    (
        "java/io/FileInputStream",
        "readAllBytes()",
        "read() read([BII)",
    ),
    (
        "java/io/FileInputStream",
        "readNBytes(I) readNBytes([BII) transferTo(Ljava/io/OutputStream;)",
        "read([BII)",
    ),
    ("java/io/FileInputStream", "skipNBytes(J)", "skip(J)"),
    (
        "java/io/ByteArrayInputStream",
        "read([B) readNBytes(I) readNBytes([BII)",
        "read([BII)",
    ),
    ("java/io/ByteArrayInputStream", "skipNBytes(J)", "skip(J)"),
];

/// What a reader or stream calls on the one it was built over to get its text.
pub(super) const READ_CALLBACKS: &[&str] = &["read", "ready", "available", "skip"];

/// Whether `list` names `method`, a name with its parameter descriptors.
fn names(list: &str, method: &str) -> bool {
    list.split(' ').any(|entry| entry == method)
}

fn without_result(name: &str, descriptor: &str) -> String {
    let parameters = descriptor.split_inclusive(')').next().unwrap_or_default();
    format!("{name}{parameters}")
}

impl<H: Host> Runtime<'_, H> {
    /// The methods the program's classes of the object `marker` declare, by [`without_result`],
    /// and the JDK class they extend. `None` for an object of a JDK class.
    fn program_methods(&self, marker: &str) -> Option<(Vec<String>, String)> {
        let mut current = jar_object::key_class(marker)?.to_owned();
        let mut declared = Vec::new();
        for _ in 0..MAX_SUPERCLASS_WALK {
            let Some(file) = self.class(&current) else {
                break;
            };
            declared.extend(
                file.methods
                    .iter()
                    .map(|method| without_result(&method.name, &method.descriptor)),
            );
            current.clone_from(&file.super_name);
        }
        (!declared.is_empty()).then_some((declared, current))
    }

    /// Whether the JDK method `r` runs on the program object `marker` calls a method the
    /// program's class overrides.
    pub(super) fn io_inherited_call_runs_override(&self, marker: &str, r: &MethodRef) -> bool {
        let Some((declared, jdk_class)) = self.program_methods(marker) else {
            return false;
        };
        let called = without_result(&r.name, &r.descriptor);
        SELF_CALLS.iter().any(|(class, methods, callees)| {
            *class == jdk_class
                && names(methods, &called)
                && declared.iter().any(|method| names(callees, method))
        })
    }

    /// Whether the program's class of the reader or stream `marker` declares a method named in
    /// `overrides`: a reader built over it calls that method instead of the text the model holds.
    pub(super) fn io_program_declares(&self, marker: &str, overrides: &[&str]) -> bool {
        self.program_methods(marker).is_some_and(|(declared, _)| {
            declared.iter().any(|method| {
                method
                    .split('(')
                    .next()
                    .is_some_and(|name| overrides.contains(&name))
            })
        })
    }
}
