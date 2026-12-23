// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The benchmark. It also compiles against the Rust crate `radix_trie`, with which it compares: see README.md. There
// `Map` is its `Trie<Vec<u8>, u64>`.

use crate::{under, walk, Map};
use std::hint::black_box;
use std::time::Instant;

// Paths like those of a web server: a few levels, with words from a small list, so that many share prefixes.
fn paths(len: usize, seed: u64) -> Vec<Vec<u8>> {
    let words: [&[u8]; 16] = [
        b"api", b"v1", b"v2", b"users", b"items", b"static", b"img", b"css", b"admin", b"login", b"search", b"docs",
        b"blog", b"2026", b"page", b"data",
    ];
    let mut state: u64 = seed;
    let mut all: Vec<Vec<u8>> = Vec::new();
    for _ in 0..len {
        let mut path: Vec<u8> = Vec::new();
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let levels = 1 + (state >> 33) % 5;
        for _ in 0..levels {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            path.push(b'/');
            path.extend_from_slice(words[((state >> 35) % 16) as usize]);
        }
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let id = (state >> 40) % 1000;
        path.push(b'/');
        path.push(b'0' + (id / 100) as u8);
        path.push(b'0' + (id / 10 % 10) as u8);
        path.push(b'0' + (id % 10) as u8);
        all.push(path);
    }
    all
}

const RUNS: usize = 15;
const KEYS: usize = 20000;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<24} {:>9}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

pub fn all() {
    let keys = paths(KEYS, 20261223);
    let others = paths(KEYS, 7);

    let mut best_insert = u64::MAX;
    let mut best_get = u64::MAX;
    let mut best_ancestor = u64::MAX;
    let mut best_remove = u64::MAX;
    let mut best_under = u64::MAX;
    let mut best_walk = u64::MAX;
    for _ in 0..RUNS {
        let mut map = Map::new();
        let start = Instant::now();
        for i in 0..keys.len() {
            black_box(map.insert(keys[i].clone(), i as u64));
        }
        best_insert = best_insert.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        let mut found = 0u64;
        for i in 0..keys.len() {
            if let Some(v) = map.get(black_box(&keys[i][..])) {
                found += *v;
            }
        }
        black_box(found);
        best_get = best_get.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        let mut found = 0u64;
        for i in 0..others.len() {
            let mut longer = others[i].clone();
            longer.extend_from_slice(b"/more");
            if let Some(v) = map.get_ancestor_value(black_box(&longer[..])) {
                found += *v;
            }
        }
        black_box(found);
        best_ancestor = best_ancestor.min(start.elapsed().as_nanos() as u64);

        let prefixes: [&[u8]; 4] = [b"/api", b"/static/img", b"/v2/users", b"/blog/2026/page"];
        let start = Instant::now();
        let mut found = 0usize;
        for i in 0..prefixes.len() {
            found += under(&map, black_box(prefixes[i]));
        }
        black_box(found);
        best_under = best_under.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        black_box(walk(&map));
        best_walk = best_walk.min(start.elapsed().as_nanos() as u64);

        let start = Instant::now();
        for i in 0..keys.len() {
            black_box(map.remove(&keys[i][..]));
        }
        best_remove = best_remove.min(start.elapsed().as_nanos() as u64);

    }
    report("insert", best_insert, KEYS);
    report("get", best_get, KEYS);
    report("get_ancestor_value", best_ancestor, KEYS);
    report("remove", best_remove, KEYS);
    report("descendant_keys, 4 prefixes", best_under, 1);
    report("iter, all pairs", best_walk, 1);
}
