package org.example;

import com.google.common.hash.Hashing;
import org.openjdk.jmh.annotations.*;

import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Random;
import java.util.concurrent.TimeUnit;

@State(Scope.Thread)
@BenchmarkMode(Mode.Throughput)
@OutputTimeUnit(TimeUnit.SECONDS)
public class HashBenchmark {

    @Param({ "1024", "1048576" }) // 1KB, 1MB
    int size;

    private byte[] data;
    private MessageDigest md5;

    @Setup
    public void setup() throws NoSuchAlgorithmException {
        data = new byte[size];
        new Random().nextBytes(data);
        md5 = MessageDigest.getInstance("MD5");
    }

    @Benchmark
    public byte[] murmur3_128() {
        return Hashing.murmur3_128().hashBytes(data).asBytes();
    }

    @Benchmark
    public byte[] md5() {
        return md5.digest(data);
    }
}
