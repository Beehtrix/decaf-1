package it.unimi.dsi.fastutil.objects;

import it.unimi.dsi.fastutil.Hash;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class Object2ObjectOpenCustomHashMap<K, V> extends java.util.HashMap<K, V> {
    public Object2ObjectOpenCustomHashMap(Hash.Strategy<? super K> strategy) {
    }

    public Object2ObjectOpenCustomHashMap(java.util.Map<? extends K, ? extends V> source, Hash.Strategy<? super K> strategy) {
    }

    public Object2ObjectOpenCustomHashMap(K[] keys, V[] values, Hash.Strategy<? super K> strategy) {
    }
}
