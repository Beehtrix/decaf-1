package lib;

import java.nio.Buffer;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharsetDecoder;
import java.nio.charset.CharsetEncoder;
import java.nio.charset.CodingErrorAction;

// Left out of the jar decaf runs: every call to it is opaque.
public final class Mover {
    private static Buffer kept;

    public static void nothing() {}

    public static void skip(Buffer buffer) {
        buffer.position(buffer.position() + 1);
    }

    public static void shorten(Buffer buffer) {
        buffer.limit(buffer.limit() - 1);
    }

    public static void skipHeld(Object holder) {
        skip((Buffer) ((Object[]) holder)[((Object[]) holder).length - 1]);
    }

    public static void skipIn(demo.Probe.Holder holder) {
        skip(holder.buffer);
    }

    public static void skipStatic() {
        skip(demo.Probe.shared);
    }

    public static void keep(Buffer buffer) {
        kept = buffer;
    }

    public static void skipKept() {
        skip(kept);
    }

    public static void replace(CharsetEncoder encoder) {
        encoder.onUnmappableCharacter(CodingErrorAction.REPLACE).replaceWith(new byte[] {'!'});
    }

    public static void replace(CharsetDecoder decoder) {
        decoder.onMalformedInput(CodingErrorAction.REPLACE).replaceWith("!");
    }

    public static void encode(CharsetEncoder encoder) {
        try {
            encoder.encode(CharBuffer.wrap("\u00E9"));
        } catch (java.nio.charset.CharacterCodingException expected) {
            // Leaves the encoder in CODING_END.
        }
    }
}
