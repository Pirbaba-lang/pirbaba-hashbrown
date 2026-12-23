# pirbaba-hashbrown API (Step 7, package 0.7.0)

Requires Pirbaba >= 0.13.1. Import lean:
`byabohar alloc; byabohar io; byabohar string; byabohar hashbrown;`

All types are handle structs (one word); copies alias the
same table. Call `free()` once when done (upstream relies
on Drop). Single-threaded use.
Iteration order is unspecified. Mutating a map while
iterating it or while holding an entry is unsupported.

## HashMap<K, V>

Generic over scalar (word-sized) K/V — `songkhya`/`bul`/`akkhor`
(Step 3) in practice. String keys: use `StrHashMap`.
`doshomik64` (f64) K/V is NOT supported: it compiles and
silently truncates through the word cast (HB9). Struct/
tuple/`nijlekha` generic keys do not compile (HB4/HB11).

Constructors (associated + free forms):

- `HashMap::new()` / `hashmap_new()` / `hashmap_notun()` /
  `হ্যাশম্যাপ_নতুন()`
- `HashMap::with_capacity(capacity)` /
  `hashmap_with_capacity(capacity)`
- `HashMap::with_hasher(kind, seed)`
- `HashMap::with_capacity_and_hasher(capacity, kind, seed)`

Methods (English only on generic types — HB7 caps generic
impl methods at 128; Banglish/Bangla aliases live on the
concrete Str* types and on free functions):

- `insert(&bodlano ami, key, val) -> bikolpo<V>` — old
  value or `nei`. Allocation failure: `nei`, unchanged.
  Aliases: `dhokao`, `ঢোকাও`.
- `get(&ami, key) -> bikolpo<V>` — `pao`, `পাও`.
- `contains_key(&ami, key) -> bul` — `chabi_ache`,
  `চাবি_আছে`.
- `remove(&bodlano ami, key) -> bikolpo<V>` — `sorao`,
  `সরাও`.
- `len() -> songkhya` — `doirgho`, `দৈর্ঘ্য`.
- `is_empty() -> bul` — `khali_ki`, `খালি_কি`.
- `clear(&bodlano ami) -> songkhya` — `khali_koro`,
  `খালি_করো`. Keeps allocation.
- `capacity() -> songkhya` — items that fit before the
  next grow/rehash (`buckets*7/8 - tombstones`).
  `dharon_khomota`, `ধারণ_ক্ষমতা`.
- `reserve(&bodlano ami, additional) -> bul` /
  `try_reserve(...) -> bul` — `jayga_rakho` (reserve).
- `shrink_to_fit(&bodlano ami) -> songkhya`
- `iter() -> HashMapIter<K, V>` — `ghure_dekho`;
  `keys()` — `chabigulo`; `values()` — `mangulo`.
- `entry(&bodlano ami, key) -> Entry<K, V>`
- `buckets() -> songkhya`, `hasher_kind() -> songkhya`
- `free(&bodlano ami) -> songkhya` — `mukto_koro`.

## Entry<K, V>

- `is_occupied() -> bul` (`dokhol_ache`),
  `is_vacant() -> bul` (`khali_ache`) — state at creation.
- `key() -> K`, `get() -> bikolpo<V>`
- `or_insert(&bodlano ami, default) -> V` —
  `nahole_dhokao`, `নাহলে_ঢোকাও`.
- `insert(&bodlano ami, val) -> bikolpo<V>` (old value)
- `remove(&bodlano ami) -> bikolpo<V>`
- `free(&bodlano ami) -> songkhya`

## HashMapIter<K, V>

- `next_pair(&bodlano ami, &bodlano K, &bodlano V) -> bul`
  (`porer_jora`) — `mittha` at end.
- `next_key() -> bikolpo<K>` (`porer_chabi`),
  `next_value() -> bikolpo<V>` (`porer_man`)
- `free(&bodlano ami) -> songkhya`

## HashSet<K>

Same constructors (`HashSet::new()` / `hashset_new()` /
`hashset_notun()` / `হ্যাশসেট_নতুন()`, `with_capacity`,
`with_hasher`, `with_capacity_and_hasher`).

- `insert(&bodlano ami, val) -> bul` — `sotto` when newly
  inserted. `dhokao`, `ঢোকাও`.
- `contains(&ami, val) -> bul` — `ache`, `আছে`.
- `remove(&bodlano ami, val) -> bul` — `sorao`, `সরাও`.
- `len/is_empty/clear/capacity/reserve/try_reserve/
  shrink_to_fit/buckets/hasher_kind/free` as HashMap.
- `iter() -> HashSetIter<K>` (`ghure_dekho`);
  `next() -> bikolpo<K>` (`porer`, `পরের`), `free()`.

## StrHashMap / StrHashSet

Owned string keys (copied on insert), `songkhya` values
(map). Lookup by `&lekha`. Constructors:
`StrHashMap::new()` / `str_hashmap_new()` /
`str_hashmap_notun()` / `লেখা_হ্যাশম্যাপ_নতুন()`, plus
`with_capacity` / `with_hasher` /
`with_capacity_and_hasher`; same for `StrHashSet`
(`str_hashset_new()` / `str_hashset_notun()` /
`লেখা_হ্যাশসেট_নতুন()`).

Methods mirror HashMap/HashSet with `&lekha` keys,
including `entry(&bodlano ami, key) -> StrEntry` with
`is_occupied/is_vacant/key(&bodlano nijlekha)/get/
or_insert/insert/remove/free`, and iterators
`StrHashMapIter` (`next_pair(&bodlano nijlekha,
&bodlano songkhya)`, `next_key`, `next_value`, `free`)
and `StrHashSetIter` (`next(&bodlano nijlekha)`, `free`).
Iterator key out-params append to the `nijlekha`; clear it
(`nijlekha_khali`) before each call if you want one key.

## Hashers

Kind constants (trilingual): `HASHER_FX` /
`hash_karok_fx` / `হ্যাশ_কারক_এফএক্স` (=0, default,
FxHash-style rotate-xor-multiply), `HASHER_SPLITMIX` /
`hash_karok_splitmix` / `হ্যাশ_কারক_স্প্লিটমিক্স` (=1,
splitmix64), `HASHER_SIMPLE` / `hash_karok_shadharon` /
`হ্যাশ_কারক_সাধারণ` (=2, identity for word keys / FNV-1a
for strings; poor distribution, for tests).

Public hash functions (FX, seed + input, 64-bit pattern as
`songkhya`): `hashbrown_hash_i64(seed, x)`,
`hashbrown_hash_str(seed, s)`, Banglish
`hashbrown_hash_koro` / `hashbrown_lekha_hash_koro`,
Bangla `হ্যাশব্রাউন_হ্যাশ_করো` /
`হ্যাশব্রাউন_লেখা_হ্যাশ_করো`.

## Step 2 everyday surface (all four map/set types unless noted)

Shapes forced by HB4 (no generic `(K, V)` tuple) and HB5
(no `&mut V` into the table) are marked.

- `get_mut(key, &bodlano V) -> bul` — copy-out (HB5);
  `update(key, kaj(songkhya) -> songkhya) -> bul` mutates in place.
- `at(key) -> bikolpo<V>` — Index equivalent, no panic form.
- `get_key_value(key, &bodlano K, &bodlano V) -> bul`,
  `remove_entry(key, &bodlano K, &bodlano V) -> bul` (HB4).
- `try_insert(key, val) -> folafol<V, V>` — `thik(inserted)`
  or `bhul(existing)`; no OccupiedError type.
- `insert_entry(key, val) -> Entry` (after insert/replace).
- Entry completion: `or_insert_with(kaj(songkhya) -> V)`
  (maker gets a dummy 0, HB8), `or_insert_with_key`
  (key word), `or_insert_default()` (word 0),
  `modify_entry(kaj(songkhya) -> songkhya) -> bul`
  (StrEntry returns the chainable handle), entry
  `get_value_mut(&bodlano V)`, `insert_entry(val) ->
  bikolpo<V>`, `remove_entry(out, out)`, `replace_key(new)
  -> bikolpo<K>`.
- `drain() -> Drain` — lazy; `next_pair(&bodlano K,
  &bodlano V) -> bul` yields+removes; `free()` removes
  every remaining entry and returns the count removed
  (upstream Drain drop). Forgetting both exhaust and
  free leaks the drain state and leaves entries in place.
- `retain(kaj(songkhya, songkhya) -> bul) -> songkhya` — removed count;
  predicate receives copies, cannot mutate values (HB5).
- `extract_if(kaj(songkhya, songkhya) -> bul) -> ExtractIf` — lazy
  `next_pair`; `free()` releases state only, unvisited
  entries stay (upstream drop).
- `values_mut()` / `iter_mut()` — iterator with
  `next_value_mut(&bodlano V)` / `next_pair` copy-out +
  `set_value(v)` write-back to the last yielded slot (HB5).
- `into_iter()` / `into_keys()` / `into_values()` —
  transfer table ownership to the iterator and empty the
  handle; iterator `free()` releases the table.
- Iterators: exact `len()` / `size_hint()` / `is_empty()`.
- `shrink_to(min_capacity) -> bul` — never grows;
  shrinking below len keeps len; `shrink_to(0)` on empty
  deallocates.
- `try_reserve(additional) -> folafol<bul,
  TryReserveError>` — `CapacityOverflow` or
  `AllocError(size)`; `is_capacity_overflow()` /
  `is_alloc_error()` / `alloc_size()` on the error.
  Breaking change from 0.1.0 (`bul`). `reserve` returns
  `bul` (`mittha` on overflow, no panic). Negative
  `additional` is treated as 0.
- `allocation_size() -> songkhya` — header+scratch (120)
  + control + keys + values + owned string key bytes.
- `clone() -> Self` deep independent copy; `eq(other) ->
  bul` content equality; `debug_format(&bodlano nijlekha)`
  appends `{k: v, ...}` / `{k, ...}` in bucket order
  (bool prints as word, string keys quoted raw).
- `default_empty()` associated + `hashmap_default()`-style free
  forms; `extend(other) -> songkhya` (count inserted).
  No extend_iter/from_iter (iterator by-value parameter
  type mismatch, HB8); use clone + extend.
- HashSet: `get(val) -> bikolpo<K>`, `replace(val) ->
  bikolpo<K>` old, `take(val) -> bikolpo<K>`,
  `get_or_insert(val) -> K`, `get_or_insert_with(kaj() ->
  K) -> K` (upstream takes value + closure; ours is
  closure-only).
- StrHashSet shapes differ (string element cannot return
  by value): `get(val, &bodlano nijlekha) -> bul`,
  `take(val, out) -> bul`, `replace(val) -> bul`
  (`sotto` = was present), `get_or_insert(val) -> bul`,
  `get_or_insert_with(kaj(&bodlano nijlekha) -> bul)`.
- Str predicates receive the stored key as `&lekha` over
  a copied buffer — do not retain it. Inline closure
  literals with `&lekha` parameters do not coerce (HB6):
  use a named function or a let-bound closure with an
  annotated type for Str retain/extract_if.

## Step 3 generality / set algebra

Generic set algebra is free functions, not methods (HB7:
126/128 generic impl methods used; methods would blow the
cap). StrHashSet has the same operations as methods with
full Banglish/Bangla aliases. Semantics are upstream-exact
including empty sets and self-algebra (union/intersection
with self = the set; difference/symmetric_difference with
self = empty), differential-proven against hashbrown
0.17.2 (sequences I/J).

- `hashset_union::<K>(&a, &b) -> SetAlgebra<K>`, likewise
  `hashset_intersection`, `hashset_difference`,
  `hashset_symmetric_difference`; Banglish
  `hashset_milon`/`hashset_chhed`/`hashset_biyog`/
  `hashset_protisomo_biyog`, Bangla
  `হ্যাশসেট_মিলন`/`হ্যাশসেট_ছেদ`/`হ্যাশসেট_বিয়োগ`/
  `হ্যাশসেট_প্রতিসম_বিয়োগ`.
- `SetAlgebra<K>::next(&bodlano ami) -> bikolpo<K>`,
  `free()`; `hashset_algebra_len(&alg)`,
  `hashset_algebra_size_hint(&alg)`,
  `hashset_algebra_is_empty(&alg)` — exact remaining
  count (upstream size_hint is a bound; ours is exact).
  The algebra handle borrows both sets: do not mutate
  either while it lives.
- `hashset_is_subset(&a, &b)`, `hashset_is_superset`,
  `hashset_is_disjoint` (+ Banglish `hashset_uposet_ki`
  etc., Bangla `হ্যাশসেট_উপসেট_কি` etc.).
- Assign equivalents (upstream `|=`/`&=`/`-=`/`^=`; no
  operator overloading in Pirbaba):
  `hashset_union_assign(&bodlano a, &b) -> songkhya`
  changed count (inserted), `hashset_intersection_assign`
  / `hashset_difference_assign` (removed),
  `hashset_symmetric_difference_assign` (inserted+removed).
  Self-assign is exact (union/intersection no-op,
  difference/symmetric_difference clear the set).
- StrHashSet methods: `union(&other) -> StrSetAlgebra`
  (`next(&bodlano nijlekha) -> bul`, `len`, `size_hint`,
  `is_empty`, `free`, trilingual aliases),
  `intersection`/`difference`/`symmetric_difference`,
  `is_subset`/`is_superset`/`is_disjoint`,
  `union_assign`/.../`symmetric_difference_assign`.

### Set entry, entry_ref, OccupiedError

- `hashset_entry::<K>(&bodlano set, key) -> SetEntry<K>`,
  `hashset_entry_ref::<K>(&bodlano set, &key)`; methods
  `is_occupied`, `key`, `insert -> bul`, `remove -> bul`,
  `free`; free `set_entry_is_vacant(&e)`,
  `set_entry_get(&e) -> bikolpo<K>`,
  `set_entry_or_insert(&bodlano e) -> K`. Banglish/Bangla
  entry aliases `hashset_entry_banano`/`হ্যাশসেট_এন্ট্রি`.
- `StrHashSet::entry(key) -> StrSetEntry`,
  `entry_ref(key)`; `is_occupied/is_vacant/key(out)/
  get(out)/insert/or_insert/remove/free`, trilingual.
- `hashmap_entry_ref::<K, V>(&bodlano map, &key) ->
  Entry<K, V>` (borrowed key, upstream `entry_ref` shape
  without the EntryRef type split); `StrHashMap::
  entry_ref(&lekha) -> StrEntry`.
- `hashmap_try_insert_entry::<K, V>(&bodlano map, key,
  val) -> folafol<V, OccupiedError<K, V>>` — upstream
  `try_insert` with the error type; accessors
  `occupied_error_key(&e)`, `occupied_error_value(&e)`,
  `occupied_error_entry(&e) -> Entry`,
  `occupied_error_free(&bodlano e)`. The Step 2
  `try_insert -> folafol<V, V>` stays.
  `StrHashMap::try_insert_entry(key, val) ->
  folafol<songkhya, StrOccupiedError>` with
  `key(out)/value/entry/free`, trilingual.

### HashBuilder / BuildHasher / random seeding

Upstream `HashMap<K, V, S: BuildHasher>` cannot be spelled
(3 type parameters are a syntax error, HB10), so the
builder is a value: `HashBuilder` (kind + seed + optional
custom closures), passed to constructors.

- `HashBuilder::new()` — FX kind, random seed (below);
  `default_empty()`, `with_kind_seed(kind, seed)`,
  `custom(word_fn, str_fn, seed)`,
  `custom_word(word_fn, seed)`, `custom_str(str_fn,
  seed)`. Free forms `hash_builder_new()`,
  `hash_builder_with_kind_seed(kind, seed)` + Banglish/
  Bangla.
- Custom closures: word keys
  `kaj(seed: songkhya, key: songkhya) -> songkhya`;
  string keys `kaj(s: &lekha) -> songkhya` (seed is mixed
  in by the table). Named functions and capturing
  closures both work; stored as code+env words
  (`kaj_code`/`kaj_poribesh`), so the closure environment
  must outlive the table. Missing closure for a key shape
  falls back to FX.
- `kind()`, `seed()`, `hash_word(x)`, `hash_str(s)`,
  `clone()`, `free()` + Banglish/Bangla aliases.
- Constructors: `hashmap_with_builder::<K, V>(&builder)`,
  `hashmap_with_capacity_and_builder(cap, &builder)`,
  `hashset_with_builder`, `hashset_with_capacity_and_builder`
  (+ Banglish/Bangla), `StrHashMap::with_builder(&builder)`,
  `with_capacity_and_builder`, same for StrHashSet.
  `hashmap_hasher(&map) -> HashBuilder`,
  `hashset_hasher(&set)`, `StrHashMap::hasher()`,
  `StrHashSet::hasher()` return a copy of the builder
  state (free it).
- `gun BuildHasher { hash_word(&ami, x); hash_str(&ami,
  s: &lekha); }` — user types can implement it and be
  used through generic bounds (`S: BuildHasher`) and
  `&choloman BuildHasher` dyn dispatch; `HashBuilder`
  itself implements it. A user BuildHasher cannot yet be
  installed into a table (only HashBuilder closures can).
- Random seeding: default constructors (`new`,
  `with_capacity`, `default_empty`, `HashBuilder::new`)
  seed from Linux `getrandom` (syscall 318); fallback is
  a splitmix of the buffer address/value (documented,
  not cryptographic). `hashbrown_random_seed() ->
  songkhya` (+ Banglish/Bangla) exposes it. This matches
  upstream's random-per-instance posture; the algorithm
  is FxHash-style, not foldhash, and neither is
  HashDoS-resistant — do not expose default hashing to
  untrusted keys where collision attacks matter.
  `with_hasher(kind, seed)` / `with_kind_seed` stay
  deterministic for tests and the differential harness.
- `HASHER_CUSTOM` (=3) joins the kind constants
  (4/4/4 trilingual).

### alias handles

`hashmap_alias(&map)` / `hashset_alias(&set)` /
`StrHashMap::alias()` / `StrHashSet::alias()` (+
Banglish `bhag_koro`, Bangla `ভাগ_করো`) return a second
handle to the SAME table (no copy; `clone()` copies).
Needed for self-assign, which the borrow checker
rejects as `&bodlano x` + `&x` in one call:
`hashset_union_assign(&bodlano a, &hashset_alias(&a))`
shape via a bound alias variable. `free()` once total
across both handles.

## Step 4 HashTable (caller-hash API)

`HashTable` (word element: scalar / `akkhor` codepoint) and
`StrHashTable` (owned-string element) mirror upstream
`table.rs`: the caller supplies the full 64-bit hash (as a
`songkhya` bit pattern) and equality closures. The full
hash is stored per bucket. The element is word-typed
(`songkhya`; char = codepoint, bool = 0/1, f64
unsupported HB9), not generic `HashTable<T>`: Pirbaba
0.13.1 caps generic definitions at 256 per package
(126 generic impl methods + 87 generic free functions
already used, HB13), so a generic surface plus aliases
cannot compile here. Surface is free functions — every
English free function has a
Banglish and a Bangla alias (`hashtable_notun`,
`হ্যাশটেবিল_নতুন`, …). `StrHashTable` is concrete: every
method has Banglish + Bangla aliases (`khujo`, `খুঁজো`, …).

### Safety contract (same as upstream, no UB)

The caller must supply consistent hash/eq/hasher: equal
elements must be probed with the same hash, `insert_unique`
callers guarantee uniqueness, and growth hashers
(`entry`/`insert_unique`/`reserve`/`try_reserve`/
`shrink_to_fit`/`shrink_to`) must return the hash each
element was inserted with. Violating the contract cannot
corrupt memory in Pirbaba — every access, including the
`*_unchecked` forms, stays bounds/occupancy checked. The
observable effect is lookup misses / unreachable entries
(wrong-hash `find` is a deterministic miss when the wrong
hash probes a different group/tag), never undefined
behaviour. Changing an element's identity through
`update`/`set_bucket`/iterator `set` without rehashing
breaks the contract the same way upstream `find_mut`
warns about. Bucket indices are valid only until the
table is resized or entries are added/removed.

### HashTable free functions (English names)

Element closures are word-typed: eq `kaj(songkhya) -> bul`
(receives the element word), hasher
`kaj(songkhya) -> songkhya`, predicate
`kaj(songkhya) -> bul`. Inline closure literals and
capturing closures work; named functions too.

- `hashtable_new()` / `hashtable_with_capacity(cap)` /
  `hashtable_default()` / `hashtable_clone(&t)` /
  `hashtable_alias(&t)` / `hashtable_free(&bodlano t)`
- `hashtable_len/is_empty/capacity/num_buckets/
  allocation_size(&t)`, `hashtable_clear(&bodlano t)`
- `hashtable_find(&t, hash, eq) -> bikolpo<T>`
- `hashtable_find_mut(&bodlano t, hash, eq, &bodlano out)
  -> bul` copy-out; `hashtable_update(&bodlano t, hash,
  eq, f) -> bul` in-place transform (HB5 shape)
- `hashtable_find_bucket_index(&t, hash, eq) ->
  bikolpo<songkhya>`
- `hashtable_entry(&bodlano t, hash, eq, hasher) ->
  TableEntry<T>` (reserves room for one more first,
  upstream behaviour)
- `hashtable_find_entry(&bodlano t, hash, eq) ->
  folafol<TableOccupiedEntry<T>, TableAbsentEntry<T>>`
- `hashtable_get_bucket_entry(&bodlano t, index) ->
  folafol<...>`; `hashtable_get_bucket_entry_unchecked`
  checked-safe (absent-state entry on invalid index)
- `hashtable_get_bucket(&t, index) -> bikolpo<T>`;
  `hashtable_get_bucket_unchecked(&t, index) -> T`
  (zero on invalid index, checked-safe);
  `hashtable_get_bucket_mut` / `..._unchecked_mut`
  copy-out; `hashtable_set_bucket(&bodlano t, index,
  val) -> bul` write-back
- `hashtable_insert_unique(&bodlano t, hash, val,
  hasher) -> TableOccupiedEntry<T>` — no duplicate check;
  duplicates are stored if the caller inserts them
  (upstream contract). Absent-state entry on alloc
  failure.
- `hashtable_reserve(&bodlano t, additional, hasher) ->
  bul`; `hashtable_try_reserve(...) ->
  folafol<bul, TryReserveError>`;
  `hashtable_shrink_to_fit(&bodlano t, hasher)`;
  `hashtable_shrink_to(&bodlano t, min_capacity, hasher)`
  — rehash recomputes hashes through the hasher closure
  and re-stores them.
- `hashtable_iter(&t)` / `hashtable_iter_mut(&bodlano t)`
  / `hashtable_unsafe_iter(&bodlano t)` (copies, no raw
  pointers) / `hashtable_into_iter(&bodlano t)` (consumes)
  -> `HashTableIter<T>`; `hashtable_iter_buckets(&t) ->
  HashTableBuckets<T>`
- `hashtable_iter_hash(&t, hash)` /
  `hashtable_iter_hash_mut(&bodlano t, hash)` ->
  `HashTableHashIter<T>`; `hashtable_iter_hash_buckets`
  -> `HashTableHashBuckets<T>`; `hashtable_hash_iter_count
  (&t, hash)`. Iteration is **exact** stored-full-hash
  matching — stronger than upstream `iter_hash`, which
  yields may-match h2 candidates the caller must validate.
- `hashtable_retain(&bodlano t, f) -> removed count`;
  `hashtable_drain(&bodlano t) -> TableDrain<T>` (free()
  removes the rest); `hashtable_extract_if(&bodlano t, f)
  -> TableExtractIf<T>`
- `hashtable_get_disjoint_mut2` / `hashtable_get_many_mut2`
  / `hashtable_get_disjoint_unchecked_mut2` /
  `hashtable_get_many_unchecked_mut2` — arity-2
  equivalents of the upstream const-generic family
  (HB4/HB5): `(hash1, hash2, eq: kaj(which, element) ->
  bul, &bodlano out1, &bodlano out2, &bodlano idx1,
  &bodlano idx2) -> found mask`, `-1` on overlap for the
  disjoint/many forms (upstream panics); unchecked forms
  allow overlap and stay memory-safe. Write back with
  `hashtable_set_bucket`.
- `hashtable_eq(&a, &b) -> bul` multiset equality
  (element + stored hash, duplicates counted; upstream
  HashTable has no Eq — Pirbaba addition);
  `hashtable_debug_format(&t, &bodlano out)` set-style
  `{el, ...}` bucket order.
- No allocator API: `new_in` / `with_capacity_in` /
  `allocator()` are not implemented (no Pirbaba
  allocator surface), not faked.

Entry handles (`TableEntry<T>` unified +
`TableOccupiedEntry<T>` / `TableVacantEntry<T>` /
`TableAbsentEntry<T>` split): `table_entry_is_occupied/
is_vacant/is_absent/get/insert/or_insert/or_insert_with/
and_modify/remove/bucket_index/into_table/free`,
`table_occupied_get/get_mut/into_mut` (copy-out) /
`set` / `remove(&bodlano out) -> TableVacantEntry`
(HB4 out-param shape) / `bucket_index` / `into_table` /
`replace_entry_with(replacement, f: kaj(element) -> bul) ->
TableEntry` (sotto = replace, mittha = remove) / `free`, `table_vacant_insert/into_table/
free`, `table_absent_into_table/free`. `into_table`
returns an alias handle to the same table (free once).
An entry's bucket slot is valid only while the table is
not resized and no entries are added/removed through
other handles.

Iterators: `hashtable_iter_next/bucket/set/remaining/
clone/free`, `hashtable_buckets_next/remaining/clone/
free`, `hashtable_hash_iter_next/bucket/set/clone/free`,
`hashtable_hash_buckets_next/clone/free`,
`table_drain_next/remaining/free`,
`table_extract_if_next/free`, `hashtable_iter_as_iter`
(IterMut/UnsafeIter/IntoIter/Drain `iter()` equivalent:
fresh shared iterator). `set` writes back the last
yielded bucket.

### StrHashTable methods (English names)

Same surface as methods; eq/hasher/predicate closures
take `&lekha` (named functions or let-bound annotated
closures — inline `&lekha` closure literals do not
coerce, HB6). Element copy-out through
`&bodlano nijlekha` out-params (appended; clear first).

`new/with_capacity/default/clone/alias/free/len/is_empty/
capacity/num_buckets/allocation_size/clear`,
`find(hash, eq, out) -> bul`, `find_mut`, `update(hash,
eq, val)`, `find_bucket_index`, `entry(hash, eq, hasher)
-> StrTableEntry`, `find_entry`, `get_bucket_entry`,
`get_bucket_entry_unchecked`, `get_bucket(index, out)`,
`get_bucket_unchecked`, `get_bucket_mut`,
`get_bucket_unchecked_mut`, `set_bucket(index, val)`,
`insert_unique(hash, val, hasher)`, `reserve`,
`try_reserve`, `shrink_to_fit`, `shrink_to`, `iter`,
`iter_mut`, `unsafe_iter`, `into_iter`, `iter_buckets`,
`iter_hash`, `iter_hash_mut`, `iter_hash_buckets`,
`iter_hash_count`, `retain`, `drain`, `extract_if`,
`get_disjoint_mut2/get_many_mut2/
get_disjoint_unchecked_mut2/get_many_unchecked_mut2`
(two eq closures, one per slot), `eq`, `debug_format`.
Free constructors `str_hashtable_new/with_capacity/
default` (+ aliases) also exist.

`StrTableEntry`: `is_occupied/is_vacant/is_absent/get/
insert/or_insert/or_insert_with/and_modify/remove/
bucket_index/into_table/free` — `and_modify(val)`
applies a replacement value only when occupied (a
closure returning a string is not expressible through
the fat-call ABI). `StrTableOccupiedEntry`: `get/get_mut/
into_mut/set/remove(out) -> StrTableVacantEntry/
bucket_index/into_table/replace_entry_with(replacement,
f: kaj(&lekha) -> bul)` (sotto = replace, mittha =
remove) `/free`. `StrTableVacantEntry`: `insert/
into_table/free`. `StrTableAbsentEntry`: `into_table/
free`. Iterators `StrHashTableIter` (`next(out)/bucket/
set/remaining/len/size_hint/is_empty/clone/iter/free`),
`StrHashTableBuckets`, `StrHashTableHashIter`,
`StrHashTableHashBuckets`, `StrTableDrain`
(`next(out)/remaining/len/is_empty/iter/free`),
`StrTableExtractIf` (`next(out)/free`).

## Step 5 surface remainder

- Map disjoint arity-2: `hashmap_get_disjoint_mut2` /
  `hashmap_get_many_mut2` (word map free fns) and
  `StrHashMap::get_disjoint_mut2` / `get_many_mut2`,
  plus checked-safe `*_unchecked_mut2` forms. Copy-out
  values + bucket indices + found bitmask (1/2/3);
  overlap returns -1 (upstream panics; unchecked forms
  allow overlap). Write back with `hashmap_disjoint_set2`
  / `StrHashMap::disjoint_set2`. Trilingual aliases for
  disjoint/many/set forms.
- `clone_from`: `hashmap_clone_from`, `hashset_clone_from`,
  `hashtable_clone_from`, `StrHashMap/StrHashSet/
  StrHashTable::clone_from` (+ trilingual aliases).
  Reuses destination allocation when it fits, adopts
  otherwise; hasher kind/seed/custom closures copied;
  self clone_from is a no-op success.
- Array-From equivalents: `hashmap_from_pairs2/3`,
  `hashset_from_values2/3`, `StrHashMap::from_pairs2/3`,
  `StrHashSet::from_values2/3` (+ trilingual aliases).
  Duplicate map key: last wins; set dedups.
- Performance/exactness: docs/BENCH.md.

## Step 6: allocator, raw entry, lean forms

### HbAllocator (allocator-api equivalent, value object)

No `A: Allocator` type parameter exists in Pirbaba
(HB10: 3 generic params is a syntax error), so the
allocator is a value: `HbAllocator::global()` /
`counting(limit_bytes)` (0 = no limit) /
`custom(alloc_fn, free_fn)` where
`alloc_fn: kaj(size) -> ptr` (0 = failure) and
`free_fn: kaj(ptr, size) -> songkhya`. Methods:
`kind/is_global/alloc_count/free_count/live_bytes/
limit/set_limit/allocate/deallocate/clone/free`
(+ Banglish/Bangla aliases; free fns
`allocator_global/counting/custom` + aliases).

Table storage routes through the allocator: header,
scratch, ctrl/keys/vals arrays, owned string keys,
growth/rehash, clone. Transient entry/iterator handles
stay global (upstream stack values; lean forms below
avoid them). Counting/limiting enforces the live-byte
limit before allocating; failure surfaces like `boraddo`
OOM (constructor empty table / insert -1 /
`try_reserve` AllocError, table unchanged on checked
paths), never a panic. Clone aliases the same state
(shared counts/limit, the `&A` shape); free the
allocator once, after freeing its tables — the
allocator must outlive every table built on it.
`clone` keeps the source allocator; `clone_from`
allocates through the destination allocator.

Constructors: word map/set free fns
`hashmap_new_in/with_capacity_in/with_hasher_in/
with_capacity_and_hasher_in/with_builder_in/
with_capacity_and_builder_in`, `hashmap_allocator`
(same for `hashset_*`), `hashtable_new_in/
with_capacity_in`, `hashtable_allocator`;
`StrHashMap/StrHashSet::new_in/with_capacity_in/
with_hasher_in/with_capacity_and_hasher_in/
with_builder_in/allocator`,
`StrHashTable::new_in/with_capacity_in/allocator`.
Trilingual aliases on the main forms. Header grew to
15 words; empty `allocation_size()` is 128
(header 120 + scratch 8).

### Raw entry (word + Str)

`hashmap_raw_entry(&map) -> RawEntryBuilder`,
`hashmap_raw_entry_mut(&bodlano map) ->
RawEntryBuilderMut`; Str mirrors
`strhashmap_raw_entry(_mut)`. Builder lookups
`from_key` / `from_key_hashed_nocheck(hash, key)` /
`from_hash(hash, is_match)`; the immutable builder
copies out via out-params and returns `bul` (HB4).
`RawEntryMut`: `is_occupied/is_vacant/key/get/
or_insert(key, val)/or_insert_with(key, maker)/
and_modify(f)/and_replace_entry_with(f, keep)/insert(key,
val)/split() -> folafol<RawOccupiedEntryMut,
RawVacantEntryMut>/free`. Occupied: `key/get/get_mut/
into_mut/into_key/get_key_value/get_key_value_mut/
into_key_value/insert/insert_key/remove/remove_entry/
replace_entry_with/free`. Vacant: `insert` (hash
recomputed) / `insert_hashed_nocheck` (supplied hash
trusted) / `insert_with_hasher` (hasher used only if
growth rehashes) / `free`. Str mirrors with `&lekha`
keys and `nijlekha` key copy-out.

Safety contract (mirrors upstream): a wrong nocheck /
from_hash hash is a logic error, never memory-unsafe
here — the entry reads vacant, and inserting can
duplicate the key or lose it after a resize. Handles
share one buffer after `insert`/`split`: free once.

### Lean allocation-free forms

Additive; nothing deprecated. `hashmap_or_insert_lean`,
`hashmap_entry_state_lean` (out-param),
`hashmap_iter_next_lean` (cursor + out-params),
`strhashmap_or_insert_lean`,
`strhashmap_entry_state_lean`,
`strhashmap_iter_next_lean`,
`hashtable_find_word` / `hashtable_find_word_index`
(closure-free word equality), `strhashtable_find_lean`,
`hashtable_or_insert_word`. These allocate nothing:
no entry/iterator handle buffer, no capturing closure.
Bench cases `int_entry_lean` / `str_entry_lean` /
`table_lookup_lean` in docs/BENCH.md.

## Step 7: rustc entry, remainder, exactness

### Rustc entry (word + Str)

`hashmap_rustc_entry(&bodlano map, key) -> RustcEntry`,
`hashmap_rustc_entry_ref(&bodlano map, &key)`,
`hashmap_rustc_try_insert(&bodlano map, key, val) ->
folafol<songkhya, RustcOccupiedError>`; Str mirrors
`strhashmap_rustc_entry` / `strhashmap_rustc_try_insert`.
Vacant creation reserves room for one entry (upstream
`reserve(1)`), so capacity can grow before any insert.
`RustcEntry`: `is_occupied/is_vacant/key/get(out)/
or_insert/or_insert_with(maker receives key)/
or_insert_with_key/or_default/and_modify(f) -> bul/
insert(val) -> RustcOccupiedEntry/split()/
rustc_iter()/free`. Occupied: `key/get/get_mut(out)/
into_mut(out)/insert/remove/remove_entry(outs)/
rustc_iter/free`. Vacant: `key/into_key(out)/insert/
insert_entry/rustc_iter/free`. `RustcOccupiedError`:
`entry()/key()/value()/free` (rejected key/value).
Str mirrors with `&lekha` keys, `nijlekha` key copy-out.
Handles share one buffer after `insert`/`split`/`entry()`:
free once. Trilingual aliases on main forms.

### Remainder

- Disjoint key-value arity-2:
  `hashmap_get_disjoint_key_value_mut2` /
  `get_many_key_value_mut2` / unchecked forms (+ Str
  methods): key+value copy-out, bucket indices, found
  mask, -1 on overlap (upstream panics); write back with
  `hashmap_disjoint_set2`.
- `hashmap_insert_unique_unchecked` /
  `hashset_insert_unique_unchecked` (+ Str methods):
  contract key absent; no duplicate check, checked-safe
  (duplicate stored twice, logic error, never UB);
  returns `bul` (mittha only on allocation failure).
- `hashset_from_map(&map)` / `StrHashSet::from_map`:
  set of the map's keys, copying (source unchanged;
  upstream adopts and consumes).

### Exactness (Step 7)

Tiny tables match upstream (4 buckets/capacity 3,
8/7, 16/14; ctrl padded to 16 bytes); erase-to-EMPTY
when the aligned group already has an EMPTY;
reserve/try_reserve upstream threshold (in-place only
up to full_cap/2, else at-least-double); shrink no-op
when bucket count would not shrink. Capacity/buckets
exact vs upstream without deletions; after deletions
formula-exact given equal tombstone count. See
docs/BENCH.md exactness section.
