//! Differential oracle for pirbaba-hashbrown Step 1.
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
    val: i64,
}

fn draw(rng: &mut Rng) -> Draw {
    let r1 = rng.next();
    let r2 = rng.next();
    let r3 = rng.next();
    Draw {
        kind: r1 % 100,
        r2,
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

fn int_map_checksum(map: &HashMap<i64, i64>) -> (usize, i64, i64) {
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

    writeln!(out, "TOTAL seqs=5 ops=18000")?;
    out.flush()
}
