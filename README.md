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

**Status: Step 2 (package 0.2.0, requires Pirbaba >= 0.13.1)
— core + everyday surface.** Own open-addressing table with SwissTable-
spirit control bytes (7-bit h2 tag, EMPTY/DELETED), 16-wide
group probing (scalar scan; SIMD probing is a later step),
growth + rehash, tombstone deletion with same-size cleanup
rehash, 7/8 load factor, `reserve`/`with_capacity`.
`HashMap<K, V>` / `HashSet<K>` generic over scalar
(word-sized) K/V, `StrHashMap` / `StrHashSet` for string
keys, entry API with completion (or_insert_with/modify_entry/
or_insert_default), drain/retain/extract_if, clone/eq/debug_format,
try_reserve with TryReserveError, iteration (order
unspecified), FxHash-style default hasher with kind+seed
selection. This is not full hashbrown parity: no `HashTable`,
raw entry, rayon, serde, allocator API, set algebra, or
SIMD yet —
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

Verification is CI-only (GitHub Actions): in-binary counted
cases, demo + consumer exact-output checks, a clean-HOME
consumer proof, and a differential job against real
hashbrown 0.17.2 — 8 seeded operation sequences, 27,000 ops
(core ops plus get_mut/update, try_insert, entry chains,
clone/eq, retain/extract_if/drain, set get/replace/take),
transcripts compared byte-for-byte, allowlist 0. Iteration
order and hash values are never compared (both differ by
design).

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

Type names stay English (clap CL1). Method counts in
`src/lib.prr`, Step 2: **238 English, 102 Banglish, 101
Bangla** impl methods (441 total; Step 1: 108/60/34),
plus 38 public free functions (12 Bangla) and hasher-kind
constants 3/3/3. Generic types are English-only: the
129th generic impl method is a bare syntax error on
0.13.1 (HB7), so trilingual aliases live on the concrete
Str* types and free functions — partial 1:1:1, counted
honestly.

```pirbaba
dhoro o1: bikolpo<songkhya> = map.dhokao(1, 10);   // Banglish
dhoro o2: bikolpo<songkhya> = map.ঢোকাও(2, 20);    // Bangla
dhoro v: bikolpo<songkhya> = map.pao(1);
dhoro w: bikolpo<songkhya> = map.পাও(2);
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
  are not compatible with upstream. `with_hasher(kind,
  seed)` selects FX / splitmix64 / simple (identity/FNV).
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

## License

MIT OR Apache-2.0, same as upstream. See `LICENSE`
(Apache-2.0), `LICENSE-MIT`, and `NOTICE`.
