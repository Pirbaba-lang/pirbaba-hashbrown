# pirbaba-hashbrown — parity with rust-lang/hashbrown

Step 2 parity inventory (same 154-row denominator as Step 1). This document is the honest ledger: what the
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

## Summary (Step 2)

Of the **154 inventoried rows** in the tables below (same denominator
as Step 1; no rows added, removed, or split):

- **DONE: 42 / 154 (27%)** (Step 1: 25)
- **PARTIAL: 48 / 154 (31%)** (Step 1: 21)
- **MISSING: 64 / 154 (42%)** (Step 1: 108)

DONE + PARTIAL together: 90 / 154 (58%) (Step 1: 46 / 154, 30%).

Read the summary as coverage of the inventoried rows only. Most missing
rows are whole upstream subsystems (`HashTable`, raw entry, rayon, serde,
allocator API, set algebra) not yet attempted. Many PARTIAL rows are
Step 2 everyday-surface items whose semantics match but whose shape is
forced by the language (out-params instead of `(K, V)` tuples, HB4;
copy-out/`update` instead of `&mut V`, HB5; named methods instead of
trait impls).

## What Step 2 is

Step 1 core (own SwissTable-spirit table, generic scalar
`HashMap<K, V>` / `HashSet<K>`, `StrHashMap` / `StrHashSet`, entry,
iteration, FxHash-style hasher with kind+seed hook) plus the everyday
surface on all four types where it applies:

- `get_mut` (copy-out) + `update(key, kaj(V) -> V)`, `at`,
  `get_key_value` / `remove_entry` (out-params), `try_insert`
  (`folafol<V, V>`), `insert_entry`.
- Entry completion: `or_insert_with`, `or_insert_with_key`,
  `or_insert_default`, `modify_entry` (bul; StrEntry chainable), entry `get_mut`,
  `insert_entry`, `remove_entry`, `replace_key`.
- `drain` / `retain` / `extract_if` (lazy iterators; drain `free()`
  removes the rest, extract_if `free()` keeps unvisited entries).
- `values_mut` / `iter_mut` (copy-out + `set_value` write-back),
  `into_iter` / `into_keys` / `into_values` (ownership transfer),
  iterator `len` / `size_hint` / `is_empty` (exact).
- `shrink_to`, `try_reserve` returning `folafol<bul, TryReserveError>`
  (CapacityOverflow vs AllocError), `allocation_size`.
- Trait-surface equivalents as named methods: `clone`, `eq`,
  `debug_format`, `default_empty`, `extend` (no
  extend_iter/from_iter, HB8).
- Set `get` / `replace` / `take` / `get_or_insert(_with)`.
- Trilingual aliases for every new public item, plus Step 1 alias
  gaps closed (Bangla iteration/reserve/free aliases).

Alias counts (measured in src/lib.prr, Step 2): **238 English /
102 Banglish / 101 Bangla** impl methods (441 total; Step 1:
108/60/34, 202 total); public free functions 38 total (Step 1:
26 by the same count, excluding `hb_*` internals), 12 of them
Bangla (Step 1: 8); hasher-kind constants 3 / 3 / 3. Generic
types are English-only because the 129th generic impl method
is a bare syntax error on Pirbaba 0.13.1 (HB7); trilingual
aliases live on the concrete Str* types. Overall coverage is
partial 1:1:1, not complete.

## Deviations and semantic differences (read before trusting parity)

1. **Type generality.** Generic `HashMap<K, V>` / `HashSet<K>` accept
   scalar word types only (`i64`/`bool`). No `String` keys, struct keys,
   tuple keys, or arbitrary `K: Hash + Eq` / `V` in the generic map;
   `StrHashMap`/`StrHashSet` cover owned strings as separate types.
   Upstream is fully generic over `K, V, S, A`.
2. **`capacity()` semantics.** Here `capacity()` reports `buckets * 7 / 8 - tombstones` —
   the maximum items before the table must grow or rehash.
   Upstream returns `items + growth_left`, documented as a lower bound on
   how many elements fit without reallocating. The two agree in spirit
   (both are "fits without reallocating" numbers at 7/8 load) but exact
   values can differ for the same insert sequence, especially after
   deletions leave tombstones. Do not assert exact upstream capacity
   numbers against this implementation.
3. **Hash values are not compatible.** Upstream's default hasher is
   foldhash (`foldhash::fast::RandomState`, feature `default-hasher`),
   randomly seeded per builder. Step 1 uses a deterministic FxHash-style
   rotate-xor-multiply. Same key ⇒ different hash, different bucket,
   different iteration order. Nothing that persists hashes, bucket
   indices, or iteration order can interoperate. FxHash also has no
   HashDoS resistance worth the name; upstream's foldhash default is
   likewise documented as not HashDoS-resistant, but the algorithms and
   their collision behaviour are different.
4. **Iteration order is unspecified on both sides.** Upstream documents
   arbitrary order for `iter`/`keys`/`values`; Step 1 order depends on
   bucket layout under a different hash. Tests must compare as sets /
   sorted vectors, never as sequences.
5. **Hasher customisation shape.** Upstream is generic over
   `S: BuildHasher` with `with_hasher` / `with_capacity_and_hasher` /
   `hasher()`. Step 1 has a selection/seed hook and public hash
   functions, not a `BuildHasher`-equivalent trait a user type can
   implement. Marked PARTIAL wherever it surfaces.
6. **Borrowed lookup.** Upstream `get<Q>` / `contains_key<Q>` /
   `remove<Q>` work through `Q: Equivalent<K>` (e.g. `&str` into a
   `HashMap<String, V>`). Step 1 has that only inside `StrHashMap` /
   `StrHashSet` (lookup by string slice); the generic scalar map looks up
   by the key type itself.
7. **Memory ownership / freeing.** Explicit `free()` on every
   map/set/entry/iterator type releases table buffers and owned
   string keys (no `Drop`-equivalent; forgetting `free()` leaks,
   double-free is unsupported, handle copies alias). Marked
   PARTIAL vs upstream Drop.
8. **Probing and group scan.** Upstream probes groups of 16 buckets with
   SSE2 on x86/x86_64, NEON on aarch64, LSX on loongarch64 (nightly), or
   a word-parallel generic group elsewhere, with quadratic probing
   between groups and mirrored control bytes so a group load never reads
   out of bounds. Step 1 scans a group scalar-ly in Pirbaba. Behaviour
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
| Engine | Group probing over control bytes | PARTIAL | Scalar group scan; upstream scans 16-wide groups (SSE2/NEON/LSX) or word-parallel generic. SIMD step later. |
| Engine | Quadratic probing between groups | PARTIAL | Group probing present; exact upstream probe sequence not replicated or claimed. |
| Engine | Mirrored/trailing control bytes for unaligned group loads | MISSING | Only needed once SIMD group loads land. Step: with SIMD. |
| Engine | Growth + rehash at 7/8 load factor | DONE | `reserve`/`with_capacity` size through the same path. |
| Engine | Tombstone deletion + same-size rehash cleanup | DONE | Cleanup rehash when tombstones dominate; exact upstream trigger thresholds not claimed. |
| Engine | `RawTable` / `RawIter` / raw bucket access (`raw.rs`, internal) | MISSING | Internal upstream; no public raw-table surface in Step 1. Step: with `HashTable`. |
| Engine | SIMD group impls: SSE2, NEON, LSX, generic word-parallel (`control/group/`) | MISSING | Needs Pirbaba SIMD/FFI story first. Later step. |
| Engine | `BitMask` match iteration (`control/bitmask.rs`) | MISSING | Part of the SIMD group machinery. Later step. |
| Engine | Allocation layout, `allocation_size` accounting | PARTIAL | Step 2: `allocation_size()` reports header+ctrl+keys+vals+owned key bytes; layout differs from upstream. |
 || Engine | Drop / free of table buffer and owned keys | PARTIAL | Explicit `free()` releases buffers + owned keys; no Drop, forgetting leaks. |
| Engine | Capacity-overflow / alloc-failure handling (`TryReserveError` path) | PARTIAL | Step 2: `try_reserve` returns `TryReserveError`; `reserve` returns `bul` instead of panicking. |
 |
### `HashMap` (`map.rs`, re-exported as `hashbrown::HashMap` and `hash_map::*`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashMap | `HashMap<K, V, S = DefaultHashBuilder, A = Global>` type | PARTIAL | Scalar `K`/`V` only; no `S`/`A` type parameters. |
| HashMap | `new` | DONE | |
| HashMap | `with_capacity` | DONE | Exact resulting `capacity()` may differ; see deviation 2. |
| HashMap | `new_in` / `with_capacity_in` (allocator-api) | MISSING | No allocator parameter. Later step, if ever. |
| HashMap | `with_hasher` / `with_capacity_and_hasher` | PARTIAL | Seed/selection hook only; no `BuildHasher` trait. Step 2+. |
| HashMap | `with_hasher_in` / `with_capacity_and_hasher_in` | MISSING | Allocator + hasher constructors. Later step. |
| HashMap | `allocator()` | MISSING | No allocator surface. Later step. |
| HashMap | `hasher()` | PARTIAL | Hook state is not an upstream-shaped builder value. Step 2+. |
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
 || HashMap | `entry_ref` → `EntryRef` / `VacantEntryRef` (+ their methods) | MISSING | Borrowed-key entry. Step 3+. |
| HashMap | `get_key_value` / `get_key_value_mut` | PARTIAL | Step 2: `get_key_value` via out-params (HB4 tuple limit); `get_key_value_mut` missing (HB5). |
 || HashMap | `get_disjoint_mut` / `get_many_mut` | MISSING | Multi-key mutable lookup. Step 3+. |
| HashMap | `get_disjoint_unchecked_mut` / `get_many_unchecked_mut` (unsafe) | MISSING | Unsafe variants. Later step, if ever. |
| HashMap | `get_disjoint_key_value_mut` / `get_many_key_value_mut` (+ unchecked forms) | MISSING | Step 3+. |
| HashMap | `insert_unique_unchecked` (unsafe) | MISSING | Later step, if ever. |
| HashMap | `try_insert` → `Result<&mut V, OccupiedError>`; `OccupiedError` type | PARTIAL | Step 2: `folafol<V, V>` — thik(inserted) / bhul(existing); no OccupiedError type or &mut return (HB5). |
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
 || HashMap | `From<[(K, V); N]>` | MISSING | Step 2/3. |
| HashMap | `FromIterator<(K, V)>` | PARTIAL | Step 2: no from_iter (iterator by-value param type mismatch, HB8); clone+extend cover it. |
 || HashMap | `Extend<(K, V)>` / `Extend<(&K, &V)>` / `Extend<&(K, V)>` | PARTIAL | Step 2: extend(other map) only (HB8). 
 || HashMap | `IntoIterator` for `&HashMap` / `&mut HashMap` / `HashMap` | PARTIAL | Step 2: iter/iter_mut/into_iter named methods; no for-loop protocol. 
 |
### `HashSet` (`set.rs`, re-exported as `hashbrown::HashSet` and `hash_set::*`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashSet | `HashSet<T, S = DefaultHashBuilder, A = Global>` type | PARTIAL | Scalar `T` only; no `S`/`A` type parameters. |
| HashSet | `new` | DONE | |
| HashSet | `with_capacity` | DONE | Exact resulting `capacity()` may differ; see deviation 2. |
| HashSet | `new_in` / `with_capacity_in` (allocator-api) | MISSING | Later step, if ever. |
| HashSet | `with_hasher` / `with_capacity_and_hasher` | PARTIAL | Seed/selection hook only. Step 2+. |
| HashSet | `with_hasher_in` / `with_capacity_and_hasher_in` | MISSING | Later step. |
| HashSet | `allocator()` | MISSING | Later step. |
| HashSet | `hasher()` | PARTIAL | See `HashMap::hasher`. Step 2+. |
| HashSet | `capacity` | PARTIAL | See deviation 2. |
| HashSet | `len` / `is_empty` | DONE | |
| HashSet | `clear` | DONE | Keeps allocation, like upstream. |
| HashSet | `insert` → `bool` (newly inserted) | DONE | Scalar `T`. |
| HashSet | `contains` | DONE | By element type; borrowed `contains<Q>` counted under `Equivalent`. |
| HashSet | `remove` → `bool` | DONE | Tombstone deletion. |
| HashSet | `get` → `Option<&T>` (canonical stored element) | DONE | Step 2 (scalar element returned by value). |
 || HashSet | `get_or_insert` / `get_or_insert_with` | PARTIAL | Step 2: get_or_insert done; get_or_insert_with takes only the closure (upstream takes value + closure). 
 || HashSet | `entry` → set `Entry` / `OccupiedEntry` / `VacantEntry` (+ methods) | MISSING | Set entry API not in Step 1. Step 3. |
| HashSet | `replace` → `Option<T>` / `take` → `Option<T>` | DONE | Step 2. |
 || HashSet | `insert_unique_unchecked` (unsafe) | MISSING | Later step, if ever. |
| HashSet | `reserve` | DONE | |
| HashSet | `try_reserve` → `Result<(), TryReserveError>` | PARTIAL | Step 2: folafol<bul, TryReserveError>. |
 || HashSet | `shrink_to_fit` | DONE | Present since Step 1 (row was stale); verified Step 2. 
 || HashSet | `shrink_to(min_capacity)` | DONE | Step 2. 
 || HashSet | `drain` → `Drain` | DONE | Step 2: next yields+removes; free() removes the rest. 
 || HashSet | `retain` | DONE | Step 2: retain(kaj(K) -> bul) returns removed count. 
 || HashSet | `extract_if` → `ExtractIf` | DONE | Step 2: lazy next iterator. 
 || HashSet | `iter` → `Iter` | DONE | Order unspecified both sides. |
| HashSet | Owned `IntoIter` | DONE | Step 2: into_iter transfers ownership. |
 || HashSet | `difference` → `Difference` | MISSING | Set algebra. Step 3. |
| HashSet | `symmetric_difference` → `SymmetricDifference` | MISSING | Step 3. |
| HashSet | `intersection` → `Intersection` | MISSING | Step 3. |
| HashSet | `union` → `Union` | MISSING | Step 3. |
| HashSet | `is_disjoint` | MISSING | Step 3. |
| HashSet | `is_subset` / `is_superset` | MISSING | Step 3. |
| HashSet | `allocation_size` | PARTIAL | Step 2; layout accounting differs. |
 || HashSet | Iterator trait guarantees (`ExactSizeIterator`, `FusedIterator`, `Clone`/`Debug`/`Default` on iterator and set-algebra types) | PARTIAL | Step 2: exact len()/size_hint()/is_empty(); no Iterator trait impl. 
 || HashSet | `Clone` | DONE | Step 2: deep copy. 
 || HashSet | `PartialEq` / `Eq` | DONE | Step 2: content eq(). 
 || HashSet | `Debug` | PARTIAL | Step 2: debug_format into nijlekha, bucket order. 
 || HashSet | `Default` | DONE | Step 2: assoc default_empty() + free hashset_default forms. 
 || HashSet | `From<HashMap<T, (), S, A>>` | MISSING | Step 3+. |
| HashSet | `From<[T; N]>` / `FromIterator<T>` | PARTIAL | Step 2: no from_iter (HB8); array form missing. |
 || HashSet | `Extend<T>` / `Extend<&T>` | PARTIAL | Step 2: extend(other set) only (HB8). 
 || HashSet | `BitOrAssign` / `BitAndAssign` / `BitXorAssign` / `SubAssign` (`\|=`, `&=`, `^=`, `-=`) | MISSING | In-place set algebra. Step 3. |
| HashSet | `IntoIterator` for `&HashSet` / `HashSet` | PARTIAL | Step 2: iter/into_iter named methods; no for-loop protocol. |
 |
### `HashTable` (`table.rs`, re-exported as `hashbrown::HashTable` and `hash_table::*`)

The whole low-level table API — caller supplies hashes and equality —
is out of Step 1. Every row is missing; grouping is by function family.

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| HashTable | `HashTable<T, A = Global>` type; `new` / `with_capacity` | MISSING | Step 4. |
| HashTable | `new_in` / `with_capacity_in` / `allocator()` | MISSING | Allocator surface. Later step. |
| HashTable | `find` / `find_mut` (hash + eq closure) | MISSING | Step 4. |
| HashTable | `find_entry` → `Entry` | MISSING | Step 4. |
| HashTable | `entry` (hash, eq, hasher closures) → `Entry` / `OccupiedEntry` / `VacantEntry` / `AbsentEntry` (+ methods incl. `or_insert`, `and_modify`, `into_table`, `bucket_index`, `replace_entry_with`) | MISSING | Step 4. |
| HashTable | `get_bucket_entry` / `get_bucket_entry_unchecked` (unsafe) | MISSING | Step 4+. |
| HashTable | `get_bucket` / `get_bucket_mut` (+ unchecked unsafe forms) | MISSING | Step 4+. |
| HashTable | `find_bucket_index` | MISSING | Step 4. |
| HashTable | `insert_unique` (hash + hasher closure) | MISSING | Step 4. |
| HashTable | `clear` / `shrink_to_fit(hasher)` / `shrink_to(hasher)` | MISSING | Step 4. |
| HashTable | `reserve(additional, hasher)` / `try_reserve(additional, hasher)` | MISSING | Step 4. |
| HashTable | `num_buckets` / `capacity` / `len` / `is_empty` | MISSING | Step 4. |
| HashTable | `iter` → `Iter` / `iter_mut` → `IterMut` / `unsafe_iter` → `UnsafeIter` / `iter_buckets` → `IterBuckets` | MISSING | Step 4. |
| HashTable | `iter_hash` → `IterHash` / `iter_hash_mut` → `IterHashMut` / `iter_hash_buckets` → `IterHashBuckets` | MISSING | Same-hash bucket iteration. Step 4+. |
| HashTable | `retain` / `drain` → `Drain` / `extract_if` → `ExtractIf` | MISSING | Step 4. |
| HashTable | `get_disjoint_mut` / `get_many_mut` (+ unchecked unsafe forms) | MISSING | Step 4+. |
| HashTable | `allocation_size` | MISSING | Step 4+. |
| HashTable | `Clone` / `Debug` / `Default` / `IntoIterator` (`&`, `&mut`, owned) + iterator trait guarantees | MISSING | Step 4+. |

### Raw entry API (`raw_entry.rs`, feature `raw-entry`, on by default; deprecated upstream)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| RawEntry | `HashMap::raw_entry` → `RawEntryBuilder` / `raw_entry_mut` → `RawEntryBuilderMut` | MISSING | Deprecated upstream in favour of `HashTable`; low priority. Step 5+, if ever. |
| RawEntry | Builder lookups: `from_key` / `from_key_hashed_nocheck` / `from_hash` (both builders) | MISSING | Step 5+, if ever. |
| RawEntry | `RawEntryMut` enum; `or_insert` / `or_insert_with` / `and_modify` / `and_replace_entry_with` | MISSING | Step 5+, if ever. |
| RawEntry | `RawOccupiedEntryMut` methods (`key`, `key_mut`, `into_key`, `get`, `get_mut`, `into_mut`, `get_key_value`, `get_key_value_mut`, `into_key_value`, `insert`, `insert_key`, `remove`, `remove_entry`, `replace_entry_with`) | MISSING | Step 5+, if ever. |
| RawEntry | `RawVacantEntryMut::insert` / `insert_hashed_nocheck` / `insert_with_hasher` | MISSING | Step 5+, if ever. |

### rustc-internal entry API (`rustc_entry.rs`, feature `rustc-internal-api`, off by default)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| RustcEntry | `HashMap::rustc_entry` → `RustcEntry`; `rustc_try_insert` | MISSING | Exists to back `std`'s entry API; no Pirbaba consumer yet. Later step, if ever. |
| RustcEntry | `RustcOccupiedEntry` / `RustcVacantEntry` (+ methods: `or_insert`, `or_insert_with`, `and_modify`, `or_insert_default`, `key`, `get`, `get_mut`, `into_mut`, `insert`, `insert_entry`, `remove`, `remove_entry`, `into_key`) | MISSING | Later step, if ever. |
| RustcEntry | `RustcOccupiedError` type | MISSING | Later step, if ever. |
| RustcEntry | `rustc_iter` on entry types | MISSING | Later step, if ever. |

### Hasher, equivalence, errors (`hasher.rs`, `lib.rs`)

| Area | Upstream item | Status | Notes / step |
| --- | --- | --- | --- |
| Hasher | `DefaultHashBuilder` (foldhash `RandomState`, feature `default-hasher`) | PARTIAL | FxHash-style default instead; deterministic, different hashes. Exact foldhash algorithm: later step, if ever. |
| Hasher | `DefaultHasher` (`Hasher` impl: `write`, `write_u8`…`write_i128`, `finish`; nightly `write_str`/`write_length_prefix`) | PARTIAL | Public Pirbaba hash functions for ints/strings; no `Hasher`-trait-shaped incremental writer. Step 2+. |
| Hasher | Custom `S: BuildHasher` type parameter on `HashMap`/`HashSet` | PARTIAL | Selection/seed hook only. Step 2+. |
| Hasher | Random per-builder seeding (foldhash `RandomState`) | MISSING | Step 1 hashing is deterministic unless the seed hook is used. Step 2+. |
| Equivalent | `Equivalent<K>` trait (re-exported from `equivalent` crate; blanket `Borrow` impl) + borrowed `get<Q>`/`contains_key<Q>`/`remove<Q>`/`contains<Q>` | PARTIAL | Only as string-slice lookup inside `StrHashMap`/`StrHashSet`; no generic borrowed lookup. Step 3. |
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
| Crate | Generic `K: Hash + Eq`, any `V` (struct/tuple/`String` keys in the generic map) | PARTIAL | Scalar word types only; strings via `StrHashMap`/`StrHashSet`. Widening is a compiler-generics question. Step 3+. |
| Crate | Allocator type parameter `A: Allocator` (`Global` default, `allocator-api2`) | MISSING | Later step, if ever. |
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

## Step 2 does NOT cover

Everything marked MISSING or PARTIAL above, in plain terms:

- **No `HashTable`** — the entire caller-supplies-hash-and-eq low-level
  API (`find`, `entry`, bucket access, `iter_hash`, …).
- **No raw entry API** (`raw_entry`/`raw_entry_mut` and friends) and
  **no rustc-internal entry API** (`rustc_entry`, `rustc_try_insert`).
- **No rayon** parallel iterators and **no serde** impls.
- **No allocator API**: no `*_in` constructors, no `allocator()`, no
  allocator type parameter.
- **No generic borrowed lookup** (`get<Q>` via `Equivalent`) outside the
  string types; **no struct/tuple/`String` keys** in the generic map;
  no set `entry` API, no `entry_ref`.
- **No SIMD** group probing (SSE2/NEON/LSX) and no word-parallel generic
  group; scalar scan only. No performance parity claim.
- **No set algebra**: `union`, `intersection`, `difference`,
  `symmetric_difference`, `is_subset`, `is_superset`, `is_disjoint`, or
  the `|=`/`&=`/`^=`/`-=` operators.
- **No `get_many`/`get_disjoint_mut`** family (no slice-of-keys /
  array-of-`&mut V` return shape in Pirbaba; HB4/HB5), no
  `get_key_value_mut`, no `and_replace_entry_with`, no
  `OccupiedError`/`OccupiedEntry`/`VacantEntry` types, no
  `bucket_index`/`find_bucket_index`.
- **No trait impls** (named-method equivalents only, deviation 10),
  no `From<[(K, V); N]>` array construction, no panicking `Index`.
- **No exact foldhash**: hash values, bucket placement, and iteration
  order differ from upstream; no random seeding by default; no
  `BuildHasher` trait shape.
- **No Drop**: explicit `free()` only (deviation 7).
- **No macros and no feature flags.**

## Proposed Step 3+ ordering

Ordered by consumer pain first, upstream-completeness second. Each step
is a gate: counted tests plus a differential check against real
hashbrown for the newly covered rows, and this file updated in the same
change.

1. **Step 3 — generality.** Set algebra (`union`/`intersection`/
   `difference`/`symmetric_difference`/`is_subset`/`is_superset`/
   `is_disjoint` + assign equivalents) · set `entry` · generic
   borrowed lookup (`Equivalent` equivalent) and `entry_ref` · array
   construction · widen generic `K`/`V` beyond scalars as Pirbaba
   generics allow (struct keys are the real unlock; the `Str*` types
   then become conveniences, not necessities) · hasher trait shape
   (`BuildHasher` equivalent) and optional random seeding ·
   `get_many`/`get_disjoint_mut` if a shape emerges.
2. **Step 4 — `HashTable`.** Caller-hash table with `find`/`find_entry`/
   `entry`, bucket access and `find_bucket_index`, `iter_hash` family,
   `retain`/`drain`/`extract_if`, disjoint-mut lookups. This is also
   where a public raw-table surface would be decided.
3. **Step 5 — performance and exactness.** SIMD group probing
   (SSE2 first on x86_64, then NEON) with mirrored control bytes and
   `BitMask` iteration · exact upstream probe sequence if benchmarks
   justify it · foldhash-compatible default hasher if hash-value
   compatibility ever becomes a requirement (it is not one today) ·
   bench vs upstream.
4. **Later / only if a consumer appears.** Allocator API (`*_in`,
   `allocator()`) · raw entry API (deprecated upstream — prefer
   `HashTable`) · rustc-internal entry API · rayon parallel iteration ·
   serde impls · unsafe unchecked variants
   (`insert_unique_unchecked`, `get_disjoint_unchecked_mut`, …) ·
   feature-flag system · `no_std` story. Registry publish/signing is a
   separate user gate, not a parity step.

## Maintenance rule

When a step lands, flip its rows in this file in the same change and
recompute the summary from the rows. A row moves to DONE only when a
counted test exercises the upstream-shaped semantics; "written" is not
"done", and grouped rows move only when every named item in the row is
covered (otherwise split the row). Step 2 kept the Step 1 denominator
(154) with no row splits, so fractions stay comparable.
