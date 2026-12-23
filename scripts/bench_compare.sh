#!/bin/sh
# Bench comparison: pirbaba-hashbrown vs real hashbrown 0.17.2.
# Both bench binaries print identical-protocol lines:
#   BENCH case=<name> n=<n> ns_per_op=<int> checksum=<i64>
# Checksums must match per case/size (correctness gate);
# ns/op ratios are reported, never gated (CI variance).
#   BENCH_ORACLE  (default tools/oracle/target/release/hashbrown-bench-oracle)
#   BENCH_PIRBABA (default tools/bench/hashbrown-bench)
set -eu

BENCH_ORACLE=${BENCH_ORACLE:-tools/oracle/target/release/hashbrown-bench-oracle}
BENCH_PIRBABA=${BENCH_PIRBABA:-tools/bench/hashbrown-bench}

for bin in "$BENCH_ORACLE" "$BENCH_PIRBABA"; do
    if [ ! -x "$bin" ]; then
        echo "bench_compare: binary not executable: $bin" >&2
        exit 1
    fi
done

oracle_out=$(mktemp)
pirbaba_out=$(mktemp)
trap 'rm -f "$oracle_out" "$pirbaba_out"' 0 HUP INT TERM

echo "== oracle (real hashbrown 0.17.2) =="
"$BENCH_ORACLE" >"$oracle_out"
cat "$oracle_out"
echo "== pirbaba-hashbrown =="
"$BENCH_PIRBABA" >"$pirbaba_out"
cat "$pirbaba_out"

echo "== ratios (pirbaba ns/op / upstream ns/op; >1 = pirbaba slower) =="
awk '
  FNR==NR {
    if ($1=="BENCH") {
      split($2,a,"="); split($3,b,"="); split($4,c,"="); split($5,d,"=");
      key=a[2] " n=" b[2]; ons[key]=c[2]; ock[key]=d[2]; order[++m]=key;
    }
    next
  }
  $1=="BENCH" {
    split($2,a,"="); split($3,b,"="); split($4,c,"="); split($5,d,"=");
    key=a[2] " n=" b[2]; pns[key]=c[2]; pck[key]=d[2];
  }
  END {
    bad=0;
    for (i=1;i<=m;i++) {
      key=order[i];
      if (!(key in pns)) { printf "MISSING pirbaba %s\n", key; bad=1; continue; }
      ratio = (ons[key]>0) ? pns[key]/ons[key] : 0;
      ck = (ock[key]==pck[key]) ? "ck=ok" : "ck=MISMATCH oracle=" ock[key] " pirbaba=" pck[key];
      if (ock[key]!=pck[key]) bad=1;
      printf "RATIO %s upstream_ns=%d pirbaba_ns=%d ratio=%.2f %s\n", key, ons[key], pns[key], ratio, ck;
    }
    if (bad) exit 1;
  }
' "$oracle_out" "$pirbaba_out"
echo "bench_compare: checksums exact, ratios reported (not gated)"
