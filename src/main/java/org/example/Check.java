package org.example;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.function.LongUnaryOperator;
import java.util.stream.LongStream;

/** Prints exactly what `hashpoc check` prints, so the two outputs can be compared with diff. */
public final class Check {
    public static void main(String[] args) throws IOException {
        long[] ids = loadIds(args[0], Integer.parseInt(args[1]));
        int groups = Integer.parseInt(args[2]);
        check("gxhash", ids, groups, Int64Hashes::gx);
        check("murmur3", ids, groups, Int64Hashes::murmur);
        check("md5", ids, groups, Int64Hashes::md5);

        long[] batch = new long[ids.length];
        GxHash.hashBatch(ids, batch);
        for (int i = 0; i < ids.length; i++) {
            if (batch[i] != GxHash.hash(ids[i])) throw new AssertionError("batch differs for " + ids[i]);
        }
    }

    /** A number means that many simulated AUTO_RANDOM IDs; anything else is a file with one int64 per line. */
    static long[] loadIds(String source, int shardBits) throws IOException {
        if (source.matches("\\d+")) {
            return LongStream.range(0, Long.parseLong(source)).map(n -> AutoRandom.id(n, shardBits)).toArray();
        }
        try (var lines = Files.lines(Path.of(source))) {
            return lines.mapToLong(l -> Long.parseLong(l.trim())).toArray();
        }
    }

    static void check(String name, long[] ids, int groups, LongUnaryOperator f) {
        for (long id : new long[] {0, 1, -1, 42, Long.MAX_VALUE, Long.MIN_VALUE}) {
            System.out.printf("%s hash(%d) = %016x%n", name, id, f.applyAsLong(id));
        }
        long[] counts = new long[groups];
        long sum = 0;
        for (int i = 0; i < ids.length; i++) {
            long h = f.applyAsLong(ids[i]);
            sum += h * (2L * i + 1);
            // Plain % would give a negative group for half of all hashes.
            counts[(int) Long.remainderUnsigned(h, groups)]++;
        }
        System.out.printf("%s ids=%d checksum=%016x%n", name, ids.length, sum);
        System.out.printf("%s groups=%d smallest=%d largest=%d%n", name, groups,
            Arrays.stream(counts).min().getAsLong(), Arrays.stream(counts).max().getAsLong());
    }
}
