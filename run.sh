#!/usr/bin/env bash
# Hashes int64 IDs with GxHash, Murmur3 and MD5 in Rust and Java: checks that both agree,
# then reports group split, collisions and speed.
set -euo pipefail
usage() {
  echo "usage: ./run.sh [--ids 10000000 | --file ids.txt] [--shard-bits 5] [--groups 100]"
  echo "  --ids         how many TiDB AUTO_RANDOM IDs to simulate"
  echo "  --file        use your own int64 IDs, one per line (duplicates are removed)"
  echo "  --shard-bits  the N in AUTO_RANDOM(N); ignored with --file"
  echo "  --groups      how many groups to split the IDs into"
}
IDS=10000000 FILE= BITS=5 NGROUPS=100
while [ $# -gt 0 ]; do
  [ $# -ge 2 ] || { usage; exit 2; }
  case $1 in
    --ids) IDS=$2 ;;
    --file) FILE=$(realpath "$2") ;;
    --shard-bits) BITS=$2 ;;
    --groups) NGROUPS=$2 ;;
    *) usage; exit 2 ;;
  esac
  shift 2
done
cd "$(dirname "$0")"
mkdir -p results
# A repeated ID would look like a collision, so remove repeats.
if [ -n "$FILE" ]; then sort -nu "$FILE" > results/keys.txt; IDS=results/keys.txt; fi
(cd rust && cargo build --release --quiet)
RUST=rust/target/release/hashpoc

{
  echo "== Do Rust and Java give the same hashes?"
  $RUST check "$IDS" "$BITS" "$NGROUPS" > results/check-rust.txt
  ./gradlew -q checkHashes --args="$IDS $BITS $NGROUPS" > results/check-java.txt
  diff results/check-rust.txt results/check-java.txt
  echo "Yes, all identical."
  echo
  echo "== Group split"
  grep groups= results/check-rust.txt
  echo
  echo "== Collisions"
  $RUST collisions "$IDS" "$BITS"
  echo
  echo "== Speed, one thread"
  $RUST bench > results/speed-rust.csv
  ./gradlew -q jmh --rerun-tasks -PjmhInclude=Int64HashBenchmark > results/jmh.log 2>&1 || { tail -30 results/jmh.log; exit 1; }
  cp build/results/jmh/results.csv results/speed-java.csv
  python3 - <<'PY'
import csv
rows = {"rust " + n: (float(lat), float(bulk)) for n, lat, bulk in csv.reader(open("results/speed-rust.csv"))}
java = {r["Benchmark"].split(".")[-1]: float(r["Score"]) for r in csv.DictReader(open("results/speed-java.csv"))}
for n in ("gxhash", "murmur3", "md5"):
    rows["java " + n] = (java[n + "Latency"], java[n])
rows["java gxhash batch"] = (None, java["gxhashBatch"])
print(f"{'':20}{'latency, ns':>13}{'bulk, ns per ID':>18}{'bulk, million IDs/s':>22}")
for name, (lat, bulk) in rows.items():
    print(f"{name:20}{'-' if lat is None else format(lat, '.2f'):>13}{bulk:18.2f}{1000 / bulk:22.0f}")
PY
} | tee results/report.txt
