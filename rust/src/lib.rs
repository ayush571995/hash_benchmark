//! Three ways to turn an int64 ID into a 64-bit hash, plus the JNI functions Java uses for GxHash.
//! Every hash reads the ID as 8 little-endian bytes, so Rust and Java agree.
use jni::objects::{JClass, JLongArray};
use jni::sys::jlong;
use jni::JNIEnv;
use md5::{Digest, Md5};

pub const SEED: u32 = 42;

#[inline]
pub fn gx(id: i64) -> u64 {
    gxhash::gxhash64(&id.to_le_bytes(), SEED as i64)
}

/// First half of MurmurHash3 x64 128-bit.
#[inline]
pub fn murmur(id: i64) -> u64 {
    murmur3::murmur3_x64_128_of_slice(&id.to_le_bytes(), SEED) as u64
}

/// First 8 bytes of the MD5 digest. MD5 has no seed.
#[inline]
pub fn md5(id: i64) -> u64 {
    u64::from_le_bytes(Md5::digest(id.to_le_bytes())[..8].try_into().unwrap())
}

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

pub const ROWS_PER_TXN: u64 = 1000;

/// The n-th ID of a simulated TiDB `BIGINT AUTO_RANDOM(shard_bits)` column:
/// 1 sign bit (0), then shard_bits that are random per transaction, then a counter.
pub fn auto_random(n: u64, shard_bits: u32) -> i64 {
    let shard = mix(n / ROWS_PER_TXN) & ((1 << shard_bits) - 1);
    ((shard << (63 - shard_bits)) | (n + 1)) as i64
}

/// Java: `static native long hash(long id)`
#[no_mangle]
pub extern "system" fn Java_org_example_GxHash_hash(_env: JNIEnv, _c: JClass, id: jlong) -> jlong {
    gx(id) as jlong
}

/// Java: `static native void hashBatch0(long[] ids, long[] out)`. The Java wrapper checks the lengths.
#[no_mangle]
pub extern "system" fn Java_org_example_GxHash_hashBatch0(env: JNIEnv, _c: JClass, ids: JLongArray, out: JLongArray) {
    let n = env.get_array_length(&ids).unwrap() as usize;
    let mut buf = [0i64; 512];
    for start in (0..n).step_by(buf.len()) {
        let part = &mut buf[..(n - start).min(512)];
        env.get_long_array_region(&ids, start as i32, part).unwrap();
        for x in part.iter_mut() {
            *x = gx(*x) as i64;
        }
        env.set_long_array_region(&out, start as i32, part).unwrap();
    }
}
