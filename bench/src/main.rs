// Copyright 2026 The radix_trie-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub(crate) type Map = radix_trie::Trie<u64>;

fn main() {
    times::all();
}
