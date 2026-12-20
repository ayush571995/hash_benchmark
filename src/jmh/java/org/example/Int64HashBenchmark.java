package org.example;

import java.util.concurrent.TimeUnit;
import org.openjdk.jmh.annotations.*;
import org.openjdk.jmh.infra.Blackhole;

/** Same IDs as `hashpoc bench`; reports ns per hash. */
@State(Scope.Thread)
@BenchmarkMode(Mode.AverageTime)
@OutputTimeUnit(TimeUnit.NANOSECONDS)
@OperationsPerInvocation(Int64HashBenchmark.IDS)
public class Int64HashBenchmark {
    static final int IDS = 1024;

    long[] ids = new long[IDS];
    long[] out = new long[IDS];

    @Setup
    public void setup() {
        for (int i = 0; i < IDS; i++) ids[i] = AutoRandom.id(i * 1000L, 5);
    }

    @Benchmark
    public void gxhash(Blackhole b) {
        for (long id : ids) b.consume(Int64Hashes.gx(id));
    }

    @Benchmark
    public long[] gxhashBatch() {
        GxHash.hashBatch(ids, out);
        return out;
    }

    @Benchmark
    public void murmur3(Blackhole b) {
        for (long id : ids) b.consume(Int64Hashes.murmur(id));
    }

    @Benchmark
    public void md5(Blackhole b) {
        for (long id : ids) b.consume(Int64Hashes.md5(id));
    }

    // Latency: each hash is the input of the next, so the CPU cannot overlap them.

    @Benchmark
    public long gxhashLatency() {
        long x = ids[0];
        for (int i = 0; i < IDS; i++) x = Int64Hashes.gx(x);
        return x;
    }

    @Benchmark
    public long murmur3Latency() {
        long x = ids[0];
        for (int i = 0; i < IDS; i++) x = Int64Hashes.murmur(x);
        return x;
    }

    @Benchmark
    public long md5Latency() {
        long x = ids[0];
        for (int i = 0; i < IDS; i++) x = Int64Hashes.md5(x);
        return x;
    }
}
