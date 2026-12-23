# Benchmarks vs real hashbrown 0.17.2 (Step 6)

CI job `bench` builds both sides on the same runner and runs
`scripts/bench_compare.sh`: the Rust oracle
(`tools/oracle/src/bin/bench.rs`, real hashbrown =0.17.2) and
the Pirbaba bench (`tools/bench/main.prr`). Checksums must
match exactly or the job fails; ratios are reported, never
gated. GitHub-hosted runners are shared and noisy: treat
single-run ratios as approximate, especially at n=100 where
upstream times are 0-2 ns/op (timer granularity) and at
n=1,000,000 where cache state dominates. No blanket
faster/slower claim is made; per-case numbers below.

## Methodology

- 21 cases x sizes 100 / 10,000 / 1,000,000 (Step 6 adds
  int_entry_lean / str_entry_lean / table_lookup_lean:
  allocation-free entry/find forms; oracle side is the
  same upstream entry/find, already stack values): int map and
  string map insert (grow + reserved), lookup hit/miss,
  remove, iterate, entry; deterministic-FX int insert/lookup
  (seed 12345 both sides); caller-hash HashTable insert/lookup
  (splitmix64 caller hash both sides, isolates table cost
  from hasher cost).
- Deterministic keys: int key(i) = i * 0x9E3779B97F4A7C15
  (wrapping), string key(i) = `key-{i:07}-abcdefghij`
  pre-generated outside timing. Default cases use default
  constructors both sides (Pirbaba FxHash-style random seed
  vs upstream foldhash RandomState: same quality class,
  different algorithm; hash cost is inside every number).
- Warmup sample discarded; median of 5 samples (3 at 1M).
  Rounds/sample: 2000 at n=100, 50 at 10k, 1-3 at 1M.
- Timing boundaries match: insert constructs + inserts +
  frees/drops inside the sample; lookup/iterate/entry maps
  pre-filled with_capacity(n) untimed; remove fills untimed,
  times only removes. Pirbaba entry/iterator/insert_unique
  handles allocate a buffer, so create+free is timed (honest
  API cost; upstream handles are stack values). Str iterate
  copies each key into the out nijlekha (upstream yields
  &String) and table find creates a capturing eq closure per
  op: both are API-shape costs visible in those rows.

## Results: before -> after Step 5 optimisations

Before: CI 51278954618 (baseline harness, scalar group scan).
After: CI 51279758015 (SWAR group probe/place/iterate,
word hash chunk + word string compare, insert re-probe
avoidance, ctrl word fill). Different runners, so compare
Pirbaba ns/op directionally, not to the nanosecond.
Ratio = Pirbaba/upstream in the after run (>1 = slower).

| case | n=100 before->after (ratio) | n=10k before->after (ratio) | n=1M before->after (ratio) |
|---|---|---|---|
| int_insert_grow | 252->139 (7.7) | 263->147 (8.7) | 355->258 (4.9) |
| int_insert_reserved | 201->96 (12.0) | 190->89 (17.8) | 312->258 (9.6) |
| int_lookup_hit | 72->57 (57) | 69->55 (27.5) | 159->206 (10.3) |
| int_lookup_miss | 92->72 (72) | 88->67 (67) | 99->83 (13.8) |
| int_remove | 86->67 (4.8) | 78->60 (10.0) | 176->237 (7.9) |
| int_iterate | 15->18 (-) | 15->19 (-) | 16->20 (20) |
| int_entry | 170->135 (135) | 164->133 (66.5) | 270->286 (15.1) |
| str_insert_grow | 443->226 (4.0) | 507->255 (3.7) | 1060->792 (2.7) |
| str_insert_reserved | 312->155 (3.5) | 319->153 (2.9) | 680->597 (2.6) |
| str_lookup_hit | 183->98 (16.3) | 198->103 (11.4) | 525->429 (6.5) |
| str_lookup_miss | 163->101 (25.3) | 158->96 (19.2) | 193->152 (6.9) |
| str_remove | 216->125 (4.5) | 223->122 (3.7) | 545->490 (2.5) |
| str_iterate | 114->95 (-) | 121->98 (-) | 225->238 (119) |
| str_entry | 425->244 (40.7) | 442->248 (27.6) | 786->638 (11.8) |
| int_fx_insert_reserved | 193->87 (9.7) | 189->88 (29.3) | 322->311 (11.5) |
| int_fx_lookup_hit | 74->57 (57) | 69->55 (55) | 171->261 (14.5) |
| table_insert | 730->710 (44.4) | 759->734 (56.5) | 853->937 (42.6) |
| table_lookup_hit | 596->606 (303) | 592->607 (303.5) | 697->862 (39.2) |

ns/op, median. `-` ratio: upstream measured 0 ns/op.

Reading: string paths roughly halved (hash chunk load +
word compare + SWAR probe). Int insert roughly halved
(SWAR probe + no double probe). Small-n lookup/entry
ratios are dominated by fixed per-op call/handle costs
against 1-2 ns upstream inlined code. Table rows barely
moved: per-op capturing-closure creation and entry-handle
allocation dominate, not probing (SWAR probe is already in
that path). 1M rows move both ways between runs: runner
variance, named not hidden. Remaining gap is mostly
compiler codegen/inlining and API-shape allocation, not
table algorithm: probe sequence and load factor match
upstream's class (see exactness below).

Rejected optimisation: memchr_simd group scan. It exists
on 0.13.1 (probe case in tests/cases) but returns only the
first match of one byte value; a group scan needs h2 +
EMPTY + DELETED masks from one load, i.e. 3 calls per
16-byte group plus call overhead, against SWAR's two u64
loads. Not adopted; HB14 asks for a match-mask intrinsic.

## SIMD verdict

Pirbaba 0.13.1 exposes `memchr_simd` (SSE2
pcmpeqb/pmovmskb, first index of one byte) and i64x4/f64x2
arithmetic with no comparisons, shuffle, or horizontal
ops. There is no 16-byte control-group compare-to-mask
intrinsic (upstream Group::match_byte). Shipped instead:
SWAR word-parallel group scan (two aligned u64 loads,
zero-byte-detection masks, tzcnt candidate iteration) for
probe/place, SWAR occupied scan (popcnt/tzcnt) for
iterate/remaining. HB14 logged with probe evidence.

## Exactness vs upstream (source-derived, cases-pinned)

- Load factor/growth: identical class. Both 7/8 buckets
  capacity, doubling growth, same-size cleanup rehash when
  tombstones dominate. with_capacity(100) -> 128 buckets,
  capacity 112 both sides; 113th insert grows to 256
  buckets (cases-pinned here, upstream formula
  capacity_to_buckets agrees for cap >= 15).
- Small tables (Step 7, now matching): 4 buckets /
  capacity 3 for cap 1-3, 8 / 7 for cap 4-7, 16 / 14 for
  cap 8-14, both sides (ctrl padded to 16 bytes here).
  Insert growth thresholds 1/4/8/15 identical. Residual:
  upstream tiny sizing depends on element size (bool
  elements get larger minimums); here word-typed.
  Empty num_buckets: 0 here, 1 upstream (singleton).
- capacity(): here buckets*7/8 - tombstones (tiny:
  buckets-1-tombstones); upstream items + growth_left.
  Algebraically the same given equal buckets and
  tombstone count. Step 7 erase converts to EMPTY when
  the aligned group already contains an EMPTY (upstream:
  sliding 16-byte window), restoring growth in the common
  case (insert 14, remove all: capacity 14 both sides,
  cases-pinned). Tombstone counts after deletions can
  still differ by hash/layout; exact capacity after
  deletions is not claimed identical.
- reserve/shrink (Step 7, now matching): reserve rehashes
  in place only when need <= full_cap/2, else resizes to
  at least double; shrink is a no-op when the bucket
  count would not shrink (tombstones stay).
- Probe sequence diverges: upstream unaligned group start
  (h1 & mask) with mirrored trailing ctrl bytes and
  triangular bucket strides; here group-aligned home group
  with triangular group offsets, no mirror needed. h2 is
  the same top-7-bits tag. Bucket placement and iteration
  order are not claimed (hash algorithm also differs).
- allocation_size diverges: upstream one allocation,
  buckets*size_of(entry) + buckets + 16 trailing ctrl,
  aligned; here header+scratch 128 bytes + ctrl + keys +
  vals as separate allocations (+ owned key bytes for
  string kinds). Reported values differ; accounting is
  documented, not identical.

## Step 6 lean forms: before -> after

Before = Step 5 after-run (CI 51279758015) handle-form
rows: int_entry 135/133/286, str_entry 244/248/638,
table_lookup_hit 606/607/862 ns/op at n=100/10k/1M.
After = Step 6 CI run 51298516363 (all 4 jobs green;
bench job checksums exact). Different runner from the
before run, so before->after is directional; the
lean-vs-handle comparison inside the after run is the
clean read. Lean forms allocate nothing per op: no entry
handle buffer, no capturing eq closure.

| case | n=100 before handle -> lean (same-run handle) | n=10k | n=1M |
|---|---|---|---|
| int_entry | 135 -> 37 (109) | 133 -> 35 (106) | 286 -> 114 (186) |
| str_entry | 244 -> 70 (207) | 248 -> 74 (210) | 638 -> 353 (468) |
| table_lookup | 606 -> 33 (317) | 607 -> 33 (317) | 862 -> 67 (429) |

ns/op, median. Same-run lean is 2.9-3.0x faster than
the handle form at n=100/10k for entry (1.3-1.6x at 1M,
where cache misses dominate both) and 9.6x / 9.6x /
6.4x for table lookup (capturing-closure creation was
the table cost, as Step 5 predicted). Lean ratios vs
upstream in the after run: int_entry_lean 37.0 / 35.0 /
16.3, str_entry_lean 17.5 / 12.3 / 11.4,
table_lookup_lean 16.5 / 16.5 / 9.6 — still slower than
upstream inlined stack-value entry/find, no blanket
claim. A second bench run the same day (51298037464)
measured lean 39/34/94, 78/67/253, 36/30/63: same
ordering, 1M rows move ~20% between runs (runner
variance, named not hidden).
