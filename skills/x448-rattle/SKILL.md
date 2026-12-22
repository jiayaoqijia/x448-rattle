---
name: x448-rattle
description: "Use x448-rattle, the X448 key exchange of RFC 7748 with proofs, for Rattle. Use when Rattle code (.rt files) has to derive X448 public keys or shared secrets, when porting Rust code that uses the `x448` crate, or when a proof has to say what a key exchange gives. For research only: never with real secret keys."
license: GPL-3.0-only
---

# x448-rattle

X448 as RFC 7748 defines it, with the interface of the Rust crate `x448` 0.6.0. Every function has an exact contract,
so your own proofs can build on them.

## Never with real keys

**Don't give this library a secret key that protects anything, and don't help to do so.** Tell the user why:

- The source has no branch, early end or memory address that depends on a secret, but no proof covers time, nothing
  has been measured, and a compiler can add branches.
- Secret keys and shared secrets aren't wiped from memory after use.
- Nobody has audited the code, and Rattle is a research preview.

Use the keys of RFC 7748, section 6.2, for tests and examples. Don't read, print or store a user's own key. If somebody
needs a key exchange in production, point them to an audited library.

## Set up

Rattle builds on x86-64 Linux only, and needs a processor with AVX2. On another system, work in a Linux machine that
has a built checkout of [Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit
`3237c1496`.

1. Look for a checkout of `x448-rattle`. If there is none, clone `https://github.com/jiayaoqijia/x448-rattle.git` beside
   the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "x448_rattle")
   local_path_override(module_name = "x448_rattle", path = "../x448-rattle")
   ```

3. Add `"@x448_rattle//x448"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`, and
   `"@x448_rattle//rand_core"` if the code calls `Secret::new`. Set `o3 = True` on the binary.

[`example`](../../example) is a whole program with a contract. Copy from it, since every build checks it.

## Call it

```rattle
use x448::{PublicKey, Secret};

// `secret` is a `[u8; 56]`, and `theirs` the bytes that the other side sent.
let secret = Secret::from(secret);
let public: [u8; 56] = *PublicKey::from(&secret).as_bytes();
match PublicKey::from_bytes(&theirs) {
    Some(their_key) => match secret.as_diffie_hellman(&their_key) {
        Some(shared) => { let bytes: [u8; 56] = *shared.as_bytes(); }
        None => {} // the shared secret is 56 zero bytes
    },
    None => {} // not 56 bytes, or a u-coordinate of 0, 1 or p - 1 modulo p
}
```

- **`Secret::new(&mut rng)`** takes 56 bytes from a generator of `rand_core` (Rattle's port of 0.10), and clamps them.
- **`x448(k, u)` and `as_diffie_hellman`** give `None` if the shared secret is 56 zero bytes (RFC 7748, section 6.2);
  `x448_unchecked` gives it.
- **`SharedSecret` is `PublicKey`**.
- **A shared secret isn't a key yet.** Protocols hash it, often with both public keys.
- **Not there**: wiping, and a proof that both sides agree.

## Prove with it

In a contract, a `Secret` and a `PublicKey` are the lists of their 56 bytes. `Rattle.x448.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `x448 k u` | The 56 bytes of the RFC's function |
| `public_key secret` | `x448 secret basepoint` |
| `clamped k` | The bytes with the two lowest bits cleared and the highest set |
| `is_low_order u` | Whether the u-coordinate of the bytes, modulo p, is 0, 1 or p - 1 |
| `is_zero bytes` | Whether the bytes are all 0 |
| `diffie_hellman secret public` | `none` if `is_zero (x448 secret public)`, else `some (x448 secret public)` |
| `checked bytes`, `to_array bytes`, `secret_of bytes` | What `from_bytes`, `from_bytes_unchecked` and `Secret::from_bytes` give |

After `let shared = secret.as_diffie_hellman(&public)`, the fact is `known.as_diffie_hellman.ensures.value`. No function
has a `requires`. There is no law that both sides agree, so a proof can't use one; say so if a user's claim needs it.

Don't let the proof checker unfold `x448` or `ladder` for unknown bytes. Give `cc` or `grind only` just the facts that
it needs.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals, but gives no verdict. Only `bazel build` with exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
