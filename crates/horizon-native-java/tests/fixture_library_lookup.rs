//! `MethodHandles.Lookup#findStatic`/`findVirtual`/`findConstructor` on a
//! library type whose class file the runtime does not hold (issue #742).
//!
//! The probe compiles with a nested interface and a nested class, but the jar
//! carries only `Probe.class`: the nested class files stay out, so the model
//! holds no method or constructor table for them. The lookups cannot be
//! answered either way and must be counted rather than throw
//! `NoSuchMethodException`. A miss on the held `Probe` class itself must still
//! throw `NoSuchMethodException` and count nothing.

#[path = "support/scratch.rs"]
mod scratch;

use horizon_native_java::{NativeJar, StdHost, Value};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
use zip::write::SimpleFileOptions;

const PROBE: &str = r##"package demo;

import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;

public class Probe {
    public interface Library {
        Object iterator();

        static Library create() {
            return null;
        }
    }

    public interface Child extends Library {}

    public static class LibraryClass {
        public LibraryClass() {}
    }

    public static class Audit {}

    public static class BaseHeld {
        public void baseVirt() {}

        public static void baseStat() {}
    }

    public static class SubHeld extends BaseHeld {}

    public interface SubRunnable extends Runnable {}

    public static class MyThread extends Thread {}

    static class HeldPkg {}

    public static String unheldLibraryLookups() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findVirtual(Library.class, "iterator", MethodType.methodType(Object.class));
            out += "v-counted";
        } catch (NoSuchMethodException missing) {
            out += "v-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findStatic(Library.class, "create", MethodType.methodType(Library.class));
            out += "|s-counted";
        } catch (NoSuchMethodException missing) {
            out += "|s-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findConstructor(LibraryClass.class, MethodType.methodType(void.class));
            out += "|c-counted";
        } catch (NoSuchMethodException missing) {
            out += "|c-no-such-method";
        }
        return out;
    }

    public static String nonVoidConstructorLookup() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findConstructor(LibraryClass.class, MethodType.methodType(LibraryClass.class));
            return "counted";
        } catch (NoSuchMethodException missing) {
            return "no-such-method";
        }
    }

    public static String reservedLookupNames() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findStatic(Probe.class, "<clinit>", MethodType.methodType(void.class));
            out += "s-found";
        } catch (NoSuchMethodException missing) {
            out += missing.getMessage();
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(Probe.class, "<init>", MethodType.methodType(void.class));
            out += "|v-found";
        } catch (NoSuchMethodException missing) {
            out += "|" + missing.getMessage();
        }
        return out;
    }

    public static String inaccessibleLookupChecks() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findStatic(Library.class, "<init>", MethodType.methodType(void.class));
            out += "s-counted";
        } catch (NoSuchMethodException missing) {
            out += "s-nsme";
        } catch (IllegalAccessException denied) {
            out += "s-iae";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(Library.class, "<clinit>", MethodType.methodType(void.class));
            out += "|v-counted";
        } catch (NoSuchMethodException missing) {
            out += "|v-nsme";
        } catch (IllegalAccessException denied) {
            out += "|v-iae";
        }
        try {
            MethodHandles.publicLookup().findStatic(Library.class, "x", null);
            out += "|sn-counted";
        } catch (NullPointerException expected) {
            out += "|sn-npe";
        } catch (NoSuchMethodException missing) {
            out += "|sn-nsme";
        }
        try {
            MethodHandles.publicLookup().findVirtual(Library.class, "x", null);
            out += "|vn-counted";
        } catch (NullPointerException expected) {
            out += "|vn-npe";
        } catch (NoSuchMethodException missing) {
            out += "|vn-nsme";
        }
        try {
            MethodHandles.publicLookup().findConstructor(Library.class, null);
            out += "|cn-counted";
        } catch (NullPointerException expected) {
            out += "|cn-npe";
        } catch (NoSuchMethodException missing) {
            out += "|cn-nsme";
        }
        try {
            MethodHandles.publicLookup().findStatic(HeldPkg.class, "x", null);
            out += "|hn-counted";
        } catch (NullPointerException expected) {
            out += "|hn-npe";
        } catch (NoSuchMethodException missing) {
            out += "|hn-nsme";
        }
        try {
            MethodHandles.publicLookup().findConstructor(HeldPkg.class, null);
            out += "|hc-counted";
        } catch (NullPointerException expected) {
            out += "|hc-npe";
        } catch (NoSuchMethodException missing) {
            out += "|hc-nsme";
        }
        try {
            MethodHandles.lookup().in(Object.class)
                .findStatic(Probe.class, "<init>", MethodType.methodType(void.class));
            out += "|ns-counted";
        } catch (NoSuchMethodException missing) {
            out += "|ns-nsme";
        } catch (IllegalAccessException denied) {
            out += "|ns-iae";
        }
        try {
            MethodHandles.lookup().in(Object.class)
                .findVirtual(Probe.class, "missing", MethodType.methodType(void.class));
            out += "|nv-counted";
        } catch (NoSuchMethodException missing) {
            out += "|nv-nsme";
        } catch (IllegalAccessException denied) {
            out += "|nv-iae";
        }
        try {
            MethodHandles.lookup().in(Object.class).findConstructor(Probe.class, null);
            out += "|nc-counted";
        } catch (NullPointerException expected) {
            out += "|nc-npe";
        } catch (NoSuchMethodException missing) {
            out += "|nc-nsme";
        }
        return out;
    }

    public static String supertypeLookups() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findVirtual(Audit.class, "toString", MethodType.methodType(String.class));
            out += "toString-counted";
        } catch (NoSuchMethodException missing) {
            out += "toString-nsme";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(Audit.class, "finalize", MethodType.methodType(void.class));
            out += "|finalize-counted";
        } catch (NoSuchMethodException missing) {
            out += "|finalize-nsme";
        } catch (IllegalAccessException denied) {
            out += "|finalize-iae";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(SubRunnable.class, "run", MethodType.methodType(void.class));
            out += "|run-counted";
        } catch (NoSuchMethodException missing) {
            out += "|run-nsme";
        }
        try {
            MethodHandles.publicLookup()
                .findStatic(MyThread.class, "currentThread", MethodType.methodType(Thread.class));
            out += "|current-counted";
        } catch (NoSuchMethodException missing) {
            out += "|current-nsme";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(SubHeld.class, "baseVirt", MethodType.methodType(void.class));
            out += "|virt-counted";
        } catch (NoSuchMethodException missing) {
            out += "|virt-nsme";
        }
        try {
            MethodHandles.publicLookup()
                .findStatic(SubHeld.class, "baseStat", MethodType.methodType(void.class));
            out += "|stat-counted";
        } catch (NoSuchMethodException missing) {
            out += "|stat-nsme";
        }
        return out;
    }

    public static String heldClassMiss() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findVirtual(Probe.class, "missing", MethodType.methodType(void.class));
            return "found";
        } catch (NoSuchMethodException missing) {
            return missing.getMessage();
        }
    }

    public static String nullLookupTypes() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup().findStatic(Probe.class, "missing", null);
            out += "s-found";
        } catch (NullPointerException expected) {
            out += "s-npe";
        } catch (NoSuchMethodException missing) {
            out += "s-no-such-method";
        }
        try {
            MethodHandles.publicLookup().findConstructor(int.class, null);
            out += "|c-found";
        } catch (NullPointerException expected) {
            out += "|c-npe";
        } catch (NoSuchMethodException missing) {
            out += "|c-no-such-method";
        }
        try {
            MethodHandles.publicLookup().findVirtual(Probe.class, "missing", null);
            out += "|v-found";
        } catch (NullPointerException expected) {
            out += "|v-npe";
        } catch (NoSuchMethodException missing) {
            out += "|v-no-such-method";
        }
        return out;
    }

    public static String arrayAccessLookups() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findVirtual(String[].class, "finalize", MethodType.methodType(void.class));
            out += "finalize-counted";
        } catch (NoSuchMethodException missing) {
            out += "finalize-no-such-method";
        } catch (IllegalAccessException denied) {
            out += "finalize-illegal-access";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(int[].class, "wait0", MethodType.methodType(void.class, long.class));
            out += "|wait0-counted";
        } catch (NoSuchMethodException missing) {
            out += "|wait0-no-such-method";
        } catch (IllegalAccessException denied) {
            out += "|wait0-illegal-access";
        }
        return out;
    }

    public static String inheritedInterfaceLookup() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findVirtual(Child.class, "iterator", MethodType.methodType(Object.class));
            return "counted";
        } catch (NoSuchMethodException missing) {
            return "no-such-method";
        }
    }

    public static String inheritedInterfaceStaticLookup() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findStatic(Child.class, "missing", MethodType.methodType(void.class));
            return "found";
        } catch (NoSuchMethodException missing) {
            return missing.getMessage();
        }
    }

    public static String hostInterfaceMiss() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findVirtual(Runnable.class, "missing", MethodType.methodType(void.class));
            return "found";
        } catch (NoSuchMethodException missing) {
            return missing.getMessage();
        }
    }

    public static String constructorMissOnHeldInterface() throws Throwable {
        try {
            MethodHandles.publicLookup()
                .findConstructor(Child.class, MethodType.methodType(void.class));
            return "found";
        } catch (NoSuchMethodException missing) {
            return missing.getMessage();
        }
    }

    public static String constructorMissOnArrayWithNullType() throws Throwable {
        try {
            MethodHandles.publicLookup().findConstructor(String[].class, null);
            return "found";
        } catch (NoSuchMethodException missing) {
            return missing.getMessage();
        } catch (Throwable other) {
            return other.getClass().getName() + ": " + other.getMessage();
        }
    }

    public static String arrayVirtualLookups() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findVirtual(String[].class, "iterator", MethodType.methodType(java.util.Iterator.class));
            out += "iterator-counted";
        } catch (NoSuchMethodException missing) {
            out += "iterator-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(String[].class, "toString", MethodType.methodType(String.class));
            out += "|toString-counted";
        } catch (NoSuchMethodException missing) {
            out += "|toString-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(String[].class, "clone", MethodType.methodType(Object.class));
            out += "|clone-counted";
        } catch (NoSuchMethodException missing) {
            out += "|clone-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(String[].class, "clone", MethodType.methodType(String[].class));
            out += "|cloneArray-counted";
        } catch (NoSuchMethodException missing) {
            out += "|cloneArray-no-such-method";
        }
        return out;
    }

    public static String primitiveAndArrayLookups() throws Throwable {
        String out = "";
        try {
            MethodHandles.publicLookup()
                .findConstructor(int.class, MethodType.methodType(void.class));
            out += "c-counted";
        } catch (NoSuchMethodException missing) {
            out += "c-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findConstructor(String[].class, MethodType.methodType(void.class));
            out += "|ac-counted";
        } catch (NoSuchMethodException missing) {
            out += "|ac-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findStatic(int.class, "missing", MethodType.methodType(void.class));
            out += "|s-counted";
        } catch (NoSuchMethodException missing) {
            out += "|s-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findVirtual(int.class, "missing", MethodType.methodType(void.class));
            out += "|v-counted";
        } catch (NoSuchMethodException missing) {
            out += "|v-no-such-method";
        }
        try {
            MethodHandles.publicLookup()
                .findStatic(String[].class, "valueOf", MethodType.methodType(String.class, String.class));
            out += "|as-counted";
        } catch (NoSuchMethodException missing) {
            out += "|as-no-such-method";
        }
        return out;
    }
}
"##;

fn javac() -> PathBuf {
    std::env::var_os("JAVA_HOME")
        .map(|home| PathBuf::from(home).join("bin/javac"))
        .unwrap_or_else(|| "javac".into())
}

fn files_under(root: &Path) -> Vec<PathBuf> {
    fs::read_dir(root)
        .unwrap()
        .flat_map(|entry| {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files_under(&path)
            } else {
                vec![path]
            }
        })
        .collect()
}

struct Fixture {
    root: PathBuf,
    jar: NativeJar,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl Fixture {
    fn build(test: &str) -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = scratch::unique_path(&format!(
            "horizon-native-java-library-lookup-{test}-{}-{unique}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let mut fixture = Self {
            root,
            jar: NativeJar::default(),
        };
        let classes = fixture.root.join("classes");
        let file = fixture.root.join("src/demo/Probe.java");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, PROBE).unwrap();
        let status = Command::new(javac())
            .args(["--release", "21", "-d"])
            .arg(&classes)
            .arg(&file)
            .status()
            .unwrap();
        assert!(
            status.success(),
            "javac failed for library-lookup fixture {test}"
        );

        let jar_path = fixture.root.join("library-lookup.jar");
        let mut zip = zip::ZipWriter::new(fs::File::create(&jar_path).unwrap());
        zip.start_file("fabric.mod.json", SimpleFileOptions::default())
            .unwrap();
        zip.write_all(
            br#"{"id":"library-lookup-fixture","version":"1.0","entrypoints":{"main":"demo.Probe"}}"#,
        )
        .unwrap();
        for class in files_under(&classes.join("demo")) {
            // Only Probe.class and the nested Child interface go into the jar:
            // the Library and LibraryClass class files stay out, so the runtime
            // holds no method table for them.
            let name = class.file_name().unwrap().to_str().unwrap();
            if name.ends_with("$Library.class") || name.ends_with("$LibraryClass.class") {
                continue;
            }
            let entry = class
                .strip_prefix(&classes)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(entry, SimpleFileOptions::default()).unwrap();
            zip.write_all(&fs::read(class).unwrap()).unwrap();
        }
        zip.finish().unwrap();

        fixture.jar = NativeJar::from_path(&jar_path).unwrap();
        fixture
    }

    fn text_and_count(&self, method: &str) -> (String, usize) {
        let mut host = self.jar.seed_host(StdHost::new());
        let text = match self
            .jar
            .invoke_method_with_args(
                "demo/Probe",
                method,
                "()Ljava/lang/String;",
                None,
                &[],
                &mut host,
            )
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
        {
            Value::Ref(Some(text)) => text,
            other => panic!("{method} did not return a string: {other:?}"),
        };
        (text, host.unknown_host_call_count())
    }
}

#[test]
fn unheld_library_lookups_are_counted_instead_of_no_such_method() {
    let fixture = Fixture::build("unheld");
    let (text, counted) = fixture.text_and_count("unheldLibraryLookups");
    assert_eq!(text, "v-counted|s-counted|c-counted");
    assert_eq!(counted, 3, "each unheld library lookup should be counted");
}

#[test]
fn reserved_lookup_names_match_java_messages_without_counting() {
    let fixture = Fixture::build("reserved");
    let (text, counted) = fixture.text_and_count("reservedLookupNames");
    assert_eq!(
        text,
        "illegal method name: <clinit>|illegal method name: <init>"
    );
    assert_eq!(counted, 0);
}

#[test]
fn a_miss_on_a_held_class_matches_java_message_without_counting() {
    let fixture = Fixture::build("held");
    let (text, counted) = fixture.text_and_count("heldClassMiss");
    assert_eq!(
        text,
        "no such method: demo.Probe.missing()void/invokeVirtual"
    );
    assert_eq!(counted, 0);
}

#[test]
fn non_void_constructor_lookup_is_counted() {
    let fixture = Fixture::build("non-void-ctor");
    let (text, counted) = fixture.text_and_count("nonVoidConstructorLookup");
    assert_eq!(text, "counted");
    assert_eq!(counted, 1);
}

#[test]
fn primitive_and_array_lookups_are_counted() {
    let fixture = Fixture::build("primitive-array");
    let (text, counted) = fixture.text_and_count("primitiveAndArrayLookups");
    assert_eq!(
        text,
        "c-counted|ac-no-such-method|s-counted|v-counted|as-counted"
    );
    assert_eq!(counted, 4);
}

#[test]
fn array_virtual_lookups_are_counted() {
    let fixture = Fixture::build("array-virtual");
    let (text, counted) = fixture.text_and_count("arrayVirtualLookups");
    assert_eq!(
        text,
        "iterator-counted|toString-counted|clone-counted|cloneArray-counted"
    );
    assert_eq!(counted, 4);
}

#[test]
fn null_method_types_throw_null_pointer_without_counting() {
    let fixture = Fixture::build("null-type");
    let (text, counted) = fixture.text_and_count("nullLookupTypes");
    assert_eq!(text, "s-npe|c-npe|v-npe");
    assert_eq!(counted, 0);
}

#[test]
fn array_access_lookups_are_counted() {
    let fixture = Fixture::build("array-access");
    let (text, counted) = fixture.text_and_count("arrayAccessLookups");
    assert_eq!(text, "finalize-counted|wait0-counted");
    assert_eq!(counted, 2);
}

#[test]
fn inherited_member_lookup_through_unheld_supertype_is_counted() {
    let fixture = Fixture::build("inherited");
    let (text, counted) = fixture.text_and_count("inheritedInterfaceLookup");
    assert_eq!(text, "counted");
    assert_eq!(counted, 1);
}

#[test]
fn static_miss_on_held_interface_ignores_unheld_superinterfaces() {
    let fixture = Fixture::build("inherited-static");
    let (text, counted) = fixture.text_and_count("inheritedInterfaceStaticLookup");
    assert_eq!(
        text,
        "no such method: demo.Probe$Child.missing()void/invokeStatic"
    );
    assert_eq!(counted, 0);
}

#[test]
fn host_interface_virtual_miss_uses_invoke_interface() {
    let fixture = Fixture::build("host-interface");
    let (text, counted) = fixture.text_and_count("hostInterfaceMiss");
    assert_eq!(
        text,
        "no such method: java.lang.Runnable.missing()void/invokeInterface"
    );
    assert_eq!(counted, 0);
}

#[test]
fn constructor_miss_on_held_interface_is_definite() {
    let fixture = Fixture::build("constructor-interface");
    let (text, counted) = fixture.text_and_count("constructorMissOnHeldInterface");
    assert_eq!(
        text,
        "no such constructor: demo.Probe$Child.<init>()void/newInvokeSpecial"
    );
    assert_eq!(counted, 0);
}

#[test]
fn array_constructor_miss_precedes_null_method_type() {
    let fixture = Fixture::build("constructor-array");
    let (text, counted) = fixture.text_and_count("constructorMissOnArrayWithNullType");
    assert_eq!(text, "no constructor for array class: [Ljava.lang.String;");
    assert_eq!(counted, 0);
}

#[test]
fn inaccessible_or_narrowed_lookups_are_counted_before_type_and_name_checks() {
    let fixture = Fixture::build("inaccessible");
    let (text, counted) = fixture.text_and_count("inaccessibleLookupChecks");
    assert_eq!(
        text,
        "s-counted|v-counted|sn-counted|vn-counted|cn-counted|hn-counted|hc-counted|ns-counted|nv-counted|nc-counted"
    );
    assert_eq!(counted, 10);
}

#[test]
fn unheld_and_held_supertype_misses_are_counted() {
    let fixture = Fixture::build("supertype");
    let (text, counted) = fixture.text_and_count("supertypeLookups");
    assert_eq!(
        text,
        "toString-counted|finalize-counted|run-counted|current-counted|virt-counted|stat-counted"
    );
    assert_eq!(counted, 6);
}
