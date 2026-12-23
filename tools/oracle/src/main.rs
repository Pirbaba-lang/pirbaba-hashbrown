//! Differential oracle for pirbaba-hashbrown Steps 1-2.
//!
//! Prints a deterministic transcript exercising the real hashbrown 0.17.2
//! `HashMap`/`HashSet` under a fixed xorshift64* operation stream. The
//! Pirbaba implementation prints the identical transcript; the two outputs
//! are compared byte-for-byte by `scripts/diff_compare.sh` (allowlist = 0).
//!
//! Protocol (both sides must match exactly):
//! - RNG xorshift64*: `state ^= state >> 12; state ^= state << 25;
//!   state ^= state >> 27; return state.wrapping_mul(0x2545F4914F6CDD1D)`.
//! - Per op, always draw r1, r2, r3 in that order regardless of op kind:
//!   `kind = r1 % 100`, `key = (r2 % keyspace) as i64` (negated when
//!   `r2 % 7 == 0`; the string sequence instead uses `k{r2 % keyspace}`),
//!   `val = (r3 % 100000) as i64`.
//! - kind: 0-44 insert, 45-64 get, 65-79 contains, 80-91 remove,
//!   92-95 len, 96-97 clear (len when clear is not allowed for the
//!   sequence), 98-99 iterate-checksum.
//! - Iterate checksums are order-independent sums, so hash iteration order
//!   (which differs between implementations) never affects the transcript.

use hashbrown::{HashMap, HashSet};
use std::io::{self, BufWriter, Write};

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Rng { state: seed }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// One drawn operation: kind bucket plus the raw key/value draws.
struct Draw {
    kind: u64,
    r2: u64,
    r3: u64,
    val: i64,
}

fn draw(rng: &mut Rng) -> Draw {
    let r1 = rng.next();
    let r2 = rng.next();
    let r3 = rng.next();
    Draw {
        kind: r1 % 100,
        r2,
        r3,
        val: (r3 % 100_000) as i64,
    }
}

/// Integer key for a draw: `r2 % keyspace`, negated when `r2 % 7 == 0`.
fn int_key(d: &Draw, keyspace: u64) -> i64 {
    let key = (d.r2 % keyspace) as i64;
    if d.r2 % 7 == 0 {
        -key
    } else {
        key
    }
}

fn opt(v: Option<i64>) -> String {
    match v {
        Some(v) => v.to_string(),
        None => "-".to_string(),
    }
}

fn bit(b: bool) -> u8 {
    if b {
        1
    } else {
        0
    }
}

/// Run one `HashMap<i64, i64>` sequence (A, B, C).
fn run_int_map<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
    clear_allowed: bool,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<i64, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=44 => {
                let old = map.insert(key, d.val);
                writeln!(
                    out,
                    "ins {key} {} old={} len={}",
                    d.val,
                    opt(old),
                    map.len()
                )?;
            }
            45..=64 => {
                let v = map.get(&key).copied();
                writeln!(out, "get {key} -> {}", opt(v))?;
            }
            65..=79 => {
                writeln!(out, "has {key} -> {}", bit(map.contains_key(&key)))?;
            }
            80..=91 => {
                let old = map.remove(&key);
                writeln!(out, "rem {key} old={} len={}", opt(old), map.len())?;
            }
            92..=95 => {
                writeln!(out, "len {} empty={}", map.len(), bit(map.is_empty()))?;
            }
            96..=97 => {
                if clear_allowed {
                    map.clear();
                    writeln!(
                        out,
                        "clear len={} empty={}",
                        map.len(),
                        bit(map.is_empty())
                    )?;
                } else {
                    writeln!(out, "len {} empty={}", map.len(), bit(map.is_empty()))?;
                }
            }
            _ => {
                let (count, ksum, vsum) = int_map_checksum(&map);
                writeln!(out, "iter count={count} ksum={ksum} vsum={vsum}")?;
            }
        }
    }
    let (_, ksum, vsum) = int_map_checksum(&map);
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

fn int_map_checksum<S, A: allocator_api2::alloc::Allocator>(
    map: &HashMap<i64, i64, S, A>,
) -> (usize, i64, i64) {
    let mut count = 0usize;
    let mut ksum: i64 = 0;
    let mut vsum: i64 = 0;
    for (k, v) in map.iter() {
        count += 1;
        ksum = ksum.wrapping_add(*k);
        vsum = vsum.wrapping_add(*v);
    }
    (count, ksum, vsum)
}

/// String-key checksum contribution: key length plus sum of its bytes.
fn string_key_sum(key: &str) -> i64 {
    let mut sum = key.len() as i64;
    for b in key.bytes() {
        sum = sum.wrapping_add(b as i64);
    }
    sum
}

fn string_map_checksum(map: &HashMap<String, i64>) -> (usize, i64, i64) {
    let mut count = 0usize;
    let mut ksum: i64 = 0;
    let mut vsum: i64 = 0;
    for (k, v) in map.iter() {
        count += 1;
        ksum = ksum.wrapping_add(string_key_sum(k));
        vsum = vsum.wrapping_add(*v);
    }
    (count, ksum, vsum)
}

/// Run the `HashMap<String, i64>` sequence (D). Keys are `k{n}` with
/// `n = r2 % keyspace` (no negation for string keys).
fn run_string_map<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
    clear_allowed: bool,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<String, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = format!("k{}", d.r2 % keyspace);
        match d.kind {
            0..=44 => {
                let old = map.insert(key.clone(), d.val);
                writeln!(
                    out,
                    "ins {key} {} old={} len={}",
                    d.val,
                    opt(old),
                    map.len()
                )?;
            }
            45..=64 => {
                let v = map.get(&key).copied();
                writeln!(out, "get {key} -> {}", opt(v))?;
            }
            65..=79 => {
                writeln!(out, "has {key} -> {}", bit(map.contains_key(&key)))?;
            }
            80..=91 => {
                let old = map.remove(&key);
                writeln!(out, "rem {key} old={} len={}", opt(old), map.len())?;
            }
            92..=95 => {
                writeln!(out, "len {} empty={}", map.len(), bit(map.is_empty()))?;
            }
            96..=97 => {
                if clear_allowed {
                    map.clear();
                    writeln!(
                        out,
                        "clear len={} empty={}",
                        map.len(),
                        bit(map.is_empty())
                    )?;
                } else {
                    writeln!(out, "len {} empty={}", map.len(), bit(map.is_empty()))?;
                }
            }
            _ => {
                let (count, ksum, vsum) = string_map_checksum(&map);
                writeln!(out, "iter count={count} ksum={ksum} vsum={vsum}")?;
            }
        }
    }
    let (_, ksum, vsum) = string_map_checksum(&map);
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

fn set_checksum(set: &HashSet<i64>) -> (usize, i64) {
    let mut count = 0usize;
    let mut ksum: i64 = 0;
    for k in set.iter() {
        count += 1;
        ksum = ksum.wrapping_add(*k);
    }
    (count, ksum)
}

/// Run the `HashSet<i64>` sequence (E). The get kind (45-64) becomes a
/// contains line, since a set has no values to fetch.
fn run_set<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
    clear_allowed: bool,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut set: HashSet<i64> = HashSet::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=44 => {
                let new = set.insert(key);
                writeln!(out, "ins {key} new={} len={}", bit(new), set.len())?;
            }
            45..=79 => {
                writeln!(out, "has {key} -> {}", bit(set.contains(&key)))?;
            }
            80..=91 => {
                let had = set.remove(&key);
                writeln!(out, "rem {key} had={} len={}", bit(had), set.len())?;
            }
            92..=95 => {
                writeln!(out, "len {} empty={}", set.len(), bit(set.is_empty()))?;
            }
            96..=97 => {
                if clear_allowed {
                    set.clear();
                    writeln!(
                        out,
                        "clear len={} empty={}",
                        set.len(),
                        bit(set.is_empty())
                    )?;
                } else {
                    writeln!(out, "len {} empty={}", set.len(), bit(set.is_empty()))?;
                }
            }
            _ => {
                let (count, ksum) = set_checksum(&set);
                writeln!(out, "iter count={count} ksum={ksum}")?;
            }
        }
    }
    let (_, ksum) = set_checksum(&set);
    writeln!(out, "end {letter} len={} ksum={ksum}", set.len())
}

/// Step 2 sequence F: HashMap everyday surface.
fn run_int_map_step2<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<i64, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=24 => {
                let old = map.insert(key, d.val);
                writeln!(out, "ins {key} {} old={} len={}", d.val, opt(old), map.len())?;
            }
            25..=34 => {
                let got = match map.get_mut(&key) {
                    Some(v) => {
                        *v += 1;
                        Some(*v)
                    }
                    None => None,
                };
                writeln!(out, "upd {key} -> {}", opt(got))?;
            }
            35..=44 => {
                let (res, existing) = match map.try_insert(key, d.val) {
                    Ok(v) => (*v, None),
                    Err(e) => (0, Some(*e.entry.get())),
                };
                match existing {
                    None => writeln!(out, "try {key} {} ok={} len={}", d.val, res, map.len())?,
                    Some(ev) => writeln!(out, "try {key} {} err={} len={}", d.val, ev, map.len())?,
                }
            }
            45..=54 => {
                let v = *map
                    .entry(key)
                    .and_modify(|v| *v += 1)
                    .or_insert(d.val);
                writeln!(out, "ent {key} {} -> {v} len={}", d.val, map.len())?;
            }
            55..=64 => {
                let got = map.get_key_value(&key).map(|(k, v)| (*k, *v));
                match got {
                    Some((k, v)) => writeln!(out, "gkv {key} -> {k}:{v}")?,
                    None => writeln!(out, "gkv {key} -> -")?,
                }
            }
            65..=72 => {
                let got = map.remove_entry(&key);
                match got {
                    Some((k, v)) => writeln!(out, "ren {key} -> {k}:{v} len={}", map.len())?,
                    None => writeln!(out, "ren {key} -> - len={}", map.len())?,
                }
            }
            73..=79 => {
                let mut cloned = map.clone();
                let eq_before = bit(cloned == map);
                cloned.insert(key + 100_000, 1);
                let eq_after = bit(cloned == map);
                writeln!(
                    out,
                    "clone len={} eq={eq_before} eq_after={eq_after}",
                    cloned.len()
                )?;
            }
            80..=84 => {
                let before = map.len();
                map.retain(|k, _| k % 3 != 0);
                writeln!(
                    out,
                    "retain removed={} len={}",
                    before - map.len(),
                    map.len()
                )?;
            }
            85..=89 => {
                let extracted: Vec<(i64, i64)> =
                    map.extract_if(|k, _| *k % 5 == 0).collect();
                let ksum: i64 = extracted.iter().map(|(k, _)| *k).sum();
                writeln!(
                    out,
                    "extract count={} ksum={ksum} len={}",
                    extracted.len(),
                    map.len()
                )?;
            }
            90..=93 => {
                let drained: Vec<(i64, i64)> = map.drain().collect();
                let ksum: i64 = drained.iter().map(|(k, _)| *k).sum();
                writeln!(
                    out,
                    "drain count={} ksum={ksum} len={}",
                    drained.len(),
                    map.len()
                )?;
            }
            94..=96 => {
                for v in map.values_mut() {
                    *v += 1;
                }
                let (_, _, vsum) = int_map_checksum(&map);
                writeln!(out, "vmul len={} vsum={vsum}", map.len())?;
            }
            _ => {
                let (count, ksum, vsum) = int_map_checksum(&map);
                writeln!(out, "iter count={count} ksum={ksum} vsum={vsum}")?;
            }
        }
    }
    let (_, ksum, vsum) = int_map_checksum(&map);
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

/// Step 2 sequence G: HashSet everyday surface.
fn run_set_step2<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut set: HashSet<i64> = HashSet::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=34 => {
                let new = set.insert(key);
                writeln!(out, "ins {key} new={} len={}", bit(new), set.len())?;
            }
            35..=49 => {
                writeln!(out, "get {key} -> {}", opt(set.get(&key).copied()))?;
            }
            50..=64 => {
                let old = set.replace(key);
                writeln!(out, "rep {key} old={} len={}", opt(old), set.len())?;
            }
            65..=79 => {
                let old = set.take(&key);
                writeln!(out, "take {key} old={} len={}", opt(old), set.len())?;
            }
            80..=86 => {
                let v = *set.get_or_insert(key);
                writeln!(out, "goi {key} -> {v} len={}", set.len())?;
            }
            87..=90 => {
                let mut cloned = set.clone();
                let eq_before = bit(cloned == set);
                cloned.insert(key + 100_000);
                let eq_after = bit(cloned == set);
                writeln!(
                    out,
                    "clone len={} eq={eq_before} eq_after={eq_after}",
                    cloned.len()
                )?;
            }
            91..=94 => {
                let before = set.len();
                set.retain(|k| k % 3 != 0);
                writeln!(
                    out,
                    "retain removed={} len={}",
                    before - set.len(),
                    set.len()
                )?;
            }
            95..=97 => {
                let extracted: Vec<i64> = set.extract_if(|k| *k % 5 == 0).collect();
                let ksum: i64 = extracted.iter().sum();
                writeln!(
                    out,
                    "extract count={} ksum={ksum} len={}",
                    extracted.len(),
                    set.len()
                )?;
            }
            _ => {
                let drained: Vec<i64> = set.drain().collect();
                let ksum: i64 = drained.iter().sum();
                writeln!(
                    out,
                    "drain count={} ksum={ksum} len={}",
                    drained.len(),
                    set.len()
                )?;
            }
        }
    }
    let (_, ksum) = set_checksum(&set);
    writeln!(out, "end {letter} len={} ksum={ksum}", set.len())
}

/// Step 2 sequence H: string map everyday surface.
fn run_string_map_step2<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<String, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = format!("k{}", d.r2 % keyspace);
        match d.kind {
            0..=29 => {
                let old = map.insert(key.clone(), d.val);
                writeln!(out, "ins {key} {} old={} len={}", d.val, opt(old), map.len())?;
            }
            30..=44 => {
                let got = match map.get_mut(&key) {
                    Some(v) => {
                        *v += 1;
                        Some(*v)
                    }
                    None => None,
                };
                writeln!(out, "upd {key} -> {}", opt(got))?;
            }
            45..=59 => {
                let (res, existing) = match map.try_insert(key.clone(), d.val) {
                    Ok(v) => (*v, None),
                    Err(e) => (0, Some(*e.entry.get())),
                };
                match existing {
                    None => writeln!(out, "try {key} {} ok={} len={}", d.val, res, map.len())?,
                    Some(ev) => writeln!(out, "try {key} {} err={} len={}", d.val, ev, map.len())?,
                }
            }
            60..=74 => {
                let v = *map
                    .entry(key.clone())
                    .and_modify(|v| *v += 1)
                    .or_insert(d.val);
                writeln!(out, "ent {key} {} -> {v} len={}", d.val, map.len())?;
            }
            75..=79 => {
                let mut cloned = map.clone();
                let eq_before = bit(cloned == map);
                cloned.insert(format!("{key}x"), 1);
                let eq_after = bit(cloned == map);
                writeln!(
                    out,
                    "clone len={} eq={eq_before} eq_after={eq_after}",
                    cloned.len()
                )?;
            }
            80..=86 => {
                let before = map.len();
                map.retain(|_, v| *v % 2 == 0);
                writeln!(
                    out,
                    "retain removed={} len={}",
                    before - map.len(),
                    map.len()
                )?;
            }
            87..=93 => {
                let extracted: Vec<(String, i64)> =
                    map.extract_if(|_, v| *v % 2 == 0).collect();
                let ksum: i64 = extracted.iter().map(|(k, _)| string_key_sum(k)).sum();
                writeln!(
                    out,
                    "extract count={} ksum={ksum} len={}",
                    extracted.len(),
                    map.len()
                )?;
            }
            _ => {
                let drained: Vec<(String, i64)> = map.drain().collect();
                let ksum: i64 = drained.iter().map(|(k, _)| string_key_sum(k)).sum();
                writeln!(
                    out,
                    "drain count={} ksum={ksum} len={}",
                    drained.len(),
                    map.len()
                )?;
            }
        }
    }
    let (_, ksum, vsum) = string_map_checksum(&map);
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

/// Step 3 sequence I: int set algebra (union/intersection/
/// difference/symmetric_difference, predicates, assign ops,
/// set entry / entry_ref) over two sets.
fn run_set_algebra_step3<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut a: HashSet<i64> = HashSet::new();
    let mut b: HashSet<i64> = HashSet::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=29 => {
                let new = a.insert(key);
                writeln!(out, "insA {key} new={} len={}", bit(new), a.len())?;
            }
            30..=49 => {
                let new = b.insert(key);
                writeln!(out, "insB {key} new={} len={}", bit(new), b.len())?;
            }
            50..=59 => {
                let had = a.remove(&key);
                writeln!(out, "remA {key} had={} len={}", bit(had), a.len())?;
            }
            60..=69 => {
                writeln!(
                    out,
                    "has {key} a={} b={}",
                    bit(a.contains(&key)),
                    bit(b.contains(&key))
                )?;
            }
            70..=74 => {
                let uni: Vec<i64> = a.union(&b).copied().collect();
                let inter: Vec<i64> = a.intersection(&b).copied().collect();
                writeln!(
                    out,
                    "alg1 union={}/{} inter={}/{}",
                    uni.len(),
                    uni.iter().sum::<i64>(),
                    inter.len(),
                    inter.iter().sum::<i64>()
                )?;
            }
            75..=79 => {
                let diff: Vec<i64> = a.difference(&b).copied().collect();
                let sym: Vec<i64> = a.symmetric_difference(&b).copied().collect();
                writeln!(
                    out,
                    "alg2 diff={}/{} sym={}/{}",
                    diff.len(),
                    diff.iter().sum::<i64>(),
                    sym.len(),
                    sym.iter().sum::<i64>()
                )?;
            }
            80..=84 => {
                writeln!(
                    out,
                    "pred subset={} superset={} disjoint={}",
                    bit(a.is_subset(&b)),
                    bit(a.is_superset(&b)),
                    bit(a.is_disjoint(&b))
                )?;
            }
            85..=89 => {
                let mode = d.val % 4;
                let changed = match mode {
                    0 => {
                        let c = b.difference(&a).count();
                        a |= &b;
                        c
                    }
                    1 => {
                        let c = a.len() - a.intersection(&b).count();
                        a &= &b;
                        c
                    }
                    2 => {
                        let c = a.intersection(&b).count();
                        a -= &b;
                        c
                    }
                    _ => {
                        let c = b.difference(&a).count() + a.intersection(&b).count();
                        a ^= &b;
                        c
                    }
                };
                let (_, ksum) = set_checksum(&a);
                writeln!(
                    out,
                    "assign mode={mode} changed={changed} len={} ksum={ksum}",
                    a.len()
                )?;
            }
            90..=94 => {
                use hashbrown::hash_set::Entry;
                let occupied = matches!(a.entry(key), Entry::Occupied(_));
                if d.val % 2 == 0 {
                    match a.entry(key) {
                        Entry::Occupied(mut e) => {
                            e.remove();
                        }
                        Entry::Vacant(e) => {
                            e.insert();
                        }
                    }
                } else {
                    a.entry(key).or_insert();
                }
                writeln!(
                    out,
                    "sentry {key} occ={} len={}",
                    bit(occupied),
                    a.len()
                )?;
            }
            _ => {
                let (_, asum) = set_checksum(&a);
                let (_, bsum) = set_checksum(&b);
                writeln!(
                    out,
                    "iter alen={} asum={asum} blen={} bsum={bsum}",
                    a.len(),
                    b.len()
                )?;
            }
        }
    }
    let (_, asum) = set_checksum(&a);
    let (_, bsum) = set_checksum(&b);
    writeln!(
        out,
        "end {letter} alen={} asum={asum} blen={} bsum={bsum}",
        a.len(),
        b.len()
    )
}

/// Step 3 sequence J: string set algebra over two sets.
fn run_string_set_algebra_step3<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut a: HashSet<String> = HashSet::new();
    let mut b: HashSet<String> = HashSet::new();
    let sum = |set: &HashSet<String>| -> i64 { set.iter().map(|k| string_key_sum(k)).sum() };
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = format!("k{}", d.r2 % keyspace);
        match d.kind {
            0..=34 => {
                let new = a.insert(key.clone());
                writeln!(out, "insA {key} new={} len={}", bit(new), a.len())?;
            }
            35..=59 => {
                let new = b.insert(key.clone());
                writeln!(out, "insB {key} new={} len={}", bit(new), b.len())?;
            }
            60..=69 => {
                let had = a.remove(&key);
                writeln!(out, "remA {key} had={} len={}", bit(had), a.len())?;
            }
            70..=79 => {
                let uni: Vec<&String> = a.union(&b).collect();
                let inter: Vec<&String> = a.intersection(&b).collect();
                let diff: Vec<&String> = a.difference(&b).collect();
                let sym: Vec<&String> = a.symmetric_difference(&b).collect();
                let s = |v: &Vec<&String>| -> i64 {
                    v.iter().map(|k| string_key_sum(k)).sum()
                };
                writeln!(
                    out,
                    "alg union={}/{} inter={}/{} diff={}/{} sym={}/{}",
                    uni.len(),
                    s(&uni),
                    inter.len(),
                    s(&inter),
                    diff.len(),
                    s(&diff),
                    sym.len(),
                    s(&sym)
                )?;
            }
            80..=84 => {
                writeln!(
                    out,
                    "pred subset={} superset={} disjoint={}",
                    bit(a.is_subset(&b)),
                    bit(a.is_superset(&b)),
                    bit(a.is_disjoint(&b))
                )?;
            }
            85..=89 => {
                let mode = d.val % 4;
                let changed = match mode {
                    0 => {
                        let c = b.difference(&a).count();
                        a |= &b;
                        c
                    }
                    1 => {
                        let c = a.len() - a.intersection(&b).count();
                        a &= &b;
                        c
                    }
                    2 => {
                        let c = a.intersection(&b).count();
                        a -= &b;
                        c
                    }
                    _ => {
                        let c = b.difference(&a).count() + a.intersection(&b).count();
                        a ^= &b;
                        c
                    }
                };
                writeln!(
                    out,
                    "assign mode={mode} changed={changed} len={} ksum={}",
                    a.len(),
                    sum(&a)
                )?;
            }
            90..=94 => {
                use hashbrown::hash_set::Entry;
                let occupied = matches!(a.entry(key.clone()), Entry::Occupied(_));
                if d.val % 2 == 0 {
                    match a.entry(key.clone()) {
                        Entry::Occupied(mut e) => {
                            e.remove();
                        }
                        Entry::Vacant(e) => {
                            e.insert();
                        }
                    }
                } else {
                    a.entry(key.clone()).or_insert();
                }
                writeln!(
                    out,
                    "sentry {key} occ={} len={}",
                    bit(occupied),
                    a.len()
                )?;
            }
            _ => {
                writeln!(
                    out,
                    "iter alen={} asum={} blen={} bsum={}",
                    a.len(),
                    sum(&a),
                    b.len(),
                    sum(&b)
                )?;
            }
        }
    }
    writeln!(
        out,
        "end {letter} alen={} asum={} blen={} bsum={}",
        a.len(),
        sum(&a),
        b.len(),
        sum(&b)
    )
}

/// Custom BuildHasher for sequence K: hash = 42 ^ key*2654435761,
/// the same formula the Pirbaba custom closure uses.
#[derive(Clone, Default)]
struct CustomBuilder;
struct CustomHasher {
    hash: u64,
}
impl std::hash::Hasher for CustomHasher {
    fn finish(&self) -> u64 {
        self.hash
    }
    fn write(&mut self, bytes: &[u8]) {
        let mut h = 42u64;
        for &byte in bytes {
            h = h.wrapping_mul(33) ^ byte as u64;
        }
        self.hash = h;
    }
    fn write_i64(&mut self, i: i64) {
        self.hash = (42i64 ^ i.wrapping_mul(2_654_435_761)) as u64;
    }
}
impl std::hash::BuildHasher for CustomBuilder {
    type Hasher = CustomHasher;
    fn build_hasher(&self) -> CustomHasher {
        CustomHasher { hash: 0 }
    }
}

/// Step 3 sequence K: custom hasher map + entry_ref +
/// try_insert_entry (OccupiedError) + char map.
fn run_custom_char_step3<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<i64, i64, CustomBuilder> =
        HashMap::with_hasher(CustomBuilder);
    let mut chars: HashMap<char, i64> = HashMap::new();
    let alphabet: [char; 6] = ['a', 'b', 'c', 'd', 'অ', 'z'];
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        let ch = alphabet[(d.r2 % 6) as usize];
        match d.kind {
            0..=39 => {
                let old = map.insert(key, d.val);
                writeln!(
                    out,
                    "ins {key} {} old={} len={} hash={}",
                    d.val,
                    opt(old),
                    map.len(),
                    42i64 ^ key.wrapping_mul(2_654_435_761)
                )?;
            }
            40..=54 => {
                let v = map.get(&key).copied();
                writeln!(out, "get {key} -> {}", opt(v))?;
            }
            55..=64 => {
                let v = *map.entry_ref(&key).or_insert(d.val);
                writeln!(out, "eref {key} {} -> {v} len={}", d.val, map.len())?;
            }
            65..=74 => {
                let (ok, shown) = match map.try_insert(key, d.val) {
                    Ok(v) => (true, *v),
                    Err(e) => (false, *e.entry.get()),
                };
                if ok {
                    writeln!(out, "try {key} {} ok={shown} len={}", d.val, map.len())?;
                } else {
                    writeln!(out, "try {key} {} err={shown} len={}", d.val, map.len())?;
                }
            }
            75..=84 => {
                let old = chars.insert(ch, d.val);
                writeln!(
                    out,
                    "cins {} {} old={} len={}",
                    ch as u32,
                    d.val,
                    opt(old),
                    chars.len()
                )?;
            }
            85..=94 => {
                let v = chars.get(&ch).copied();
                writeln!(out, "cget {} -> {}", ch as u32, opt(v))?;
            }
            _ => {
                let (_, ksum, vsum) = int_map_checksum(&map);
                let csum: i64 = chars.keys().map(|c| *c as i64).sum();
                writeln!(
                    out,
                    "iter len={} ksum={ksum} vsum={vsum} clen={} csum={csum}",
                    map.len(),
                    chars.len()
                )?;
            }
        }
    }
    let (_, ksum, vsum) = int_map_checksum(&map);
    let csum: i64 = chars.keys().map(|c| *c as i64).sum();
    writeln!(
        out,
        "end {letter} len={} ksum={ksum} vsum={vsum} clen={} csum={csum}",
        map.len(),
        chars.len()
    )
}

/// Step 4 caller-hash sequences L/N: HashTable<i64> with an
/// identical deterministic caller hash on both sides.
/// Observable results only; bucket indices are NOT compared
/// (layout is not proven identical). iter_hash candidates
/// are filtered by recomputing the caller hash, matching
/// Pirbaba's exact stored-hash iteration.
fn caller_hash_word(el: &i64) -> u64 {
    let mut h = (*el as u64).wrapping_mul(2_654_435_761);
    h ^= h >> 29;
    h
}

fn caller_hash_collide(el: &i64) -> u64 {
    ((((el % 8) + 8) % 8) as u64) << 57 | 74_565
}

fn caller_hash_str(s: &String) -> u64 {
    let mut h: u64 = 5381;
    for b in s.bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h
}

fn run_table_step4<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
    collide: bool,
) -> io::Result<()> {
    use hashbrown::hash_table::Entry;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut table: hashbrown::HashTable<i64> = hashbrown::HashTable::new();
    let hasher: fn(&i64) -> u64 = if collide {
        caller_hash_collide
    } else {
        caller_hash_word
    };
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        let hash = hasher(&key);
        match d.kind {
            0..=29 => {
                let occ = match table.entry(hash, |x| *x == key, hasher) {
                    Entry::Occupied(_) => true,
                    Entry::Vacant(v) => {
                        v.insert(key);
                        false
                    }
                };
                writeln!(out, "entry {key} occ={} len={}", bit(occ), table.len())?;
            }
            30..=44 => {
                let dup = table.find(hash, |x| *x == key).is_some();
                table.insert_unique(hash, key, hasher);
                writeln!(out, "insu {key} dup={} len={}", bit(dup), table.len())?;
            }
            45..=59 => {
                writeln!(
                    out,
                    "find {key} -> {}",
                    opt(table.find(hash, |x| *x == key).copied())
                )?;
            }
            60..=74 => {
                let removed = match table.find_entry(hash, |x| *x == key) {
                    Ok(o) => {
                        o.remove();
                        true
                    }
                    Err(_) => false,
                };
                writeln!(
                    out,
                    "fentry {key} removed={} len={}",
                    bit(removed),
                    table.len()
                )?;
            }
            75..=79 => {
                let exact: Vec<i64> = table
                    .iter_hash(hash)
                    .filter(|x| hasher(x) == hash)
                    .copied()
                    .collect();
                let sum: i64 = exact.iter().sum();
                writeln!(out, "ihash {key} n={} sum={sum}", exact.len())?;
            }
            80..=84 => {
                let before = table.len();
                table.retain(|x| *x % 3 != 0);
                writeln!(
                    out,
                    "retain removed={} len={}",
                    before - table.len(),
                    table.len()
                )?;
            }
            85..=89 => {
                let extracted: Vec<i64> = table.extract_if(|x| *x % 5 == 0).collect();
                let sum: i64 = extracted.iter().sum();
                writeln!(
                    out,
                    "extract n={} sum={sum} len={}",
                    extracted.len(),
                    table.len()
                )?;
            }
            90..=94 => {
                if d.val % 2 == 0 {
                    table.reserve(50, hasher);
                } else {
                    table.shrink_to_fit(hasher);
                }
                let sum: i64 = table.iter().sum();
                writeln!(out, "grow len={} sum={sum}", table.len())?;
            }
            _ => {
                if d.val % 7 == 0 {
                    let drained: Vec<i64> = table.drain().collect();
                    let sum: i64 = drained.iter().sum();
                    writeln!(
                        out,
                        "drain n={} sum={sum} len={}",
                        drained.len(),
                        table.len()
                    )?;
                } else {
                    let sum: i64 = table.iter().sum();
                    writeln!(out, "iter n={} sum={sum}", table.len())?;
                }
            }
        }
    }
    let sum: i64 = table.iter().sum();
    writeln!(out, "end {letter} len={} sum={sum}", table.len())
}

/// Step 4 sequence M: HashTable<String> caller-hash surface.
fn run_string_table_step4<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    use hashbrown::hash_table::Entry;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut table: hashbrown::HashTable<String> = hashbrown::HashTable::new();
    let key_sum = |s: &String| -> i64 { s.len() as i64 + s.bytes().map(|b| b as i64).sum::<i64>() };
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = format!("k{}", d.r2 % keyspace);
        let hash = caller_hash_str(&key);
        match d.kind {
            0..=29 => {
                let occ = match table.entry(hash, |x| *x == key, caller_hash_str) {
                    Entry::Occupied(_) => true,
                    Entry::Vacant(v) => {
                        v.insert(key.clone());
                        false
                    }
                };
                writeln!(out, "entry {key} occ={} len={}", bit(occ), table.len())?;
            }
            30..=44 => {
                let dup = table.find(hash, |x| *x == key).is_some();
                table.insert_unique(hash, key.clone(), caller_hash_str);
                writeln!(out, "insu {key} dup={} len={}", bit(dup), table.len())?;
            }
            45..=59 => {
                let found = table.find(hash, |x| *x == key);
                match found {
                    Some(v) => writeln!(out, "find {key} -> {v}")?,
                    None => writeln!(out, "find {key} -> -")?,
                }
            }
            60..=74 => {
                let removed = match table.find_entry(hash, |x| *x == key) {
                    Ok(o) => {
                        o.remove();
                        true
                    }
                    Err(_) => false,
                };
                writeln!(
                    out,
                    "fentry {key} removed={} len={}",
                    bit(removed),
                    table.len()
                )?;
            }
            75..=79 => {
                let exact: Vec<&String> = table
                    .iter_hash(hash)
                    .filter(|x| caller_hash_str(x) == hash)
                    .collect();
                let sum: i64 = exact.iter().map(|s| key_sum(s)).sum();
                writeln!(out, "ihash {key} n={} sum={sum}", exact.len())?;
            }
            80..=84 => {
                let before = table.len();
                table.retain(|x| x.len() % 2 == 0);
                writeln!(
                    out,
                    "retain removed={} len={}",
                    before - table.len(),
                    table.len()
                )?;
            }
            85..=89 => {
                let extracted: Vec<String> =
                    table.extract_if(|x| x.len() % 2 == 1).collect();
                let sum: i64 = extracted.iter().map(|s| key_sum(s)).sum();
                writeln!(
                    out,
                    "extract n={} sum={sum} len={}",
                    extracted.len(),
                    table.len()
                )?;
            }
            90..=94 => {
                if d.val % 2 == 0 {
                    table.reserve(50, caller_hash_str);
                } else {
                    table.shrink_to_fit(caller_hash_str);
                }
                let sum: i64 = table.iter().map(|s| key_sum(s)).sum();
                writeln!(out, "grow len={} sum={sum}", table.len())?;
            }
            _ => {
                if d.val % 7 == 0 {
                    let drained: Vec<String> = table.drain().collect();
                    let sum: i64 = drained.iter().map(|s| key_sum(s)).sum();
                    writeln!(
                        out,
                        "drain n={} sum={sum} len={}",
                        drained.len(),
                        table.len()
                    )?;
                } else {
                    let sum: i64 = table.iter().map(|s| key_sum(s)).sum();
                    writeln!(out, "iter n={} sum={sum}", table.len())?;
                }
            }
        }
    }
    let sum: i64 = table.iter().map(|s| key_sum(s)).sum();
    writeln!(out, "end {letter} len={} sum={sum}", table.len())
}

/// Step 5 sequence O: map get_disjoint_mut arity-2,
/// clone_from, From-array equivalents. Overlap (key == key2)
/// prints mask=-1: upstream get_disjoint_mut panics on
/// duplicate keys, pirbaba-hashbrown reports -1 (documented
/// deviation), so the oracle does not call it in that case.
fn run_surface_step5<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<i64, i64> = HashMap::new();
    let mut dst: HashMap<i64, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        let key2 = {
            let k = (d.r3 % keyspace) as i64;
            if d.r3 % 7 == 0 {
                -k
            } else {
                k
            }
        };
        match d.kind {
            0..=39 => {
                let old = map.insert(key, d.val);
                writeln!(
                    out,
                    "ins {key} {} old={} len={}",
                    d.val,
                    opt(old),
                    map.len()
                )?;
            }
            40..=64 => {
                if key == key2 {
                    // Pirbaba side: mask=-1, outs stay -1/-1
                    // printed as -:-, written=0. Only print
                    // mask=-1 when the key is present (same
                    // bucket); absent duplicate gives mask=0
                    // on the Pirbaba side.
                    if map.contains_key(&key) {
                        writeln!(out, "disj {key} {key2} mask=-1 out=-:- written=0")?;
                    } else {
                        writeln!(out, "disj {key} {key2} mask=0 out=-:- written=0")?;
                    }
                } else {
                    let [a, b] = map.get_disjoint_mut([&key, &key2]);
                    let (mask, out1, out2) = match (a, b) {
                        (Some(x), Some(y)) => {
                            let (vx, vy) = (*x, *y);
                            *x += 1;
                            *y += 1;
                            (3, Some(vx), Some(vy))
                        }
                        (Some(x), None) => {
                            let vx = *x;
                            *x += 1;
                            (1, Some(vx), None)
                        }
                        (None, Some(y)) => {
                            let vy = *y;
                            *y += 1;
                            (2, None, Some(vy))
                        }
                        (None, None) => (0, None, None),
                    };
                    let written = (mask & 1) + ((mask >> 1) & 1);
                    writeln!(
                        out,
                        "disj {key} {key2} mask={mask} out={}:{} written={written}",
                        opt(out1),
                        opt(out2)
                    )?;
                }
            }
            65..=79 => {
                dst.clone_from(&map);
                let eq_before = bit(dst == map);
                dst.insert(key + 100_000, 1);
                let eq_after = bit(dst == map);
                writeln!(
                    out,
                    "clone_from ok=1 len={} eq={eq_before} eq_after={eq_after}",
                    dst.len()
                )?;
            }
            80..=89 => {
                let fp: HashMap<i64, i64> =
                    HashMap::from([(key, d.val), (key2, d.val + 1), (key, d.val + 2)]);
                writeln!(
                    out,
                    "from_pairs len={} get={}",
                    fp.len(),
                    opt(fp.get(&key).copied())
                )?;
            }
            _ => {
                let old = map.remove(&key);
                writeln!(out, "rem {key} old={} len={}", opt(old), map.len())?;
            }
        }
    }
    let (count, ksum, vsum) = int_map_checksum(&map);
    let _ = count;
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

/// Counting allocator for Step 6 sequences P/Q: wraps
/// Global, shares counters across clones (the Pirbaba
/// HbAllocator clone-alias shape). Transcript prints only
/// activity/balance booleans + live bytes after drop;
/// exact counts differ by layout and are not transcripted.
#[derive(Clone, Default)]
struct CountingAlloc {
    inner: std::rc::Rc<CountingInner>,
}

#[derive(Default)]
struct CountingInner {
    allocs: std::cell::Cell<usize>,
    frees: std::cell::Cell<usize>,
    live: std::cell::Cell<isize>,
}

unsafe impl allocator_api2::alloc::Allocator for CountingAlloc {
    fn allocate(
        &self,
        layout: std::alloc::Layout,
    ) -> Result<std::ptr::NonNull<[u8]>, allocator_api2::alloc::AllocError> {
        let r = allocator_api2::alloc::Global.allocate(layout);
        if r.is_ok() {
            self.inner.allocs.set(self.inner.allocs.get() + 1);
            self.inner
                .live
                .set(self.inner.live.get() + layout.size() as isize);
        }
        r
    }

    unsafe fn deallocate(&self, ptr: std::ptr::NonNull<u8>, layout: std::alloc::Layout) {
        self.inner.frees.set(self.inner.frees.get() + 1);
        self.inner
            .live
            .set(self.inner.live.get() - layout.size() as isize);
        unsafe { allocator_api2::alloc::Global.deallocate(ptr, layout) }
    }
}

impl CountingAlloc {
    fn active(&self) -> bool {
        self.inner.allocs.get() > 0
    }
    fn balance(&self) -> bool {
        self.inner.allocs.get() == self.inner.frees.get()
    }
    fn live(&self) -> isize {
        self.inner.live.get()
    }
}

/// Step 6 sequence P: allocator-routed word map + raw
/// entry + lean-equivalent entry forms.
fn run_raw_step6<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    use hashbrown::hash_map::RawEntryMut;
    use std::hash::BuildHasher as _;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let alloc = CountingAlloc::default();
    let mut map: HashMap<i64, i64, hashbrown::DefaultHashBuilder, CountingAlloc> =
        HashMap::new_in(alloc.clone());
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=24 => {
                let (occ, got) = match map.raw_entry_mut().from_key(&key) {
                    RawEntryMut::Occupied(e) => (1, *e.into_mut()),
                    RawEntryMut::Vacant(e) => (0, *e.insert(key, d.val).1),
                };
                writeln!(out, "raw_key {key} occ={occ} got={got} len={}", map.len())?;
            }
            25..=44 => {
                let hash = map.hasher().hash_one(key);
                let (occ, got) = match map.raw_entry_mut().from_hash(hash, |k| *k == key) {
                    RawEntryMut::Occupied(e) => (1, *e.into_mut()),
                    RawEntryMut::Vacant(e) => (0, *e.insert(key, d.val).1),
                };
                writeln!(out, "raw_hash {key} occ={occ} got={got} len={}", map.len())?;
            }
            45..=59 => {
                let got = *map.entry(key).or_insert(d.val);
                writeln!(out, "lean {key} got={got} len={}", map.len())?;
            }
            60..=74 => {
                let occ = bit(map.contains_key(&key));
                let mut modified = 0;
                match map.raw_entry_mut().from_key(&key) {
                    RawEntryMut::Occupied(mut e) => {
                        // RawOccupiedEntryMut has no and_modify
                        // upstream (that is on RawEntryMut); same
                        // observable mutation via get_mut.
                        let k = *e.key();
                        *e.get_mut() += k;
                        modified = 1;
                    }
                    RawEntryMut::Vacant(_) => {}
                }
                writeln!(
                    out,
                    "raw_modify {key} occ={occ} mod={modified} val={}",
                    opt(map.get(&key).copied())
                )?;
            }
            75..=84 => {
                let (occ, result) = match map.raw_entry_mut().from_key(&key) {
                    RawEntryMut::Occupied(mut e) => (1, e.insert(d.val)),
                    RawEntryMut::Vacant(e) => (0, *e.insert(key, d.val).1),
                };
                writeln!(
                    out,
                    "raw_split {key} occ={occ} result={result} len={}",
                    map.len()
                )?;
            }
            85..=89 => {
                let cloned = map.clone();
                writeln!(
                    out,
                    "alloc_clone len={} eq={} active={}",
                    cloned.len(),
                    bit(cloned == map),
                    bit(alloc.active())
                )?;
            }
            90..=94 => {
                writeln!(
                    out,
                    "lean_state {key} has={} val={}",
                    bit(map.contains_key(&key)),
                    opt(map.get(&key).copied())
                )?;
            }
            _ => {
                let (count, ksum, vsum) = int_map_checksum(&map);
                writeln!(out, "iter count={count} ksum={ksum} vsum={vsum}")?;
            }
        }
    }
    let (_, ksum, vsum) = int_map_checksum(&map);
    let end_len = map.len();
    drop(map);
    writeln!(
        out,
        "end {letter} len={end_len} ksum={ksum} vsum={vsum} alloc_live={} alloc_active={} alloc_balance={}",
        alloc.live(),
        bit(alloc.active()),
        bit(alloc.balance())
    )
}

/// Step 6 sequence Q: allocator-routed String map + raw
/// entry + lean-equivalent entry forms.
fn run_str_raw_step6<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    use hashbrown::hash_map::RawEntryMut;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let alloc = CountingAlloc::default();
    let mut map: HashMap<String, i64, hashbrown::DefaultHashBuilder, CountingAlloc> =
        HashMap::new_in(alloc.clone());
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = format!("k{}", d.r2 % keyspace);
        match d.kind {
            0..=34 => {
                let (occ, got) = match map.raw_entry_mut().from_key(key.as_str()) {
                    RawEntryMut::Occupied(e) => (1, *e.into_mut()),
                    RawEntryMut::Vacant(e) => (0, *e.insert(key.clone(), d.val).1),
                };
                writeln!(out, "str_raw {key} occ={occ} got={got} len={}", map.len())?;
            }
            35..=54 => {
                // Lean-equivalent: raw entry on borrowed key
                // (normal entry would clone the String).
                let got = match map.raw_entry_mut().from_key(key.as_str()) {
                    RawEntryMut::Occupied(e) => *e.into_mut(),
                    RawEntryMut::Vacant(e) => *e.insert(key.clone(), d.val).1,
                };
                writeln!(out, "str_lean {key} got={got} len={}", map.len())?;
            }
            55..=69 => {
                let occ = bit(map.contains_key(key.as_str()));
                let mut modified = 0;
                match map.raw_entry_mut().from_key(key.as_str()) {
                    RawEntryMut::Occupied(mut e) => {
                        *e.get_mut() += 1;
                        modified = 1;
                    }
                    RawEntryMut::Vacant(_) => {}
                }
                writeln!(
                    out,
                    "str_raw_modify {key} occ={occ} mod={modified} val={}",
                    opt(map.get(key.as_str()).copied())
                )?;
            }
            70..=84 => {
                let (occ, result) = match map.raw_entry_mut().from_key(key.as_str()) {
                    RawEntryMut::Occupied(mut e) => (1, e.insert(d.val)),
                    RawEntryMut::Vacant(e) => (0, *e.insert(key.clone(), d.val).1),
                };
                writeln!(
                    out,
                    "str_raw_split {key} occ={occ} result={result} len={}",
                    map.len()
                )?;
            }
            85..=94 => {
                let cloned = map.clone();
                writeln!(
                    out,
                    "str_alloc_clone len={} eq={} active={}",
                    cloned.len(),
                    bit(cloned == map),
                    bit(alloc.active())
                )?;
            }
            _ => {
                let mut ksum: i64 = 0;
                let mut vsum: i64 = 0;
                for (k, v) in map.iter() {
                    ksum += k.len() as i64 + k.bytes().map(|b| b as i64).sum::<i64>();
                    vsum += v;
                }
                writeln!(out, "iter count={} ksum={ksum} vsum={vsum}", map.len())?;
            }
        }
    }
    let mut ksum: i64 = 0;
    let mut vsum: i64 = 0;
    for (k, v) in map.iter() {
        ksum += k.len() as i64 + k.bytes().map(|b| b as i64).sum::<i64>();
        vsum += v;
    }
    let end_len = map.len();
    drop(map);
    writeln!(
        out,
        "end {letter} len={end_len} ksum={ksum} vsum={vsum} alloc_live={} alloc_active={} alloc_balance={}",
        alloc.live(),
        bit(alloc.active()),
        bit(alloc.balance())
    )
}


/// Step 7 sequence R: rustc entry + disjoint key-value +
/// insert_unique_unchecked + From<HashMap> set form.
fn run_rustc_step7<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    use hashbrown::hash_map::RustcEntry;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<i64, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let key = int_key(&d, keyspace);
        match d.kind {
            0..=29 => {
                let (occ, got) = match map.rustc_entry(key) {
                    RustcEntry::Occupied(e) => (1, *e.into_mut()),
                    RustcEntry::Vacant(e) => (0, *e.insert(d.val)),
                };
                writeln!(out, "rustc_entry {key} occ={occ} got={got} len={}", map.len())?;
            }
            30..=49 => {
                let (ok_val, err_key, err_val, entry_get) = match map.rustc_try_insert(key, d.val) {
                    Ok(v) => (*v, -1, -1, -1),
                    Err(e) => (-1, e.key, e.value, *e.entry.get()),
                };
                writeln!(
                    out,
                    "rustc_try {key} ok={ok_val} err_key={err_key} err_val={err_val} entry_get={entry_get} len={}",
                    map.len()
                )?;
            }
            50..=64 => {
                let key2 = key + 1;
                let [a, b] = map.get_disjoint_key_value_mut([&key, &key2]);
                let (mask, k1, v1, k2, v2) = match (a, b) {
                    (Some((ka, va)), Some((kb, vb))) => (3, *ka, *va, *kb, *vb),
                    (Some((ka, va)), None) => (1, *ka, *va, -1_000_000, -1_000_000),
                    (None, Some((kb, vb))) => (2, -1_000_000, -1_000_000, *kb, *vb),
                    (None, None) => (0, -1_000_000, -1_000_000, -1_000_000, -1_000_000),
                };
                writeln!(
                    out,
                    "disjoint_kv {key} mask={mask} k1={k1} v1={v1} k2={k2} v2={v2}"
                )?;
            }
            65..=79 => {
                let present = map.contains_key(&key);
                let mut placed = false;
                if !present {
                    // SAFETY: key checked absent above.
                    unsafe { map.insert_unique_unchecked(key, d.val) };
                    placed = true;
                }
                writeln!(
                    out,
                    "insert_unique {key} present={} placed={} len={}",
                    bit(present),
                    bit(placed),
                    map.len()
                )?;
            }
            80..=89 => {
                // From<HashMap<T, ()>>: build the unit map
                // from current keys, convert, compare.
                let unit: HashMap<i64, ()> = map.keys().map(|k| (*k, ())).collect();
                let set: HashSet<i64> = HashSet::from(unit);
                writeln!(
                    out,
                    "from_map len={} contains={}",
                    set.len(),
                    bit(set.contains(&key))
                )?;
            }
            _ => {
                let (count, ksum, vsum) = int_map_checksum(&map);
                writeln!(out, "iter count={count} ksum={ksum} vsum={vsum}")?;
            }
        }
    }
    let (_, ksum, vsum) = int_map_checksum(&map);
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

/// Step 7 sequence S: String rustc entry + disjoint
/// key-value + insert_unique_unchecked + from_map.
fn run_str_rustc_step7<W: Write>(
    out: &mut W,
    letter: char,
    seed: u64,
    ops: u64,
    keyspace: u64,
) -> io::Result<()> {
    use hashbrown::hash_map::RustcEntry;
    writeln!(out, "seq {letter} ops={ops} keyspace={keyspace}")?;
    let mut rng = Rng::new(seed);
    let mut map: HashMap<String, i64> = HashMap::new();
    for _ in 0..ops {
        let d = draw(&mut rng);
        let n = d.r2 % keyspace;
        let key = format!("k{n}");
        match d.kind {
            0..=34 => {
                let (occ, got) = match map.rustc_entry(key.clone()) {
                    RustcEntry::Occupied(e) => (1, *e.into_mut()),
                    RustcEntry::Vacant(e) => (0, *e.insert(d.val)),
                };
                writeln!(out, "str_rustc {key} occ={occ} got={got} len={}", map.len())?;
            }
            35..=54 => {
                let (ok_val, err_val, entry_get) =
                    match map.rustc_try_insert(key.clone(), d.val) {
                        Ok(v) => (*v, -1, -1),
                        Err(e) => (-1, e.value, *e.entry.get()),
                    };
                writeln!(
                    out,
                    "str_rustc_try {key} ok={ok_val} err_val={err_val} entry_get={entry_get} len={}",
                    map.len()
                )?;
            }
            55..=69 => {
                let key2 = format!("k{}", (n + 1) % keyspace);
                let [a, b] = map.get_disjoint_key_value_mut([key.as_str(), key2.as_str()]);
                let (mask, k1, v1, k2, v2) = match (a, b) {
                    (Some((ka, va)), Some((kb, vb))) => {
                        (3, ka.clone(), *va, kb.clone(), *vb)
                    }
                    (Some((ka, va)), None) => (1, ka.clone(), *va, String::new(), -1_000_000),
                    (None, Some((kb, vb))) => (2, String::new(), -1_000_000, kb.clone(), *vb),
                    (None, None) => (0, String::new(), -1_000_000, String::new(), -1_000_000),
                };
                writeln!(
                    out,
                    "str_disjoint_kv {key} mask={mask} k1={k1} v1={v1} k2={k2} v2={v2}"
                )?;
            }
            70..=84 => {
                let present = map.contains_key(key.as_str());
                let mut placed = false;
                if !present {
                    // SAFETY: key checked absent above.
                    unsafe { map.insert_unique_unchecked(key.clone(), d.val) };
                    placed = true;
                }
                writeln!(
                    out,
                    "str_insert_unique {key} present={} placed={} len={}",
                    bit(present),
                    bit(placed),
                    map.len()
                )?;
            }
            85..=94 => {
                let unit: HashMap<String, ()> =
                    map.keys().map(|k| (k.clone(), ())).collect();
                let set: HashSet<String> = HashSet::from(unit);
                writeln!(
                    out,
                    "str_from_map len={} contains={}",
                    set.len(),
                    bit(set.contains(key.as_str()))
                )?;
            }
            _ => {
                let mut ksum: i64 = 0;
                let mut vsum: i64 = 0;
                for (k, v) in map.iter() {
                    ksum += k.len() as i64 + k.bytes().map(|b| b as i64).sum::<i64>();
                    vsum += v;
                }
                writeln!(out, "iter count={} ksum={ksum} vsum={vsum}", map.len())?;
            }
        }
    }
    let mut ksum: i64 = 0;
    let mut vsum: i64 = 0;
    for (k, v) in map.iter() {
        ksum += k.len() as i64 + k.bytes().map(|b| b as i64).sum::<i64>();
        vsum += v;
    }
    writeln!(out, "end {letter} len={} ksum={ksum} vsum={vsum}", map.len())
}

fn main() -> io::Result<()> {
    let stdout = io::stdout();
    let lock = stdout.lock();
    let mut out = BufWriter::new(lock);

    // seq A: heavy collisions / tombstones, clear allowed.
    run_int_map(&mut out, 'A', 0x9E37_79B9_7F4A_7C15, 3000, 64, true)?;
    // seq B: growth over a large keyspace, clear NOT allowed (len instead).
    run_int_map(&mut out, 'B', 0xD1B5_4A32_D192_ED03, 5000, 100_000, false)?;
    // seq C: tiny keyspace, overwrite/remove churn, clear allowed.
    run_int_map(&mut out, 'C', 0x2545_F491_4F6C_DD1D, 4000, 8, true)?;
    // seq D: string keys, clear allowed.
    run_string_map(&mut out, 'D', 0xA076_1D64_78BD_642F, 3000, 128, true)?;
    // seq E: set, clear allowed.
    run_set(&mut out, 'E', 0xE703_7ED1_A0B4_28DB, 3000, 96, true)?;

    run_int_map_step2(&mut out, 'F', 0x9E37_79B9_7F4A_7C16, 4000, 64)?;
    run_set_step2(&mut out, 'G', 0xD1B5_4A32_D192_ED04, 3000, 96)?;
    run_string_map_step2(&mut out, 'H', 0xA076_1D64_78BD_6420, 2000, 32)?;

    run_set_algebra_step3(&mut out, 'I', 0x9E37_79B9_7F4A_7C17, 3000, 48)?;
    run_string_set_algebra_step3(&mut out, 'J', 0xD1B5_4A32_D192_ED05, 2000, 32)?;
    run_custom_char_step3(&mut out, 'K', 0x2545_F491_4F6C_DD1E, 2000, 64)?;

    run_table_step4(&mut out, 'L', 0x9E37_79B9_7F4A_7C18, 4000, 64, false)?;
    run_string_table_step4(&mut out, 'M', 0xD1B5_4A32_D192_ED06, 3000, 32)?;
    run_table_step4(&mut out, 'N', 0x2545_F491_4F6C_DD1F, 2000, 128, true)?;

    run_surface_step5(&mut out, 'O', 0x9E37_79B9_7F4A_7C19, 2000, 64)?;
    run_raw_step6(&mut out, 'P', 0xD1B5_4A32_D192_ED07, 2000, 64)?;
    run_str_raw_step6(&mut out, 'Q', 0xA076_1D64_78BD_6430, 2000, 32)?;
    run_rustc_step7(&mut out, 'R', 0x9E37_79B9_7F4A_7C1A, 2000, 64)?;
    run_str_rustc_step7(&mut out, 'S', 0xD1B5_4A32_D192_ED08, 2000, 32)?;

    writeln!(out, "TOTAL seqs=19 ops=53000")?;
    out.flush()
}
