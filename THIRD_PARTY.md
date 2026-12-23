# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `radix_trie`

Copyright 2015, Michael Sproul, and the crate's other authors, under the [MIT](licenses/radix_trie/LICENSE) license.

| Files | Follow |
|:--|:--|
| `radix_trie/src/lib.rt` | `src/trie.rs` and `src/trie_node.rs` of version 0.3.1: the names, which key is an ancestor of another, and a tree with pieces of keys in its nodes. No code was taken |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
