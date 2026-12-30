package it.unimi.dsi.fastutil;

/** A compile-time stand-in for the fastutil interface; it is not packed into the jar. */
public interface Hash {
    interface Strategy<K> {
        int hashCode(K key);

        boolean equals(K a, K b);
    }
}
