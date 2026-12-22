# Pirbaba problems faced building pirbaba-hashbrown

Protocol: minimal repro, expected vs actual, version,
severity, workaround. Parent forwards to the Pirbaba
creator chat; this repo never patches the compiler. All on
Pirbaba **0.13.1** unless stated. Problems are numbered
HB1, HB2, ... in the order faced.

Step 1 status: see below. Known limits inherited from
pirbaba-clap/pirbaba-syn that shaped this design (not
re-reported as HB entries): CL1 no type alias (type names
stay English), CL36 impl-method cap (lean std imports,
202 own methods), CL45 boraddo contents unspecified
(explicit zeroing), CL52 1 MB module cap (lib is far below).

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
