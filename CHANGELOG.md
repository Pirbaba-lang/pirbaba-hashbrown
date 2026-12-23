# Changelog

## 0.7.0 — Step 7: rustc entry + remainder + exactness (2026-12-23)

- Rustc-internal entry word + Str: hashmap_rustc_entry
  (_ref) / hashmap_rustc_try_insert + Str mirrors,
  RustcEntry/Occupied/Vacant/OccupiedError handles,
  split(), rustc_iter. Vacant creation reserves 1 like
  upstream. Copy-out/out-params (HB4/HB5); and_modify
  returns bul; or_insert_with maker receives the key.
- Remainder: disjoint key-value arity-2 (+ many /
  unchecked, word + Str), insert_unique_unchecked
  map/set/Str (checked-safe duplicate contract),
  hashset_from_map / StrHashSet::from_map (copying).
- Exactness hardening: tiny 4/8-bucket tables match
  upstream (capacity 3/7; ctrl padded to 16 bytes),
  erase-to-EMPTY when the aligned group already has an
  EMPTY, reserve/try_reserve upstream threshold
  (in-place only up to full_cap/2, else at-least-double),
  shrink no-op when bucket count would not shrink.
  Capacity/buckets exact without deletions; allocation_
  size layout accounting unchanged (documented).
- Cases 675 -> 736, run_tests 14 -> 15 (demo step7),
  differential 17 -> 19 sequences / 49,000 -> 53,000 ops
  (seq R word rustc/disjoint-kv/insert_unique/from_map,
  seq S Str; oracle gains rustc-internal-api feature),
  parity 42/92/20 -> 42/100/12 of 154. Zero new generic
  definitions; no new compiler problems (HB1-HB15 still
  unreleased on 0.13.1, latest release re-checked).
- No registry publish/signing in Step 7 (main-chat gate).
- Verdict: CI run 51301878597 green, all 4 jobs
  (pirbaba-hashbrown cases 736/736 + run_tests 15/15,
  differential 53,039/53,039 lines exact mismatched 0
  allowlisted 0, bench checksums exact, consumer-proof)
  on Pirbaba 0.13.1, commit bd85b8b.

## 0.6.0 — Step 6: allocator + raw entry + lean forms (2026-12-23)

- `HbAllocator` value object (global / counting-limiting
  / custom alloc+free callbacks; no `A` type parameter,
  HB10): `*_in` constructors + `allocator()` for word
  map/set/table and Str forms. Table storage (header,
  scratch, arrays, owned string keys, growth, clone)
  routes through it; counting test proves routing and
  balance, limit failure tested via constructor +
  try_reserve AllocError with table unchanged. Header
  15 words; empty allocation_size 120 -> 128.
- Raw entry word + Str: builders
  from_key/from_key_hashed_nocheck/from_hash,
  RawEntryMut or_insert/or_insert_with/and_modify/
  and_replace_entry_with/insert/split, occupied +
  vacant handles incl. insert_hashed_nocheck and
  insert_with_hasher. Copy-out/out-params (HB4/HB5);
  nocheck wrong-hash contract documented and case-tested.
- Lean allocation-free forms (additive, nothing
  deprecated): or_insert_lean / entry_state_lean /
  iter_next_lean (word + Str), hashtable_find_word(+index),
  strhashtable_find_lean, hashtable_or_insert_word.
  Bench gains int_entry_lean / str_entry_lean /
  table_lookup_lean (21 cases; docs/BENCH.md).
- Serde/rayon probe: no Pirbaba serde-equivalent or
  parallel-iteration story on 0.13.1; rows stay MISSING,
  no framework built.
- Cases 603 -> 675, run_tests 13 -> 14 (demo step6),
  differential 15 -> 17 sequences / 45,000 -> 49,000 ops
  exact (seq P word allocator/raw/lean, seq Q Str;
  oracle counting allocator via allocator-api2, activity
  booleans only in transcript), parity 42/79/33 ->
  42/92/20 of 154. Zero new generic definitions
  (HB7/HB13 caps untouched). New problem HB15:
  closure returning bikolpo unsupported, so
  and_replace_entry_with splits into f + keep closures.
- No registry publish/signing in Step 6 (main-chat gate).
- Verdict: CI run 51298516363 green, all 4 jobs
  (pirbaba-hashbrown, differential 49,035/49,035 lines
  exact, bench, consumer-proof) on Pirbaba 0.13.1.
  Lean bench after-numbers in docs/BENCH.md.

## 0.5.0 — Step 5: performance/exactness + surface remainder (2026-12-23)

- Bench harness in CI vs real hashbrown 0.17.2 (18 cases x
  100/10k/1M, checksums gated, ratios reported): baseline
  CI 51278954618, after optimisations CI 51279758015.
  Methodology, before->after table, variance and API-shape
  costs in docs/BENCH.md. No blanket speed claim.
- Optimisations (measured, differential stayed exact):
  SWAR word-parallel group probe/place + occupied
  iterate/remaining (tzcnt/popcnt), word hash chunk load,
  word string compare, insert re-probe avoidance when
  ensure_room did not rehash, ctrl EMPTY word fill,
  hb_buf unroll. String paths ~2x, int insert ~2x at
  small/medium sizes; table rows dominated by closure/
  handle allocation, barely moved.
- SIMD probe: memchr_simd exists on 0.13.1 (cases probe),
  no group match-mask intrinsic / i64x4 compare: HB14.
  memchr_simd group scan rejected (3 calls/group vs SWAR).
- Exactness audit (docs/BENCH.md): 7/8 load + doubling
  identical class, with_capacity(100)=128 buckets/112
  capacity both sides; small-table minimum (16 vs
  upstream 4/8), capacity-after-deletions, probe sequence,
  allocation_size diverge, documented.
- Surface: map get_disjoint_mut2/get_many_mut2 +
  checked-safe unchecked arity-2 (word-map free fns +
  StrHashMap methods, copy-out + disjoint_set2;
  overlap -1 vs upstream panic), clone_from for
  map/set/table + Str* (reuse/adopt, hasher copied),
  from_pairs2/3 + from_values2/3. No new generic
  definitions (HB7/HB13 caps untouched, generic methods
  still 126/128). Trilingual aliases for the new surface.
- Cases 553 -> 603, differential 14 -> 15 sequences /
  43,000 -> 45,000 ops exact (seq O disjoint/clone_from/
  from_pairs), parity 42/76/36 -> 42/79/33 of 154.
- No registry publish/signing in Step 5 (main-chat gate).

## 0.4.0 — Step 4: HashTable caller-hash API (2026-12-23)

- `HashTable` word element (scalar/akkhor codepoint) +
  `StrHashTable` owned-string element on the existing
  table core (kinds 4/5, full caller hash stored per
  bucket; no second table implementation, map/set
  behaviour unchanged). Surface as free functions with
  trilingual aliases; StrHashTable methods with full
  trilingual aliases. Element word-typed, not generic
  HashTable<T>: generic-definition cap 256/package
  (HB13; 126 generic methods + 87 generic free functions
  already used, none dropped). Library split into
  spliced modules src/hashbrown/{core,table,
  table_aliases}.prr (consumer-transparent).
- Upstream table.rs surface (60 pub fns inventoried):
  new/with_capacity/default, find/find_mut(copy-out+
  update), find_entry, entry(hash, eq, hasher-for-growth)
  with split Entry/Occupied/Vacant/Absent handles
  (insert/or_insert/or_insert_with/and_modify/remove/
  get/get_mut/into_mut/bucket_index/replace_entry_with/
  into_table), insert_unique (duplicates stored, upstream
  contract), get_bucket family + find_bucket_index
  (unchecked forms checked-safe, no UB), iter/iter_mut/
  unsafe_iter(copy-out)/into_iter/iter_buckets,
  iter_hash family (exact stored-hash; upstream may-match
  documented), retain/drain/extract_if, clear/len/
  is_empty/capacity/num_buckets, reserve/try_reserve
  (TryReserveError reuse), shrink_to_fit/shrink_to
  (hasher recomputes + re-stores caller hashes),
  allocation_size, clone/eq(multiset addition)/debug.
  get_disjoint_mut/get_many_mut + unchecked forms as
  arity-2 equivalents (copy-out + indices + found mask,
  overlap -1 instead of panic). Allocator API
  (new_in/with_capacity_in/allocator) NOT covered, not
  faked. Raw entry/rustc entry untouched (Step 5 gate).
- Safety contract documented (docs/API.md): consistent
  hash/eq/hasher required; wrong-hash find is a
  deterministic miss; violations never UB.
- Methods 578 -> 896 (405 EN / 246 Banglish / 245
  Bangla), public free functions 114 -> 417 (133 Bangla).
  Parity 42/58/54 -> 42/76/36 of 154 (17 HashTable rows +
  engine raw-bucket row MISSING -> PARTIAL; allocator row
  stays MISSING).
- Cases 426/426 -> 553/553 executed, run_tests 12 -> 13, differential
  11 sequences/34,000 ops -> 14 sequences/43,000 ops
  (L word HashTable, M string HashTable, N collision-hash
  growth; identical caller hash both sides, bucket
  indices not compared, iter_hash exact subset).
- No registry publish/signing in Step 4 (later gate).
- Verdict: CI run 51276028372 green (3 jobs) on commit
  c0a02e3, Pirbaba 0.13.1 (still latest release; no
  re-pin, no HB workaround dropped). Differential
  43,029/43,029 lines exact, mismatched 0, allowlisted 0.

## 0.3.0 — Step 3: generality / set algebra (2026-12-23)

- Set algebra on HashSet + StrHashSet: union /
  intersection / difference / symmetric_difference
  (generic free functions `hashset_union` etc. + Str
  methods, one SetAlgebra/StrSetAlgebra handle, exact
  remaining len), is_subset / is_superset / is_disjoint,
  assign equivalents returning changed count. Empty-set
  and self-algebra semantics upstream-exact.
- Set entry API (`SetEntry`/`StrSetEntry`,
  hashset_entry/hashset_entry_ref, Str entry/entry_ref),
  map entry_ref (hashmap_entry_ref, StrHashMap::
  entry_ref), OccupiedError types
  (hashmap_try_insert_entry, StrHashMap::
  try_insert_entry) beside Step 2 try_insert.
- Widened K/V: akkhor char keys/values/set elements
  shipped with cases + differential. f64 K/V probed and
  REJECTED as unsupported (silent truncation, HB9);
  struct/nijlekha generic keys blocked (HB11), tuple
  keys HB4.
- Hasher trait shape: HashBuilder value (kind+seed+
  custom word/str closures via kaj_code/kaj_poribesh),
  with_builder constructors, hasher() accessors,
  `gun BuildHasher` trait (user impls, bounds, dyn;
  HashBuilder implements it). `HashMap<K, V, S>` shape
  blocked by 3-type-parameter syntax error (HB10).
- Random per-instance default seeding from Linux
  getrandom (syscall 318, documented fallback);
  deterministic with_hasher(kind, seed) stays.
  HASHER_CUSTOM kind added (constants 4/4/4).
- Generic borrowed lookup beyond Str types: entry_ref
  by &K shipped; generic get<Q>/Equivalent still not
  expressible (no Hash/Eq dispatch, HB11).
- HB7 budget: generic impl methods 119 -> 126 of 128
  (Step 2 report said 120; recount of the Step 2 file
  gives 119). No existing API dropped; generic algebra
  is free functions. Methods 441 -> 578
  (299 EN / 140 Banglish / 139 Bangla), free functions
  38 -> 114 (32 Bangla).
- Cases 299 -> 426, run_tests 11 -> 12, differential
  8 sequences/27,000 ops -> 11 sequences/34,000 ops
  (allowlist 0), parity 42/48/64 -> 42/58/54 of 154.
- Problems HB9 (f64 silent truncation), HB10 (3 type
  params syntax error), HB11 (composite generic keys),
  HB12 (fn cast diagnostic) logged from probe PR #3.
- No registry publish/signing in Step 3 (later gate).
- Verdict: CI run 51259244960 green (commit 55e85b1,
  Pirbaba 0.13.1, 3 jobs): cases 426/426, run_tests
  12/12, differential 34,023/34,023 exact,
  allowlisted 0.

## 0.2.0 — Step 2: everyday surface (2026-12-23)

- HashMap/StrHashMap: get_mut (copy-out) + update closure,
  at, get_key_value / remove_entry (out-params, HB4),
  try_insert (folafol<V, V>), insert_entry, entry
  completion (or_insert_with, or_insert_with_key,
  or_insert_default, and_modify chainable, entry get_mut /
  insert_entry / remove_entry / replace_key), drain /
  retain / extract_if, values_mut / iter_mut (copy-out +
  set_value, HB5), into_iter / into_keys / into_values
  (ownership transfer), shrink_to, allocation_size.
- HashSet/StrHashSet: get, replace, take,
  get_or_insert(_with), drain / retain / extract_if,
  into_iter, shrink_to.
- TryReserveError enum (CapacityOverflow / AllocError);
  try_reserve now returns folafol<bul, TryReserveError>
  (breaking signature change from 0.1.0's bul); reserve
  returns bul on overflow instead of panicking-shaped
  failure. Negative additional treated as 0.
- Trait-surface equivalents as named methods: clone
  (deep), eq (content), debug_format, default, extend /
  extend_iter, from_iter free functions; iterator exact
  len/size_hint/is_empty.
- Trilingual aliases on concrete Str* types; generic
  types English-only (129th generic impl method is a
  syntax error, HB7): 238 English / 102 Banglish / 101
  Bangla impl methods (was 108/60/34), 38 free functions.
- Cases 112 → 299, run_tests 10 → 11, differential
  5 sequences/18,000 ops → 8 sequences/27,000 ops
  (allowlist 0), parity 25/21/108 → 42/48/64 of 154.
- Problems HB4 (generic tuple), HB5 (no &mut into
  buffer), HB6 (inline &lekha closure), HB7 (generic
  method cap), HB8 (iterator by-value param) logged.
- No extend_iter/from_iter (HB8); modify_entry returns
  bul on generic Entry (StrEntry chainable); maker and
  predicate closures are word-typed.
- No registry publish/signing in Step 2 (later gate).
- Verdict: CI run 51236259148 green (commit 6acb483,
  Pirbaba 0.13.1): cases 299/299, run_tests 11/11,
  differential 27,017/27,017 exact, allowlisted 0.

## 0.1.0 — Step 1: core table, maps, sets, entry, differential (2026-12-23)

- Own open-addressing SwissTable-spirit table in Pirbaba:
  control bytes (7-bit h2 tag, EMPTY/DELETED), 16-wide group
  probing (scalar), growth + rehash, tombstone deletion with
  same-size cleanup rehash, 7/8 load factor,
  reserve/with_capacity/shrink_to_fit.
- `HashMap<K, V>` / `HashSet<K>` generic over scalar K/V:
  new/with_capacity/with_hasher/with_capacity_and_hasher,
  insert (old value), get, contains_key/contains, remove,
  len, is_empty, clear, capacity, reserve, try_reserve,
  iter/keys/values, entry (or_insert/insert/remove).
- `StrHashMap` / `StrHashSet`: owned string keys, same core
  ops, borrowed `&lekha` lookup, StrEntry.
- FxHash-style default hasher; hasher kind+seed selection
  (FX / splitmix64 / simple); public hash functions.
- Trilingual aliases: 108 English / 60 Banglish / 34 Bangla
  impl methods; free functions 8/8/8 (partial 1:1:1).
- Demo + consumer examples, counted in-binary cases,
  differential harness vs real hashbrown 0.17.2 (5 seeded
  sequences, 18,000 ops, allowlist 0), CI on Pirbaba 0.13.1.
- No registry publish/signing in Step 1 (next-gate option).
- Verdict: CI run 51142181458 green (commit 5c9fbcc,
  Pirbaba 0.13.1): cases 112/112, run_tests 10/10,
  differential 18,011/18,011 exact, allowlisted 0.
  Problems HB1-HB3 logged for the creator chat.
