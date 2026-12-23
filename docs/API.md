# pirbaba-hashbrown API (Step 3, package 0.3.0)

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
