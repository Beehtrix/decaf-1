package it.unimi.dsi.fastutil.objects;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class Object2ObjectArrayMap<K, V> extends java.util.HashMap<K, V> {
    public Object2ObjectArrayMap() {
    }

    public Object2ObjectArrayMap(java.util.Map<? extends K, ? extends V> source) {
    }

    public Object2ObjectArrayMap(K[] keys, V[] values, int size) {
    }
}
