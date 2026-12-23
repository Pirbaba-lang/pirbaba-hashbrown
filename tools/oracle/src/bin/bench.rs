//! Benchmark oracle for pirbaba-hashbrown: real hashbrown 0.17.2 side.
//!
//! Prints one line per case/size, identical protocol to the Pirbaba bench:
//!   BENCH case=<name> n=<n> ns_per_op=<int> checksum=<i64>
//! Checksums must match the Pirbaba side exactly (correctness gate in
//! scripts/bench_compare.sh); ns/op ratios are reported, never gated.
//!
//! Protocol:
//! - Sizes 100, 10_000, 1_000_000 (size-major output order, cases in the
//!   order listed in `main`).
//! - Int key(i) = (i as i64).wrapping_mul(0x9E3779B97F4A7C15 as i64),
//!   val = i as i64. Miss keys use index n + i. Keys are pre-generated
//!   outside timing.
//! - Str key(i) = format!("key-{i:07}-abcdefghij"), val = i as i64.
//!   Miss keys use index n + i. Key/miss `Vec<String>`s are pre-generated
//!   per size outside timing; lookups go through `&str`. String inserts
//!   clone the pre-generated key (an owned `String` key must be allocated
//!   somehow; that allocation is part of the measured insert).
//! - Default cases use `hashbrown::HashMap` with its default hasher
//!   (foldhash RandomState). `int_fx_*` uses `BuildHasherDefault` over
//!   `FxSeedHasher` below, mirroring pirbaba-hashbrown's FX hash with
//!   seed 12345, so hash quality/seed match the Pirbaba side.
//! - `table_*` uses `hashbrown::HashTable<i64>` with caller-supplied
//!   splitmix64 hashes (see `splitmix64`).
//! - insert_grow: fresh map each round. insert_reserved:
//!   `with_capacity(n)` each round. table_insert: fresh
//!   `HashTable::new()` each round (grow; there is no reserved variant).
//!   lookup/iterate/entry: one prefilled map (`with_capacity(n)` +
//!   inserts, untimed) reused across rounds/samples. remove: fresh
//!   prefilled map each round (fill untimed), timed removal of all keys;
//!   only the removal phases are summed into the sample time.
//! - entry: existing keys, `or_insert(-1)`, sum of returned values.
//!   Int entry uses the normal entry API. Str entry uses
//!   `raw_entry_mut().from_key(&str)` (hashbrown default features include
//!   `raw-entry`): the normal entry API takes an owned `String`, which
//!   would allocate/clone per op and be unfair against the Pirbaba
//!   `entry(&str)`; the raw entry matches on the borrowed key and only
//!   the (never-taken here, keys are prefilled) vacant arm clones.
//! - Rounds per sample: n=100 -> 2000, n=10_000 -> 50; n=1_000_000 ->
//!   1 for insert/remove/table_insert, 3 for lookup/iterate/entry.
//!   Samples: 5 for n <= 10_000, 3 for n = 1_000_000. Reported ns/op is
//!   the median sample time divided by rounds*n (integer division).
//! - Warmup: one discarded sample before the measured samples. For
//!   n <= 10_000 it is identical to a measured sample. For n = 1_000_000
//!   lookup/iterate/entry warm up with 1 round; insert/remove/
//!   table_insert warm up with 1 round at n = 100_000 (first 100k keys).
//! - Checksums (wrapping i64, identical to the Pirbaba side):
//!   insert/table_insert: len*1_000_003 + sum of values/elements,
//!   iterated untimed after the last sample; lookup_hit/table_lookup:
//!   sum of found values per round; lookup_miss: count found per round;
//!   remove: sum of removed values + count*1_000_003 per round;
//!   iterate: int sum(k+v), str sum(v + key.len()), per round;
//!   entry: sum of returned values per round.

use hashbrown::hash_map::RawEntryMut;
use hashbrown::{HashMap, HashTable};
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};
use std::hint::black_box;
use std::time::{Duration, Instant};

const SIZES: [usize; 3] = [100, 10_000, 1_000_000];
const WARMUP_N_1M: usize = 100_000;

/// FX-style hasher mirroring pirbaba-hashbrown's `hb_hash_bytes` FX path.
///
/// State starts at seed 12345. Each word step is
/// `state = (state.rotate_left(5) ^ word).wrapping_mul(0x517cc1b727220a95)`.
/// Only int keys are hashed with it here, and `Hash` for `i64` calls
/// `write_i64`, so that is the path that matters; `write` mirrors the
/// byte path anyway (8-byte little-endian chunks, one tail chunk for the
/// remainder, then a length step).
#[derive(Clone)]
struct FxSeedHasher {
    state: u64,
}

impl FxSeedHasher {
    fn step(&mut self, word: u64) {
        self.state = (self.state.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Default for FxSeedHasher {
    fn default() -> Self {
        FxSeedHasher { state: 12345 }
    }
}

impl Hasher for FxSeedHasher {
    fn finish(&self) -> u64 {
        self.state
    }

    fn write(&mut self, bytes: &[u8]) {
        let mut chunks = bytes.chunks_exact(8);
        for chunk in &mut chunks {
            self.step(u64::from_le_bytes(chunk.try_into().expect("8-byte chunk")));
        }
        let tail = chunks.remainder();
        if !tail.is_empty() {
            let mut word: u64 = 0;
            for (i, &b) in tail.iter().enumerate() {
                word |= (b as u64) << (8 * i);
            }
            self.step(word);
        }
        self.step(bytes.len() as u64);
    }

    fn write_i64(&mut self, i: i64) {
        self.step(i as u64);
    }

    fn write_u64(&mut self, i: u64) {
        self.step(i);
    }
}

type FxBuildHasher = BuildHasherDefault<FxSeedHasher>;

/// Caller hash for the `HashTable` cases: splitmix64 finalizer.
fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn int_key(i: usize) -> i64 {
    (i as i64).wrapping_mul(0x9E37_79B9_7F4A_7C15u64 as i64)
}

fn str_key(i: usize) -> String {
    format!("key-{i:07}-abcdefghij")
}

/// Pre-generated keys for one size (built outside all timing).
struct Keys {
    n: usize,
    int_keys: Vec<i64>,
    int_miss: Vec<i64>,
    str_keys: Vec<String>,
    str_miss: Vec<String>,
}

impl Keys {
    fn new(n: usize) -> Keys {
        Keys {
            n,
            int_keys: (0..n).map(int_key).collect(),
            int_miss: (0..n).map(|i| int_key(n + i)).collect(),
            str_keys: (0..n).map(str_key).collect(),
            str_miss: (0..n).map(|i| str_key(n + i)).collect(),
        }
    }
}

/// Which rounds-per-sample class a case falls in at n = 1_000_000.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    /// insert / remove / table_insert: 1 round per sample at 1M,
    /// warmup is 1 round at n = 100_000.
    Fresh,
    /// lookup / iterate / entry: 3 rounds per sample at 1M,
    /// warmup is 1 round at full n.
    Reused,
}

fn rounds_for(n: usize, class: Class) -> usize {
    match n {
        100 => 2000,
        10_000 => 50,
        _ => match class {
            Class::Fresh => 1,
            Class::Reused => 3,
        },
    }
}

fn samples_for(n: usize) -> usize {
    if n <= 10_000 {
        5
    } else {
        3
    }
}

/// (warmup_n, warmup_rounds) for a case at size n.
fn warmup_for(n: usize, class: Class) -> (usize, usize) {
    if n <= 10_000 {
        (n, rounds_for(n, class))
    } else {
        match class {
            Class::Fresh => (WARMUP_N_1M, 1),
            Class::Reused => (n, 1),
        }
    }
}

/// Run `samples` measured samples (callers run one discarded warmup
/// first); return (median ns/op, checksum from the last sample). Each
/// sample closure returns its own timed duration plus the case checksum,
/// so untimed setup/checksum work inside the closure stays out of the
/// measurement.
fn run_bench(
    n: usize,
    class: Class,
    mut sample: impl FnMut() -> (Duration, i64),
) -> (u64, i64) {
    let samples = samples_for(n);
    let ops_per_sample = (rounds_for(n, class) * n) as u128;
    let mut times: Vec<u128> = Vec::with_capacity(samples);
    let mut checksum: i64 = 0;
    for _ in 0..samples {
        let (elapsed, ck) = sample();
        times.push(elapsed.as_nanos());
        checksum = ck;
    }
    times.sort_unstable();
    let median_ns = times[times.len() / 2];
    ((median_ns / ops_per_sample) as u64, checksum)
}

fn print_bench(case: &str, n: usize, result: (u64, i64)) {
    println!(
        "BENCH case={case} n={n} ns_per_op={} checksum={}",
        result.0, result.1
    );
}

// ---------------------------------------------------------------------------
// Int cases, generic over the build hasher (default foldhash or FX).
// ---------------------------------------------------------------------------

fn int_insert<S: BuildHasher + Default>(keys: &Keys, reserved: bool) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Fresh;
    let rounds = rounds_for(n, class);
    let (warm_n, warm_rounds) = warmup_for(n, class);
    let run = |count: usize, rounds: usize| -> (Duration, i64) {
        let mut last: Option<HashMap<i64, i64, S>> = None;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut map: HashMap<i64, i64, S> = if reserved {
                HashMap::with_capacity_and_hasher(count, S::default())
            } else {
                HashMap::with_hasher(S::default())
            };
            for (i, &key) in keys.int_keys[..count].iter().enumerate() {
                map.insert(key, i as i64);
            }
            black_box(&map);
            // Retaining the last map drops the previous round's map
            // inside the timed region; the final map is kept for the
            // untimed checksum below.
            last = Some(map);
        }
        let elapsed = start.elapsed();
        let map = last.expect("at least one round");
        let mut checksum = (map.len() as i64).wrapping_mul(1_000_003);
        for &v in map.values() {
            checksum = checksum.wrapping_add(v);
        }
        (elapsed, checksum)
    };
    black_box(run(warm_n, warm_rounds));
    run_bench(n, class, || run(n, rounds))
}

fn int_prefilled<S: BuildHasher + Default>(keys: &Keys) -> HashMap<i64, i64, S> {
    let mut map: HashMap<i64, i64, S> =
        HashMap::with_capacity_and_hasher(keys.n, S::default());
    for (i, &key) in keys.int_keys.iter().enumerate() {
        map.insert(key, i as i64);
    }
    map
}

fn int_lookup<S: BuildHasher + Default>(keys: &Keys, miss: bool) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let map = int_prefilled::<S>(keys);
    let probes: &[i64] = if miss { &keys.int_miss } else { &keys.int_keys };
    let run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for &key in probes {
                if let Some(&v) = map.get(&key) {
                    // Hit: sum of values. Miss: count found (the +1
                    // keeps count semantics; v is unused on that path).
                    round_sum = round_sum.wrapping_add(if miss { 1 } else { v });
                }
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

fn int_remove(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Fresh;
    let rounds = rounds_for(n, class);
    let (warm_n, warm_rounds) = warmup_for(n, class);
    let run = |count: usize, rounds: usize| -> (Duration, i64) {
        let mut total = Duration::ZERO;
        let mut checksum: i64 = 0;
        for _ in 0..rounds {
            // Fresh prefilled map each round; the fill is untimed.
            let mut map: HashMap<i64, i64> = HashMap::with_capacity(count);
            for (i, &key) in keys.int_keys[..count].iter().enumerate() {
                map.insert(key, i as i64);
            }
            let mut removed_sum: i64 = 0;
            let mut removed_count: i64 = 0;
            let start = Instant::now();
            for &key in &keys.int_keys[..count] {
                if let Some(v) = map.remove(&key) {
                    removed_sum = removed_sum.wrapping_add(v);
                    removed_count += 1;
                }
            }
            total += start.elapsed();
            black_box(&map);
            checksum =
                removed_sum.wrapping_add(removed_count.wrapping_mul(1_000_003));
        }
        (total, checksum)
    };
    black_box(run(warm_n, warm_rounds));
    run_bench(n, class, || run(n, rounds))
}

fn int_iterate(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let map: HashMap<i64, i64> = int_prefilled(keys);
    let run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for (&k, &v) in map.iter() {
                round_sum = round_sum.wrapping_add(k.wrapping_add(v));
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

fn int_entry(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let mut map: HashMap<i64, i64> = int_prefilled(keys);
    let mut run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for &key in &keys.int_keys {
                round_sum = round_sum.wrapping_add(*map.entry(key).or_insert(-1));
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

// ---------------------------------------------------------------------------
// String cases (default hasher; lookups through &str).
// ---------------------------------------------------------------------------

fn str_insert(keys: &Keys, reserved: bool) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Fresh;
    let rounds = rounds_for(n, class);
    let (warm_n, warm_rounds) = warmup_for(n, class);
    let run = |count: usize, rounds: usize| -> (Duration, i64) {
        let mut last: Option<HashMap<String, i64>> = None;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut map: HashMap<String, i64> = if reserved {
                HashMap::with_capacity(count)
            } else {
                HashMap::new()
            };
            for (i, key) in keys.str_keys[..count].iter().enumerate() {
                map.insert(key.clone(), i as i64);
            }
            black_box(&map);
            last = Some(map);
        }
        let elapsed = start.elapsed();
        let map = last.expect("at least one round");
        let mut checksum = (map.len() as i64).wrapping_mul(1_000_003);
        for &v in map.values() {
            checksum = checksum.wrapping_add(v);
        }
        (elapsed, checksum)
    };
    black_box(run(warm_n, warm_rounds));
    run_bench(n, class, || run(n, rounds))
}

fn str_prefilled(keys: &Keys) -> HashMap<String, i64> {
    let mut map: HashMap<String, i64> = HashMap::with_capacity(keys.n);
    for (i, key) in keys.str_keys.iter().enumerate() {
        map.insert(key.clone(), i as i64);
    }
    map
}

fn str_lookup(keys: &Keys, miss: bool) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let map = str_prefilled(keys);
    let probes: &[String] = if miss { &keys.str_miss } else { &keys.str_keys };
    let run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for key in probes {
                if let Some(&v) = map.get(key.as_str()) {
                    round_sum = round_sum.wrapping_add(if miss { 1 } else { v });
                }
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

fn str_remove(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Fresh;
    let rounds = rounds_for(n, class);
    let (warm_n, warm_rounds) = warmup_for(n, class);
    let run = |count: usize, rounds: usize| -> (Duration, i64) {
        let mut total = Duration::ZERO;
        let mut checksum: i64 = 0;
        for _ in 0..rounds {
            let mut map: HashMap<String, i64> = HashMap::with_capacity(count);
            for (i, key) in keys.str_keys[..count].iter().enumerate() {
                map.insert(key.clone(), i as i64);
            }
            let mut removed_sum: i64 = 0;
            let mut removed_count: i64 = 0;
            let start = Instant::now();
            for key in &keys.str_keys[..count] {
                if let Some(v) = map.remove(key.as_str()) {
                    removed_sum = removed_sum.wrapping_add(v);
                    removed_count += 1;
                }
            }
            total += start.elapsed();
            black_box(&map);
            checksum =
                removed_sum.wrapping_add(removed_count.wrapping_mul(1_000_003));
        }
        (total, checksum)
    };
    black_box(run(warm_n, warm_rounds));
    run_bench(n, class, || run(n, rounds))
}

fn str_iterate(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let map = str_prefilled(keys);
    let run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for (k, &v) in map.iter() {
                round_sum = round_sum.wrapping_add(v.wrapping_add(k.len() as i64));
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

fn str_entry(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let mut map = str_prefilled(keys);
    // Raw entry on the borrowed &str: no owned-String clone per op (see
    // module docs). Keys are prefilled, so the vacant arm — the only
    // place a clone happens — is never taken in this bench.
    let mut run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for key in &keys.str_keys {
                let value = match map.raw_entry_mut().from_key(key.as_str()) {
                    RawEntryMut::Occupied(entry) => *entry.into_mut(),
                    RawEntryMut::Vacant(entry) => *entry.insert(key.clone(), -1).1,
                };
                round_sum = round_sum.wrapping_add(value);
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

// ---------------------------------------------------------------------------
// HashTable cases (caller-supplied splitmix64 hashes).
// ---------------------------------------------------------------------------

fn table_insert(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Fresh;
    let rounds = rounds_for(n, class);
    let (warm_n, warm_rounds) = warmup_for(n, class);
    let run = |count: usize, rounds: usize| -> (Duration, i64) {
        let mut last: Option<HashTable<i64>> = None;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut table: HashTable<i64> = HashTable::new();
            for &key in &keys.int_keys[..count] {
                let hash = splitmix64(key as u64);
                let _ = table.insert_unique(hash, key, |&e| splitmix64(e as u64));
            }
            black_box(&table);
            last = Some(table);
        }
        let elapsed = start.elapsed();
        let table = last.expect("at least one round");
        let mut checksum = (table.len() as i64).wrapping_mul(1_000_003);
        for &e in table.iter() {
            checksum = checksum.wrapping_add(e);
        }
        (elapsed, checksum)
    };
    black_box(run(warm_n, warm_rounds));
    run_bench(n, class, || run(n, rounds))
}

fn table_lookup_hit(keys: &Keys) -> (u64, i64) {
    let n = keys.n;
    let class = Class::Reused;
    let rounds = rounds_for(n, class);
    let (_, warm_rounds) = warmup_for(n, class);
    let mut table: HashTable<i64> = HashTable::with_capacity(n);
    for &key in &keys.int_keys {
        let hash = splitmix64(key as u64);
        let _ = table.insert_unique(hash, key, |&e| splitmix64(e as u64));
    }
    let run = |rounds: usize| -> (Duration, i64) {
        let mut checksum: i64 = 0;
        let start = Instant::now();
        for _ in 0..rounds {
            let mut round_sum: i64 = 0;
            for &key in &keys.int_keys {
                let hash = splitmix64(key as u64);
                if let Some(&e) = table.find(hash, |&e| e == key) {
                    round_sum = round_sum.wrapping_add(e);
                }
            }
            black_box(round_sum);
            checksum = round_sum;
        }
        (start.elapsed(), checksum)
    };
    black_box(run(warm_rounds));
    run_bench(n, class, || run(rounds))
}

fn main() {
    type Def = hashbrown::DefaultHashBuilder;
    for &n in &SIZES {
        let keys = Keys::new(n);
        black_box(&keys.int_keys);
        black_box(&keys.str_keys);

        print_bench("int_insert_grow", n, int_insert::<Def>(&keys, false));
        print_bench("int_insert_reserved", n, int_insert::<Def>(&keys, true));
        print_bench("int_lookup_hit", n, int_lookup::<Def>(&keys, false));
        print_bench("int_lookup_miss", n, int_lookup::<Def>(&keys, true));
        print_bench("int_remove", n, int_remove(&keys));
        print_bench("int_iterate", n, int_iterate(&keys));
        print_bench("int_entry", n, int_entry(&keys));

        print_bench("str_insert_grow", n, str_insert(&keys, false));
        print_bench("str_insert_reserved", n, str_insert(&keys, true));
        print_bench("str_lookup_hit", n, str_lookup(&keys, false));
        print_bench("str_lookup_miss", n, str_lookup(&keys, true));
        print_bench("str_remove", n, str_remove(&keys));
        print_bench("str_iterate", n, str_iterate(&keys));
        print_bench("str_entry", n, str_entry(&keys));

        print_bench(
            "int_fx_insert_reserved",
            n,
            int_insert::<FxBuildHasher>(&keys, true),
        );
        print_bench(
            "int_fx_lookup_hit",
            n,
            int_lookup::<FxBuildHasher>(&keys, false),
        );

        print_bench("table_insert", n, table_insert(&keys));
        print_bench("table_lookup_hit", n, table_lookup_hit(&keys));

        // Step 6 lean cases: upstream entry/find are
        // already allocation-free stack values, so the
        // oracle side is the same operation; the Pirbaba
        // side drops its handle/closure allocation.
        print_bench("int_entry_lean", n, int_entry(&keys));
        print_bench("str_entry_lean", n, str_entry(&keys));
        print_bench("table_lookup_lean", n, table_lookup_hit(&keys));
    }
}
