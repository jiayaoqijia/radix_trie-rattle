// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

use radix_trie::TrieCommon;

pub(crate) type Map = radix_trie::Trie<Vec<u8>, u64>;

// The number of keys under the prefix, collected.
pub(crate) fn under(map: &Map, prefix: &[u8]) -> usize {
    match map.get_raw_descendant(&prefix.to_vec()) {
        Some(sub) => sub.keys().cloned().collect::<Vec<Vec<u8>>>().len(),
        None => 0,
    }
}

// The sum of the values, over every pair with its key.
pub(crate) fn walk(map: &Map) -> u64 {
    let mut sum = 0u64;
    for (k, v) in map.iter() {
        sum = sum.wrapping_add(*v + k.len() as u64);
    }
    sum
}

fn main() {
    times::all();
}
