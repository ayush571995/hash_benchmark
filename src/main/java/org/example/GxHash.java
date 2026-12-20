package org.example;

/** GxHash from the Rust library in rust/. Needs -Djava.library.path to contain libhashpoc.so. */
public final class GxHash {
    static {
        System.loadLibrary("hashpoc");
    }

    private GxHash() {}

    public static native long hash(long id);

    /** Hashes every ID with one native call, which avoids paying the JNI cost per ID. */
    public static void hashBatch(long[] ids, long[] out) {
        if (ids.length != out.length) {
            throw new IllegalArgumentException("ids and out must have the same length");
        }
        hashBatch0(ids, out);
    }

    private static native void hashBatch0(long[] ids, long[] out);
}
