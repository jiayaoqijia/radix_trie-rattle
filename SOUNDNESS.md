# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every function gives the result that the definition says**, for every key and value. A proof sees the trie as the
tree itself, and `lookup` says what it maps a key to. The contracts are in
[`radix_trie/src/lib.rt`](radix_trie/src/lib.rt), and what they refer to is in
[`radix_trie/specs/Lib.antt`](radix_trie/specs/Lib.antt).

**A key finds what was stored.** After `insert`, the key maps to the new value, and every other key to what it mapped
to before. After `remove`, the key maps to nothing, and every other key to what it mapped to before. The contracts say
so for every key.

**The ancestor is the longest prefix with a value.** `get_ancestor_len` gives the largest `n` up to the key's length
for which `lookup` of the first `n` bytes has a value, by the definition `ancestor_len`.

**`get_mut` changes one key.** After a change through the value that it lends, the key maps to the new value and
every other key to what it mapped to before.

**The keys under a prefix are exactly those stored.** `descendant_keys` gives the keys with a value that start with
the prefix, each once, in the order of `keys`. `keys` holds each key with a value once, and `iter` and `values` give
the pairs and values in that order, each pair as `lookup` gives it.

**The tree keeps its shape**, by an invariant of the trie: every node but the root has a piece that isn't empty, the
pieces of siblings start with different bytes, and a node without a value has at least two children.

**`len` is the number of keys with a value.** The invariant says that it counts the values in the nodes, and a theorem
that, in a tree of this shape, the list of keys with a value has no key twice and holds just the keys that `lookup`
gives a value.

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has `unsafe` code, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Are the answers those of `radix_trie`? | The tests compare 238,065 of them. Which key is an ancestor of another was read from the crate's source and its tests |
| Does `remove` join nodes just where the crate does? | The shape says that no node without a value has a single child, and the tests compare the answers. The crate's own layout of nodes, by nibbles, is another one |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition**, in [`radix_trie/specs/Lib.antt`](radix_trie/specs/Lib.antt).
- **The contracts**, those here and those of Rattle's standard library that the code calls, such as `Vec::split_off`
  and `mem::replace`. A proof shows that the code does what they say, not that
  they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
