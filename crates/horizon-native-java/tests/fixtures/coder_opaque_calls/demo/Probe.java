package demo;

import java.lang.reflect.InvocationTargetException;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharsetDecoder;
import java.nio.charset.CharsetEncoder;
import java.nio.charset.StandardCharsets;
import lib.Mover;

public final class Probe {
    public static ByteBuffer shared;

    public static final class Holder {
        public ByteBuffer buffer = bytes();
    }

    private static ByteBuffer bytes() {
        return ByteBuffer.wrap(new byte[] {'a', 'b', 'c'});
    }

    private static String decode(ByteBuffer buffer) throws Exception {
        return StandardCharsets.UTF_8.newDecoder().decode(buffer).toString();
    }

    private static CharsetEncoder ascii() {
        return StandardCharsets.US_ASCII.newEncoder();
    }

    public static String position() {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        return "" + buffer.position();
    }

    public static String remaining() {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        return "" + buffer.remaining();
    }

    public static String hasRemaining() {
        ByteBuffer buffer = ByteBuffer.wrap(new byte[1]);
        Mover.skip(buffer);
        return "" + buffer.hasRemaining();
    }

    public static String limit() {
        ByteBuffer buffer = bytes();
        Mover.shorten(buffer);
        return "" + buffer.limit();
    }

    public static String text() {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        return buffer.toString();
    }

    public static String decoded() throws Exception {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        return decode(buffer);
    }

    public static String copied() {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        byte[] to = new byte[2];
        buffer.get(to);
        return to[0] + "," + to[1];
    }

    public static String chars() {
        CharBuffer buffer = CharBuffer.wrap("abc");
        Mover.skip(buffer);
        return buffer.toString();
    }

    public static String charsLength() {
        CharBuffer buffer = CharBuffer.wrap(new char[] {'a', 'b'});
        Mover.skip(buffer);
        return "" + buffer.length();
    }

    public static String charsEncoded() throws Exception {
        CharBuffer buffer = CharBuffer.wrap("abc");
        Mover.skip(buffer);
        return "" + StandardCharsets.UTF_8.newEncoder().encode(buffer).remaining();
    }

    public static String charsEncodable() {
        CharBuffer buffer = CharBuffer.wrap("\u00E9a");
        Mover.skip(buffer);
        return "" + ascii().canEncode(buffer);
    }

    public static String inArray() {
        ByteBuffer buffer = bytes();
        Mover.skipHeld(new Object[] {"x", buffer});
        return "" + buffer.position();
    }

    public static String inWideArray() {
        ByteBuffer buffer = bytes();
        Object[] wide = new Object[5000];
        for (int i = 0; i < wide.length; i++) {
            wide[i] = new Object();
        }
        wide[wide.length - 1] = buffer;
        Mover.skipHeld(wide);
        return "" + buffer.position();
    }

    public static String inField() {
        Holder holder = new Holder();
        Mover.skipIn(holder);
        return "" + holder.buffer.position();
    }

    public static String inStatic() {
        shared = bytes();
        Mover.skipStatic();
        return "" + shared.position();
    }

    public static String inStaticAgain() {
        shared = bytes();
        Mover.skipStatic();
        shared = bytes();
        Mover.skipStatic();
        return "" + shared.position();
    }

    public static String kept() {
        ByteBuffer buffer = bytes();
        Mover.keep(buffer);
        Mover.skipKept();
        return "" + buffer.position();
    }

    public static String flipped() {
        ByteBuffer buffer = bytes();
        buffer.flip();
        return "" + buffer.limit();
    }

    public static String put() {
        ByteBuffer buffer = bytes();
        buffer.put((byte) 'x');
        return "" + buffer.position();
    }

    public static String encoderAction() {
        CharsetEncoder encoder = ascii();
        Mover.replace(encoder);
        return "" + encoder.unmappableCharacterAction();
    }

    public static String encoderReplacement() {
        CharsetEncoder encoder = ascii();
        Mover.replace(encoder);
        return "" + encoder.replacement()[0];
    }

    public static String encoderEncodes() throws Exception {
        CharsetEncoder encoder = ascii();
        Mover.replace(encoder);
        return "" + encoder.encode(CharBuffer.wrap("\u00E9")).remaining();
    }

    public static String encoderState() {
        CharsetEncoder encoder = ascii();
        Mover.encode(encoder);
        try {
            return "" + encoder.canEncode("a");
        } catch (IllegalStateException e) {
            return e.getMessage();
        }
    }

    public static String decoderReplacement() {
        CharsetDecoder decoder = StandardCharsets.UTF_8.newDecoder();
        Mover.replace(decoder);
        return decoder.replacement();
    }

    public static String decoderDecodes() throws Exception {
        CharsetDecoder decoder = StandardCharsets.UTF_8.newDecoder();
        Mover.replace(decoder);
        return decoder.decode(ByteBuffer.wrap(new byte[] {(byte) 0xFF})).toString();
    }

    // What such a call cannot change stays answered.
    public static String fixedOfBuffer() {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        return buffer.capacity() + "," + buffer.isDirect() + "," + buffer.hasArray() + ","
                + buffer.isReadOnly() + "," + buffer.arrayOffset() + "," + buffer.array().length;
    }

    public static String fixedOfChars() {
        CharBuffer buffer = CharBuffer.wrap("abc");
        Mover.skip(buffer);
        return buffer.capacity() + "," + buffer.hasArray() + "," + buffer.isReadOnly();
    }

    public static String fixedOfEncoder() {
        CharsetEncoder encoder = ascii();
        Mover.encode(encoder);
        return encoder.charset().name() + "," + encoder.maxBytesPerChar() + ","
                + encoder.averageBytesPerChar() + "," + encoder.canEncode('\u00E9') + ","
                + encoder.canEncode('e') + "," + encoder.isLegalReplacement(new byte[] {'!'});
    }

    public static String fixedOfDecoder() {
        CharsetDecoder decoder = StandardCharsets.UTF_8.newDecoder();
        Mover.replace(decoder);
        return decoder.charset().name() + "," + decoder.maxCharsPerByte() + ","
                + decoder.averageCharsPerByte();
    }

    public static String unreached() throws Exception {
        ByteBuffer buffer = bytes();
        CharsetEncoder encoder = ascii();
        Mover.nothing();
        return buffer.position() + "," + decode(buffer) + "," + buffer.position() + ","
                + encoder.canEncode("a") + "," + encoder.unmappableCharacterAction();
    }

    public static String madeAfter() throws Exception {
        ByteBuffer buffer = bytes();
        Mover.skip(buffer);
        ByteBuffer made = bytes();
        return made.position() + "," + decode(made) + "," + made.remaining();
    }

    // Writes `java25.txt`: one `row=answer` line per name in the arguments.
    public static void main(String[] rows) throws Exception {
        for (String row : rows) {
            Object answer;
            try {
                answer = Probe.class.getMethod(row).invoke(null);
            } catch (InvocationTargetException e) {
                answer = e.getCause();
            }
            System.out.println(row + "=" + answer);
        }
    }
}
