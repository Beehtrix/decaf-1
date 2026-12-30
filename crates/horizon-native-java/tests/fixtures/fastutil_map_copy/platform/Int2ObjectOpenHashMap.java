package it.unimi.dsi.fastutil.ints;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class Int2ObjectOpenHashMap<V> extends java.util.HashMap<Integer, V> {
    public Int2ObjectOpenHashMap() {
    }

    public Int2ObjectOpenHashMap(java.util.Map<? extends Integer, ? extends V> source) {
    }

    public V get(int key) {
        throw new UnsupportedOperationException();
    }
}
