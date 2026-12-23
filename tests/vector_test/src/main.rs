// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use radix_trie::Trie;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

// The key at `from`, and where the next field starts.
fn key(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    if data[from] == b'-' {
        return (out, from + 2);
    }
    let mut i = from;
    while data[i] != b' ' {
        out.push(digit(data[i]) * 16 + digit(data[i + 1]));
        i += 2;
    }
    (out, i + 1)
}

const P: u64 = 1_000_000_007;

// A digest of a key, the same as in tests/oracle.
fn hash(key: &[u8]) -> u64 {
    let mut h: u64 = 7;
    let mut i = 0;
    while i < key.len() {
        h = (h * 257 + key[i] as u64 + 1) % P;
        i += 1;
    }
    h
}

// Adds a pair to the digest [number, keys, pairs].
fn add(d: &mut Vec<u64>, k: &[u8], v: u64) {
    d[0] += 1;
    d[1] = (d[1] + hash(k)) % P;
    d[2] = (d[2] + (hash(k) * 1_000_003 + v) % P) % P;
}

fn opt(v: Option<&u64>) -> u64 {
    match v {
        Some(x) => x + 1,
        None => 0,
    }
}

fn answer(trie: &mut Trie<u64>, op: u8, key: Vec<u8>, a: u64) -> Vec<u64> {
    match op {
        b'z' => {
            *trie = Trie::new();
            Vec::new()
        }
        b'i' => vec![opt(trie.insert(key, a).as_ref())],
        b'g' => vec![opt(trie.get(&key))],
        b'r' => vec![opt(trie.remove(&key).as_ref())],
        b'c' => vec![trie.contains_key(&key) as u64],
        b'a' => vec![opt(trie.get_ancestor_value(&key))],
        b'n' => match trie.get_ancestor_len(&key) {
            Some(n) => vec![n as u64 + 1],
            None => vec![0],
        },
        b'd' => {
            let mut d = vec![0, 0, 0];
            let keys = trie.descendant_keys(&key);
            let mut i = 0;
            while i < keys.len() {
                let v = match trie.get(&keys[i]) {
                    Some(x) => *x,
                    None => 0,
                };
                add(&mut d, &keys[i], v);
                i += 1;
            }
            if trie.descendant_count(&key) != keys.len() {
                d[0] = 1_000_000_000;
            }
            d
        }
        b'e' => {
            let mut d = vec![0, 0, 0];
            let pairs = trie.iter();
            let mut i = 0;
            while i < pairs.len() {
                add(&mut d, &pairs[i].0, *pairs[i].1);
                i += 1;
            }
            let mut e = vec![0, 0, 0];
            let keys = trie.keys();
            let mut i = 0;
            while i < keys.len() {
                add(&mut e, &keys[i], 0);
                i += 1;
            }
            let values = trie.values();
            let mut sum = 0;
            let mut i = 0;
            while i < values.len() {
                sum = (sum + *values[i]) % P;
                i += 1;
            }
            vec![d[0], d[1], d[2], e[0], e[1], e[2], sum]
        }
        b'm' => match trie.get_mut(&key) {
            Some(v) => {
                let old = *v;
                *v = a;
                vec![old + 1]
            }
            None => vec![0],
        },
        b'p' => {
            let lens = trie.get_all_ancestor_lens(&key);
            let mut out = Vec::new();
            let mut i = 0;
            while i < lens.len() {
                out.push(lens[i] as u64);
                i += 1;
            }
            out
        }
        _ => vec![trie.len() as u64],
    }
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut trie: Trie<u64> = Trie::new();
    let mut passed = 0u64;
    let mut failed = 0u64;
    let mut from = 0;
    let mut line = 0;
    while from < data.len() {
        line += 1;
        let op = data[from];
        let (k, next) = key(&data, from + 2);
        let (a, next) = number(&data, next);
        // After the colon
        let mut at = next + 1;
        let results = answer(&mut trie, op, k, a);
        let mut same = true;
        for i in 0..results.len() {
            let (expected, next) = number(&data, at + 1);
            same = same && expected == results[i];
            at = next - 1;
        }
        if same && data[at] == b'\n' {
            passed += 1;
        } else {
            failed += 1;
            if failed < 20 {
                println!("wrong: line {}, of kind {}: {:?}", line, op as char, results);
            }
        }
        while data[at] != b'\n' {
            at += 1;
        }
        from = at + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
