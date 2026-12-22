<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">x448-rattle</h1>

<p align="center">
  <strong>The X448 key exchange of RFC 7748, with proofs</strong>
  <br />
  The Rust crate <a href="https://github.com/crate-crypto/x448"><code>x448</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20x448%200.6.0-3%2C000%20cases-blue" alt="tested against x448 0.6.0: 3,000 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20not%20for%20real%20keys-red" alt="status: research, not for real keys" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/crate-crypto/x448"><img src="https://img.shields.io/badge/port%20of-x448-dea584?logo=rust&amp;logoColor=white" alt="port of: x448" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **Proved:** that `x448`, `x448_unchecked`, public keys and `as_diffie_hellman` give the bytes of the function X448 of
> RFC 7748, for all 56-byte inputs; that `x448` and `as_diffie_hellman` give `None` exactly when that result is 56
> zero bytes, as section 6.2 allows; that keys are clamped; and that `PublicKey::from_bytes` refuses a u-coordinate that
> is 0, 1 or p - 1 modulo p.
> **Only tested:** that both sides of an exchange get the same secret (no proof of the group law here), and that the
> results are the Rust crate's in 3,000 cases and the RFC's in its vectors.
> **Limits:** in the source, no branch, early end or memory address depends on a secret; the one branch near one is
> on whether the whole shared secret is zero. The compiled program's timing is neither proved nor measured. Secret
> keys and shared secrets are not erased from memory.
> A shared secret takes about 0.74 times as long as with the Rust crate, on one shared machine; `Secret::new` with the
> benchmark's generator takes eight times as long, which is the generator's loop.
> **Missing:** the theorem that both sides agree, the wiping of secrets, and builds for other systems. See
> [What is missing](#what-is-missing).

This is research code that nobody has audited. Don't use it with keys that protect anything.

With X448, two sides that have never met agree on a secret, although everybody can read what they send. Each side
makes a secret key of 56 bytes, sends the public key that belongs to it, and computes the shared secret from its own
secret key and the other's public key. The contracts say which bytes each function gives, in the words of
[RFC 7748](https://www.rfc-editor.org/rfc/rfc7748), and each build proves them.

```rust
use x448::{PublicKey, Secret};

// `rng` is a generator that nobody can guess; any `rand_core::CryptoRng` will do.
let alice = Secret::new(&mut rng);
let bob = Secret::new(&mut rng);

// Each side sends its public key to the other.
let alice_public = PublicKey::from(&alice);
let bob_public = PublicKey::from(&bob);

// `None` if the shared secret is 56 zero bytes, which RFC 7748 lets a party refuse.
let for_alice = alice.as_diffie_hellman(&bob_public).unwrap();
let for_bob = bob.as_diffie_hellman(&alice_public).unwrap();
assert!(for_alice.as_bytes() == for_bob.as_bytes());
```

| Claim | Basis |
|:--|:--|
| Public keys and shared secrets are the bytes that RFC 7748 defines, for every secret key and every public key | **Proved** |
| Secret keys are clamped as the RFC says: the two lowest bits cleared and the highest set | **Proved** |
| `as_diffie_hellman` and `x448` give `None` exactly when the shared secret is 56 zero bytes | **Proved** |
| `PublicKey::from_bytes` refuses exactly the u-coordinates that are 0, 1 or p - 1 modulo p | **Proved** |
| No function panics, and every call ends | **Proved** |
| Both sides get the same shared secret | **Tested**, in 3,000 exchanges and the RFC's. Not proved |
| The results are those of the Rust crate | **Tested**, in 3,000 cases |
| The time doesn't depend on the secret key | **No claim.** Neither proved nor measured. See [below](#secrets-and-time) |
| A shared secret or a public key takes 0.74 times as long as with the Rust crate. See [below](#benchmarks) | **Measured**, on one machine |

## Features

- **Proved against the standard**: [one file](x448/specs/Lib.antt) has the RFC's procedure, with its names: the
  decoding, the ladder of 448 passes, and the encoding.
- **The interface of the crate `x448` 0.6.0**: `Secret`, `PublicKey`, `SharedSecret`, `x448`, `x448_unchecked`,
  `X448_BASEPOINT_BYTES`, and `Secret::new` with a generator of `rand_core`.
- **No `panic` and no `unsafe`**, and every call ends.
- **No branch on a secret** in the source: the ladder swaps with masks, and numbers have no early ends.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs) with `cargo`, and
[Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle has no package manager and no binary
release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of memory, and has to be
done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Then check every proof, run the example, and compare with the Rust crate:

```bash
# Rattle, at the commit that this repository is proved with, and this repository beside it
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
git clone https://github.com/jiayaoqijia/x448-rattle.git
cd x448-rattle

# Every proof, and the example
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them, with the RFC's vectors, in the proved program
(cd tests/oracle && cargo run --release -- ../vectors/x448.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/x448.txt
```

The first build also checks the proofs of Rattle's standard library, which takes about half an hour on 8 cores. This
library's own proofs take a few minutes.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "x448_rattle")
local_path_override(module_name = "x448_rattle", path = "../x448-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@x448_rattle//x448",
    ],
    o3 = True,
)
```

No function asks anything of its caller, so a program without contracts of its own needs no proofs.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. These are parts of the
definition that the contracts rest on, from [`x448/specs/Lib.antt`](x448/specs/Lib.antt). Keys are lists of 56 bytes,
and numbers are whole numbers modulo p = 2^448 - 2^224 - 1:

```
ladder k x_1 =
    let s = passes k x_1 448 in
    let x_2 = cswap_first s.swap s.x_2 s.x_3 in
    let z_2 = cswap_first s.swap s.z_2 s.z_3 in
    mul x_2 (power z_2 (p - 2))

x448 k u = encode_u_coordinate (ladder (decode_scalar k) (decode_u_coordinate u % p))

diffie_hellman secret public = cond (is_zero (x448 secret public)) none (some (x448 secret public))
```

One of the 448 passes is the body of the RFC's loop, line by line, with the constant a24 = 39081. **So the definition
is the RFC's ladder, and not "a multiple of a point".**

```mermaid
flowchart LR
    src["<b>x448/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>x448/specs</b><br/>what RFC 7748 says"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>x448/proofs</b><br/>answers to the goals"] --> antt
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
| `x448_unchecked` | The 56 bytes of the RFC's function X448 (section 5) |
| `x448` | The same, or `None` if those are 56 zero bytes (section 6.2) |
| `PublicKey::from(&secret)` | X448 of the secret bytes and 5 (section 6.2) |
| `Secret::as_diffie_hellman`, `Secret::to_diffie_hellman` | X448 of the secret bytes and the other side's bytes, or `None` if those are 56 zero bytes |
| `Secret::from`, `Secret::new`, `Secret::from_bytes` | The clamped bytes; `new` takes 56 bytes from the generator, `from_bytes` needs 56 |
| `PublicKey::from_bytes` | The bytes, if there are 56 and their u-coordinate modulo p isn't 0, 1 or p - 1 |
| `PublicKey::from_bytes_unchecked` | The bytes, if there are 56 |
| `as_bytes` | The same 56 bytes |

**Both sides agree** is not proved here. It needs the group law of Curve448 and that p is prime, which no Rattle port
has yet. The tests check it in 3,000 exchanges.

[`example`](example) has a function with a contract that says what Alice computes, and prints the RFC's keys.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`x448/specs/Lib.antt`](x448/specs/Lib.antt) and the contracts in
  [`x448/src`](x448/src).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how hard it is to find a shared secret. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Secrets and time

This holds for the source: no branch, early end or memory address depends on a secret key, a scalar or a shared secret.
The ladder always makes 448 passes, and swaps with masks; the bit of the scalar that a pass reads chooses its word by
the pass's number only. Whether a shared secret is zero is decided once, from an "or" of all its words, and
`as_diffie_hellman` and `x448` branch on that answer alone. `PublicKey::from_bytes` branches on the public key.

**The compiled program's timing is neither proved nor measured**, and nobody has checked the machine code. A compiler
may turn a choice with masks into a branch. `std::hint::black_box` around the masks makes that less likely, and no
more than that. Secret keys and shared secrets are not erased from memory.

## Design

```mermaid
flowchart TB
    keys["secret keys, public keys, the low-order test<br/><code>keys.rt</code>"]
    ladder["decoding, the Montgomery ladder<br/><code>ladder.rt</code>"]
    field["numbers modulo 2^448 - 2^224 - 1<br/><code>field.rt</code>, limbs of 56 bits"]
    bytes["56 bytes as seven words<br/><code>bytes.rt</code>"]
    keys --> ladder
    keys --> bytes
    ladder --> field
    ladder --> bytes
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class keys,ladder,field,bytes part
```

- **The ladder** is the RFC's pseudocode with the same names. It needs only u-coordinates, as fractions x/z.
- **A number** has eight limbs of 56 bits. As 2^448 is 2^224 + 1 modulo p, what a product has above 2^448 comes back
  at limbs 0 and 4, without a multiplication. A sum has no carries, and the next product takes care of them.
- **The inverse** at the end is the power p - 2, with 447 squarings and 12 products.
- **Public keys** take the same way as shared secrets, with 5 as the u-coordinate.

The interface is that of the Rust crate, and the code is new. The package began as a copy of the one of
[x25519-dalek-rattle](https://github.com/jiayaoqijia/x25519-dalek-rattle), whose ladder and layout it keeps.

## API

`x448` and `x448_unchecked` are the functions on bytes, and `X448_BASEPOINT_BYTES` are the bytes of the number 5.
`Secret` comes from 56 bytes with `from`, from a slice with `from_bytes`, or from a generator with `new`, and has
`as_bytes`, `as_diffie_hellman` and `to_diffie_hellman`. `PublicKey` comes from a secret key with `from`, or from a
slice with `from_bytes` and `from_bytes_unchecked`, and has `as_bytes`. `SharedSecret` is `PublicKey`.

Three things to know:

- `as_diffie_hellman` and `x448` refuse a shared secret of 56 zero bytes, which a public key of low order gives. RFC
  7748, section 6.2, lets a party check for that. `x448_unchecked` gives it.
- `PublicKey::from_bytes` reduces the u-coordinate modulo p, as the RFC decodes it, and refuses 0, 1 and p - 1, the
  u-coordinates of the points of low order. `from_bytes_unchecked` takes every u-coordinate.
- A secret key is clamped when it is made, so `as_bytes` gives the clamped bytes.

What differs: `Secret::new` takes a generator of `rand_core` 0.10, as Rattle's port has it, where the crate takes one of
`rand_core` 0.5. `PublicKey` and `Secret` can be cloned, and `PublicKey` copied; in the crate they can't.

### What is missing

- **The theorem that both sides agree**, and that public keys are multiples of the base point.
- **Wiping** secrets when they are dropped.
- A `no_std` build, and other systems than x86-64 Linux.

## Use it with an AI model

[`skills/x448-rattle`](skills/x448-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. It also tells it to keep real keys away. In Claude Code:

```
/plugin marketplace add jiayaoqijia/x448-rattle
/plugin install x448-rattle@x448-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/x448-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a Rattle function that derives the public key of a 56-byte secret with x448-rattle, and prove what it returns.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`x448/src`](x448/src) | The code with its contracts |
| [`x448/specs`](x448/specs) | The definition, and laws on bytes |
| [`x448/proofs`](x448/proofs) | The proofs |
| [`rand_core`](rand_core) | The traits of random number generators, from rand_core-rattle |
| [`example`](example) | A small program with a contract, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them, and the RFC's vectors |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program gives the same digests as the Rust crate 0.6.0 in all of 3,000 cases, and passes the RFC's checks:

- the test vectors of RFC 7748: the two of section 5.2, the first 1 and 1,000 iterations, Alice's and Bob's keys and
  shared secret of section 6.2, and two checks that a shared secret of 56 zero bytes is refused. Nine checks in all.
- 3,000 cases, each from its own seed: a scalar, and a u-coordinate that is random, 0, 1 or p - 1, random with its
  upper half all ones, the base point, or below 2^440. Each case calls `x448`, `x448_unchecked`,
  `PublicKey::from_bytes` and `from_bytes_unchecked` with 55 to 57 bytes, `Secret::from_bytes`, `Secret::from`, the
  public key, `as_diffie_hellman` with the u-coordinate as it is, and an exchange with a second party from
  `Secret::new`, whose two sides are compared.

`tests/oracle` writes a line with the seed and the digest of all results for each case, and `tests/vector_test` makes
the same calls in the proved program. Of the 3,000 cases, 369 have a shared secret of 56 zero bytes, and the proved
program also checks that `x448` and `as_diffie_hellman` refuse each of them, as RFC 7748, section 6.2, allows. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Twenty-one planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

**The field**

- a difference adds too much at limb 4, so the number added isn't twice p
- a carry out of the top doesn't come back at limb 4
- a product takes one high part once and not twice
- one word is shifted by one bit too few when a number is read
- p is taken away without its 2^224
- the constant of the ladder is 39082
- the inverse has one squaring less
- a power ends with the wrong factor

**Bytes**

- the fifth word is written in place of the fourth
- the test for low order misses p - 1

**The ladder**

- the ladder starts at bit 446
- a bit is read from the wrong word
- three low bits of the scalar are cleared and not two
- z_3 adds where it should subtract

**Keys**

- a secret key gets bit 446 set and not bit 447
- `as_diffie_hellman` tests the public key for zero, and not the shared secret
- the test for a zero secret leaves out the last word
- `x448` gives a zero secret too
- the test of `PublicKey::from_bytes` doesn't reduce u modulo p
- `x448_unchecked` takes the scalar and the u-coordinate the other way round
- `PublicKey::from_bytes` keeps a key of low order

Sixteen logs show a goal of the contract that stays open, or a proof that fails for the changed value. In the other
five (the high part of a product, p taken away, the last factor of a power, the word of a bit, and the reduction in
`PublicKey::from_bytes`), a proof by hand names the code's terms, and the build refuses it because they changed. They
are refused too, but they show less.

</details>

## Benchmarks

The time for one call, and the lower the better: the best of 3 rounds, each the best of 7 runs. `Rust` is `x448`
0.6.0 with `ed448-goldilocks` 0.7.2, compiled by rustc 1.97 with LTO, and both use the same source in `bench/src`.

| | This library | Rust | Ratio |
|:--|--:|--:|--:|
| `PublicKey::from(&Secret)` | **272 µs** | 364 µs | 0.75 |
| `as_diffie_hellman` | **272 µs** | 365 µs | 0.74 |
| `x448` | **271 µs** | 365 µs | 0.74 |
| `PublicKey::from_bytes` | **21 ns** | 371 ns | 0.06 |
| `Secret::new`, with the benchmark's own generator | 29 ns | **3.5 ns** | 8.3 |

`Secret::new` is mostly the benchmark's generator, which copies 56 bytes one by one, and Rattle's loop is slower at
that.

These were measured on a shared cloud machine (Intel Xeon at 2.2 GHz) with a load of about 30 from other work.
`bazel run //bench` and `cargo run --release` in `bench/rust` time the same
source.

## FAQ

### Is it ready for production?

No. Don't give it a secret key that protects anything. Its timing is neither proved nor measured, Rattle is a research
preview, and this code has had no security audit and has no users yet.

### May I use the shared secret as a key?

Protocols put it through a hash first, often together with both public keys. RFC 7748 says more in its section 6.2.
This library gives the 56 bytes and no more.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use the crate `x448` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the definition in `x448/specs/Lib.antt` and the contracts in `x448/src`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //x448:x448.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/x448-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

x448-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, share and
change it; a program that you distribute with it has to be under the same license. It follows the interface of the Rust
crate [`x448`](https://github.com/crate-crypto/x448) by Kevaundray Wedderburn, and RFC 7748 by Adam Langley, Mike
Hamburg and Sean Turner. [THIRD_PARTY.md](THIRD_PARTY.md) lists what comes from elsewhere.
