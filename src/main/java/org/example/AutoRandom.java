package org.example;

/** Simulated TiDB BIGINT AUTO_RANDOM IDs. Must match auto_random in rust/src/lib.rs. */
public final class AutoRandom {
    static final long ROWS_PER_TXN = 1000;

    private AutoRandom() {}

    /** 1 sign bit (0), then shardBits that are random per transaction, then a counter. */
    public static long id(long n, int shardBits) {
        long shard = mix(n / ROWS_PER_TXN) & ((1L << shardBits) - 1);
        return (shard << (63 - shardBits)) | (n + 1);
    }

    private static long mix(long z) {
        z += 0x9E3779B97F4A7C15L;
        z = (z ^ (z >>> 30)) * 0xBF58476D1CE4E5B9L;
        z = (z ^ (z >>> 27)) * 0x94D049BB133111EBL;
        return z ^ (z >>> 31);
    }
}
