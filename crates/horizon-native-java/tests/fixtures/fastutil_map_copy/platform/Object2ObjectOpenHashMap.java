package it.unimi.dsi.fastutil.objects;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class Object2ObjectOpenHashMap<K, V> extends java.util.HashMap<K, V> implements Object2ObjectMap<K, V> {
    public Object2ObjectOpenHashMap(Object2ObjectMap<K, V> source) {
    }

    public Object2ObjectOpenHashMap() {
    }

    public Object2ObjectOpenHashMap(java.util.Map<? extends K, ? extends V> source) {
    }

    public Object2ObjectOpenHashMap(java.util.Map<? extends K, ? extends V> source, float load) {
    }

    public Object2ObjectOpenHashMap(K[] keys, V[] values) {
    }
}
