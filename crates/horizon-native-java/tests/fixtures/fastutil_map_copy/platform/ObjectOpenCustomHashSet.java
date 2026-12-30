package it.unimi.dsi.fastutil.objects;

import it.unimi.dsi.fastutil.Hash;

/** A compile-time stand-in for the fastutil class; it is not packed into the jar. */
public class ObjectOpenCustomHashSet<K> extends java.util.HashSet<K> {
    public ObjectOpenCustomHashSet(Hash.Strategy<? super K> strategy) {
    }
}
