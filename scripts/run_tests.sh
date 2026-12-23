#!/bin/sh
# pirbaba-hashbrown Step 4 tests: build demo + consumer +
# in-binary cases, then assert stdout / exit codes.
# Usage: PIRBABA=/path/to/pirbaba PIRBABA_HOME=/path/to/pirbaba-lang \
#        sh scripts/run_tests.sh
set -eu
cd "$(dirname "$0")/.."
PIRBABA="${PIRBABA:-pirbaba}"
if [ -z "${PIRBABA_HOME:-}" ]; then
  PIRBABA_HOME=$(dirname "$(command -v "$PIRBABA" 2>/dev/null || echo "$PIRBABA")")
  export PIRBABA_HOME
fi
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
pass=0; fail=0

build_pkg() { # dir
  (cd "$1" && rm -rf vendor pirbaba.lock && "$PIRBABA" fetch >/dev/null && "$PIRBABA" build >/dev/null)
}
for pkg in examples/demo examples/consumer tests/cases; do
  if build_pkg "$pkg"; then pass=$((pass+1)); echo "ok build $pkg"
  else fail=$((fail+1)); echo "FAIL build $pkg"; fi
done

check() {
  name=$1; want=$2; out_sub=$3; err_sub=$4; shift 4
  set +e; "$@" >"$TMP/out" 2>"$TMP/err"; rc=$?; set -e
  ok=1
  [ "$rc" = "$want" ] || ok=0
  if [ "$out_sub" != "-" ]; then grep -qF -- "$out_sub" "$TMP/out" || ok=0; fi
  if [ "$err_sub" != "-" ]; then grep -qF -- "$err_sub" "$TMP/err" || ok=0; fi
  if [ "$ok" = 1 ]; then pass=$((pass+1)); echo "ok $name"
  else
    fail=$((fail+1)); echo "FAIL $name exit=$rc want=$want"
    echo "-- stdout:"; cat "$TMP/out"; echo "-- stderr:"; cat "$TMP/err"
  fi
}

check "in-binary cases" 0 "PASS 736/736" - tests/cases/hashbrown-cases
check "demo map"    0 "map len=3 old=20 get2=25 has9=0 rem1=10 len=2" - examples/demo/demo
check "demo entry"  0 "entry v1=50 v2=50 occupied=1" - examples/demo/demo
check "demo iter"   0 "iter ksum=10 vsum=105" - examples/demo/demo
check "demo set"    0 "set len=2 dup_new=0 has8=1 cap>=1" - examples/demo/demo
check "demo str"    0 "str len=2 apple=4 banana=6 cherry=-" - examples/demo/demo
check "demo step2"  0 "step2 upd=26 try_err=26 clone_eq=1 retain_removed=1 len=2 debug={7: 8} drain=1" - examples/demo/demo
check "demo step3"  0 "step3 union=6 subset=1 custom=42 char=2 seed_nz=1" - examples/demo/demo
check "demo step4"  0 "step4 table_len=3 find_key=2 ihash=2 str=poney" - examples/demo/demo
check "demo step6"  0 "step6 raw=70 lean=70 alloc_active=1" - examples/demo/demo
check "demo step7"  0 "step7 rustc=80 uniq=1 cap=3" - examples/demo/demo
check "consumer"    0 "consumer pirbaba=3 words=2 seen=1 clone_eq=1 union=2 table=2" - examples/consumer/consumer

echo "run_tests: $pass passed, $fail failed"
[ "$fail" = 0 ]
