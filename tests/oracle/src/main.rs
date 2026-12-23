// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `radix_trie` 0.3.1.
//!
//! A case is a line `OP KEY A : R...`. KEY is a byte string in hexadecimal, and `-` is the empty one. A and the
//! results are numbers in base 10. An optional value is 0 for `None`, and the value plus 1 for `Some`. All cases act
//! on one `Trie<Vec<u8>, u64>`. The operations:
//!
//! - `i` insert(KEY, A), and what it returned; `g` get(KEY); `r` remove(KEY); `c` whether it contains KEY
//! - `d` the keys under KEY: their number, and digests of the keys and of the pairs; `e` the same of all pairs, of
//!   `keys`, and the sum of `values`; `m` get_mut(KEY), set to A, and the old value; `p` the lengths of the prefixes
//!   of KEY that have a value
//! - `a` get_ancestor_value(KEY); `n` the length of the key of get_ancestor(KEY)
//! - `l` len
//! - `z` a new trie

use radix_trie::{Trie, TrieCommon};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: u64) -> u64 {
        self.next() % end
    }

    /// A short key over few bytes, so that keys often start each other.
    fn key(&mut self, alphabet: &[u8], longest: u64) -> Vec<u8> {
        let n = self.below(longest + 1);
        (0..n).map(|_| alphabet[self.below(alphabet.len() as u64) as usize]).collect()
    }
}

fn hex(key: &[u8]) -> String {
    if key.is_empty() {
        return "-".to_string();
    }
    key.iter().map(|b| format!("{:02x}", b)).collect()
}

const P: u64 = 1_000_000_007;

// A digest of a key, the same in tests/vector_test.
fn hash(key: &[u8]) -> u64 {
    let mut h: u64 = 7;
    for &b in key {
        h = (h * 257 + b as u64 + 1) % P;
    }
    h
}

// A digest of pairs, keys and values that doesn't depend on their order.
fn digest<'a>(pairs: impl Iterator<Item = (&'a [u8], u64)>) -> Vec<u64> {
    let (mut n, mut keys, mut both) = (0u64, 0u64, 0u64);
    for (k, v) in pairs {
        n += 1;
        keys = (keys + hash(k)) % P;
        both = (both + (hash(k) * 1_000_003 + v) % P) % P;
    }
    vec![n, keys, both]
}

fn opt(v: Option<&u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("a file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = Random { state: 2026 };
    let alphabets: [&[u8]; 4] = [b"ab", b"abc", &[0, 1, 0x61, 0xff], b"abcdefgh"];
    let mut trie: Trie<Vec<u8>, u64>;
    let mut cases = 0u64;
    for round in 0..2_000u64 {
        let alphabet = alphabets[(round % 4) as usize];
        let longest = 2 + round % 7;
        writeln!(out, "z - 0 :").unwrap();
        trie = Trie::new();
        let steps = 20 + random.below(200);
        for _ in 0..steps {
            let key = random.key(alphabet, longest);
            let a = random.below(1_000_000);
            let op = match random.below(26) {
                0..=6 => b'i',
                7 | 8 => b'g',
                9..=11 => b'r',
                12 | 13 => b'c',
                14 | 15 => b'a',
                16 | 17 => b'n',
                18 | 19 => b'd',
                20 => b'e',
                21 | 22 => b'm',
                23 | 24 => b'p',
                _ => b'l',
            };
            let results: Vec<u64> = match op {
                b'i' => vec![opt(trie.insert(key.clone(), a).as_ref())],
                b'g' => vec![opt(trie.get(&key))],
                b'r' => vec![opt(trie.remove(&key).as_ref())],
                b'c' => vec![trie.get(&key).is_some() as u64],
                b'a' => vec![opt(trie.get_ancestor_value(&key))],
                b'n' => match trie.get_ancestor(&key) {
                    Some(sub) => vec![sub.key().map(|k| k.len() as u64 + 1).unwrap_or(0)],
                    None => vec![0],
                },
                b'd' => match trie.get_raw_descendant(&key) {
                    Some(sub) => digest(sub.iter().map(|(k, v)| (k.as_slice(), *v))),
                    None => vec![0, 0, 0],
                },
                b'e' => {
                    let mut all = digest(trie.iter().map(|(k, v)| (k.as_slice(), *v)));
                    all.extend(digest(trie.keys().map(|k| (k.as_slice(), 0))));
                    all.push(trie.values().fold(0, |s, v| (s + v) % P));
                    all
                }
                b'm' => match trie.get_mut(&key) {
                    Some(v) => {
                        let old = *v;
                        *v = a;
                        vec![old + 1]
                    }
                    None => vec![0],
                },
                b'p' => (0..=key.len()).filter(|&n| trie.get(&key[..n].to_vec()).is_some()).map(|n| n as u64).collect(),
                _ => vec![trie.len() as u64],
            };
            write!(out, "{} {} {} :", op as char, hex(&key), a).unwrap();
            for r in results {
                write!(out, " {}", r).unwrap();
            }
            writeln!(out).unwrap();
            cases += 1;
        }
    }
    eprintln!("oracle: {} cases", cases);
}
