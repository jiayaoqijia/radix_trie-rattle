<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">radix_trie-rattle</h1>

<p align="center">
  <strong>A map from byte strings to values, with the prefix lookups of a radix trie, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/michaelsproul/rust_radix_trie"><code>radix_trie</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20radix__trie%200.3.1-238%2C065%20cases-blue" alt="tested against radix_trie 0.3.1: 238,065 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/michaelsproul/rust_radix_trie"><img src="https://img.shields.io/badge/port%20of-radix__trie-dea584?logo=rust&amp;logoColor=white" alt="port of: radix_trie" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **What is proved, what is only tested, and what is missing.** The tree of the crate, with its lookups, `insert`,
> `remove` and `get_mut`, the keys under a prefix, and the lists of keys, values and pairs. The crate's `SubTrie` and
> its lazy iterators are missing.
>
> - **Proved**, for every key and value: `get` and `contains_key` give what the tree maps the key to. `insert` gives
>   back the old value, and afterwards the key maps to the new value and every other key to what it mapped to before.
>   `remove` gives back the old value, and afterwards the key maps to nothing and every other key to what it mapped to
>   before. A change through `get_mut` does the same with the new value. `get_ancestor_value` and `get_ancestor_len`
>   give the longest prefix of the key that has a value, and `get_all_ancestor_lens` the length of each, from the
>   shortest. `descendant_keys` gives exactly the stored keys that start with a prefix, each once. `keys`, `values`
>   and `iter` list every key, value and pair, in one order, and each pair is what `lookup` gives. `len` is the number
>   of keys with a value. The tree keeps its shape. Nothing panics, and every call ends.
> - **Only tested**: that the answers are those of `radix_trie` 0.3.1, in 238,065 cases.
> - **Missing**: `SubTrie`, with `get_ancestor`, `get_raw_ancestor` and `get_raw_descendant`; `iter_mut`; iterators
>   that are lazy.
> - **Limits**: keys are byte strings. `keys`, `values`, `iter` and `descendant_keys` give a `Vec`, in the order of the
>   tree, which is the order in which siblings were made and not that of the bytes. `get_all_ancestor_lens` looks up
>   each prefix in turn. Children are a list, so a node with many children is slower to search than in the crate.

A `Trie<V>` maps byte strings to values, as `Trie<Vec<u8>, V>` of `radix_trie` does. It is a radix tree: each node
holds a piece of a key, and the keys that go on from there are among its children. Besides `get` and `insert` it finds
which stored key is the longest prefix of a given one, as a router or a longest-prefix match needs.

```rust
use radix_trie::Trie;

let mut routes: Trie<u32> = Trie::new();
routes.insert(b"/".to_vec(), 1);
routes.insert(b"/api/".to_vec(), 2);
routes.insert(b"/api/v2/".to_vec(), 3);

// The longest stored prefix of a path picks its route.
assert!(routes.get_ancestor_value(b"/api/v2/users") == Some(&3));
assert!(routes.get_ancestor_value(b"/about") == Some(&1));
assert!(routes.get_ancestor_len(b"/api/v1/users") == Some(5));

// insert and remove give back the old value
assert!(routes.insert(b"/api/".to_vec(), 5) == Some(2));
assert!(routes.remove(b"/api/v2/") == Some(3));
assert!(routes.get_ancestor_value(b"/api/v2/users") == Some(&5));
```

| Claim | Basis |
|:--|:--|
| `get` gives the value that the tree maps the key to | **Proved**, for every key and value |
| After `insert`, the key maps to the new value, and every other key to what it mapped to before | **Proved** |
| After `remove`, the key maps to nothing, and every other key to what it mapped to before | **Proved** |
| `len` is the number of keys with a value | **Proved** |
| `descendant_keys` gives exactly the stored keys that start with the prefix, each once | **Proved** |
| Each pair of `iter` is what `lookup` gives, and its keys are those of `keys` | **Proved** |
| `get_ancestor_value` gives the value of the longest prefix of the key that has a value | **Proved** |
| It gives the same answers as the Rust crate, in 238,065 cases | **Tested** |
| `get`, `insert` and `remove` take about half the time of the Rust crate, `get_ancestor_value` about two thirds, and the keys under a prefix a fifth | **Measured**, on one machine |

**Related work.** A search on GitHub found no other trie in Rattle.

## Features

- **A radix tree**, with pieces of keys in the nodes, as in the crate: a lookup walks down once.
- **Longest-prefix match** with `get_ancestor_value` and `get_ancestor_len`.
- **Pointwise contracts**: what every key maps to after `insert` and `remove`, so a program that uses the library can
  cite the contract itself in its own proofs.
- **A tree that keeps its shape**: siblings start with different bytes, only the root has an empty piece, and a node
  without a value has at least two children, as `remove` joins a node to its only child as the crate does.
- **The Rust crate's names**, so a program that uses byte keys needs few changes.
- **No `unsafe`** and no axioms.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/radix_trie-rattle.git
cd radix_trie-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/trie.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/trie.txt

# The benchmark, here and with the Rust crate
bazel run //bench
(cd bench/rust && cargo run --release)
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "radix_trie_rattle")
local_path_override(module_name = "radix_trie_rattle", path = "../radix_trie-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@radix_trie_rattle//radix_trie",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition in [`radix_trie/specs`](radix_trie/specs). A proof sees the trie as the tree itself: a node has a piece of a
key, the value of the key that ends there, its first child and its next sibling. This is its core:

```
data Tree V = leaf | node Key (Option V) (Tree V) (Tree V)     -- piece, value, first child, next sibling

lookup leaf _ = None
lookup (node piece value child next) key =
    cond (heads piece key)                                     -- the piece is empty, or starts with key's first byte
      (cond (is_prefix piece key)
        (cond (eqb (length piece) (length key)) value (lookup child (drop (length piece) key)))
        None)
      (lookup next key)

count leaf = 0                                                 -- what len gives
count (node _ value child next) = cond (is_some value) 1 0 + count child + count next

shaped leaf = true                                             -- the shape that every trie keeps
shaped (node [] _ _ _) = false
shaped (node (x ∷ _) value child next) =
    (is_some value || several child) && free x next && shaped child && shaped next

ancestor_len_upto t key zero = cond (is_some (lookup t (take zero key))) (Some zero) None
ancestor_len_upto t key (suc n) =
    cond (is_some (lookup t (take (suc n) key))) (Some (suc n)) (ancestor_len_upto t key n)
ancestor_len t key = ancestor_len_upto t key (length key)
```

```mermaid
flowchart LR
    src["<b>radix_trie/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>radix_trie/specs</b><br/>the tree, lookup, ancestors"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>radix_trie/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `new` | The tree with no value |
| `len`, `is_empty` | The number of keys that have a value, and whether it is 0. With it: the list of those keys has no key twice, and holds a key just when `lookup` gives it a value |
| `get`, `contains_key` | `lookup` of the key: its value, or `None` |
| `insert` | `lookup` of the key before; and afterwards, for every key `k`, `lookup k` is the new value if `k` is the key, and what it was before if not |
| `remove` | `lookup` of the key before; and afterwards, for every key `k`, `lookup k` is `None` if `k` is the key, and what it was before if not |
| `get_mut` | With `Some(v)`: `lookup` of the key was the value that `v` points to, and afterwards every key `k` maps to what `v` was set to if `k` is the key, and to what it mapped to before if not. With `None`: the key had no value, and nothing changes |
| `get_ancestor_len`, `get_ancestor_value` | The length of the longest prefix of the key, the key itself included, that `lookup` gives a value, and that value |
| `get_all_ancestor_lens` | The length of each prefix of the key, the key itself included, that `lookup` gives a value, from the shortest |
| `keys` | `keys` of the tree: each key that `lookup` gives a value, once |
| `descendant_keys`, `descendant_count` | Those of `keys` that start with the prefix, in their order, and how many there are |
| `iter`, `values` | `entries` of the tree, the pairs of key and value in the order of `keys`, and their values. Every pair is what `lookup` gives its key |

Every trie is `shaped`, by its invariant: each node but the root has a piece that isn't empty, the pieces of siblings
start with different bytes, and a node without a value has at least two children. Nothing panics, and every call
ends. A `len` of `usize::MAX` keys can't be in memory, so `insert` stops the program
there as the standard library's `BTreeMap` does.

The contracts of `insert` and `remove` say what every key maps to afterwards, so a caller needs no other law. `same_key_eq` and
`same_key_refl` in [`radix_trie/specs/Lemmas.antt`](radix_trie/specs/Lemmas.antt) say that the test of two keys is
equality. [`example`](example) uses them. Its function `put_then_get` stores a route and looks it up again, and its
contract says that it finds the value that it stored. `take_out` removes a route, and its contract says that the key
is gone.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the contracts in [`radix_trie/src`](radix_trie/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes and what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 507 | 278 | 3,141 |

Most of the proofs are about `insert` and `remove`. A key that leaves a node's piece inside it splits the node in two,
and 20 lemmas about `common`, `is_prefix` and `lookup` show that every other key still finds what it found. `remove`
is stated as a function on the tree, `removed`, that mirrors the code, and the theorems about it are proved apart: what
every key finds afterwards, that the shape stays, and that the count drops by one when a value goes. The shape is what
makes `len` the number of keys, since without it two nodes could hold one key. It has to hold for every type of value,
so the proofs show that it depends only on the skeleton of the tree.

## Design

**The tree.** A node has a piece of a key, an optional value, its first child and its next sibling, each in a `Box`.
The children of a node are a list of siblings, each starting with a different byte. The root has the empty piece, and
the value of the empty key.

```mermaid
flowchart TB
    root["root: piece = &quot;&quot;"] --> a["&quot;/&quot; = 1"]
    a --> api["&quot;api/&quot; = 2"]
    api --> v2["&quot;v2/&quot; = 3"]
    api -. "next sibling" .-> st["&quot;static/&quot; = 4"]
    classDef node fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class root,a,api,v2,st node
```

**`insert`** walks down as `get` does. Where the key ends inside a piece, or leaves it, the node keeps the part that
both share, and the rest of the piece goes to a new child with the node's old value and children.

**`remove`** walks down to the key and takes its value. A node that is left with no value and no children leaves its
chain, and one with no value and a single child is joined to it, so the tree keeps its shape.

**`descendant_keys`** walks down to the node where the prefix ends, as `get` does, and collects the keys of that
node and of the nodes below it only. A theorem says that this is the list of `keys` with those that don't start with
the prefix left out. `keys`, `values` and `iter` collect the whole tree in the same order.

**`get_mut`** walks down as `get` does and lends the value in its node. Its contract says what the tree is after any
value is written through it, and the trie keeps its shape and its count, since a change of a value leaves the skeleton
of the tree as it was.

**`get_ancestor_len`** walks down once, and keeps the length of the last key on the way that has a value. A theorem
says that this is the longest prefix of the key that `lookup` gives a value, as the definition `ancestor_len` says.
`get_ancestor_value` then looks that prefix up.

**Children are a list, not an array of 16 nibbles** as in the crate. That makes the tree smaller and the proofs short,
but a node with many children is slower to search.

## API

| Part | Available |
|:--|:--|
| Making one | `new` |
| Size | `len`, `is_empty` |
| One key | `get`, `get_mut`, `contains_key`, `insert`, `remove` |
| Ancestors | `get_ancestor_value`, `get_ancestor_len`, `get_all_ancestor_lens` |
| Descendants | `descendant_keys`, `descendant_count` |
| Everything | `keys`, `values`, `iter`, each as a `Vec` |

### What is missing

- `SubTrie`, and with it `get_ancestor`, `get_raw_ancestor` and `get_raw_descendant`. `descendant_keys` gives the keys
  under a prefix.
- Iterators that are lazy. `keys`, `values` and `iter` give a `Vec`.
- Keys of other types. `radix_trie` takes any `TrieKey`, such as `String` and the integers. Here keys are byte strings;
  a `String` key is its bytes, `key.as_bytes().to_vec()`.
- `map_with_default`, `iter_mut` and `serde`.
- The crate's order of keys, by bytes. Here siblings are in the order in which they were made.

## Use it with an AI model

[`skills/radix_trie-rattle`](skills/radix_trie-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/radix_trie-rattle
/plugin install radix_trie-rattle@radix_trie-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/radix_trie-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Route each request to the handler of the longest matching path prefix, and prove that a more specific route always
> wins.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`radix_trie/src`](radix_trie/src) | The code, with its contracts |
| [`radix_trie/specs`](radix_trie/specs) | The definition, and lemmas about it |
| [`radix_trie/proofs`](radix_trie/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 238,065 cases, and compares each with what the Rust crate 0.3.1 gave. They are 2,000 rounds
of random operations on one trie, with keys of up to 8 bytes over 2 to 8 letters, so that keys often start each other
and nodes split. Every operation of the [API](#api) is among them, and so is `get_ancestor` of the crate, whose key's
length is compared with `get_ancestor_len`. One alphabet has the bytes 0 and 255. The crate goes through its keys in
the order of the bytes, and this one in the order of its tree, so the keys under a prefix and all pairs are compared
by their number and by sums of a digest of each, which don't depend on the order. `get_mut` writes a value and its
next lookups show it.

<details>
<summary><b>Twenty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in `get`:
  - it always gives `None`
  - it skips the later siblings
- in `insert`:
  - it goes on in the child where it should go to the next sibling
  - it hides the old value
  - a split of a node loses the new key
  - a split puts the new value in the lower node
  - keys of one byte go to the root
- in the size: `len` counts the replacements and not the new keys
- in `remove`:
  - it always gives `None`, as if no key were there
  - it leaves the value of the empty key in the root
  - it never joins a node to its only child
  - it joins a node to its child although the child has siblings
  - taking a dead node out of its chain drops the rest of the chain
- in the ancestors: the walk down skips the later siblings
- in `get_mut`:
  - it never lends the value of the empty key, as if the key had none
  - it skips the later siblings
  - it takes a key of one byte for the empty key
- in `get_all_ancestor_lens`:
  - it always gives none
  - it leaves out the key itself
  - it stops at four bytes
- in `descendant_count`: it counts every key, not those under the prefix

Each was refused because a contract or the trie's invariant was no longer proved. Seven more were refused too, where a
proof no longer fitted the code and so no goal was left open to show the bug: `remove` that keeps a dead first node,
that doesn't lower `len`, that takes the value of a longer key, or that keeps dead nodes further down, and a walk down
for the ancestors that forgets the value found above, that counts from the node and not from the start of the key, or
that ignores the root's value. Ten more of the same kind were planted in the lists and the keys under a prefix:
`descendant_keys` that always gives none, that takes the subtree of a node whose piece is shorter than the prefix;
`keys` that leaves out the empty key, the collection that skips later siblings or keeps a piece on the path for them;
`iter` that leaves out the values of nodes, `values` that skips the children, `get_mut` that lends the value of a
longer key, and `get_all_ancestor_lens` that gives each length one too long or tests only the empty prefix. They
aren't counted. The sources without the bugs build again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `radix_trie` 0.3.1, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too. There are 20,000 keys like the paths of a
web server, `/api/v2/users/042`, with words from a list of 16, so that many share prefixes.

| Call | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `insert` | **527 ns** | 1.03 µs | 942 ns |
| `get` | **339 ns** | 639 ns | 595 ns |
| `get_ancestor_value`, of a key 5 bytes longer than a stored one | **442 ns** | 605 ns | 551 ns |
| `remove`, of every key in turn | **454 ns** | 833 ns | 842 ns |
| `descendant_keys` of 4 prefixes, collected | **131 µs** | 702 µs | 690 µs |
| `iter`, all 20,000 pairs | **1.88 ms** | 5.73 ms | 5.36 ms |

These are the best of three runs of 15 rounds each, on a shared cloud machine (Intel Xeon at 2.2 GHz) that others were
using at the time, so small differences mean little. A node here compares a whole piece of the key at once, where the
crate goes by nibbles. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Is this a radix trie?

Yes. The nodes hold pieces of keys, and a lookup walks down once. Its children are a list of siblings, not the
crate's array of 16 nibbles.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `radix_trie` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //radix_trie:radix_trie.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/radix_trie-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does. RustSec
has no advisory for `radix_trie`.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

radix_trie-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface follows [`radix_trie`](https://github.com/michaelsproul/rust_radix_trie) by Michael Sproul and others,
which is under the [MIT](licenses/radix_trie/LICENSE) license. It has no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
