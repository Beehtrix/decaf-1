//! JDK members proven unable to run user code or reach state beyond their
//! operands (#603 F3/F4). One allow-list, shared by the two places that ask
//! "could this counted call have changed anything a later read observes?":
//!
//! - `reachable_taint.rs`: a counted call on this list cannot mutate what it
//!   cannot reach, so it does not taint every collection reachable from its
//!   operands and the statics. Without this, a counted `Math.clamp(FFF)F`
//!   walked every static and turned clientsort's exact config reads into
//!   counted ones.
//! - `immutable_collections.rs`: such a call cannot touch an identity
//!   collection, so it does not bump the identity epoch.
//!
//! The rule for an entry is strict: its JDK 25 body (checked with `javap -c -p`
//! on Temurin 25.0.5+8; `src.zip` is not shipped) must not call user code,
//! directly or through a virtual call a jar class could override, and must not
//! write any state a mod can observe except what the entry itself records here.
//! Members are listed whole only for `final` value-domain classes whose
//! operands are checked to be primitives, boxes, `null` or plain `String`s, so
//! no jar object, lambda, collection or array can reach the body at all.
//! Everything not on this list stays an opaque call and keeps its taint.

use super::*;
use crate::runtime::jdk_object_methods::{Member, overrides};

/// What a counted call on the allow-list can do to the reachable graph.
pub(crate) enum PureJdkCall {
    /// Reads only its operands and JDK-private state. Taints nothing.
    ReachesNothing,
    /// Stores its argument in one field of its receiver and nothing else.
    /// The call taints nothing, but the edge it adds must stay visible to
    /// later walks: a later opaque call on the receiver (say `Thread.start`)
    /// can run code that reaches the stored value. `key` is the receiver's
    /// instance-field key the walk follows (`{marker}|owner#nameDesc`).
    StoresField { key: String, value: Value },
}

/// `final` JDK classes whose every member, given only inert operands (see
/// [`Runtime::pure_jdk_operand`]), reaches nothing mutable a mod can see.
/// `final` rules out a jar override; inert operands rule out a callback.
///
/// - `Boolean`, `Byte`, `Short`, `Character`, `Integer`, `Long`, `Float`,
///   `Double`: arithmetic, parsing and formatting over the value itself. The
///   only shared state is JDK-private (the `IntegerCache`/`LongCache` arrays,
///   read only). `Integer.getInteger`/`Long.getLong`/`Boolean.getBoolean`
///   read `System.getProperty`, a read.
/// - `Math`, `StrictMath`: pure arithmetic. `Math.random` advances the
///   generator in the private `RandomNumberGeneratorHolder`, which no mod
///   reference can reach. `Math.clamp(FFF)F`, the clientsort call: `fcmpg`,
///   `Float.isNaN`, `Float.compare`, a `StringBuilder` for the exception
///   message, then `min(max(..))`.
/// - `String`: operations over its own `value` array; the receiver and every
///   argument must be plain `String`s here, so `valueOf(Object)` with a jar
///   object, `format(..., Object[])` and `join(..., Iterable)` never qualify.
///   `intern` writes the JVM's string table, which only identity can observe,
///   and no collection.
/// - `MathContext`, `RoundingMode`: immutable descriptors; `RoundingMode`'s
///   `valueOf(String)` reads `Class.enumConstantDirectory`, a JDK cache.
/// - `java.time`'s `Instant`, `Duration`, `LocalDate`, `LocalTime`,
///   `LocalDateTime`, `Period`, `Year`, `YearMonth`, `MonthDay`, `DayOfWeek`,
///   `Month`, `ZoneOffset`: immutable values. The `now()` family resolves
///   `ZoneId.systemDefault()`; `ZoneRulesProvider.<clinit>` loads providers
///   with `ClassLoader.getSystemClassLoader()` (both the
///   `java.time.zone.DefaultZoneRulesProvider` property and `ServiceLoader`),
///   and a mod's classes are never on the system class loader under Knot or
///   ModLauncher. `ZoneOffset.of` caches in its own private maps.
/// - `UUID`: two longs. `randomUUID` reads a private `SecureRandom`, whose
///   providers come from the `java.security` file via the system/platform
///   loaders, as above.
///
/// Instances of these classes are not inert operands, so only their static
/// members (and `String` members on a plain `String` receiver) ever match.
pub(crate) fn is_pure_value_class(owner: &str) -> bool {
    matches!(
        owner,
        "java/lang/Boolean"
            | "java/lang/Byte"
            | "java/lang/Short"
            | "java/lang/Character"
            | "java/lang/Integer"
            | "java/lang/Long"
            | "java/lang/Float"
            | "java/lang/Double"
            | "java/lang/Math"
            | "java/lang/StrictMath"
            | "java/lang/String"
            | "java/math/MathContext"
            | "java/math/RoundingMode"
            | "java/time/Instant"
            | "java/time/Duration"
            | "java/time/LocalDate"
            | "java/time/LocalTime"
            | "java/time/LocalDateTime"
            | "java/time/Period"
            | "java/time/Year"
            | "java/time/YearMonth"
            | "java/time/MonthDay"
            | "java/time/DayOfWeek"
            | "java/time/Month"
            | "java/time/ZoneOffset"
            | "java/util/UUID"
    )
}

/// `Thread#setUncaughtExceptionHandler(UncaughtExceptionHandler)V`. JDK 25:
///
/// ```text
/// aload_0; aload_1; invokevirtual uncaughtExceptionHandler(UncaughtExceptionHandler)V; return
/// // the package-private `uncaughtExceptionHandler(..)`:
/// aload_0; aload_1; putfield uncaughtExceptionHandler; return
/// ```
///
/// No security-manager check is left in 25, and the handler is stored, never
/// invoked. The setter is not `final`, so this only holds when the receiver
/// is exactly `java.lang.Thread` (a plain `new Thread(...)`); a jar subclass
/// stays opaque even if it inherits the setter. This is the call entityculling
/// makes on its `CullThread` before the reads that #603 started counting.
const THREAD_SET_HANDLER: StoringCall = StoringCall {
    owner: "java/lang/Thread",
    name: "setUncaughtExceptionHandler",
    descriptor: "(Ljava/lang/Thread$UncaughtExceptionHandler;)V",
    field: "uncaughtExceptionHandler",
    field_descriptor: "Ljava/lang/Thread$UncaughtExceptionHandler;",
    exact_receiver: true,
};

/// `EventObject#<init>(Object)V` stores the source and calls nothing (`null` throws). A
/// later call on the event reaches it: `toString()` prints it.
const EVENT_OBJECT: StoringCall = StoringCall {
    owner: "java/util/EventObject",
    name: "<init>",
    descriptor: "(Ljava/lang/Object;)V",
    field: "source",
    field_descriptor: "Ljava/lang/Object;",
    exact_receiver: false,
};

/// Counted JDK calls that only store their one operand in a field of the receiver.
const STORING_CALLS: &[StoringCall] = &[THREAD_SET_HANDLER, EVENT_OBJECT];

/// One of [`STORING_CALLS`], and the field it writes, as the walk keys instance fields.
struct StoringCall {
    owner: &'static str,
    name: &'static str,
    descriptor: &'static str,
    field: &'static str,
    field_descriptor: &'static str,
    /// Whether a subclass can override it, so that the receiver must be exactly `owner`.
    exact_receiver: bool,
}

/// The packages of `java.base` and `java.logging` whose constructors were measured
/// ([`jdk_constructor_is_isolated`]). `java.desktop`, `java.sql` and the other
/// modules were not, so their constructors stay opaque.
const MEASURED_PACKAGES: &[&str] = &[
    "java/io",
    "java/lang",
    "java/lang/invoke",
    "java/lang/ref",
    "java/lang/reflect",
    "java/math",
    "java/net",
    "java/net/spi",
    "java/nio/channels",
    "java/nio/channels/spi",
    "java/nio/charset",
    "java/nio/charset/spi",
    "java/nio/file",
    "java/nio/file/attribute",
    "java/nio/file/spi",
    "java/security",
    "java/security/cert",
    "java/security/spec",
    "java/text",
    "java/text/spi",
    "java/time",
    "java/time/format",
    "java/time/zone",
    "java/util",
    "java/util/concurrent",
    "java/util/concurrent/atomic",
    "java/util/concurrent/locks",
    "java/util/jar",
    "java/util/logging",
    "java/util/spi",
    "java/util/zip",
    "javax/crypto",
    "javax/crypto/spec",
    "javax/net",
    "javax/net/ssl",
    "javax/security/auth",
    "javax/security/auth/callback",
    "javax/security/auth/login",
    "javax/security/auth/x500",
    "javax/security/cert",
];

/// Classes in those packages whose constructor opens a socket or a file, throws for want
/// of a configuration, or keeps the primitive array it is given without copying it. They
/// stay opaque.
const CONSTRUCTORS_REACHING_OUT: &[&str] = &[
    "java/io/ByteArrayInputStream",
    "java/io/CharArrayReader",
    "java/net/DatagramPacket",
    "java/net/DatagramSocket",
    "java/net/MulticastSocket",
    "java/net/ServerSocket",
    "java/net/Socket",
    "java/util/logging/FileHandler",
    "java/util/logging/MemoryHandler",
    "java/util/logging/SocketHandler",
    "javax/net/ssl/SSLServerSocket",
    "javax/net/ssl/SSLSocket",
];

/// Classes in those packages whose constructor without parameters calls a method a
/// subclass can override (`Random` calls `setSeed`). As the `super()` of a jar class they
/// may run the jar's code.
const CONSTRUCTORS_CALLING_BACK: &[&str] = &[
    "java/lang/ClassLoader",
    "java/security/SecureClassLoader",
    "java/security/SecureRandom",
    "java/text/DecimalFormat",
    "java/util/GregorianCalendar",
    "java/util/Random",
    "java/util/logging/ConsoleHandler",
    "java/util/logging/StreamHandler",
];

/// Whether a constructor of the JDK class `r` names, given only operands that hold no
/// reference ([`Runtime::holds_no_reference`]), runs no program code and so changes
/// nothing a program can reach (#720). Measured on JDK 25: every public and protected
/// constructor of [`MEASURED_PACKAGES`] ran under a subclass that records each
/// overridable method it calls (a final class ran as it is). Throwables have a model of
/// their own and never get here. `receiver` is the object under construction: when its
/// class is a jar's, this is a `super(..)` call. One with parameters may call back into the
/// subclass on a path its operands choose, so only `super()` is isolated then, unless
/// [`CONSTRUCTORS_CALLING_BACK`] lists it.
fn jdk_constructor_is_isolated(r: &MethodRef, receiver: &Value) -> bool {
    r.name == "<init>"
        && r.owner
            .rsplit_once('/')
            .is_some_and(|(package, _)| MEASURED_PACKAGES.contains(&package))
        && !CONSTRUCTORS_REACHING_OUT.contains(&r.owner.as_str())
        && (jar_object::object_class(receiver) == Some(r.owner.as_str())
            || r.descriptor == "()V" && !CONSTRUCTORS_CALLING_BACK.contains(&r.owner.as_str()))
}

/// Whether objects of the JDK class `class` compare and hash as `Object` does. `Record`
/// and `Object` pass as well: what runs then is the subclass's.
fn compares_by_identity(class: &str) -> bool {
    matches!(class, "java/lang/Object" | "java/lang/Record")
        || [Member::Equals, Member::HashCode]
            .into_iter()
            .all(|member| overrides(class, member) == Some(false))
}

/// The operands a constructor of [`STORING_CONSTRUCTORS`] takes without looking into them.
enum Accepts {
    /// Every value, `null` included.
    Anything,
    /// Plain `String`s: it rejects `null`, and calls `toString` on any other
    /// `CharSequence`.
    PlainText,
}

/// Other constructors that only store their operands and call no method a subclass can
/// override. Measured like [`MEASURED_PACKAGES`], on JDK 25 with the libraries of the
/// 26.3 server.
///
/// Reading what the object stored is counted. Comparing and hashing two objects is not
/// always, so every class here has the `equals` and `hashCode` of `Object`
/// ([`compares_by_identity`]). `Integer(int)`, `Vec2`, `Date(long)` and `ZipEntry` are
/// absent for that reason: two equal ones could answer `false`, or a hash set iterate in
/// the wrong order, without counting. `EventObject` is absent because a later call on the
/// event reaches its source, which has to be recorded ([`STORING_CALLS`]).
const STORING_CONSTRUCTORS: &[(&str, &str, Accepts)] = &[
    ("com/google/gson/TypeAdapter", "()V", Accepts::Anything),
    (
        "com/mojang/serialization/MapCodec",
        "()V",
        Accepts::Anything,
    ),
    (
        "com/mojang/serialization/codecs/RecordCodecBuilder$Instance",
        "()V",
        Accepts::Anything,
    ),
    (
        "java/util/StringJoiner",
        "(Ljava/lang/CharSequence;)V",
        Accepts::PlainText,
    ),
    (
        "java/util/StringJoiner",
        "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;Ljava/lang/CharSequence;)V",
        Accepts::PlainText,
    ),
    (
        "net/minecraft/core/RegistrySetBuilder",
        "()V",
        Accepts::Anything,
    ),
    (
        "net/minecraft/world/effect/MobEffect",
        "(Lnet/minecraft/world/effect/MobEffectCategory;I)V",
        Accepts::Anything,
    ),
    (
        "net/minecraft/world/level/saveddata/SavedData",
        "()V",
        Accepts::Anything,
    ),
    (
        "org/apache/logging/log4j/message/AbstractMessageFactory",
        "()V",
        Accepts::Anything,
    ),
    (
        "org/apache/logging/log4j/message/FormattedMessageFactory",
        "()V",
        Accepts::Anything,
    ),
    (
        "org/apache/logging/log4j/message/ParameterizedMessageFactory",
        "()V",
        Accepts::Anything,
    ),
];

/// Whether a constructor no model answered is exact as a no-op, so it is not counted:
/// a measured JDK constructor without parameters (none of them throws) of a class whose
/// objects compare by identity, or one of [`STORING_CONSTRUCTORS`] given operands it accepts. What the object then does is a
/// call of its own. Any other constructor may reject its operands or do I/O, and is
/// counted.
pub(crate) fn constructor_is_no_op(r: &MethodRef, receiver: &Value, args: &[Value]) -> bool {
    if r.descriptor == "()V"
        && compares_by_identity(&r.owner)
        && jdk_constructor_is_isolated(r, receiver)
    {
        return true;
    }
    STORING_CONSTRUCTORS
        .iter()
        .find(|(owner, descriptor, _)| r.owner == *owner && r.descriptor == *descriptor)
        .is_some_and(|(_, _, accepts)| match accepts {
            Accepts::Anything => true,
            Accepts::PlainText => args.iter().all(spells_plain_string),
        })
}

/// Whether a reference is a `String` by its text alone: no object, builder or view marker.
fn spells_plain_string(value: &Value) -> bool {
    !jar_object::is_object(value)
        && expect_ref(value).is_some_and(|text| {
            value_class::string_shape(text) == value_class::Shape::String
                && matches!(
                    class_of_text(text).as_deref(),
                    None | Some("java/lang/String")
                )
        })
}

impl<H: Host> Runtime<'_, H> {
    /// An operand that carries no reference to anything mutable or callable:
    /// a primitive, a box, `null`, or a plain `String` that is not a live
    /// stream, builder, collection or view marker.
    pub(crate) fn pure_jdk_operand(&self, value: &Value) -> bool {
        !jar_object::is_object(value)
            && match value {
                Value::Void
                | Value::Int(_)
                | Value::Long(_)
                | Value::Float(_)
                | Value::Boxed(_)
                | Value::Ref(None) => true,
                Value::Ref(Some(text)) => {
                    !self.is_live_stream(text)
                        && !self.string_builders.contains_key(text)
                        && !self.host.holds_collection(value)
                        && !self.host.is_unmodifiable_collection(text)
                        && self.host.view_copy_source(text).is_none()
                        && self.host.reversed_view_source(text).is_none()
                        && self.host.sub_list_link(text).is_none()
                        && spells_plain_string(value)
                }
                Value::Host(_) => false,
            }
    }

    /// [`Self::pure_jdk_operand`], or an array of primitives. The measured
    /// constructors read such an array and never write it.
    fn holds_no_reference(&self, value: &Value) -> bool {
        self.pure_jdk_operand(value)
            || value_class::array_component(value).is_some_and(|component| {
                matches!(
                    component.as_str(),
                    "boolean" | "byte" | "char" | "short" | "int" | "long" | "float" | "double"
                )
            })
    }

    /// Whether a counted call is a member on the shared allow-list above, and
    /// what it can do. `None` means the call stays fully opaque.
    pub(crate) fn pure_jdk_call(
        &self,
        r: &MethodRef,
        receiver: Option<&Value>,
        args: &[Value],
    ) -> Option<PureJdkCall> {
        // A class the jar (or a linked jar) defines under a JDK name is not
        // the JDK's class.
        if self.has_class(&r.owner) || self.linked.contains_key(&r.owner) {
            return None;
        }
        if is_pure_value_class(&r.owner)
            && receiver.is_none_or(|value| self.pure_jdk_operand(value))
            && args.iter().all(|value| self.pure_jdk_operand(value))
        {
            return Some(PureJdkCall::ReachesNothing);
        }
        if receiver.is_some_and(|object| jdk_constructor_is_isolated(r, object))
            && args.iter().all(|value| self.holds_no_reference(value))
        {
            return Some(PureJdkCall::ReachesNothing);
        }
        let (Some(object), [stored]) = (receiver, args) else {
            return None;
        };
        let call = STORING_CALLS.iter().find(|call| {
            r.owner == call.owner
                && r.name == call.name
                && r.descriptor == call.descriptor
                && (!call.exact_receiver || jar_object::object_class(object) == Some(call.owner))
        })?;
        let field = MethodRef {
            owner: call.owner.into(),
            name: call.field.into(),
            descriptor: call.field_descriptor.into(),
        };
        instance_field_key(object, &field).map(|key| PureJdkCall::StoresField {
            key,
            value: stored.clone(),
        })
    }
}
