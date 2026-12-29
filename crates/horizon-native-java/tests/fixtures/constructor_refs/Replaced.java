package demo;

import com.mojang.datafixers.util.Pair;
import java.util.Optional;
import java.util.function.BiFunction;
import net.minecraft.resources.Identifier;
import net.minecraft.sounds.SoundEvent;

/** Constructors whose call puts another value in the place of the object {@code new} made. */
public class Replaced {
    static Pair<String, String> newPair() {
        return new Pair<>("a", "b");
    }

    static Pair<String, String> refPair() {
        BiFunction<String, String, Pair<String, String>> make = Pair::new;
        return make.apply("a", "b");
    }

    static SoundEvent newSound() {
        return new SoundEvent(Identifier.fromNamespaceAndPath("demo", "ping"), Optional.empty());
    }

    static SoundEvent refSound() {
        BiFunction<Identifier, Optional<Float>, SoundEvent> make = SoundEvent::new;
        return make.apply(Identifier.fromNamespaceAndPath("demo", "ping"), Optional.empty());
    }

    public static Object pairNew() {
        return newPair();
    }

    public static Object pairRef() {
        return refPair();
    }

    public static Object pairNewFirst() {
        return newPair().getFirst();
    }

    public static Object pairRefFirst() {
        return refPair().getFirst();
    }

    public static Object pairNewSecond() {
        return newPair().getSecond();
    }

    public static Object pairRefSecond() {
        return refPair().getSecond();
    }

    public static Object soundNew() {
        return newSound();
    }

    public static Object soundRef() {
        return refSound();
    }

    public static Object soundNewLocation() {
        return String.valueOf(newSound().location());
    }

    public static Object soundRefLocation() {
        return String.valueOf(refSound().location());
    }

    public static Object soundNewRange() {
        return String.valueOf(newSound().fixedRange());
    }

    public static Object soundRefRange() {
        return String.valueOf(refSound().fixedRange());
    }
}
