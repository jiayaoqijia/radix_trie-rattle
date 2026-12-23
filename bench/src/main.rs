// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) type Map = radix_trie::Trie<u64>;

// The number of keys under the prefix, collected.
pub(crate) fn under(map: &Map, prefix: &[u8]) -> usize {
    map.descendant_keys(prefix).len()
}

// The sum of the values, over every pair with its key.
pub(crate) fn walk(map: &Map) -> u64 {
    let pairs = map.iter();
    let mut sum = 0u64;
    let mut i = 0;
    while i < pairs.len() {
        sum = sum.wrapping_add(*pairs[i].1 + pairs[i].0.len() as u64);
        i += 1;
    }
    sum
}

fn main() {
    times::all();
}
