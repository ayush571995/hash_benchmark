# Hash benchmark: GxHash, Murmur3 and MD5 on int64 IDs

Hashes int64 IDs in Rust and Java and reports speed, collisions and how evenly the IDs split into groups. The IDs are shaped like the ones TiDB generates for a `BIGINT AUTO_RANDOM` column.

## Which one to use

**Murmur3 is the simplest choice if both Rust and Java need the same hash.** Both have ordinary libraries for it, and its latency was 5 times lower than MD5 in Java and 10 times lower in Rust.

**GxHash is the fastest**, but Java has to call it through a native Rust library, and it needs a CPU with AES instructions. In Java, hash IDs in batches to get most of its speed.

**MD5 has no advantage here.** It was the slowest and had no fewer collisions.

None of these is suitable for passwords or security.

## Results

10 million simulated `AUTO_RANDOM(5)` IDs. Intel Core i5-14600K, WSL2, Java 17, Rust 1.96, one thread, 20 December 2026.

### Latency (ns per hash)

Time to hash one int64 ID on its own. Lower is better.

| Hash | Rust | Java |
|---|---:|---:|
| GxHash | **3.84 ns** | **6.00 ns** |
| Murmur3 | **7.48 ns** | **14.88 ns** |
| MD5 | **75.79 ns** | **75.86 ns** |

Each hash is the input of the next, so the CPU has to finish one before it starts another. These are averages; a single hash is too short to time separately.

### Bulk speed

Average time per ID when hashing many IDs in a loop, where the CPU can overlap the work.

| Hash | Rust, ns per ID | Rust, million IDs per second | Java, ns per ID | Java, million IDs per second |
|---|---:|---:|---:|---:|
| GxHash | 0.43 | 2,299 | 5.77 | 173 |
| GxHash, batches of 1,024 | not needed | not needed | 0.69 | 1,439 |
| Murmur3 | 1.38 | 726 | 14.64 | 68 |
| MD5 | 76.53 | 13 | 72.26 | 14 |

### Collisions

| Hash | 32-bit: expected | 32-bit: actual | 64-bit: actual |
|---|---:|---:|---:|
| GxHash | 11,633 | 11,790 | 0 |
| Murmur3 | 11,633 | 11,735 | 0 |
| MD5 | 11,633 | 11,784 | 0 |

All three behave like a random hash. What matters is how many bits you keep:

| IDs | Chance of any collision, 32-bit | 64-bit | 128-bit |
|---:|---:|---:|---:|
| 10 thousand | 1.16% | 2.7e-10% | 1.5e-29% |
| 10 million | 100% | 0.00027% | 1.5e-23% |
| 500 million | 100% | 0.68% | 3.7e-20% |
| 1 billion | 100% | 2.67% | 1.5e-19% |
| 10 billion | 100% | 93.35% | 1.5e-17% |

Collisions matter if the hash replaces the ID as a key. They do not matter for putting members into experiment groups, where many IDs share a group by design. An `AUTO_RANDOM` ID is already unique, so keep the ID itself when you need a unique key.

### Group split

10 million IDs into 100 groups. A perfect split is 100,000 each.

| Hash | Smallest group | Largest group |
|---|---:|---:|
| GxHash | 99,307 | 100,783 |
| Murmur3 | 99,558 | 100,975 |
| MD5 | 99,136 | 100,774 |

The full output is in [`results/report.txt`](results/report.txt).

## Run it

Needs Rust, Java 17, Python 3 and Linux. Takes about 3 minutes.

```bash
./run.sh
./run.sh --ids 50000000 --shard-bits 5 --groups 20
./run.sh --file ids.txt --groups 100
```

| Option | Meaning | Default |
|---|---|---|
| `--ids` | How many `AUTO_RANDOM` IDs to simulate | 10000000 |
| `--shard-bits` | The N in `AUTO_RANDOM(N)`, 1 to 15 | 5 |
| `--file` | Your own int64 IDs, one per line. Repeats are removed | none |
| `--groups` | How many groups to split the IDs into | 100 |

The options change the collision and group tests. The speed test always uses the same 1,024 simulated IDs.

To test real IDs from TiDB:

```bash
mysql -N -h HOST -P 4000 -u USER -p -e "SELECT id FROM db.table" > ids.txt
./run.sh --file ids.txt
```

## How it works

- **Input:** each ID is hashed as 8 little-endian bytes. The seed is 42; MD5 has no seed.
- **Output:** 64 bits. Murmur3 is the first half of the x64 128-bit version, and MD5 is the first 8 bytes of the digest.
- **`AUTO_RANDOM` IDs:** 1 sign bit, then 5 shard bits that are random per transaction, then a 58-bit counter. The simulation uses 1,000 rows per transaction.
- **Rust and Java agreement:** `run.sh` compares every hash through a checksum and stops if they differ.
- **GxHash in Java:** Java calls the Rust library through JNI. There was no Java version on Maven Central when this was written.

To give each experiment a different split, use a different seed per experiment. With MD5, add the experiment ID to the input instead.

GxHash promises the same output only within a major version, so pin the version if you store the hashes.

## Files

| Path | Contents |
|---|---|
| `rust/src/lib.rs` | Rust hashes and the functions Java calls |
| `rust/src/main.rs` | Rust speed, comparison and collision tests |
| `src/main/java/org/example/` | Java hashes and comparison |
| `src/jmh/java/org/example/Int64HashBenchmark.java` | Java speed test |
| `src/jmh/java/org/example/HashBenchmark.java` | The earlier Java test on 1 KB and 1 MB inputs |
