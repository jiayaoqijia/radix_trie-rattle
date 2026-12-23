// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub(crate) type Map = radix_trie::Trie<Vec<u8>, u64>;

fn main() {
    times::all();
}
