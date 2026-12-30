//! `@Accessor`/`@Invoker` members run natively.
//!
//! Real Mixin generates a getter, setter or forwarding call for each of these
//! members; the jar only holds the abstract interface method plus its
//! annotation. The fixture declares all three shapes against a target whose
//! field and method are private, so the run can only pass if the interpreter
//! applied the annexation contract instead of answering the interface's
//! default value.
//!
//! The target class stays in the jar here so the field and method bodies are
//! executable. A game-class target takes the same path: the field table is
//! receiver-keyed and a target outside the jar reaches the host, which is what
//! the second test pins.

#[path = "support/scratch.rs"]
mod scratch;

use horizon_native_java::{
    MixinAccessorKind, MixinSide, MixinSkipReason, NativeJar, StdHost, Value,
};
use std::{collections::BTreeMap, fs, io::Write, path::Path, process::Command};
use zip::write::SimpleFileOptions;

fn javac() -> std::path::PathBuf {
    std::env::var_os("JAVA_HOME")
        .map(|home| std::path::PathBuf::from(home).join("bin/javac"))
        .unwrap_or_else(|| "javac".into())
}

fn files_under(root: &Path) -> Vec<std::path::PathBuf> {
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

fn build_jar(
    name: &str,
    sources: BTreeMap<&str, &str>,
    resources: &[(&str, &str)],
    excluded: &[&str],
) -> scratch::Scratch {
    let root = scratch::Scratch::new(&format!("mixin-accessor-{name}"));
    let src = root.join("src");
    let classes = root.join("classes");
    fs::create_dir_all(&classes).unwrap();
    let mut paths = Vec::new();
    for (relative, body) in sources {
        let path = src.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, body).unwrap();
        paths.push(path);
    }
    let status = Command::new(javac())
        .arg("--release")
        .arg("17")
        .arg("-d")
        .arg(&classes)
        .args(paths)
        .status()
        .unwrap();
    assert!(status.success(), "javac failed for {name}");

    let jar_path = root.join(format!("{name}.jar"));
    let mut zip = zip::ZipWriter::new(fs::File::create(&jar_path).unwrap());
    for (path, body) in resources {
        zip.start_file(*path, SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    for class in files_under(&classes) {
        let entry = class
            .strip_prefix(&classes)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if excluded.contains(&entry.as_str()) {
            continue;
        }
        zip.start_file(entry, SimpleFileOptions::default()).unwrap();
        zip.write_all(&fs::read(class).unwrap()).unwrap();
    }
    zip.finish().unwrap();
    root.into_path(jar_path)
}

fn annotation_sources() -> BTreeMap<&'static str, &'static str> {
    let mut sources = BTreeMap::new();
    sources.insert(
        "org/spongepowered/asm/mixin/Mixin.java",
        r#"package org.spongepowered.asm.mixin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.CLASS)
@Target(ElementType.TYPE)
public @interface Mixin {
    Class<?>[] value() default {};
    String[] targets() default {};
}
"#,
    );
    sources.insert(
        "org/spongepowered/asm/mixin/gen/Accessor.java",
        r#"package org.spongepowered.asm.mixin.gen;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
public @interface Accessor { String value() default ""; }
"#,
    );
    sources.insert(
        "org/spongepowered/asm/mixin/gen/Invoker.java",
        r#"package org.spongepowered.asm.mixin.gen;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target(ElementType.METHOD)
public @interface Invoker { String value() default ""; }
"#,
    );
    sources
}

fn checks(host: &StdHost) -> BTreeMap<String, bool> {
    host.invocations()
        .iter()
        .filter(|invocation| {
            invocation.method.owner == "demoprobe/Probe" && invocation.method.name == "check"
        })
        .filter_map(|invocation| match invocation.args.as_slice() {
            [Value::Ref(Some(label)), Value::Int(flag)] => Some((label.clone(), *flag != 0)),
            _ => None,
        })
        .collect()
}

/// The same-jar target: the generated members must read and write the private
/// field and dispatch the private method.
#[test]
fn accessors_and_invokers_run_the_generated_contract() {
    let mut sources = annotation_sources();
    sources.insert(
        "demoprobe/Probe.java",
        r#"package demoprobe;
public final class Probe {
    public static void check(String label, boolean value) {}
}
"#,
    );
    sources.insert(
        "demoprobe/Target.java",
        r#"package demoprobe;
public class Target {
    private int value;
    private int twice(int argument) { return argument * 2; }
}
"#,
    );
    sources.insert(
        "demo/TargetAccessor.java",
        r#"package demo;
import demoprobe.Target;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

@Mixin(Target.class)
public interface TargetAccessor {
    @Accessor("value") int getValue();
    @Accessor("value") void setValue(int value);
    @Invoker("twice") int callTwice(int argument);
    @Accessor int getUnnamed(); // inferred from the method name: `unnamed`
}
"#,
    );
    sources.insert(
        "demoprobe/Main.java",
        r#"package demoprobe;
import demo.TargetAccessor;
public final class Main {
    public static void main() {
        Target target = new Target();
        TargetAccessor accessor = (TargetAccessor) target;
        accessor.setValue(7);
        Probe.check("getter", accessor.getValue() == 7);
        Probe.check("invoker", accessor.callTwice(3) == 6);
        Probe.check("inferred", accessor.getUnnamed() == 0);
    }
}
"#,
    );
    let jar_path = build_jar(
        "same-jar",
        sources,
        &[(
            "demo.mixins.json",
            r#"{"required":true,"package":"demo","mixins":["TargetAccessor"]}"#,
        )],
        &[
            "demoprobe/Probe.class",
            "org/spongepowered/asm/mixin/Mixin.class",
            "org/spongepowered/asm/mixin/gen/Accessor.class",
            "org/spongepowered/asm/mixin/gen/Invoker.class",
        ],
    );
    let jar = NativeJar::from_path(&jar_path).unwrap();

    let plans = jar.mixin_accessor_plans();
    assert_eq!(plans.len(), 4, "{plans:?}");
    let targets: Vec<(&str, &str)> = plans
        .iter()
        .map(|plan| (plan.target.name.as_str(), plan.target.descriptor.as_str()))
        .collect();
    assert_eq!(
        targets,
        [
            ("twice", "(I)I"),
            ("unnamed", "I"),
            ("value", "I"),
            ("value", "I"),
        ]
    );
    assert_eq!(
        plans
            .iter()
            .map(|plan| plan.kind)
            .collect::<Vec<MixinAccessorKind>>(),
        [
            MixinAccessorKind::Invoker,
            MixinAccessorKind::Getter,
            MixinAccessorKind::Getter,
            MixinAccessorKind::Setter,
        ]
    );

    let weave = jar.plan_load_time_weave(MixinSide::Server);
    assert_eq!(weave.accessors.len(), 4);
    assert!(
        weave
            .skipped
            .iter()
            .all(|plan| plan.reason != MixinSkipReason::UnsupportedFamily),
        "accessor members are applied, not reported as generic mixin members: {:?}",
        weave.skipped
    );

    let mut host = StdHost::new();
    jar.execute("demoprobe.Main", Some("main"), "main", &mut host)
        .unwrap();
    assert_eq!(
        checks(&host),
        BTreeMap::from([
            ("getter".to_owned(), true),
            ("inferred".to_owned(), true),
            ("invoker".to_owned(), true),
        ])
    );
}

/// An accessor whose target is a game class: the field table is keyed by the
/// object marker, so a read answers the type's default and a write is visible
/// to the next read without needing the target's bytecode.
#[test]
fn game_class_accessor_reads_and_writes_the_receiver_field() {
    let mut sources = annotation_sources();
    // The game class is a compile-time stub only: it is excluded from the jar,
    // exactly like a real Minecraft target.
    sources.insert(
        "net/minecraft/world/entity/player/Player.java",
        r#"package net.minecraft.world.entity.player;
public class Player {}
"#,
    );
    sources.insert(
        "demoprobe/Probe.java",
        r#"package demoprobe;
public final class Probe {
    public static void check(String label, boolean value) {}
}
"#,
    );
    sources.insert(
        "demo/PlayerAccessor.java",
        r#"package demo;
import net.minecraft.world.entity.player.Player;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(Player.class)
public interface PlayerAccessor {
    @Accessor("walkSpeed") float getWalkSpeed();
    @Accessor("walkSpeed") void setWalkSpeed(float value);
}
"#,
    );
    // The object is a game `Player` (a host-side marker: the stub class is
    // not in the jar). The accessor keys the field by the target owner and
    // the receiver marker, so the read/write pair is the contract under test.
    // The cast passes because the jar's `@Mixin(Player.class)` accessor gives
    // `Player` that interface; a plain `Object` here would be the JVM's
    // `ClassCastException`.
    sources.insert(
        "demoprobe/Main.java",
        r#"package demoprobe;
import demo.PlayerAccessor;
public final class Main {
    public static void main() {
        Object player = PlayerFactory.create();
        PlayerAccessor accessor = (PlayerAccessor) player;
        Probe.check("default", accessor.getWalkSpeed() == 0.0f);
        accessor.setWalkSpeed(0.25f);
        Probe.check("roundtrip", accessor.getWalkSpeed() == 0.25f);
    }
}
"#,
    );
    sources.insert(
        "demoprobe/PlayerFactory.java",
        r#"package demoprobe;
public final class PlayerFactory {
    public static Object create() { return new net.minecraft.world.entity.player.Player(); }
}
"#,
    );
    let jar_path = build_jar(
        "game-target",
        sources,
        &[(
            "demo.mixins.json",
            r#"{"required":true,"package":"demo","mixins":["PlayerAccessor"]}"#,
        )],
        &[
            "demoprobe/Probe.class",
            "net/minecraft/world/entity/player/Player.class",
            "org/spongepowered/asm/mixin/Mixin.class",
            "org/spongepowered/asm/mixin/gen/Accessor.class",
            "org/spongepowered/asm/mixin/gen/Invoker.class",
        ],
    );
    let jar = NativeJar::from_path(&jar_path).unwrap();
    let mut host = StdHost::new();
    // The host owns the game object, so it hands the fixture a marker. The
    // field table is receiver-keyed, which is what the accessor reads.
    host = host.with_mod("demo", "1");
    jar.execute("demoprobe.Main", Some("main"), "main", &mut host)
        .unwrap();
    assert_eq!(
        checks(&host),
        BTreeMap::from([("default".to_owned(), true), ("roundtrip".to_owned(), true),])
    );
}

/// A `static` accessor and invoker in a Mixin interface carry a placeholder
/// body (`throw new AssertionError()`) because Java requires one; Mixin
/// replaces it. CreativeCore's `ArgumentTypeInfosAccessor.getByClass()` is this
/// shape against a game registry map. The run must take the generated
/// contract, not the placeholder, and the game map must keep its identity
/// across reads, as the one field it is.
#[test]
fn static_accessor_placeholder_body_is_replaced_by_the_generated_contract() {
    let mut sources = annotation_sources();
    sources.insert(
        "net/minecraft/commands/synchronization/ArgumentTypeInfos.java",
        r#"package net.minecraft.commands.synchronization;
public class ArgumentTypeInfos {}
"#,
    );
    sources.insert(
        "demoprobe/Probe.java",
        r#"package demoprobe;
public final class Probe {
    public static void check(String label, boolean value) {}
}
"#,
    );
    sources.insert(
        "demo/InfosAccessor.java",
        r#"package demo;
import java.util.Map;
import net.minecraft.commands.synchronization.ArgumentTypeInfos;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;

@Mixin(ArgumentTypeInfos.class)
public interface InfosAccessor {
    @Accessor("BY_CLASS")
    static Map<Class<?>, Object> getByClass() { throw new AssertionError(); }
    @Invoker("bootstrap")
    static Object callBootstrap(Object registry) { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "demoprobe/Main.java",
        r#"package demoprobe;
import demo.InfosAccessor;
import java.util.Map;
public final class Main {
    public static String staticInvokerOnly() { InfosAccessor.callBootstrap(null); return "invoked"; }
    public static void main() {
        Map<Class<?>, Object> first = InfosAccessor.getByClass();
        boolean map = first != null;
        first.put(String.class, "info");
        boolean sameMap = InfosAccessor.getByClass().get(String.class) == "info";
        // The omitted reporter is opaque: read the map before reporting.
        Probe.check("map", map);
        Probe.check("same-map", sameMap);
        InfosAccessor.callBootstrap(null);
        Probe.check("invoker", true);
    }
}
"#,
    );
    let jar_path = build_jar(
        "static-placeholder",
        sources,
        &[(
            "demo.mixins.json",
            r#"{"required":true,"package":"demo","mixins":["InfosAccessor"]}"#,
        )],
        &[
            "demoprobe/Probe.class",
            "net/minecraft/commands/synchronization/ArgumentTypeInfos.class",
            "org/spongepowered/asm/mixin/Mixin.class",
            "org/spongepowered/asm/mixin/gen/Accessor.class",
            "org/spongepowered/asm/mixin/gen/Invoker.class",
        ],
    );
    let jar = NativeJar::from_path(&jar_path).unwrap();
    let mut host = StdHost::new();
    let error = jar
        .execute("demoprobe.Main", Some("main"), "main", &mut host)
        .unwrap_err();
    assert!(
        matches!(error, horizon_native_java::NativeError::UnknownValueUsed { ref call }
        if call.name == "BY_CLASS"),
        "{error:?}"
    );
    assert!(checks(&host).is_empty());
    assert_eq!(host.unknown_host_call_count(), 1);
    let mut invoker_host = StdHost::new();
    let result = jar
        .invoke_method(
            "demoprobe/Main",
            "staticInvokerOnly",
            "()Ljava/lang/String;",
            None,
            &mut invoker_host,
        )
        .unwrap();
    assert_eq!(result, Value::Ref(Some("invoked".into())));
    assert_eq!(invoker_host.unknown_host_calls(), vec![("net/minecraft/commands/synchronization/ArgumentTypeInfos#bootstrap(Ljava/lang/Object;)Ljava/lang/Object;".into(), 1)]);
}

/// A static `@Accessor` whose field another mixin merges into the target reaches that
/// field, and its first use runs the target's initializer, which Mixin appended the other
/// mixin's `<clinit>` to. A target that neither declares the field nor gets it from a
/// mixin has no exact answer: Mixin finds no accessor candidate there.
///
/// The expected values are what JDK 25 printed with sponge-mixin 0.17.5 applying these
/// mixins, one JVM per row, in either config order. `inherited`, `writeInherited` and
/// `notPrivate` throw `MixinApplyError` there, `writeFixed` throws `IllegalAccessError`,
/// and `declaredTwice` depends on the order of the two mixins: those are counted or
/// refused here. The two game rows are the jar-target rows with a game class as the
/// target, and were not run on Mixin.
#[test]
fn static_accessors_reach_the_statics_other_mixins_merge() {
    let mut sources = annotation_sources();
    sources.insert(
        "org/spongepowered/asm/mixin/Mutable.java",
        r#"package org.spongepowered.asm.mixin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.METHOD, ElementType.FIELD})
public @interface Mutable {}
"#,
    );
    sources.insert(
        "net/minecraft/world/item/ItemStack.java",
        "package net.minecraft.world.item;\npublic class ItemStack {}\n",
    );
    sources.insert(
        "p/Log.java",
        r#"package p; public class Log { public static int inits; }
"#,
    );
    sources.insert(
        "p/Target.java",
        r#"package p; public class Target { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Base.java",
        r#"package p; public class Base { public static int inherited = 4; }
"#,
    );
    sources.insert(
        "p/Child.java",
        r#"package p; public class Child extends Base { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Twice.java",
        r#"package p; public class Twice { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Rejected.java",
        r#"package p; public class Rejected { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/mixin/Merged.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import p.Target;

@Mixin(Target.class)
public class Merged {
    private static int plain = 5;
    private static final int CONSTANT = 3;
    private static final int FIXED = Integer.parseInt("7");
    private static final int OPENED = Integer.parseInt("6");
    private static int twicePlain() { return plain * 2; }
}
"#,
    );
    sources.insert(
        "p/mixin/Reach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Mutable;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.gen.Invoker;
import p.Target;

@Mixin(Target.class)
public interface Reach {
    @Accessor("plain") static int plain() { throw new AssertionError(); }
    @Accessor("plain") static void plain(int v) { throw new AssertionError(); }
    @Accessor("CONSTANT") static int constant() { throw new AssertionError(); }
    @Mutable @Accessor("CONSTANT") static void constant(int v) { throw new AssertionError(); }
    @Accessor("FIXED") static int fixed() { throw new AssertionError(); }
    @Accessor("FIXED") static void fixed(int v) { throw new AssertionError(); }
    @Accessor("OPENED") static int opened() { throw new AssertionError(); }
    @Mutable @Accessor("OPENED") static void opened(int v) { throw new AssertionError(); }
    @Invoker("twicePlain") static int twice() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/ChildReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import p.Child;

@Mixin(Child.class)
public interface ChildReach {
    @Accessor("inherited") static int inherited() { throw new AssertionError(); }
    @Accessor("inherited") static void inherited(int v) { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/First.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import p.Twice;

@Mixin(Twice.class)
public class First { private static int both = 1; }
"#,
    );
    sources.insert(
        "p/mixin/Second.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import p.Twice;

@Mixin(Twice.class)
public class Second { private static int both = 2; }
"#,
    );
    sources.insert(
        "p/mixin/TwiceReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import p.Twice;

@Mixin(Twice.class)
public interface TwiceReach { @Accessor("both") static int both() { throw new AssertionError(); } }
"#,
    );
    sources.insert(
        "p/mixin/Open.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import p.Rejected;

@Mixin(Rejected.class)
public class Open { public static int open = 5; }
"#,
    );
    sources.insert(
        "p/mixin/OpenReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import p.Rejected;

@Mixin(Rejected.class)
public interface OpenReach { @Accessor("open") static int open() { throw new AssertionError(); } }
"#,
    );
    sources.insert(
        "p/Main.java",
        r#"package p;

import p.mixin.ChildReach;
import p.mixin.GameReach;
import p.mixin.OpenReach;
import p.mixin.Reach;
import p.mixin.TwiceReach;

public final class Main {
    public static int read() { int v = Reach.plain(); return Log.inits * 100 + v; }
    public static int readByReference() { java.util.function.IntSupplier get = Reach::plain; int v = get.getAsInt(); return Log.inits * 100 + v; }
    public static int readByReflection() throws Exception { int v = (Integer) Reach.class.getMethod("plain").invoke(null); return Log.inits * 100 + v; }
    public static int writeThenRead() { Reach.plain(9); int v = Reach.plain(); return Log.inits * 100 + v; }
    public static int constant() { int v = Reach.constant(); return Log.inits * 100 + v; }
    public static int writeConstant() { Reach.constant(8); return Reach.constant(); }
    public static int fixed() { int v = Reach.fixed(); return Log.inits * 100 + v; }
    public static int writeFixed() { Reach.fixed(8); return Reach.fixed(); }
    public static int opened() { Reach.opened(8); int v = Reach.opened(); return Log.inits * 100 + v; }
    public static int invoked() { int v = Reach.twice(); return Log.inits * 100 + v; }
    public static int gameRead() { return GameReach.plain(); }
    public static int gameWriteThenRead() { GameReach.plain(9); return GameReach.plain(); }
    public static int inherited() { return ChildReach.inherited(); }
    public static int writeInherited() { ChildReach.inherited(8); return 0; }
    public static int declaredTwice() { return TwiceReach.both(); }
    public static int notPrivate() { return OpenReach.open(); }
}
"#,
    );
    sources.insert(
        "p/mixin/GameMerged.java",
        r#"package p.mixin;

import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;

@Mixin(ItemStack.class)
public class GameMerged { private static int plain = 5; }
"#,
    );
    sources.insert(
        "p/mixin/GameReach.java",
        r#"package p.mixin;

import net.minecraft.world.item.ItemStack;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(ItemStack.class)
public interface GameReach {
    @Accessor("plain") static int plain() { throw new AssertionError(); }
    @Accessor("plain") static void plain(int v) { throw new AssertionError(); }
}
"#,
    );
    let mixins = [
        "Merged",
        "Reach",
        "ChildReach",
        "First",
        "Second",
        "TwiceReach",
        "Open",
        "OpenReach",
        "GameMerged",
        "GameReach",
    ];
    let exact = [
        ("read", 105),
        ("readByReference", 105),
        ("readByReflection", 105),
        ("writeThenRead", 109),
        ("constant", 103),
        ("writeConstant", 8),
        ("fixed", 107),
        ("opened", 108),
        ("gameRead", 5),
        ("gameWriteThenRead", 9),
    ];
    let counted = [
        "writeFixed",
        "inherited",
        "writeInherited",
        "declaredTwice",
        "notPrivate",
        // The merged method is not there to invoke here; Java answers 110.
        "invoked",
    ];
    let mut wrong = Vec::new();
    for reversed in [false, true] {
        let mut names = mixins.to_vec();
        if reversed {
            names.reverse();
        }
        let config = format!(
            r#"{{"required":true,"package":"p.mixin","mixins":["{}"]}}"#,
            names.join(r#"",""#)
        );
        let jar_path = build_jar(
            if reversed {
                "merged-reversed"
            } else {
                "merged"
            },
            sources.clone(),
            &[
                (
                    "fabric.mod.json",
                    r#"{"id":"merged","version":"1.0","mixins":["p.mixins.json"]}"#,
                ),
                ("p.mixins.json", &config),
            ],
            &[
                "net/minecraft/world/item/ItemStack.class",
                "org/spongepowered/asm/mixin/Mixin.class",
                "org/spongepowered/asm/mixin/Mutable.class",
                "org/spongepowered/asm/mixin/gen/Accessor.class",
                "org/spongepowered/asm/mixin/gen/Invoker.class",
            ],
        );
        let jar = NativeJar::from_path(&jar_path).unwrap();
        let call = |class: &str, method: &str| {
            let mut host = StdHost::new().with_environment_type("SERVER");
            let result = jar.invoke_method(class, method, "()I", None, &mut host);
            (result, host.unknown_host_calls())
        };
        let run = |method: &str| call("p/Main", method);
        // The accessor itself as the first use of anything.
        for (method, expected) in [("plain", 5), ("constant", 3), ("fixed", 7)] {
            let (result, calls) = call("p/mixin/Reach", method);
            if !matches!(&result, Ok(Value::Int(value)) if *value == expected) || !calls.is_empty()
            {
                wrong.push(format!(
                    "Reach.{method} (reversed {reversed}): {result:?} {calls:?}, Java {expected}"
                ));
            }
        }
        for (method, expected) in exact {
            let (result, calls) = run(method);
            if !matches!(&result, Ok(Value::Int(value)) if *value == expected) || !calls.is_empty()
            {
                wrong.push(format!(
                    "{method} (reversed {reversed}): {result:?} {calls:?}, Java {expected}"
                ));
            }
        }
        for method in counted {
            let (result, calls) = run(method);
            if result.is_ok() && calls.is_empty() {
                wrong.push(format!(
                    "{method} (reversed {reversed}): {result:?} is neither counted nor refused"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An accessor names its field as Mixin does: `get`/`set` names keep an all-capitals rest
/// and match ignoring case, a multi-target mixin's static is one slot per target, two
/// `@Unique` statics of one name leave the first one's field, and a `@Mutable` setter
/// opens a `final` field for every writer.
///
/// The expected values are what JDK 25 printed with sponge-mixin 0.17.5 applying these
/// mixins, one JVM per row, in either config order. `instanceFirst` throws
/// `InvalidAccessorException` there and `mutableGetter` `IllegalAccessError`; the runtime
/// runs no initializer of a multi-target mixin, so it counts `spreadSeeded`, where Java
/// answers 4. `SealedWriter.poke` was run there through an `@Inject` into its target.
#[test]
fn static_accessors_name_fields_as_mixin_does() {
    let mut sources = annotation_sources();
    sources.insert(
        "org/spongepowered/asm/mixin/Mutable.java",
        r#"package org.spongepowered.asm.mixin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.METHOD, ElementType.FIELD})
public @interface Mutable {}
"#,
    );
    sources.insert(
        "org/spongepowered/asm/mixin/Unique.java",
        r#"package org.spongepowered.asm.mixin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.METHOD, ElementType.FIELD})
public @interface Unique {}
"#,
    );
    sources.insert(
        "org/spongepowered/asm/mixin/Shadow.java",
        r#"package org.spongepowered.asm.mixin;
import java.lang.annotation.*;
@Retention(RetentionPolicy.RUNTIME)
@Target({ElementType.METHOD, ElementType.FIELD})
public @interface Shadow {}
"#,
    );
    sources.insert(
        "p/Log.java",
        r#"package p; public class Log { public static int inits; }
"#,
    );
    sources.insert(
        "p/One.java",
        r#"package p; public class One { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Two.java",
        r#"package p; public class Two { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Pair.java",
        r#"package p; public class Pair { static { Log.inits++; } }
"#,
    );
    sources.insert(
        "p/Caps.java",
        r#"package p; public class Caps {
    private static int HITS;
    private static int ID = 4;
    private int XML = 3;
    static { Log.inits++; }
    public static int hits() { return HITS; }
}
"#,
    );
    sources.insert(
        "p/Hidden.java",
        r#"package p; public class Hidden { private int hidden; private static int HIDDEN = 2; }
"#,
    );
    sources.insert(
        "p/Sealed.java",
        r#"package p; public class Sealed {
    private static final int OWN = Integer.parseInt("7");
    static { Log.inits++; }
}
"#,
    );
    sources.insert(
        "p/mixin/CapsReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Caps.class)
public interface CapsReach {
    @Accessor static int getHITS() { throw new AssertionError(); }
    @Accessor static void setHITS(int v) { throw new AssertionError(); }
    @Accessor static int getId() { throw new AssertionError(); }
    @Accessor static void setId(int v) { throw new AssertionError(); }
    @Accessor("Hits") static int mixed() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/CapsFields.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin(p.Caps.class)
public class CapsFields {
    private static int URL;
}
"#,
    );
    sources.insert(
        "p/mixin/CapsMerged.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Caps.class)
public interface CapsMerged {
    @Accessor static int getURL() { throw new AssertionError(); }
    @Accessor static void setURL(int v) { throw new AssertionError(); }
    @Accessor static int getUrl() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/CapsInstance.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Caps.class)
public interface CapsInstance {
    @Accessor int getXML();
}
"#,
    );
    sources.insert(
        "p/mixin/HiddenReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Hidden.class)
public interface HiddenReach {
    @Accessor("HIDDEN") static int hidden() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/Spread.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin({p.One.class, p.Two.class})
public class Spread {
    private static int count;
    private static final int LIMIT = 4;
    private static int seeded = Integer.parseInt("4");
}
"#,
    );
    sources.insert(
        "p/mixin/OneReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.One.class)
public interface OneReach {
    @Accessor("count") static int count() { throw new AssertionError(); }
    @Accessor("count") static void count(int v) { throw new AssertionError(); }
    @Accessor("LIMIT") static int limit() { throw new AssertionError(); }
    @Accessor("seeded") static int seeded() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/TwoReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Two.class)
public interface TwoReach {
    @Accessor("count") static int count() { throw new AssertionError(); }
    @Accessor("LIMIT") static int limit() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/Left.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;

@Mixin(p.Pair.class)
public class Left {
    @Unique private static int shared;
}
"#,
    );
    sources.insert(
        "p/mixin/Right.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Unique;

@Mixin(p.Pair.class)
public class Right {
    @Unique private static int shared;
}
"#,
    );
    sources.insert(
        "p/mixin/PairReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Pair.class)
public interface PairReach {
    @Accessor("shared") static int shared() { throw new AssertionError(); }
    @Accessor("shared") static void shared(int v) { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/Sealer.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin(p.Sealed.class)
public class Sealer {
    private static final int FIRST = Integer.parseInt("7");
    private static final int SECOND = Integer.parseInt("7");
}
"#,
    );
    sources.insert(
        "p/mixin/SealedReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Sealed.class)
public interface SealedReach {
    @Accessor("FIRST") static int first() { throw new AssertionError(); }
    @Accessor("FIRST") static void first(int v) { throw new AssertionError(); }
    @Accessor("SECOND") static int second() { throw new AssertionError(); }
    @Accessor("SECOND") static void second(int v) { throw new AssertionError(); }
    @Accessor("OWN") static int own() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/SealedOpen.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;
import org.spongepowered.asm.mixin.Mutable;

@Mixin(p.Sealed.class)
public interface SealedOpen {
    @Mutable @Accessor("first") static void open(int v) { throw new AssertionError(); }
    @Mutable @Accessor("SECOND") static int peek() { throw new AssertionError(); }
    @Mutable @Accessor("OWN") static void openOwn(int v) { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/SealedWriter.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;

@Mixin(p.Sealed.class)
public class SealedWriter {
    @Shadow private static int OWN;
    static int poke() { OWN = 11; return OWN; }
}
"#,
    );
    sources.insert(
        "p/Plain.java",
        r#"package p; public class Plain { private int x = 7; public int read() { return x; } }
"#,
    );
    sources.insert(
        "p/mixin/PlainFields.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin(p.Plain.class)
public class PlainFields {
    private int y;
}
"#,
    );
    // The game's `Options.AUTO_GUI_SCALE` comes before a merged static whose name differs
    // only in case, as `Player.experienceLevel` does before a merged instance field.
    sources.insert(
        "net/minecraft/world/entity/player/Player.java",
        r#"package net.minecraft.world.entity.player; public class Player { public int experienceLevel; }
"#,
    );
    sources.insert(
        "p/mixin/OptionsFields.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin(targets = "net.minecraft.client.Options")
public class OptionsFields {
    private static int auto_gui_scale;
}
"#,
    );
    sources.insert(
        "p/mixin/OptionsReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(targets = "net.minecraft.client.Options")
public interface OptionsReach {
    @Accessor static int getAuto_gui_scale() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/mixin/PlayerFields.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;

@Mixin(net.minecraft.world.entity.player.Player.class)
public class PlayerFields {
    private int experiencelevel;
}
"#,
    );
    sources.insert(
        "p/mixin/PlayerReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(net.minecraft.world.entity.player.Player.class)
public interface PlayerReach {
    @Accessor void setExperiencelevel(int v);
    @Accessor("experienceLevel") int level();
}
"#,
    );
    sources.insert(
        "p/mixin/PlainReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(p.Plain.class)
public interface PlainReach {
    @Accessor int getX();
    @Accessor void setX(int v);
    @Accessor int getY();
    @Accessor void setY(int v);
    @Accessor int getZ();
}
"#,
    );
    sources.insert(
        "p/mixin/GameReach.java",
        r#"package p.mixin;

import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.gen.Accessor;

@Mixin(targets = "net.minecraft.Unlisted")
public interface GameReach {
    @Accessor static int getX() { throw new AssertionError(); }
}
"#,
    );
    sources.insert(
        "p/Main.java",
        r#"package p;

import net.minecraft.world.entity.player.Player;
import p.mixin.PlayerReach;
import p.mixin.GameReach;
import p.mixin.OptionsReach;
import p.mixin.PlainReach;
import p.mixin.CapsInstance;
import p.mixin.CapsMerged;
import p.mixin.CapsReach;
import p.mixin.HiddenReach;
import p.mixin.OneReach;
import p.mixin.PairReach;
import p.mixin.SealedReach;
import p.mixin.TwoReach;

public final class Main {
    public static int upperCase() { CapsReach.setHITS(9); return CapsReach.getHITS() * 100 + Caps.hits() * 10 + CapsReach.mixed(); }
    public static int otherCase() { int v = CapsReach.getId(); CapsReach.setId(6); return v * 10 + CapsReach.getId(); }
    public static int mergedUpperCase() { CapsMerged.setURL(9); return CapsMerged.getURL() * 10 + CapsMerged.getUrl(); }
    public static int instanceUpperCase() { return ((CapsInstance) (Object) new Caps()).getXML(); }
    public static int instanceFirst() { return HiddenReach.hidden(); }
    public static int oneLetter() { Plain p = new Plain(); PlainReach r = (PlainReach) (Object) p; int v = r.getX(); r.setX(9); return v * 100 + r.getX() * 10 + p.read(); }
    public static int oneLetterMerged() { PlainReach r = (PlainReach) (Object) new Plain(); r.setY(5); return r.getY(); }
    public static int gameLetter() { return GameReach.getX(); }
    public static int gameStaticCase() { return OptionsReach.getAuto_gui_scale(); }
    public static int gameInstanceCase() { PlayerReach r = (PlayerReach) (Object) new Player(); r.setExperiencelevel(3); return r.level(); }
    public static int noSuchField() { return ((PlainReach) (Object) new Plain()).getZ(); }
    public static int spread() { OneReach.count(9); return OneReach.count() * 100 + TwoReach.count(); }
    public static int spreadConstant() { int v = OneReach.limit() * 100 + TwoReach.limit(); return Log.inits * 1000 + v; }
    public static int spreadSeeded() { return OneReach.seeded(); }
    public static int uniqueTwice() { PairReach.shared(9); return PairReach.shared(); }
    public static int openedElsewhere() { SealedReach.first(8); return SealedReach.first(); }
    public static int mutableGetter() { SealedReach.second(8); return SealedReach.second(); }
}
"#,
    );
    let mixins = [
        "CapsReach",
        "CapsFields",
        "CapsMerged",
        "CapsInstance",
        "HiddenReach",
        "Spread",
        "OneReach",
        "TwoReach",
        "Left",
        "Right",
        "PairReach",
        "Sealer",
        "SealedReach",
        "SealedOpen",
        "SealedWriter",
        "PlainFields",
        "PlainReach",
        "GameReach",
        "OptionsFields",
        "OptionsReach",
        "PlayerFields",
        "PlayerReach",
    ];
    let exact = [
        ("p/Main", "upperCase", 999),
        ("p/Main", "otherCase", 46),
        ("p/Main", "mergedUpperCase", 99),
        ("p/Main", "instanceUpperCase", 3),
        ("p/Main", "oneLetter", 799),
        ("p/Main", "oneLetterMerged", 5),
        ("p/Main", "spread", 900),
        ("p/Main", "spreadConstant", 2404),
        ("p/Main", "uniqueTwice", 9),
        ("p/Main", "openedElsewhere", 8),
        ("p/mixin/SealedWriter", "poke", 11),
    ];
    let counted = [
        "instanceFirst",
        "spreadSeeded",
        "mutableGetter",
        "noSuchField",
        "gameLetter",
        "gameStaticCase",
    ];
    let classes: Vec<String> = sources
        .keys()
        .filter(|name| name.starts_with("org/spongepowered/") || name.starts_with("net/minecraft/"))
        .map(|name| name.replace(".java", ".class"))
        .collect();
    let classes: Vec<&str> = classes.iter().map(String::as_str).collect();
    let mut wrong = Vec::new();
    for reversed in [false, true] {
        let mut names = mixins.to_vec();
        if reversed {
            names.reverse();
        }
        let config = format!(
            r#"{{"required":true,"package":"p.mixin","mixins":["{}"]}}"#,
            names.join(r#"",""#)
        );
        let jar_path = build_jar(
            if reversed { "named-reversed" } else { "named" },
            sources.clone(),
            &[
                (
                    "fabric.mod.json",
                    r#"{"id":"named","version":"1.0","mixins":["p.mixins.json"]}"#,
                ),
                ("p.mixins.json", &config),
            ],
            &classes,
        );
        let jar = NativeJar::from_path(&jar_path).unwrap();
        let call = |class: &str, method: &str| {
            let mut host = StdHost::new().with_environment_type("SERVER");
            let result = jar.invoke_method(class, method, "()I", None, &mut host);
            (result, host.unknown_host_calls())
        };
        for (class, method, expected) in exact {
            let (result, calls) = call(class, method);
            if !matches!(&result, Ok(Value::Int(value)) if *value == expected) || !calls.is_empty()
            {
                wrong.push(format!(
                    "{method} (reversed {reversed}): {result:?} {calls:?}, Java {expected}"
                ));
            }
        }
        // The stub player's constructor is counted, so only the answer is pinned.
        let (result, _) = call("p/Main", "gameInstanceCase");
        if !matches!(&result, Ok(Value::Int(3))) {
            wrong.push(format!(
                "gameInstanceCase (reversed {reversed}): {result:?}, Java 3"
            ));
        }
        for method in counted {
            let (result, calls) = call("p/Main", method);
            if result.is_ok() && calls.is_empty() {
                wrong.push(format!(
                    "{method} (reversed {reversed}): {result:?} is neither counted nor refused"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
