package com.google.common.collect;

public class Maps {
    public static <K, V> java.util.concurrent.ConcurrentMap<K, V> newConcurrentMap() {
        return new java.util.concurrent.ConcurrentHashMap<>();
    }
}
