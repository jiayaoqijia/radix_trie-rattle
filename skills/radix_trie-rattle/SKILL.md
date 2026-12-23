---
name: radix_trie-rattle
description: "Use radix_trie-rattle, a proved radix tree from byte strings to values, for Rattle. Use when Rattle code (.rt files) needs a longest-prefix match (routes, path or name lookups) or a map keyed by byte strings, when porting Rust code that uses the `radix_trie` crate, or when a proof has to say what such a lookup finds."
license: GPL-3.0-only
---

# radix_trie-rattle

A radix tree from byte strings to values. Besides `get` and `insert`, it finds the longest stored prefix of a key. The
contracts are proved, so your own proofs can build on them. It also lists the keys under a prefix, and every key,
value and pair, each as a `Vec`.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `radix_trie-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/radix_trie-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "radix_trie_rattle")
   local_path_override(module_name = "radix_trie_rattle", path = "../radix_trie-rattle")
   ```

3. Add `"@radix_trie_rattle//radix_trie"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use radix_trie::Trie;

let mut routes: Trie<u32> = Trie::new();
routes.insert(b"/api/".to_vec(), 2);                     // returns the old value, here None
routes.insert(b"/".to_vec(), 1);
let r = routes.get_ancestor_value(b"/api/users");       // Some(&2): the longest stored prefix
let n = routes.get_ancestor_len(b"/api/users");         // Some(5): the length of that key
let old = routes.insert(b"/api/".to_vec(), 3);           // Some(2)
let gone = routes.remove(b"/api/");                      // Some(3); the key now maps to nothing
```

- **Keys are byte strings**, and `insert` takes a `Vec<u8>`. `radix_trie`'s `Trie<String, V>` becomes `Trie<V>` with
  `key.as_bytes().to_vec()`. Integer keys of the crate are their big-endian bytes.
- **A key is its own ancestor**: `get_ancestor_value(k)` gives `k`'s value if `k` is stored, and the empty key is a
  prefix of every key.
- **`get_mut` lends the value** to change in its place; `insert` also gives back the old one.
- **`keys`, `values`, `iter` and `descendant_keys` give a `Vec`**, in the order of the tree, which is not the order of
  the bytes. Sort them if you need that.
- `get_ancestor_len` walks down once; `get_ancestor_value` then looks the prefix up.

## Prove with it

`Rattle.radix_trie.specs` has the definitions. A proof sees a `Trie<V>` as a `Tree V`, and a key as a list of bytes.

| Word | Meaning |
|:--|:--|
| `lookup tree key` | The key's value, `Some v` or `None` |
| `keys tree` | The keys with a value, each once, in the order of the tree |
| `under prefix keys` | Those keys that start with `prefix`, in their order |
| `entries tree` | The pairs of key and value, in the order of `keys` |
| `count tree` | The number of values, which `len` gives; `len` is also proved to be `length (keys tree)` |
| `is_prefix prefix key` | `prefix` starts `key` |
| `ancestor_len tree key`, `ancestor_value tree key` | The longest prefix of `key` with a value: its length, and its value |
| `same_key one other` | Whether two keys are the same, as a `Bool` |

| After | The fact is |
|:--|:--|
| `t.get(k)` | `known.get.ensures.value : seen result ≡ lookup t.now k.now` |
| `t.insert(k, v)` | `.ensures.value : result ≡ lookup t.old k`, and `.ensures.unnamed-2 : (j : Key) → lookup t.new j ≡ cond (same_key j k) (Some v) (lookup t.old j)` |
| `t.remove(k)` | `.ensures.value : result ≡ lookup t.old k`, and `.ensures.unnamed-2 : (j : Key) → lookup t.new j ≡ cond (same_key j k) None (lookup t.old j)` |
| `t.descendant_keys(p)` | `.ensures.value : result ≡ under p.now (keys t.now)`, `.unnamed-2 : distinct result ≡ true`, `.unnamed-3 : (k : Key) → member k result ≡ (is_prefix p.now k && is_some (lookup t.now k))` |
| `t.iter()` | `.ensures.value : map (λ e. (e.0, e.1.now)) result ≡ entries t.now`; `.unnamed-3`: a pair `listed` in `entries` is what `lookup` gives |
| `t.get_mut(k)` | `.ensures.value`: with `Some value`, `lookup t.old k ≡ Some value.old` and every `j` maps in `t.new` to `value.new` if it is `k`, else as in `t.old` |
| `t.len()` | `.ensures.value : result ≡ length (keys t.now)` |
| `t.get_ancestor_len(k)` | `.ensures.value : result ≡ ancestor_len t.now k.now` |

`same_key_refl key` and `same_key_eq a b same`, in `Rattle.radix_trie.specs.Lemmas`, say that `same_key` is equality.
A clone of a key is the same key: `equal_clones` of `Rattle.core.specs.Lemmas.Traits.Clone`. Copy the proofs of
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt): `put_then_get` for `insert`, `take_out` for `remove`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
