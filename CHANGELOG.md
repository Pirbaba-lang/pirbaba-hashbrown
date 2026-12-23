# Changelog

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
