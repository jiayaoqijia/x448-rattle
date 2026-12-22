# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**`x448_unchecked` gives the bytes of RFC 7748**, for every 56 bytes as the scalar and every 56 bytes as the
u-coordinate. The definition in [`x448/specs/Lib.antt`](x448/specs/Lib.antt) is the RFC's own procedure: its decoding,
its pseudocode for the Montgomery ladder, and its encoding. A public key is that function of the secret bytes and 5.

**`x448` and `as_diffie_hellman` give `None` exactly when that function gives 56 zero bytes**, which RFC 7748,
section 6.2, lets a party refuse, and otherwise its bytes. **`PublicKey::from_bytes` refuses exactly the bytes whose
u-coordinate, reduced modulo p, is 0, 1 or p - 1**, and otherwise gives the key's bytes.

**Secret keys are clamped**: the two lowest bits are cleared and the highest is set, as the RFC says.

**Nothing panics, and every call ends.** No function asks anything of its caller.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom. None has `unsafe`
  code.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Do both sides get the same secret? | Tested in 3,000 exchanges and the RFC's. No law here says so: that needs the group law of Curve448 and that p is prime |
| Does the time depend on the secret key? | Nothing proved and nothing measured. The source has no branch, early end or place in memory that depends on it, but a compiler can add branches. Nobody has checked the machine code |
| Can power use, faults or other programs on the machine give the key away? | Nothing |
| Is a secret gone after use? | No. Nothing is wiped, and copies may stay on the stack and in registers |
| Is it hard to find the shared secret from the two public keys? | That is what people believe of Curve448. The proofs are about what is computed |
| Is the secret key hard to guess? | `Secret::new` takes what the caller's generator gives |
| Does the definition say what RFC 7748 says? | The tests compare it with the RFC's vectors, through the proved program. The rest is for a reader to judge |
| Does it behave as the Rust crate does? | The results are the same in 3,000 cases. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want.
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
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
