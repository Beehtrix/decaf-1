# Buffers and coders an opaque call can change

`demo.Probe` hands `ByteBuffer`s, `CharBuffer`s, `CharsetEncoder`s and `CharsetDecoder`s to
`lib.Mover`, which moves or reconfigures them. The fixture jar has no `lib.Mover`, so each call to
it is opaque. `java25.txt` is raw output of JDK 25 with both classes. From this directory:

```sh
javac --release 21 -d /tmp/coder_opaque_calls demo/Probe.java lib/Mover.java
java -cp /tmp/coder_opaque_calls demo.Probe $(grep -oP 'public static String \K\w+(?=\(\))' demo/Probe.java) > java25.txt
```
