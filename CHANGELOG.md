# Changelog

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
