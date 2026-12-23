# pirbaba-hashbrown — parity with rust-lang/hashbrown

Step 7 parity inventory (same 154-row denominator as Steps 1-2). This document is the honest ledger: what the
Pirbaba reimplementation covers, what it only partly covers, and what it
does not cover at all. It is not a claim of drop-in compatibility.

## Reference and method

- Upstream reference: **rust-lang/hashbrown v0.17.2 @ `83846431`**
  ("chore: release v0.17.2"), cloned read-only at
  `~/workspace/hashbrown-upstream`.
- Upstream size at that commit (Rust `src/`, counted with `wc -l`):
  `map.rs` 7,046 · `raw.rs` 4,633 · `set.rs` 3,157 · `table.rs` 3,197 ·
  `raw_entry.rs` 1,729 · `rustc_entry.rs` 629 ·
  `external_trait_impls/serde.rs` 219 · `hasher.rs` 77 · `alloc.rs` 104 ·
  `macros.rs` 42 · `control/` 199 (`bitmask.rs` 107, `tag.rs` 82,
  `mod.rs` 10) plus `control/group/` 486 (`generic.rs` 153, `sse2.rs` 142,
  `neon.rs` 118, `lsx.rs` 123, `mod.rs` 50) · rayon impls 1,857 ·
  `lib.rs` 184 · `scopeguard.rs` 72 · `util.rs` 30.
- Inventory method: every `pub fn` / `pub struct` / `pub enum` /
  `pub trait` / `pub use` in upstream `src/lib.rs`, `src/map.rs`,
  `src/set.rs`, `src/table.rs`, `src/raw_entry.rs`, `src/rustc_entry.rs`,
  `src/hasher.rs`, plus the rayon and serde impl files and the trait
  impls (`Clone`, `Eq`, `Debug`, `Extend`, …) on the public types.
  Closely related names that share one implementation decision are grouped
  into one row (the row names every grouped item); the summary counts
  below count **table rows**, so the denominator is the number of rows in
  this file, not the number of upstream symbols.
- Feature gates matter upstream and are noted per row. Default features
  at 0.17.2: `default-hasher`, `inline-more`, `allocator-api2`,
  `equivalent`, `raw-entry`. Optional: `serde`, `rayon` (implicit via the
  optional dependency), `nightly`, `rustc-internal-api`,
  `rustc-dep-of-std`. pirbaba-hashbrown has no feature-flag system; a gated upstream item
  is still inventoried and marked missing unless implemented.
- `src/raw.rs` (`RawTable`, `RawIter`, …) and `src/control/` (`Tag`,
  `Group`, `BitMask`) are `pub(crate)` upstream — internal machinery, not
  public API. They appear in the engine table because behavioural parity
  depends on them, and are labelled internal there.

## Status meanings

- **DONE** — implemented with the upstream-shaped semantics for the types supported (see the type-generality deviation below;
  that limitation is counted once, in its own row, not re-charged against
  every method row).
- **PARTIAL** — something exists, but shape, generality, algorithm, or
  exact semantics differ from upstream in a way a user could observe.
- **MISSING** — not implemented. The Notes column suggests the step that
  should add it.

## Summary (Step 7)

Of the **154 inventoried rows** in the tables below (same denominator
as Steps 1-3; no rows added, removed, or split):

- **DONE: 42 / 154 (27%)** (Step 6: 42; Step 5: 42; Step 4: 42; Step 3: 42; Step 2: 42; Step 1: 25)
- **PARTIAL: 100 / 154 (65%)** (Step 6: 92; Step 5: 79; Step 4: 76; Step 3: 58; Step 2: 48; Step 1: 21)
- **MISSING: 12 / 154 (8%)** (Step 6: 20; Step 5: 33; Step 4: 36; Step 3: 54; Step 2: 64; Step 1: 108)

DONE + PARTIAL together: 142 / 154 (92%) (Step 6: 134 / 154, 87%).

Step 7 flipped 8 rows MISSING -> PARTIAL (rustc entry
4, disjoint key-value 1, map + set
insert_unique_unchecked 2, From<HashMap> set form 1)
and no rows to DONE: shapes differ (word/Str free
constructors + unified handles, copy-out/out-params,
checked-safe unchecked forms, copying from_map).
Exactness hardening (no row flips; capacity rows stay
PARTIAL): tiny 4/8-bucket tables now match upstream
(capacity 3/7, padded ctrl), erase-to-EMPTY when the
aligned group already has an EMPTY, reserve/try_reserve
upstream threshold (in-place only up to full_cap/2,
else at-least-double), shrink no-op when bucket count
would not shrink. Capacity/buckets are now exact vs
upstream for sequences without deletions; after
deletions the formula matches given equal tombstone
count, counts themselves differ by layout/hash.

Step 6 flipped 13 rows MISSING -> PARTIAL (HashMap
allocator constructors + allocator() 3, HashSet 3,
HashTable allocator row 1, raw entry 5, allocator type
parameter row 1) and no rows to DONE: the allocator is a
value object (HbAllocator global/counting/custom), not an
`A: Allocator` type parameter (HB10); raw entry is
word/Str-shaped with copy-out + out-params instead of
`(&mut K, &mut V)` (HB4/HB5/HB13). Serde/rayon rows stay
MISSING: probe found no Pirbaba serde-equivalent or
parallel-iteration story in the ecosystem on 0.13.1;
no serialization framework was built in this step.

Step 5 flipped 3 rows MISSING -> PARTIAL (map
get_disjoint_mut/get_many_mut arity-2, checked-safe
unchecked arity-2, From-array arity-2/3) and no rows to
DONE: shapes differ (word-typed free functions + Str*
methods, copy-out + disjoint_set2 write-back instead of
&mut V, overlap returns -1 instead of panicking).
clone_from landed for map/set/table (Clone rows already
DONE/PARTIAL, notes updated). Engine rows: group probing
is now SWAR word-parallel (still PARTIAL: probe sequence
differs, no SSE2 group mask, HB14); SIMD group impls and
BitMask stay MISSING (SWAR is generic word-parallel, no
public BitMask type). Bench + exactness: docs/BENCH.md.

Step 4 flipped 18 rows MISSING → PARTIAL (17 HashTable rows +
the engine raw-bucket-access row) and no rows to DONE: the
caller-hash surface is differential-proven against real
hashbrown HashTable, but every shape differs from upstream
(generic free functions instead of methods, HB7; copy-out +
set_bucket instead of `&mut T`, HB5; out-params instead of
tuples, HB4; arity-2 disjoint forms instead of const-generic
N; checked-safe unchecked forms instead of unsafe; exact
stored-hash iter_hash instead of upstream may-match), so
PARTIAL is the honest grade. The allocator row
(`new_in`/`with_capacity_in`/`allocator()`) stays MISSING.

Read the summary as coverage of the inventoried rows only. Most missing
rows are whole upstream subsystems (rayon, serde,
rustc entry, SIMD group impls) not yet attempted. Many PARTIAL rows are
Step 2 everyday-surface items whose semantics match but whose shape is
forced by the language (out-params instead of `(K, V)` tuples, HB4;
copy-out/`update` instead of `&mut V`, HB5; named methods instead of
trait impls).

## What Step 4 is

Steps 1-3 (below) plus the caller-hash `HashTable` API
(upstream `table.rs`, 60 pub fns inventoried: 41 HashTable +
5 Entry + 7 OccupiedEntry + 2 VacantEntry + 1 AbsentEntry +
4 iterator `iter()`):

- `HashTable` word element (scalar/char codepoint) + `StrHashTable`
  owned-string element on the same table core (kinds 4/5;
  full caller hash stored per bucket). Surface is free
  functions with trilingual aliases; StrHashTable methods
  carry full trilingual aliases. The element is word-typed,
  not generic `HashTable<T>`: Pirbaba 0.13.1 caps generic
  definitions at 256 per package (126 generic impl methods
  + 87 generic free functions already used; the 257th is a
  bare syntax error, HB13), so a generic HashTable surface
  plus its trilingual aliases cannot compile in this
  package. Generic impl methods stay 126/128, none dropped.
- find/find_mut(copy-out+update)/find_entry/entry(hash, eq,
  hasher-for-growth)/insert_unique/get_bucket family/
  find_bucket_index/iter/iter_mut/unsafe_iter(copy-out)/
  iter_buckets/iter_hash family (exact stored-hash, stronger
  than upstream may-match)/retain/drain/extract_if/
  reserve/try_reserve/shrink family/clear/len/capacity/
  num_buckets/allocation_size/clone/eq(multiset, addition —
  upstream has no Eq)/debug/default/into_iter, split
  Entry/Occupied/Vacant/Absent handles with
  or_insert/or_insert_with/and_modify/remove/bucket_index/
  replace_entry_with/into_table, arity-2
  get_disjoint_mut/get_many_mut + checked-safe unchecked
  forms. Allocator API not covered.
- Safety contract documented in docs/API.md: caller must
  supply consistent hash/eq/hasher (upstream contract);
  violations cause lookup misses, never UB — every access
  stays bounds/occupancy checked, unchecked forms included.
- Alias counts (measured, Step 4): **405 English / 246
  Banglish / 245 Bangla** impl methods (896 total; Step 3:
  299/140/139, 578); public free functions 417 (Step 3:
  114), 133 Bangla (Step 3: 32); hasher-kind constants
  4/4/4. Generic impl methods unchanged 126/128.

## What Step 3 was

Steps 1-2 (below) plus generality / set algebra:

- Set algebra on `HashSet` + `StrHashSet`: union / intersection /
  difference / symmetric_difference, is_subset / is_superset /
  is_disjoint, assign equivalents returning changed count.
  Generic forms are free functions (HB7 cap: 126/128 generic impl
  methods used, none dropped); Str forms are methods with full
  trilingual aliases. One `SetAlgebra`/`StrSetAlgebra` handle for
  all four ops, exact remaining len. Empty/self semantics exact.
- Set entry (`SetEntry`/`StrSetEntry`), map/set `entry_ref`,
  `OccupiedError`/`StrOccupiedError` via `try_insert_entry`.
- `akkhor` char keys/values/set elements. f64 K/V probed and
  rejected (HB9 silent truncation); struct/String generic keys
  blocked (HB11), tuple keys HB4.
- `HashBuilder` custom hasher closures + `gun BuildHasher` trait;
  random per-instance default seeding via getrandom;
  deterministic `with_hasher(kind, seed)` stays.
- Alias counts (measured, Step 3): **299 English / 140 Banglish /
  139 Bangla** impl methods (578 total; Step 2: 238/102/101, 441);
  public free functions 114 (Step 2: 38), 32 Bangla (Step 2: 12);
  hasher-kind constants 4/4/4. Generic impl methods 119 -> 126
  (Step 2 report said 120; recount of the Step 2 file gives 119).

## What Step 2 was

## Deviations and semantic differences (read before trusting parity)

1. **Type generality.** Generic `HashMap<K, V>` / `HashSet<K>` accept
   scalar word types only (`i64`/`bool`/`akkhor` char, Step 3). No
   `String` keys (HB11), struct keys (HB11), tuple keys (HB4), f64
   keys/values (silent truncation, HB9 — documented unsupported), or
   arbitrary `K: Hash + Eq` / `V` in the generic map;
   `StrHashMap`/`StrHashSet` cover owned strings as separate types.
   Upstream is fully generic over `K, V, S, A`; `S` cannot even be
   spelled here (3 type parameters, HB10).
2. **`capacity()` semantics.** Here `capacity()` reports `buckets * 7 / 8 - tombstones` —
   the maximum items before the table must grow or rehash.
   Upstream returns `items + growth_left`, documented as a lower bound on
   how many elements fit without reallocating. The two agree in spirit
   (both are "fits without reallocating" numbers at 7/8 load) but exact
   values can differ for the same insert sequence, especially after
   deletions leave tombstones. Step 7 exactness hardening
   (docs/BENCH.md): tiny tables match upstream (4 buckets /
   capacity 3, 8 / 7, 16 / 14), reserve/shrink thresholds
   match, and erase converts to EMPTY when the aligned
   group already contains an EMPTY (upstream uses a
   sliding 16-byte window). Formulas agree given equal
   buckets and tombstone count; tombstone counts after
   deletions can still differ (different hash/layout/
   probe), so exact capacity after deletions is not
   claimed. Bool-element tiny sizing differs (upstream
   min capacity depends on element size; here word-typed).
3. **Hash values are not compatible.** Upstream's default hasher is
   foldhash (`foldhash::fast::RandomState`, feature `default-hasher`),
   randomly seeded per builder. Step 3 random-seeds per instance from
   Linux getrandom (syscall 318, documented splitmix fallback) but the
   algorithm is FxHash-style rotate-xor-multiply, not foldhash. Same
   key ⇒ different hash, different bucket, different iteration order.
   Nothing that persists hashes, bucket indices, or iteration order
   can interoperate. FxHash has no HashDoS resistance worth the name;
   upstream's foldhash default is likewise documented as not
   HashDoS-resistant, but the algorithms and their collision
   behaviour are different.
4. **Iteration order is unspecified on both sides.** Upstream documents
   arbitrary order for `iter`/`keys`/`values`; Step 1 order depends on
   bucket layout under a different hash. Tests must compare as sets /
   sorted vectors, never as sequences.
5. **Hasher customisation shape.** Upstream is generic over
   `S: BuildHasher` with `with_hasher` / `with_capacity_and_hasher` /
   `hasher()`. Step 3 has a `HashBuilder` value (kind + seed + custom
   word/str closures) passed to `*_with_builder` constructors,
   `hasher()` returning a builder copy, and a `gun BuildHasher` trait
   user types can implement (bounds + dyn dispatch proven) — but a
   user BuildHasher cannot be installed into a table, and the `S`
   type parameter itself is a syntax error (HB10). Marked PARTIAL
   wherever it surfaces.
6. **Borrowed lookup.** Upstream `get<Q>` / `contains_key<Q>` /
   `remove<Q>` work through `Q: Equivalent<K>` (e.g. `&str` into a
   `HashMap<String, V>`). Step 3 has string-slice lookup inside
   `StrHashMap` / `StrHashSet` plus borrowed-key `entry_ref` by `&K`
   on the generic map/set; generic `get<Q>` for a different borrowed
   type is still inexpressible (no Hash/Eq dispatch, HB11).
7. **Memory ownership / freeing.** Explicit `free()` on every
   map/set/entry/iterator type releases table buffers and owned
   string keys (no `Drop`-equivalent; forgetting `free()` leaks,
   double-free is unsupported, handle copies alias). Marked
   PARTIAL vs upstream Drop.
8. **Probing and group scan.** Upstream probes groups of 16 buckets with
   SSE2 on x86/x86_64, NEON on aarch64, LSX on loongarch64 (nightly), or
   a word-parallel generic group elsewhere, with quadratic probing
   between groups and mirrored control bytes so a group load never reads
   out of bounds. Step 5 scans a group SWAR word-parallel
   (group-aligned, no mirror needed). Behaviour
   (find/insert/remove results) is intended to match; probe sequence,
   worst-case clustering, and speed do not. No performance parity is
   claimed in Step 1.
9. **Failure behaviour.** Upstream `reserve` panics on capacity overflow
   / allocation failure and `try_reserve` returns `TryReserveError`.
   Step 2 `try_reserve` returns `folafol<bul, TryReserveError>` with the
   CapacityOverflow/AllocError distinction (overflow is tested;
   alloc failure is not forced in tests and its reported size is
   approximate). `reserve` returns `bul` instead of panicking, and
   `insert` on allocation failure returns `nei` with the table
   unchanged. Negative `additional` is treated as 0 (upstream takes
   `usize`).
10. **Trait surface as named methods.** Step 2 implements
    `clone`/`eq`/`debug_format`/`default_empty`/`extend`/`at`
    equivalents, but Pirbaba std has no `Clone`/`Eq`/`Debug`/`Default`/
    `Index`/`FromIterator`/`Extend`/`IntoIterator` traits to implement,
    and the std `Iterator` trait's `Item = (K, V)` is blocked by the
    generic-tuple limit (HB4). Iterators expose exact
    `len`/`size_hint`/`is_empty` instead.
11. **No `&mut V` into the table (HB5).** `get_mut` copies out,
    `update(key, kaj(V) -> V)` mutates in place, `values_mut`/
    `iter_mut` copy out + `set_value` write-back, `retain`/
    `extract_if` predicates receive values by copy and cannot mutate
    them (upstream `FnMut(&K, &mut V)` can). Semantics match for pure
    predicates; aliasing-observable programs differ.
12. **No `(K, V)` tuple returns (HB4).** `get_key_value`,
    `remove_entry`, and entry `remove_entry` use out-params + `bul`.
    `try_insert` returns `folafol<V, V>` (inserted vs existing value),
    not `Result<&mut V, OccupiedError>`.

## Parity tables

### Core table engine (upstream `raw.rs` + `control/`, internal `pub(crate)`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Engine | Control bytes: 7-bit `h2` tag, `EMPTY`, `DELETED` (`control/tag.rs`) | DONE | Same scheme; scalar Pirbaba implementation. |
| Engine | Group probing over control bytes | PARTIAL | Step 5: SWAR word-parallel 16-wide group scan (two u64 loads, match masks, tzcnt); upstream SSE2/NEON/LSX or word-parallel generic, unaligned group start + mirrored ctrl. Probe sequence differs; bench docs/BENCH.md. |
| Engine | Quadratic probing between groups | PARTIAL | Group probing present; exact upstream probe sequence not replicated or claimed. |
| Engine | Mirrored/trailing control bytes for unaligned group loads | MISSING | Only needed once SIMD group loads land. Step: with SIMD. |
| Engine | Growth + rehash at 7/8 load factor | DONE | `reserve`/`with_capacity` size through the same path. |
| Engine | Tombstone deletion + same-size rehash cleanup | DONE | Cleanup rehash when tombstones dominate; exact upstream trigger thresholds not claimed. |
| Engine | `RawTable` / `RawIter` / raw bucket access (`raw.rs`, internal) | PARTIAL | Step 4: public bucket access via HashTable (get_bucket/find_bucket_index/iter_buckets); internal RawTable/RawIter types themselves not exposed. |
| Engine | SIMD group impls: SSE2, NEON, LSX, generic word-parallel (`control/group/`) | MISSING | Step 5 probe: memchr_simd exists (first-match only), no group match-mask intrinsic, no i64x4 compare (HB14). SWAR scan shipped instead. |
| Engine | `BitMask` match iteration (`control/bitmask.rs`) | MISSING | Step 5: SWAR masks iterated internally via tzcnt; no public BitMask type. |
| Engine | Allocation layout, `allocation_size` accounting | PARTIAL | Step 2: `allocation_size()` reports header+ctrl+keys+vals+owned key bytes; layout differs from upstream. |
 || Engine | Drop / free of table buffer and owned keys | PARTIAL | Explicit `free()` releases buffers + owned keys; no Drop, forgetting leaks. |
| Engine | Capacity-overflow / alloc-failure handling (`TryReserveError` path) | PARTIAL | Step 2: `try_reserve` returns `TryReserveError`; `reserve` returns `bul` instead of panicking. |
 |
### `HashMap` (`map.rs`, re-exported as `hashbrown::HashMap` and `hash_map::*`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashMap | `HashMap<K, V, S = DefaultHashBuilder, A = Global>` type | PARTIAL | Scalar `K`/`V` incl. akkhor; no `S` (HB10) / `A` type parameters. |
| HashMap | `new` | DONE | |
| HashMap | `with_capacity` | DONE | Exact resulting `capacity()` may differ; see deviation 2. |
| HashMap | `new_in` / `with_capacity_in` (allocator-api) | PARTIAL | Step 6: `hashmap_new_in`/`hashmap_with_capacity_in` word-map free fns + StrHashMap methods, HbAllocator value (not type param, HB10); table storage routes through it, counting-proven. |
| HashMap | `with_hasher` / `with_capacity_and_hasher` | PARTIAL | Kind/seed hook + Step 3 `*_with_builder` constructors; no `S` parameter (HB10). |
| HashMap | `with_hasher_in` / `with_capacity_and_hasher_in` | PARTIAL | Step 6: `hashmap_with_hasher_in`/`hashmap_with_capacity_and_hasher_in` + builder forms + StrHashMap methods. |
| HashMap | `allocator()` | PARTIAL | Step 6: `hashmap_allocator` / StrHashMap::allocator returns alias handle sharing counts/limit; global tables report kind 0. |
| HashMap | `hasher()` | PARTIAL | Step 3: returns a `HashBuilder` copy of kind/seed/custom closures. |
| HashMap | `capacity` | PARTIAL | `buckets * 7 / 8` vs upstream `items + growth_left`; see deviation 2. |
| HashMap | `len` / `is_empty` | DONE | |
| HashMap | `clear` | DONE | Keeps allocation, like upstream. |
| HashMap | `insert` → `Option<V>` old value | DONE | Scalar `K`/`V`. |
| HashMap | `get` | DONE | By key type; borrowed `get<Q>` counted under `Equivalent` below. |
| HashMap | `contains_key` | DONE | By key type. |
| HashMap | `remove` → `Option<V>` | DONE | Tombstone deletion. |
| HashMap | `get_mut` | PARTIAL | Step 2: get_mut(key, &bodlano V) copy-out + update(key, kaj(V) -> V) in place; no &mut V return (HB5). |
 || HashMap | `entry` → `Entry` (occupied/vacant) | PARTIAL | Step 2: full everyday entry completion on one unified Entry type; no Occupied/Vacant enum split. 
 || HashMap | `Entry::or_insert` | DONE | |
| HashMap | `Entry::or_insert_with` / `or_insert_with_key` / `or_insert_default` / `or_insert_entry` | PARTIAL | Step 2: first three done; `or_insert_entry` is `Entry::insert_entry` returning the old value, not an occupied entry. |
 || HashMap | `Entry::and_modify` / `and_replace_entry_with` | PARTIAL | Step 2: `modify_entry(kaj(songkhya) -> songkhya) -> bul` done (Entry return with closure param is a syntax error, HB8); StrEntry chainable; `and_replace_entry_with` missing. 
 || HashMap | `Entry::key` / `into_map`; `OccupiedEntry` full set (`get`, `get_mut`, `into_mut`, `into_entry`, `insert`, `remove`, `remove_entry`, `replace_key`, `replace_key_unchecked`, `replace_entry_with`, `into_map`, `key`) | PARTIAL | Step 2: key/get/get_mut/insert/remove/remove_entry/replace_key on the unified Entry; no separate OccupiedEntry type, no into_mut/into_entry/into_map/replace_entry_with. 
 || HashMap | `VacantEntry::insert` / `insert_entry` / `into_key` / `key` / `into_map` | PARTIAL | Step 2: insert/insert_entry/key on the unified Entry; no into_key/into_map. 
 || HashMap | `entry_ref` → `EntryRef` / `VacantEntryRef` (+ their methods) | PARTIAL | Step 3: `hashmap_entry_ref(&bodlano map, &key)` + `StrHashMap::entry_ref(&lekha)` return the unified Entry; no EntryRef/VacantEntryRef type split. |
| HashMap | `get_key_value` / `get_key_value_mut` | PARTIAL | Step 2: `get_key_value` via out-params (HB4 tuple limit); `get_key_value_mut` missing (HB5). |
 || HashMap | `get_disjoint_mut` / `get_many_mut` | PARTIAL | Step 5: arity-2 word-map free fns + StrHashMap methods, copy-out + disjoint_set2 write-back; overlap -1 vs upstream panic. |
| HashMap | `get_disjoint_unchecked_mut` / `get_many_unchecked_mut` (unsafe) | PARTIAL | Step 5: arity-2 checked-safe forms (no UB possible); overlap allowed like upstream unchecked. |
| HashMap | `get_disjoint_key_value_mut` / `get_many_key_value_mut` (+ unchecked forms) | PARTIAL | Step 7: arity-2 word-map free fns + StrHashMap methods, key/value copy-out + bucket indices; overlap -1 vs upstream panic, unchecked checked-safe. |
| HashMap | `insert_unique_unchecked` (unsafe) | PARTIAL | Step 7: `hashmap_insert_unique_unchecked` + Str method, checked-safe (duplicate stored twice, logic error, never UB); returns bul instead of (&K, &mut V). |
| HashMap | `try_insert` → `Result<&mut V, OccupiedError>`; `OccupiedError` type | PARTIAL | Step 2 `folafol<V, V>` plus Step 3 `hashmap_try_insert_entry -> folafol<V, OccupiedError<K, V>>`; no &mut return (HB5). |
 || HashMap | `remove_entry` → `Option<(K, V)>` | PARTIAL | Step 2: out-param form returning `bul` (HB4 tuple limit); semantics exact. 
 || HashMap | `reserve` | DONE | |
| HashMap | `try_reserve` → `Result<(), TryReserveError>` | PARTIAL | Step 2: `folafol<bul, TryReserveError>`; alloc-failure size is approximate and unforced in tests. |
 || HashMap | `shrink_to_fit` | DONE | |
| HashMap | `shrink_to(min_capacity)` | DONE | Step 2. Shrinking below len keeps len; never grows. |
 || HashMap | `drain` → `Drain` | DONE | Step 2: next_pair yields+removes; free() removes the rest (upstream Drain drop). 
 || HashMap | `retain` | PARTIAL | Step 2: `retain(kaj(K, V) -> bul)` returns removed count; predicate cannot mutate values (upstream FnMut(&K, &mut V)). 
 || HashMap | `extract_if` → `ExtractIf` | PARTIAL | Step 2: lazy next_pair iterator; predicate cannot mutate values. 
 || HashMap | `iter` → `Iter` | DONE | Order unspecified both sides. |
| HashMap | `keys` → `Keys` / `values` → `Values` | DONE | Order unspecified both sides. |
| HashMap | `values_mut` → `ValuesMut` / `iter_mut` → `IterMut` | PARTIAL | Step 2: copy-out next_value_mut/next_pair + set_value write-back (HB5, no &mut V). |
 || HashMap | `into_keys` → `IntoKeys` / `into_values` → `IntoValues` / owned `IntoIter` | DONE | Step 2: into_keys/into_values/into_iter transfer table ownership to the iterator. 
 || HashMap | `allocation_size` | PARTIAL | Step 2; layout accounting differs from upstream. 
 || HashMap | Iterator trait guarantees (`ExactSizeIterator`, `FusedIterator`, exact `size_hint`, `Clone`/`Debug`/`Default` on iterator types) | PARTIAL | Step 2: exact len()/size_hint()/is_empty() on iterators; no Iterator trait impl (Item=(K,V) blocked by HB4). 
 || HashMap | `Clone` | DONE | Step 2: deep copy, independent table. 
 || HashMap | `PartialEq` / `Eq` | DONE | Step 2: content eq(), hasher/buckets may differ. 
 || HashMap | `Debug` | PARTIAL | Step 2: debug_format into nijlekha, bucket order; bool prints as word, string keys quoted raw. 
 || HashMap | `Default` | DONE | Step 2: assoc default_empty() + free hashmap_default forms; no Default trait in Pirbaba std. 
 || HashMap | `Index<&Q>` (`map[&key]`, panicking) | PARTIAL | Step 2: at(key) -> bikolpo<V>; no Index trait/operator overloading in Pirbaba, no panic form. 
 || HashMap | `From<[(K, V); N]>` | PARTIAL | Step 5: from_pairs2/3 word-map + StrHashMap, duplicate key last wins. |
| HashMap | `FromIterator<(K, V)>` | PARTIAL | Step 2: no from_iter (iterator by-value param type mismatch, HB8); clone+extend cover it. |
 || HashMap | `Extend<(K, V)>` / `Extend<(&K, &V)>` / `Extend<&(K, V)>` | PARTIAL | Step 2: extend(other map) only (HB8). 
 || HashMap | `IntoIterator` for `&HashMap` / `&mut HashMap` / `HashMap` | PARTIAL | Step 2: iter/iter_mut/into_iter named methods; no for-loop protocol. 
 |
### `HashSet` (`set.rs`, re-exported as `hashbrown::HashSet` and `hash_set::*`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashSet | `HashSet<T, S = DefaultHashBuilder, A = Global>` type | PARTIAL | Scalar `T` incl. akkhor; no `S` (HB10) / `A` type parameters. |
| HashSet | `new` | DONE | |
| HashSet | `with_capacity` | DONE | Exact resulting `capacity()` may differ; see deviation 2. |
| HashSet | `new_in` / `with_capacity_in` (allocator-api) | PARTIAL | Step 6: `hashset_new_in`/`hashset_with_capacity_in` + StrHashSet methods. |
| HashSet | `with_hasher` / `with_capacity_and_hasher` | PARTIAL | Kind/seed hook + Step 3 `hashset_with_builder`; no `S` parameter (HB10). |
| HashSet | `with_hasher_in` / `with_capacity_and_hasher_in` | PARTIAL | Step 6: `hashset_with_hasher_in`/`hashset_with_capacity_and_hasher_in` + builder forms + StrHashSet methods. |
| HashSet | `allocator()` | PARTIAL | Step 6: `hashset_allocator` / StrHashSet::allocator alias handle. |
| HashSet | `hasher()` | PARTIAL | Step 3: `hashset_hasher` returns a `HashBuilder` copy. |
| HashSet | `capacity` | PARTIAL | See deviation 2. |
| HashSet | `len` / `is_empty` | DONE | |
| HashSet | `clear` | DONE | Keeps allocation, like upstream. |
| HashSet | `insert` → `bool` (newly inserted) | DONE | Scalar `T`. |
| HashSet | `contains` | DONE | By element type; borrowed `contains<Q>` counted under `Equivalent`. |
| HashSet | `remove` → `bool` | DONE | Tombstone deletion. |
| HashSet | `get` → `Option<&T>` (canonical stored element) | DONE | Step 2 (scalar element returned by value). |
 || HashSet | `get_or_insert` / `get_or_insert_with` | PARTIAL | Step 2: get_or_insert done; get_or_insert_with takes only the closure (upstream takes value + closure). 
 || HashSet | `entry` → set `Entry` / `OccupiedEntry` / `VacantEntry` (+ methods) | PARTIAL | Step 3: unified `SetEntry`/`StrSetEntry` (is_occupied/is_vacant/key/get/insert/or_insert/remove) via `hashset_entry`/`hashset_entry_ref` free functions + Str methods; no Occupied/Vacant type split. |
| HashSet | `replace` → `Option<T>` / `take` → `Option<T>` | DONE | Step 2. |
 || HashSet | `insert_unique_unchecked` (unsafe) | PARTIAL | Step 7: `hashset_insert_unique_unchecked` + Str method, checked-safe like map form. |
| HashSet | `reserve` | DONE | |
| HashSet | `try_reserve` → `Result<(), TryReserveError>` | PARTIAL | Step 2: folafol<bul, TryReserveError>. |
 || HashSet | `shrink_to_fit` | DONE | Present since Step 1 (row was stale); verified Step 2. 
 || HashSet | `shrink_to(min_capacity)` | DONE | Step 2. 
 || HashSet | `drain` → `Drain` | DONE | Step 2: next yields+removes; free() removes the rest. 
 || HashSet | `retain` | DONE | Step 2: retain(kaj(K) -> bul) returns removed count. 
 || HashSet | `extract_if` → `ExtractIf` | DONE | Step 2: lazy next iterator. 
 || HashSet | `iter` → `Iter` | DONE | Order unspecified both sides. |
| HashSet | Owned `IntoIter` | DONE | Step 2: into_iter transfers ownership. |
 || HashSet | `difference` → `Difference` | PARTIAL | Step 3: `hashset_difference` free function (HB7) + `StrHashSet::difference` method, one `SetAlgebra`/`StrSetAlgebra` handle for all four ops; exact remaining len (stronger than upstream size_hint). |
| HashSet | `symmetric_difference` → `SymmetricDifference` | PARTIAL | Step 3: `hashset_symmetric_difference` + Str method; see `difference` row. |
| HashSet | `intersection` → `Intersection` | PARTIAL | Step 3: `hashset_intersection` + Str method; see `difference` row. |
| HashSet | `union` → `Union` | PARTIAL | Step 3: `hashset_union` + Str method; see `difference` row. |
| HashSet | `is_disjoint` | PARTIAL | Step 3: `hashset_is_disjoint` free function + Str method; semantics exact incl. empty/self. |
| HashSet | `is_subset` / `is_superset` | PARTIAL | Step 3: `hashset_is_subset`/`hashset_is_superset` free functions + Str methods; semantics exact incl. empty/self. |
| HashSet | `allocation_size` | PARTIAL | Step 2; layout accounting differs. |
 || HashSet | Iterator trait guarantees (`ExactSizeIterator`, `FusedIterator`, `Clone`/`Debug`/`Default` on iterator and set-algebra types) | PARTIAL | Step 2: exact len()/size_hint()/is_empty(); no Iterator trait impl. 
 || HashSet | `Clone` | DONE | Step 2: deep copy. 
 || HashSet | `PartialEq` / `Eq` | DONE | Step 2: content eq(). 
 || HashSet | `Debug` | PARTIAL | Step 2: debug_format into nijlekha, bucket order. 
 || HashSet | `Default` | DONE | Step 2: assoc default_empty() + free hashset_default forms. 
 || HashSet | `From<HashMap<T, (), S, A>>` | PARTIAL | Step 7: `hashset_from_map` + `StrHashSet::from_map` copying forms (upstream adopts table O(1) and consumes map; source unchanged here). |
| HashSet | `From<[T; N]>` / `FromIterator<T>` | PARTIAL | Step 2: no from_iter (HB8); array form missing. |
 || HashSet | `Extend<T>` / `Extend<&T>` | PARTIAL | Step 2: extend(other set) only (HB8). 
 || HashSet | `BitOrAssign` / `BitAndAssign` / `BitXorAssign` / `SubAssign` (`\|=`, `&=`, `^=`, `-=`) | PARTIAL | Step 3: `hashset_*_assign` free functions + Str `*_assign` methods returning changed count; no operator overloading in Pirbaba. Self-assign exact. |
| HashSet | `IntoIterator` for `&HashSet` / `HashSet` | PARTIAL | Step 2: iter/into_iter named methods; no for-loop protocol. |
 |
### `HashTable` (`table.rs`, re-exported as `hashbrown::HashTable` and `hash_table::*`)

The whole low-level table API — caller supplies hashes and equality.
Step 4 covers it as `HashTable` word-element free functions + `StrHashTable`
methods (HB7); grouping is by function family. Upstream table.rs
has 60 pub fns (41 HashTable, 5 Entry, 7 OccupiedEntry,
2 VacantEntry, 1 AbsentEntry, 4 iterator `iter()`); every one is
named in a row below.

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashTable | `HashTable<T, A = Global>` type; `new` / `with_capacity` | PARTIAL | Step 4: `hashtable_new`/`hashtable_with_capacity` free functions + `StrHashTable::new/with_capacity`; no allocator parameter. |
| HashTable | `new_in` / `with_capacity_in` / `allocator()` | PARTIAL | Step 6: `hashtable_new_in`/`hashtable_with_capacity_in`/`hashtable_allocator` + StrHashTable methods. |
| HashTable | `find` / `find_mut` (hash + eq closure) | PARTIAL | Step 4: `hashtable_find`/`hashtable_find_mut` copy-out + `hashtable_update`/`set_bucket` write-back (HB5); Str find/find_mut/update out-param. Eq closure word-typed (generic) / `&lekha` (Str). |
| HashTable | `find_entry` → `Entry` | PARTIAL | Step 4: `folafol<TableOccupiedEntry, TableAbsentEntry>` (upstream `Result<OccupiedEntry, AbsentEntry>` shape kept). |
| HashTable | `entry` (hash, eq, hasher closures) → `Entry` / `OccupiedEntry` / `VacantEntry` / `AbsentEntry` (+ `insert`/`or_insert`/`or_insert_with`/`and_modify`/`into_table`; Occupied `remove`/`get`/`get_mut`/`into_mut`/`bucket_index`/`replace_entry_with`; Vacant `insert`/`into_table`; Absent `into_table`) | PARTIAL | Step 4: unified TableEntry + split occupied/vacant/absent handles, free functions (HB7) / Str methods; `remove` out-param instead of `(T, VacantEntry)` tuple (HB4); Str and_modify/replace_entry_with take replacement value (closure-returning-string inexpressible). |
| HashTable | `get_bucket_entry` / `get_bucket_entry_unchecked` (unsafe) | PARTIAL | Step 4: checked form `folafol<Occupied, Absent>`; unchecked form stays bounds/occupancy checked (absent-state entry on invalid index) — no UB surface. |
| HashTable | `get_bucket` / `get_bucket_mut` (+ `get_bucket_unchecked` / `get_bucket_unchecked_mut` unsafe forms) | PARTIAL | Step 4: copy-out + `set_bucket` write-back (HB5); unchecked forms checked-safe (zero/mittha on invalid index). |
| HashTable | `find_bucket_index` | PARTIAL | Step 4: `bikolpo<songkhya>`; index valid only until resize/insert/remove (upstream caveat). Bucket indices never compared differentially (layout not proven identical). |
| HashTable | `insert_unique` (hash, value, hasher closure) | PARTIAL | Step 4: no duplicate check (upstream contract; duplicates stored, differential-proven); returns occupied-entry handle, absent-state on alloc failure instead of panic. |
| HashTable | `clear` / `shrink_to_fit(hasher)` / `shrink_to(min_capacity, hasher)` | PARTIAL | Step 4: growth hasher recomputes + re-stores caller hashes on rehash; exact capacity values may differ from upstream. |
| HashTable | `reserve(additional, hasher)` / `try_reserve(additional, hasher)` | PARTIAL | Step 4: reserve returns `bul` (upstream panics on failure); try_reserve reuses TryReserveError. |
| HashTable | `num_buckets` / `capacity` / `len` / `is_empty` | PARTIAL | Step 4: free functions / Str methods; capacity = buckets*7/8 - tombstones, may differ from upstream. |
| HashTable | `iter` → `Iter` / `iter_mut` → `IterMut` / `unsafe_iter` → `UnsafeIter` / `iter_buckets` → `IterBuckets` (+ `IterMut::iter`/`UnsafeIter::iter`/`IntoIter::iter`/`Drain::iter`) | PARTIAL | Step 4: copy-out iterators + bucket/set write-back; unsafe_iter yields copies, no NonNull pointers. |
| HashTable | `iter_hash` → `IterHash` / `iter_hash_mut` → `IterHashMut` / `iter_hash_buckets` → `IterHashBuckets` | PARTIAL | Step 4: exact stored-full-hash iteration (stronger than upstream may-match h2 candidates the caller must validate); differential filters oracle candidates by recomputed hash. |
| HashTable | `retain` / `drain` → `Drain` / `extract_if` → `ExtractIf` | PARTIAL | Step 4: retain returns removed count (upstream `()`); drain free() removes rest; extract_if predicate word/`&lekha` typed. |
| HashTable | `get_disjoint_mut` / `get_many_mut` (deprecated) / `get_disjoint_unchecked_mut` / `get_many_unchecked_mut` (deprecated) | PARTIAL | Step 4: arity-2 equivalents only (upstream const-generic N, HB4/HB5): copy-out + bucket indices + found mask; overlap returns -1 (upstream panics), unchecked forms checked-safe. |
| HashTable | `allocation_size` | PARTIAL | Step 4: header+ctrl+keys+vals+owned element bytes; layout differs from upstream. |
| HashTable | `Clone` (+`clone_from`) / `Debug` / `Default` / `IntoIterator` (`&`, `&mut`, owned) + iterator guarantees (ExactSize/Fused/Clone/Default/Debug per iterator type) | PARTIAL | Step 4: named clone/debug_format/default/into_iter equivalents (no trait impls, clone_from Step 5, no for-loop protocol); iterator remaining/clone where upstream has them; eq is a Pirbaba addition (upstream HashTable has no Eq). |

### Raw entry API (`raw_entry.rs`, feature `raw-entry`, on by default; deprecated upstream)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| RawEntry | `HashMap::raw_entry` → `RawEntryBuilder` / `raw_entry_mut` → `RawEntryBuilderMut` | PARTIAL | Step 6: `hashmap_raw_entry(_mut)` word-map free fns + Str mirrors; builders allocate a handle buffer (upstream stack value). |
| RawEntry | Builder lookups: `from_key` / `from_key_hashed_nocheck` / `from_hash` (both builders) | PARTIAL | Step 6: all three, word + Str; immutable builder copy-out via out-params (HB4); nocheck contract documented (wrong hash = logic error, vacant/duplicate/lost-after-resize). |
| RawEntry | `RawEntryMut` enum; `or_insert` / `or_insert_with` / `and_modify` / `and_replace_entry_with` | PARTIAL | Step 6: unified handle + split() folafol; or_insert_with maker `kaj(key)->val` (tuple maker HB4); and_modify cannot mutate key; and_replace splits into f + keep closures (HB15). |
| RawEntry | `RawOccupiedEntryMut` methods (`key`, `key_mut`, `into_key`, `get`, `get_mut`, `into_mut`, `get_key_value`, `get_key_value_mut`, `into_key_value`, `insert`, `insert_key`, `remove`, `remove_entry`, `replace_entry_with`) | PARTIAL | Step 6: word + Str occupied handles; copy-out/out-params instead of &mut (HB5); insert_key no rehash like upstream. |
| RawEntry | `RawVacantEntryMut::insert` / `insert_hashed_nocheck` / `insert_with_hasher` | PARTIAL | Step 6: word + Str vacant handles; insert recomputes hash, nocheck trusts supplied hash, insert_with_hasher hasher used on growth rehash. |

### rustc-internal entry API (`rustc_entry.rs`, feature `rustc-internal-api`, off by default)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| RustcEntry | `HashMap::rustc_entry` → `RustcEntry`; `rustc_try_insert` | PARTIAL | Step 7: `hashmap_rustc_entry(_ref)`/`hashmap_rustc_try_insert` + Str mirrors; vacant creation reserves 1 like upstream. |
| RustcEntry | `RustcOccupiedEntry` / `RustcVacantEntry` (+ methods: `or_insert`, `or_insert_with`, `and_modify`, `or_insert_default`, `key`, `get`, `get_mut`, `into_mut`, `insert`, `insert_entry`, `remove`, `remove_entry`, `into_key`) | PARTIAL | Step 7: word + Str unified handles + split(); copy-out/out-params (HB4/HB5), and_modify returns bul, or_insert_with maker receives key. |
| RustcEntry | `RustcOccupiedError` type | PARTIAL | Step 7: word + Str error handles with entry()/key()/value(). |
| RustcEntry | `rustc_iter` on entry types | PARTIAL | Step 7: rustc_iter on entry/occupied/vacant, word + Str. |

### Hasher, equivalence, errors (`hasher.rs`, `lib.rs`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Hasher | `DefaultHashBuilder` (foldhash `RandomState`, feature `default-hasher`) | PARTIAL | FxHash-style default, Step 3 random-seeded per instance (getrandom); different hashes. Exact foldhash: later step, if ever. |
| Hasher | `DefaultHasher` (`Hasher` impl: `write`, `write_u8`…`write_i128`, `finish`; nightly `write_str`/`write_length_prefix`) | PARTIAL | Public Pirbaba hash functions for ints/strings; no `Hasher`-trait-shaped incremental writer. Step 2+. |
| Hasher | Custom `S: BuildHasher` type parameter on `HashMap`/`HashSet` | PARTIAL | Step 3: HashBuilder closures + `gun BuildHasher` trait; no `S` type parameter (HB10), user impls not installable into a table. |
| Hasher | Random per-builder seeding (foldhash `RandomState`) | PARTIAL | Step 3: default constructors/`HashBuilder::new` seed from Linux getrandom (syscall 318, documented fallback); algorithm is FxHash-style, not foldhash. Deterministic `with_hasher(kind, seed)` stays. |
| Equivalent | `Equivalent<K>` trait (re-exported from `equivalent` crate; blanket `Borrow` impl) + borrowed `get<Q>`/`contains_key<Q>`/`remove<Q>`/`contains<Q>` | PARTIAL | String-slice lookup in Str* types + Step 3 entry_ref by &K; generic get<Q> still inexpressible (HB11). |
| Errors | `TryReserveError` (`CapacityOverflow` / `AllocError { layout }`, `Display` + `Error`) | PARTIAL | Step 2: enum with CapacityOverflow / AllocError(size) + is_* / alloc_size methods; no Display/Error trait. |
 |
### Rayon parallel iteration (`external_trait_impls/rayon/`, feature `rayon`, off by default)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Rayon | Map: `ParIter` / `ParKeys` / `ParValues` / `ParIterMut` / `ParValuesMut` / `IntoParIter` / `ParDrain`; `par_keys` / `par_values` / `par_values_mut` / `par_drain` / `par_eq` | MISSING | Needs a Pirbaba parallelism story. Later step. |
| Rayon | Set: `ParIter` / `IntoParIter` / `ParDrain` / `ParUnion` / `ParIntersection` / `ParDifference` / `ParSymmetricDifference`; `par_union` / `par_intersection` / `par_difference` / `par_symmetric_difference` / `par_is_disjoint` / `par_is_subset` / `par_is_superset` / `par_eq` / `par_drain` | MISSING | Later step. |
| Rayon | Table: `ParIter` / `ParIterMut` / `IntoParIter` / `ParDrain`; `par_drain` | MISSING | Later step. |
| Rayon | `ParallelExtend` / `FromParallelIterator` impls (map/set) | MISSING | Later step. |

### Serde (`external_trait_impls/serde.rs`, feature `serde`, off by default)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Serde | `Serialize` / `Deserialize` for `HashMap` | MISSING | Needs a Pirbaba serde-equivalent first. Later step. |
| Serde | `Serialize` / `Deserialize` for `HashSet` | MISSING | Later step. |

### Crate surface (`lib.rs`, `macros.rs`, features)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Crate | Module layout: `hash_map` / `hash_set` / `hash_table` modules + crate-root re-exports | PARTIAL | Same type names at the top level; no module-for-module mirror. |
| Crate | Generic `K: Hash + Eq`, any `V` (struct/tuple/`String` keys in the generic map) | PARTIAL | Scalar word types + akkhor char (Step 3); f64 truncates silently (HB9), struct/String keys blocked (HB11), tuple HB4. |
| Crate | Allocator type parameter `A: Allocator` (`Global` default, `allocator-api2`) | PARTIAL | Step 6: HbAllocator value object (global/counting-limiting/custom callbacks) instead of type parameter (HB10); clone aliases shared state like &A; allocator must outlive tables. |
| Crate | Macros | MISSING | Upstream exports no collection macro at 0.17.2 (only the internal `cfg_select!` fallback in `macros.rs`); nothing user-facing to copy yet. |
| Crate | Feature flags (`default-hasher`, `inline-more`, `allocator-api2`, `equivalent`, `raw-entry`, `serde`, `rayon`, `nightly`, `rustc-internal-api`, `rustc-dep-of-std`) | MISSING | No feature system in Step 1; gated items inventoried above. |
| Crate | `no_std` + `alloc`-only operation; nightly specialisation paths | MISSING | Pirbaba runtime assumptions differ; not claimed. |

## Pirbaba-side additions (no upstream counterpart, not counted above)

- `StrHashMap` (`String` → `i64`) and `StrHashSet` (`String`): the full
  Step 1 + Step 2 everyday surface with owned key copies and
  string-slice lookup. Upstream covers this ground through generic
  `K = String` plus `Equivalent` borrowed lookup, which scalar
  generics cannot express.
- Public FxHash-style hash functions for integers and strings, and the
  hasher-selection/seed hook.
- Trilingual English/Banglish/Bangla aliases (counts in the summary).

## Step 7 does NOT cover

Everything marked MISSING or PARTIAL above, in plain terms:

- **No rayon** parallel iterators and **no serde** impls (probe:
  no Pirbaba serde-equivalent / parallel story on 0.13.1).
- **No allocator type parameter**: HbAllocator is a value object;
  transient entry/iterator handles stay global (lean forms avoid
  them), allocator must outlive its tables.
- **No generic `get<Q>` borrowed lookup** (`Equivalent`) beyond
  string-slice lookup in the Str* types and `entry_ref` by `&K`;
  **no struct/tuple/`String` keys** in the generic map (HB4/HB11);
  **no f64 keys/values** (HB9 silent truncation, unsupported).
- **No SIMD** group probing (SSE2/NEON/LSX) and no word-parallel generic
  group; scalar scan only. No performance parity claim.
- **No map `get_many`/`get_disjoint_mut`** family (HB4/HB5; the
  HashTable arity-2 equivalents shipped in Step 4), no
  `get_key_value_mut`, no `and_replace_entry_with`, no separate
  map `OccupiedEntry`/`VacantEntry`/`EntryRef` types (unified
  handles; HashTable split handles shipped), no map
  `bucket_index`/`find_bucket_index`.
- **No trait impls** for Clone/Eq/Debug/Default/Index/Extend
  (named-method equivalents only, deviation 10), no
  `From<[(K, V); N]>` array construction, no panicking `Index`,
  no extend_iter/from_iter (HB8).
- **No exact foldhash**: hash values, bucket placement, and iteration
  order differ from upstream; random seeding matches upstream's
  posture, not its algorithm. No `S: BuildHasher` type parameter
  (HB10); user BuildHasher impls cannot be installed into a table.
- **No trilingual generic methods** (HB7 cap); generic algebra/entry
  are free functions with trilingual free-function aliases.
- **No Drop**: explicit `free()` only (deviation 7).
- **No macros and no feature flags.**
- **No registry publish/signing** (separate user gate).

## Proposed Step 4+ ordering

Ordered by consumer pain first, upstream-completeness second. Each step
is a gate: counted tests plus a differential check against real
hashbrown for the newly covered rows, and this file updated in the same
change.

1. **Freeze + registry publish/signing** (user gate; needs signing seed).
2. **Raw entry / rustc entry** (deprecated upstream; HashTable entry
   may make a shape fall out) — only if a consumer appears.
3. **Performance and exactness.** SIMD group probing (SSE2 first on
   x86_64, then NEON) with mirrored control bytes and `BitMask`
   iteration · exact upstream probe sequence if benchmarks justify
   it · foldhash-compatible default hasher if hash-value
   compatibility ever becomes a requirement (it is not one today) ·
   bench vs upstream.
4. **Generality remainder if HB fixes land in a release** — trilingual
   generic aliases after an HB7 fix, assoc constructors / `gopon`
   fields after HB1/HB2, struct/String keys after HB11, `S` parameter
   after HB10, f64 after HB9.
5. **Later / only if a consumer appears.** Allocator API (`*_in`,
   `allocator()`) · raw entry API (deprecated upstream — prefer
   `HashTable`) · rustc-internal entry API · rayon parallel iteration ·
   serde impls · unsafe unchecked variants · feature-flag system ·
   `no_std` story.

## Maintenance rule

When a step lands, flip its rows in this file in the same change and
recompute the summary from the rows. A row moves to DONE only when a
counted test exercises the upstream-shaped semantics; "written" is not
"done", and grouped rows move only when every named item in the row is
covered (otherwise split the row). Steps 2-4 kept the Step 1 denominator
(154) with no row splits, so fractions stay comparable.
