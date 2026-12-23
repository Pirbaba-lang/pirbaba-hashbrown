# Pirbaba problems faced building pirbaba-hashbrown

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All on
Pirbaba **0.13.1** unless stated. Problems are numbered
HB1, HB2, ... in the order faced.

Step 1 status: HB1–HB3 below (fixes exist on a pirbaba-lang
branch/PR, not merged/released as of Step 2 start; Step 2
stayed on released 0.13.1, workarounds kept). Step 2 added
HB4–HB8. Step 3 added HB9–HB12 (probe PR #3, CI
51257125755 / 51257351258); still on released 0.13.1,
HB1–HB8 workarounds kept. Known limits inherited from pirbaba-clap/
pirbaba-syn that shaped this design (not re-reported as HB
entries): CL1 no type alias (type names stay English; note
CL1 type aliases have since landed upstream, unused here),
CL36 impl-method cap (lean std imports; 650 own methods at
Step 2, cap raised to 4096 in 0.13.0), CL45 boraddo
contents unspecified (explicit zeroing), CL52 1 MB module
cap (lib is far below).

## HB1 — Generic constructor type not inferred from let annotation

- Repro (Pirbaba 0.13.1, CI run 51139442399):
  ```pirbaba
  byabohar hashbrown;
  kaj mul() -> songkhya {
    dhoro bodlano seen: HashSet<songkhya> = hashset_notun();
    ferot 0;
  }
  ```
  Same shape with `HashMap::new()` assigned to an annotated
  `HashMap<songkhya, songkhya>` binding (demo/cases/dump).
- Expected: K/V inferred from the annotation (Rust does;
  LANGUAGE.md says generics infer "from arguments and
  struct literals" — return-position inference is not
  listed, so this may be a documented limit rather than a
  bug; logged because every generic-container consumer
  hits it at the first line, and the diagnostic does not
  hint at turbofish).
- Actual: `EN: type mismatch` at the constructor call, no
  suggestion. In demo/cases the error location was the
  expanded `decl kaj mul...` line, not the call site.
- Severity: medium (API-shape: upstream `HashMap::new()`
  with annotation is the canonical spelling).
- Workaround: turbofish free constructors everywhere:
  `hashmap_new::<songkhya, songkhya>()`,
  `hashset_notun::<songkhya>()`. Associated `HashMap::new()`
  remains defined and works inside generic functions
  (return-type context), but consumers are steered to the
  turbofish free forms in README/API.
- Agents: 3 triage (diagnostic hint at minimum).
- Update (CI run 51139768214): with turbofish at the call
  site, instantiation then failed inside the library:
  `kaj hashset_notun<K>() -> HashSet<K> { ferot HashSet::new(); }`
  gives `EN: trait/impl/method error` at `HashSet::new()`.
  So an associated-function call on a generic type inside
  a generic function does not resolve on 0.13.1 (the
  non-generic `StrHashMap::new()` shape works). Workaround
  extended: free constructors build the handle directly
  (`HashSet { st: hb_table_new(...) }`) and never call the
  associated form; associated `new`/`with_capacity`/...
  stay defined on the generic types for API shape but are
  not the supported consumer spelling until this resolves.

## HB2 — Generic instantiation loses defining-file origin for gopon fields

- Repro (Pirbaba 0.13.1, CI run 51140002075): library
  defines `kathamo HashSet<K> { gopon st: songkhya }` and
  `kaj hashset_notun<K>() -> HashSet<K> { ferot HashSet { st: ... }; }`;
  a consumer calling `hashset_notun::<songkhya>()` fails:
  `EN: private field: only the defining file may access it`
  at an expanded-source location (`3289:45`, no file name).
- Expected: LANGUAGE.md states inline/generic bodies keep
  their defining file's origin, so the struct literal in
  the generic constructor should be legal (the non-generic
  equivalent, pirbaba-syn's `syn_error_notun`, works).
- Actual: origin is lost on generic instantiation; the
  error also lacks a usable source location.
- Severity: medium (forces public handle fields on generic
  types, weakening encapsulation for every generic library).
- Workaround: `st` is a public field on the generic types
  (HashMap/HashSet/Entry/HashMapIter/HashSetIter),
  documented do-not-touch; non-generic Str* types keep
  `gopon st`.
- Agents: 3 triage.

## HB3 — By-value Option parameter: misleading diagnostic, wrong location

- Repro (Pirbaba 0.13.1, CI runs 51140250392 + probe PR #1):
  ```pirbaba
  kaj print_opt(o: bikolpo<songkhya>) -> songkhya {
    milao o {
      kichu(v) => { ferot chhapao("x"); }
      nei => { ferot chhapao("-"); }
    }
  }
  ```
  called from `mul` in a program importing a library.
- Expected: this is the known CL5 limit (enum/Option
  by-value parameters unsupported) — a diagnostic naming
  that limit at the parameter, like other trilingual
  limit errors.
- Actual: `EN: type mismatch` pointing at the expanded
  `decl kaj mul() -> songkhya ;` line of the *caller*
  file (demo `main.prr:4:105`), nothing about Option
  parameters. Bisecting took 7 probe CI runs. The
  `&bikolpo<songkhya>` parameter + `milao o` shape fails
  the same way.
- Severity: medium (diagnostic quality; the limit itself
  is known/documented as CL5, but every hash-map consumer
  writes an Option-printing helper on day one).
- Workaround: has/val helper pairs
  (`eq_opt_parts(name, got_has, got_val, ...)`) with
  `milao` at each call site.
- Agents: 3 triage (diagnostic + location).

## HB4 — No generic element type inside tuple: (K, V) returns inexpressible

- Repro (Pirbaba 0.13.1, probe PR #2, CI run 51218002712,
  expected-fail probe):
  ```pirbaba
  kaj pair_shape<K, V>(k: K, v: V) -> bikolpo<(K, V)> {
    ferot kichu((k, v));
  }
  ```
- Expected: generic tuple element types, so a generic
  container can return `bikolpo<(K, V)>` (upstream
  `remove_entry -> Option<(K, V)>`, `get_key_value ->
  Option<(&K, &V)>`, `Iterator::Item = (K, V)`).
  LANGUAGE.md documents the limit ("no generic element
  type inside tuple/slice"), so this is a known-limit
  report, not a surprise bug — logged because it forces
  the API shape of every generic container.
- Actual: `EN: type mismatch` at the `(K, V)` in the
  return type (`main.prr:7:47`), nothing naming the
  generic-tuple limit.
- Severity: medium (API-shape: remove_entry/get_key_value
  become out-param + bul; std Iterator trait cannot be
  implemented for map iterators).
- Workaround: out-parameters everywhere a pair would be
  returned; named next_pair/next_key/next_value instead
  of an Iterator impl.
- Agents: 3 triage (generic tuple elements, or at minimum
  a diagnostic naming the limit).

## HB5 — No way to form &mut V pointing into an allocated buffer

- Repro shape (Pirbaba 0.13.1): a handle-struct container
  stores values in a `boraddo` word buffer; upstream
  `get_mut -> Option<&mut V>`, `values_mut`/`iter_mut`
  yielding `&mut V`, `try_insert -> Result<&mut V, _>`,
  and `retain(FnMut(&K, &mut V))` all need a mutable
  reference into that buffer. There is no documented
  unsafe constructor from a raw address to `&bodlano V`
  (the inverse, `ref_addr`-style, exists in std). A
  concrete `bikolpo<&bodlano songkhya>` return borrowing
  a struct field compiles (probe PR #2, CI 51218002712,
  P5), so the gap is specifically reference-from-address.
- Expected: an unsafe `ref_from_addr`-style builtin (or
  raw-pointer-to-reference cast) with the usual
  caller-proves-validity contract, so container libraries
  can expose upstream-shaped `&mut V` APIs.
- Actual: no such constructor found in LANGUAGE.md/std;
  `get_mut` must copy out.
- Severity: medium (API-shape for every buffer-backed
  container; retain/extract_if predicates cannot mutate
  values).
- Workaround: `get_mut(key, &bodlano V)` copy-out +
  `update(key, kaj(V) -> V)` in-place closure;
  `values_mut`/`iter_mut` copy-out + `set_value`
  write-back; retain/extract_if predicates by value.
- Agents: 3 triage.

## HB6 — Inline closure literal with &lekha parameter does not coerce to fn type

- Repro (Pirbaba 0.13.1, probe PR #2, CI run
  51217758657):
  ```pirbaba
  kaj apply_str(f: kaj(&lekha, songkhya) -> bul) -> bul {
    ferot f("abc", 5);
  }
  // in mul:
  dhoro d: songkhya = print_bool(apply_str(
    |k: &lekha, v: songkhya| -> bul { ferot sotto; }));
  ```
- Expected: LANGUAGE.md (CL13) says a named function or
  a capturing closure with an `&str` parameter coerces
  to `fn(&str) -> bool` shape; the inline literal should
  coerce the same way.
- Actual: `EN: type mismatch` at the closure literal
  (`main.prr:205:45`). The same closure let-bound with an
  annotated type, and a named function, both compile and
  run (CI run 51218002712, P6).
- Severity: low-medium (every Str* retain/extract_if
  consumer hits it; workaround is one extra let binding,
  but the diagnostic does not hint at it).
- Workaround: named predicate functions or let-bound
  closures for `kaj(&lekha, ...)` parameters; documented
  in API.md.
- Agents: 3 triage (coercion at argument position, or a
  diagnostic hint).

## HB7 — 129th generic impl method: bare syntax error (generic-method cap)

- Repro (Pirbaba 0.13.1, Step 2 CI runs 51219651952 …
  51227351480): a library with >128 methods across
  generic impl blocks (`bastobayon<K, V> HashMap<K, V>`
  etc.) fails with `EN: syntax error` at the closing
  brace of the 129th generic impl method, whichever
  method that happens to be. Moving/deleting methods
  moves the error to the new 129th method; concrete
  impl methods do not count. Step 1 had 101 generic
  methods and compiled; Step 2 first cut had 221.
- Expected: either no such cap, or a diagnostic naming
  the limit (like the documented fn caps).
- Actual: bare syntax error at a valid method's `}`.
- Severity: high for trilingual generic libraries
  (aliases on generic types are exactly what blows the
  cap: EN+Banglish+Bangla on HashMap/HashSet/Entry/
  iterators).
- Workaround: generic types are English-only in
  Step 2 (120 generic methods); Str* concrete types
  keep full trilingual aliases. Alias counts dropped
  from the first-cut 242/204/204 to 238 EN / 102
  Banglish / 101 Bangla.
- Agents: 3 triage (raise cap and/or name it).

## HB8 — Iterator handle by-value parameter: type mismatch; method call on &bodlano param fails

- Repro (Pirbaba 0.13.1, Step 2 CI 51227574681,
  51236013118): `kaj extend_iter(&bodlano ami, it:
  StrHashMapIter)` then calling it, or
  `hashmap_from_iter::<K, V>(ext_it)`, gives
  `EN: type mismatch` (expanded-code location
  `lib.prr:61:53xx` in most builds). The earlier
  `it: &bodlano StrHashMapIter` shape fails inside
  with trait/impl/method error on `it.next_pair(...)`,
  and copying the handle out of the reference
  (`dhoro it2: StrHashMapIter = it;`) is a type
  mismatch. Related shape limits hit in the same step:
  maker closures `kaj() -> V` and generic closure
  params `kaj(K) -> V` in method position desync the
  parser / type-checker, so Step 2 closures are
  word-typed (`kaj(songkhya) -> songkhya`, maker
  receives a dummy 0, or_insert_with_key receives the
  key word), and `Entry::and_modify` returning
  `Entry<K, V>` is a syntax error, so it is
  `modify_entry(...) -> bul` (StrEntry keeps the
  chainable handle return).
- Expected: handle structs pass by value like other
  word-sized types; method calls on `&bodlano` struct
  parameters work.
- Actual: type mismatch / method error as above.
- Severity: medium (extend_iter/FromIterator shape
  inexpressible; extend(other) remains).
- Workaround: no extend_iter/from_iter in Step 2;
  `extend(other)` + `clone()` cover the cases.
- Agents: 3 triage.

## HB9 — f64 (doshomik64) generic K/V silently truncates through word cast

- Repro (Pirbaba 0.13.1, Step 3 probe CI 51257125755,
  51257351258, PR #3): `HashMap<doshomik64, songkhya>`
  insert 1.5 and 1.9 → len 1 (both truncate to word 1);
  `HashMap<songkhya, doshomik64>` insert 1.5, get → 1.0.
  Both compile with no diagnostic. The generic handle
  stores K/V as words via cast; the cast truncates
  instead of bit-preserving, and nothing rejects a
  non-word-sized generic argument.
- Expected: either bit-preserving storage for f64
  generic arguments, or a compile-time rejection /
  diagnostic naming the unsupported type. (Upstream
  Rust f64 has no Hash/Eq so f64 keys are out there
  too, but f64 values are fully supported upstream.)
- Actual: compiles, silently corrupts data.
- Severity: high (silent data corruption; any generic
  library instantiated with f64 hits it).
- Workaround: f64 K/V documented unsupported in
  pirbaba-hashbrown 0.3.0; no test ships it as working.
- Agents: 3 triage (reject non-word generic args at
  instantiation, or bitcast).

## HB10 — Three generic type parameters: bare syntax error

- Repro (Pirbaba 0.13.1, Step 3 probe CI 51257351258):
  `kaj pick3<K, V, S>(...)` / a type `HashMap<K, V, S>`
  fails with bare `EN: syntax error`. Two type
  parameters work everywhere in this library.
- Expected: N type parameters, or a diagnostic naming
  the 2-parameter limit.
- Actual: bare syntax error at a valid-looking
  declaration.
- Severity: medium-high (blocks the upstream
  `HashMap<K, V, S: BuildHasher, A: Allocator>` shape
  outright; any 3-parameter generic library hits it).
- Workaround: hasher is a `HashBuilder` value passed
  to constructors instead of an `S` type parameter;
  `gun BuildHasher` trait exists for user types but
  cannot parameterise the map.
- Agents: 3 triage.

## HB11 — Composite generic keys (struct / nijlekha): unexplained type mismatch

- Repro (Pirbaba 0.13.1, Step 3 probe CI 51257125755):
  `hashmap_new::<Point, songkhya>()` for a user
  `kathamo Point { x, y }`, and
  `hashmap_new::<nijlekha, songkhya>()`, both fail with
  `EN: type mismatch` at the constructor call, no
  explanation. Tuple keys fail the same way (already
  HB4). There is no Hash/Eq trait dispatch a generic
  container could use for composite keys.
- Expected: composite keys work via Hash/Eq dispatch,
  or a diagnostic saying generic arguments must be
  word-sized scalars and why.
- Actual: unexplained type mismatch.
- Severity: medium (the real generality unlock for
  hashbrown parity; Str* types remain necessities,
  not conveniences).
- Workaround: scalar/char generic keys; owned strings
  via StrHashMap/StrHashSet.
- Agents: 3 triage.

## HB12 — Fn value cast to word: type mismatch, no hint to kaj_code/kaj_poribesh

- Repro (Pirbaba 0.13.1, Step 3 probe CI 51257125755):
  `rupantor::<songkhya>(f)` for a fn/closure value `f`
  is `EN: type mismatch`. The working shape —
  `kaj_code(f)` + `kaj_poribesh(f)` stored as words,
  called via `thikana_dako3(code, env, ...)` — is
  discoverable only from std source.
- Expected: cast works, or diagnostic hints at
  kaj_code/kaj_poribesh.
- Actual: bare type mismatch.
- Severity: low (workaround exists and is now used for
  custom hasher closures).
- Workaround: kaj_code/kaj_poribesh + thikana_dako3.
- Agents: 1-2 triage (diagnostic hint).

## HB13 — 257th generic definition in one module file: bare syntax error (generic-definition cap)

- Repro (Pirbaba 0.13.1, Step 4 CI run 51270992105):
  single-file src/lib.prr with 126 generic impl methods
  (HB7 budget) + 131 generic free functions fails with
  `EN: syntax error` at the `<T>` of the 131st generic
  free function (hashtable_get_disjoint_unchecked_mut2,
  lib.prr:4331:42) — i.e. the 257th generic definition
  in the file. 126 + 130 compile; the next generic
  definition does not, whichever function it is.
- Expected: either no such cap, or a diagnostic naming
  the limit (256 generic definitions per module file?)
  like the documented fn caps.
- Actual: bare syntax error at a valid `<T>`.
- Severity: high for trilingual generic libraries
  (generic free functions are the HB7 workaround, and
  their Banglish/Bangla aliases are generic too).
- Workaround: spliced-module split does NOT help (CI
  run 51271281860: same error in table.prr — cap is per
  package/splice unit, not per file). Step 4 surface is
  therefore word-typed (non-generic HashTable element)
  with trilingual non-generic aliases; library still
  split into src/hashbrown/{core,table,table_aliases}.prr
  for CL52 headroom, consumer-transparent.
- Agents: 3 triage (raise cap and/or name it).

## HB14 — no SIMD group match-mask intrinsic (medium)

- Version: Pirbaba 0.13.1.
- Probe: `simd_memchr(ptr, 17, 103, 0)` compiles and
  returns 16, miss returns -1 (cases "simd memchr probe",
  CI Step 5). LANGUAGE.md documents memchr_simd (SSE2
  pcmpeqb/pmovmskb, first match of one byte) and
  i64x4/f64x2 arithmetic with no comparisons, shuffle, or
  horizontal ops.
- Expected: a SwissTable group scan needs, from one
  16-byte control-group load, match masks for three byte
  values (h2 tag, EMPTY, DELETED) — upstream
  Group::match_byte/match_empty/match_full_or_deleted via
  pcmpeqb+pmovmskb. A `match_mask(ptr, byte) -> mask`
  intrinsic (or SIMD compare + movemask) would express it.
- Actual: only first-match memchr_simd; expressing the
  group scan needs 3 calls per group plus re-scans for
  further candidates, losing to SWAR u64 loads.
- Workaround: SWAR word-parallel group scan (two aligned
  u64 loads, zero-byte-detection masks, tzcnt/popcnt),
  measured in docs/BENCH.md.
- Severity: medium (performance ceiling for hash tables /
  byte-scan data structures; correctness unaffected).

## HB15 — closure type returning bikolpo unsupported (medium)

- Version: Pirbaba 0.13.1. Found Step 6 (CI 51282661966).
- Repro: a method parameter typed
  `f: kaj(songkhya, songkhya) -> bikolpo<songkhya>`
  (upstream raw-entry `FnOnce(&K, V) -> Option<V>` shape).
- Expected: closure/fn type with an Option return, like
  ordinary functions returning `bikolpo<songkhya>`.
- Actual: compile error at the `bikolpo` in the closure
  type: "closure/async error: bad capture, await outside
  async fn, or unsupported closure/async form" — the
  diagnostic does not name the actual limitation.
- Workaround: split into two closures,
  `f: kaj(k, v) -> songkhya` (new value) +
  `keep: kaj(k, v) -> bul` (mittha = remove, the None
  arm); shipped as and_replace_entry_with(f, keep),
  word + Str.
- Severity: medium (API-shape distortion for any
  Option-returning callback; diagnostic misleading).
