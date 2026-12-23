# pirbaba-hashbrown

A clone of [hashbrown](https://github.com/rust-lang/hashbrown)
(the SwissTable hash map, v0.17.2) written in
[Pirbaba](https://github.com/Pirbaba-lang/pirbaba-lang).
Independent reimplementation for Pirbaba dogfooding;
behaviour / API-shape copy with attribution, no Rust source
copied, not affiliated with the hashbrown project. Every
compiler/std problem hit is logged in
[docs/PIRBABA_PROBLEMS.md](docs/PIRBABA_PROBLEMS.md) and
forwarded to the Pirbaba creator chat.

**Status: Step 7 (package 0.7.0, requires Pirbaba >= 0.13.1)
— core + everyday surface + generality/set algebra +
caller-hash HashTable + performance/exactness +
allocator/raw-entry/lean forms + rustc entry/remainder.** Own open-addressing table with SwissTable-
spirit control bytes (7-bit h2 tag, EMPTY/DELETED), 16-wide
group probing (SWAR word-parallel scan; no SIMD group
mask intrinsic on 0.13.1, HB14; bench docs/BENCH.md),
growth + rehash, tombstone deletion with same-size cleanup
rehash, 7/8 load factor, `reserve`/`with_capacity`.
`HashMap<K, V>` / `HashSet<K>` generic over scalar
(word-sized) K/V incl. `akkhor` char keys/values,
`StrHashMap` / `StrHashSet` for string keys, entry API
with completion, set entry + entry_ref + OccupiedError,
set algebra (union/intersection/difference/
symmetric_difference, predicates, assign equivalents),
drain/retain/extract_if, clone/eq/debug_format,
try_reserve with TryReserveError, iteration (order
unspecified), FxHash-style default hasher with random
per-instance seeding (getrandom), `HashBuilder` custom
hasher closures + `gun BuildHasher` trait shape,
`HashTable` / `StrHashTable` caller-hash API (find/
entry/insert_unique/bucket access/iter_hash/retain/drain/
extract_if/disjoint-mut arity-2, split entry handles,
exact stored-hash iteration), `HbAllocator` value
object (global/counting-limiting/custom callbacks;
`*_in` constructors + `allocator()` for map/set/table
+ Str forms, table storage routed through it), raw
entry (word + Str builders, occupied/vacant handles,
insert_with_hasher), allocation-lean entry/iter/
find forms, rustc-internal entry (word + Str,
vacant-reserve semantics), disjoint key-value,
insert_unique_unchecked, and From<HashMap> set forms.
Tiny-table/reserve/shrink/erase capacity semantics now
match upstream (docs/BENCH.md). This is
not full hashbrown parity: no rayon, serde,
allocator type parameter, or SIMD group
probing yet —
see [docs/PARITY.md](docs/PARITY.md) for the honest
have/partial/missing matrix and [docs/API.md](docs/API.md)
for the API reference.

Step 1 verdict (CI run 51142181458, commit 5c9fbcc):
cases 112/112, run_tests 10/10, differential 18,011/18,011
exact (5 sequences, 18,000 ops), parity 25/21/108 of 154.
Step 2 verdict (CI run 51236259148, commit 6acb483, all
three jobs green on Pirbaba 0.13.1): cases **299/299**,
run_tests **11/11**, differential **27,017/27,017 lines
exact, mismatched 0, allowlisted 0** (8 sequences,
27,000 ops), clean-HOME consumer proof exact. Library
2,645 lines; parity 42 DONE / 48 PARTIAL / 64 MISSING
of 154. Problems HB1-HB8 in
docs/PIRBABA_PROBLEMS.md.

Step 3 verdict (CI run 51259244960, commit 55e85b1, all
three jobs green on Pirbaba 0.13.1): cases **426/426**,
run_tests **12/12**, differential **34,023/34,023 lines
exact, mismatched 0, allowlisted 0** (11 sequences,
34,000 ops), clean-HOME consumer proof exact. Library
3,730 lines; parity 42 DONE / 58 PARTIAL / 54 MISSING
of 154. Problems HB9-HB12 in docs/PIRBABA_PROBLEMS.md.
Step 4 verdict (CI run 51276028372, commit c0a02e3, all
three jobs green on Pirbaba 0.13.1): cases **553/553**,
run_tests **13/13**, differential **43,029/43,029 lines
exact, mismatched 0, allowlisted 0** (14 sequences,
43,000 ops), clean-HOME consumer proof exact. Library
5,879 lines across spliced modules; parity 42 DONE /
76 PARTIAL / 36 MISSING of 154. Problem HB13
(generic-definition cap 256/package; HashTable element
word-typed) in docs/PIRBABA_PROBLEMS.md.
Step 5: bench harness vs upstream in CI (docs/BENCH.md),
SWAR group probing, map disjoint/clone_from/from_pairs
surface; cases 603, differential 45,031/45,031 exact
(15 sequences, 45,000 ops), parity 42 DONE / 79 PARTIAL /
33 MISSING of 154. Problem HB14 (no SIMD group match-mask
intrinsic) in docs/PIRBABA_PROBLEMS.md.
Step 6: HbAllocator + raw entry + lean forms; cases 675,
differential 17 sequences / 49,000 ops exact, parity
42 DONE / 92 PARTIAL / 20 MISSING of 154. New problem HB15
(closure returning bikolpo unsupported);
HB1-HB14 still unreleased on 0.13.1.
Step 7: rustc entry + disjoint key-value +
insert_unique_unchecked + from_map + exactness hardening
(tiny 4/8 buckets, erase-to-EMPTY, reserve/shrink
thresholds); cases 736, differential 19 sequences /
53,000 ops, parity 42 DONE / 100 PARTIAL / 12 MISSING
of 154. No new compiler problems; HB1-HB15 unreleased.
Step 7 verdict (CI run 51301878597, commit bd85b8b, all
4 jobs green on Pirbaba 0.13.1): cases **736/736**,
run_tests **15/15**, differential **53,039/53,039 lines
exact, mismatched 0, allowlisted 0** (19 sequences,
53,000 ops).
Verification is CI-only (GitHub Actions): in-binary counted
cases, demo + consumer exact-output checks, a clean-HOME
consumer proof, and a differential job against real
hashbrown 0.17.2 — 19 seeded operation sequences, 53,000 ops
(Steps 1-3 plus caller-hash HashTable word/string/collision
sequences with an identical deterministic caller hash on
both sides), transcripts compared byte-for-byte,
allowlist 0. Iteration
order, hash values, and bucket indices are never compared
(all differ by design / layout not proven identical);
iter_hash compares the exact-hash subset (oracle filters
upstream may-match candidates by recomputed hash).

## Usage

```pirbaba
byabohar alloc;
byabohar io;
byabohar string;
byabohar hashbrown;

kaj mul() -> songkhya {
  dhoro bodlano map: HashMap<songkhya, songkhya> = hashmap_new::<songkhya, songkhya>();
  dhoro old: bikolpo<songkhya> = map.insert(1, 10);
  dhoro bodlano e: Entry<songkhya, songkhya> = map.entry(2);
  dhoro v: songkhya = e.or_insert(20);
  milao map.get(1) {
    kichu(x) => { dhoro q: songkhya = chhapao_line("found"); }
    nei => { dhoro q: songkhya = chhapao_line("missing"); }
  }
  dhoro bodlano words: StrHashMap = StrHashMap::new();
  dhoro o: bikolpo<songkhya> = words.insert("pirbaba", 1);
  dhoro f1: songkhya = map.free();
  dhoro f2: songkhya = words.free();
  ferot 0;
}
```

As a dependency (path form, as in `examples/consumer`):

```toml
[dependencies]
hashbrown = { path = "../.." }
```

Import lean std modules (`alloc`/`io`/`string`), not full
`std` — the impl-method cap (clap CL36) makes lean imports
the supported shape for Pirbaba libraries. This library
itself imports only `alloc` + `string`.

## Trilingual API (1:1:1 law, measured)

Type names stay English (clap CL1). Method counts by
grep (impl-method definitions): Step 7 **1,277 impl
methods, 344 of them Bangla** (Step 6 same grep: 1,142
total, 312 Bangla; Step 6 reported 1,144 by its count),
plus **552 public free functions, 172 Bangla** (Step 6
same grep: 525 / 164), and hasher-kind constants 4/4/4.
Zero new generic definitions in Step 7 (generic impl
methods still 126/128, HB13 cap untouched). Generic types are
English-only: the 129th generic impl method is a bare
syntax error on 0.13.1 (HB7; Step 4 still uses 126/128,
none dropped), so
trilingual aliases live on the concrete Str* types and
free functions — partial 1:1:1, counted honestly.
Generic set algebra/entry and the whole generic
HashTable surface are free functions for the same reason;
every Step 4 English free function and Str* method has
Banglish + Bangla aliases.

```pirbaba
dhoro o1: bikolpo<songkhya> = words.dhokao("a", 1);  // Banglish (Str*)
dhoro o2: bikolpo<songkhya> = words.ঢোকাও("b", 2);   // Bangla (Str*)
dhoro bodlano uni: SetAlgebra<songkhya> = hashset_milon::<songkhya>(&sa, &sb);
dhoro bodlano uni2: SetAlgebra<songkhya> = হ্যাশসেট_মিলন::<songkhya>(&sa, &sb);
```

## Design notes

- Handle structs (one `songkhya` = address of a word
  buffer), the pirbaba-clap / pirbaba-syn pattern. Handle
  copies alias the same table; call `free()` once.
- The table is this repo's own — it does not wrap the std
  `Map`. Dogfooding the language on a real data structure
  is the point.
- Default hasher is FxHash-style (rotate-xor-multiply),
  not upstream's foldhash: hash values and iteration order
  are not compatible with upstream. Default constructors
  random-seed per instance from Linux getrandom (syscall
  318, documented fallback); `with_hasher(kind, seed)`
  stays deterministic and selects FX / splitmix64 /
  simple (identity/FNV); `HashBuilder::custom` installs
  user hash closures. Neither FxHash nor foldhash is
  HashDoS-resistant.
- `capacity()` = `buckets*7/8 - tombstones`; exact values
  may differ from upstream for the same op sequence.
- Allocation failure: insert returns `nei` / set insert
  returns `mittha` and the table is unchanged (upstream
  panics); `try_reserve` returns `folafol<bul,
  TryReserveError>` distinguishing capacity overflow from
  allocation failure; `reserve` returns `bul`.
- No `&mut V` into the table (HB5): `get_mut` copies out,
  `update(key, kaj(V) -> V)` mutates in place. No `(K, V)`
  tuple returns (HB4): `remove_entry`/`get_key_value` use
  out-params. `drain()` removes lazily; its `free()`
  removes the rest. `into_iter`/`into_keys`/`into_values`
  transfer table ownership to the iterator.
- Single-threaded use; mutating a map while iterating it
  or while holding an `Entry` is unsupported (upstream
  forbids both by borrow).
- HashTable caller contract: consistent hash/eq/hasher
  required (upstream contract); violations cause lookup
  misses, never UB — unchecked forms stay checked-safe.
  Full caller hash stored per bucket, so `iter_hash` is
  exact (upstream is may-match). See docs/API.md.

## License

MIT OR Apache-2.0, same as upstream. See `LICENSE`
(Apache-2.0), `LICENSE-MIT`, and `NOTICE`.
