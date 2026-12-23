# Pirbaba problems faced building pirbaba-hashbrown

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All on
Pirbaba **0.13.1** unless stated. Problems are numbered
HB1, HB2, ... in the order faced.

Step 1 status: HB1–HB3 below (fixes exist on a pirbaba-lang
branch/PR, not merged/released as of Step 2 start; Step 2
stayed on released 0.13.1, workarounds kept). Step 2 added
HB4–HB6. Known limits inherited from pirbaba-clap/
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
