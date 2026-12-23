#!/bin/sh
# Differential comparison: real hashbrown oracle vs Pirbaba dump.
#
# Both binaries print the identical deterministic transcript (see
# tools/oracle/src/main.rs for the protocol). Outputs must match
# byte-for-byte; there is no allowlist (allowlisted is always 0) and any
# mismatch exits nonzero.
#
# Binary paths come from the environment, with repo-relative defaults:
#   ORACLE        (default: tools/oracle/target/release/hashbrown-oracle)
#   PIRBABA_DUMP  (default: tools/dump/hashbrown-dump)
set -eu

ORACLE=${ORACLE:-tools/oracle/target/release/hashbrown-oracle}
PIRBABA_DUMP=${PIRBABA_DUMP:-tools/dump/hashbrown-dump}
TOTAL_LINE='TOTAL seqs=11 ops=34000'

for bin in "$ORACLE" "$PIRBABA_DUMP"; do
    if [ ! -x "$bin" ]; then
        echo "diff_compare: binary not executable: $bin" >&2
        exit 1
    fi
done

oracle_out=$(mktemp)
pirbaba_out=$(mktemp)
trap 'rm -f "$oracle_out" "$pirbaba_out"' 0 HUP INT TERM

"$ORACLE" >"$oracle_out"
"$PIRBABA_DUMP" >"$pirbaba_out"

oracle_lines=$(wc -l <"$oracle_out" | tr -d '[:space:]')
pirbaba_lines=$(wc -l <"$pirbaba_out" | tr -d '[:space:]')
if [ "$oracle_lines" -ge "$pirbaba_lines" ]; then
    lines=$oracle_lines
else
    lines=$pirbaba_lines
fi

# The final TOTAL line must be present (as the last line) in both outputs,
# even if the two outputs happen to be identical without it.
total_ok=1
if [ "$(tail -n 1 "$oracle_out")" != "$TOTAL_LINE" ]; then
    echo "diff_compare: oracle output missing final line: $TOTAL_LINE" >&2
    total_ok=0
fi
if [ "$(tail -n 1 "$pirbaba_out")" != "$TOTAL_LINE" ]; then
    echo "diff_compare: pirbaba output missing final line: $TOTAL_LINE" >&2
    total_ok=0
fi

if cmp -s "$oracle_out" "$pirbaba_out" && [ "$total_ok" -eq 1 ]; then
    echo "differential: lines=$lines exact=$lines mismatched=0 allowlisted=0"
    exit 0
fi

echo "diff_compare: transcript mismatch (--- oracle, +++ pirbaba-dump), first 50 diff lines:"
diff -u "$oracle_out" "$pirbaba_out" | head -n 50 || true
echo "differential: lines=$lines exact=0 mismatched=$lines allowlisted=0"
exit 1
