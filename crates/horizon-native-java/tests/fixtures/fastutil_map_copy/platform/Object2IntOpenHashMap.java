package it.unimi.dsi.fastutil.objects;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class Object2IntOpenHashMap<K> extends java.util.HashMap<K, Integer> {
    public Object2IntOpenHashMap() {
    }

    public Object2IntOpenHashMap(java.util.Map<? extends K, ? extends Integer> source) {
    }

    public int getInt(Object key) {
        throw new UnsupportedOperationException();
    }
}
