package org.example;

import com.google.common.hash.HashFunction;
import com.google.common.hash.Hashing;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;

/** The same three int64 hashes as rust/src/lib.rs. */
public final class Int64Hashes {
    private static final HashFunction MURMUR = Hashing.murmur3_128(42);

    // MessageDigest is not thread-safe, and creating one per call is slow.
    private static final ThreadLocal<MessageDigest> MD5 = ThreadLocal.withInitial(() -> {
        try {
            return MessageDigest.getInstance("MD5");
        } catch (NoSuchAlgorithmException e) {
            throw new IllegalStateException(e);
        }
    });

    private Int64Hashes() {}

    public static long gx(long id) {
        return GxHash.hash(id);
    }

    public static long murmur(long id) {
        return MURMUR.hashLong(id).asLong();
    }

    public static long md5(long id) {
        byte[] in = ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN).putLong(id).array();
        return ByteBuffer.wrap(MD5.get().digest(in)).order(ByteOrder.LITTLE_ENDIAN).getLong();
    }
}
