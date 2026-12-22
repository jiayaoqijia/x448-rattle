# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `x448`

By Kevaundray Wedderburn, under the [BSD-3-Clause](licenses/x448/LICENSE) license.

| Files | Follow |
|:--|:--|
| `x448/src/keys.rt`, `x448/src/lib.rt` | The interface of version 0.6.0: `Secret`, `PublicKey`, `SharedSecret`, `x448`, `x448_unchecked` and `X448_BASEPOINT_BYTES`, and the clamping of secret keys |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Packages from other Rattle ports

| Packages | From | Their own sources |
|:--|:--|:--|
| `x448` | [x25519-dalek-rattle](https://github.com/jiayaoqijia/x25519-dalek-rattle/tree/dfebfe20910df773034c4a8795cb7296be8b1f21), commit `dfebfe2`, its package `x25519_dalek` | The interface of the Rust crate `x25519-dalek` ([BSD-3-Clause](licenses/x25519-dalek/LICENSE)) |
| `rand_core` | [rand_core-rattle](https://github.com/jiayaoqijia/rand_core-rattle), commit `74a3f5b`, as [rand_pcg-rattle](https://github.com/jiayaoqijia/rand_pcg-rattle) has it | The Rust crate `rand_core` ([MIT](licenses/rand_core/LICENSE-MIT) or [Apache-2.0](licenses/rand_core/LICENSE-APACHE)) |

`rand_core` is copied unchanged, with its proofs. `x448` began as a copy of `x25519_dalek`, and its layout, the ladder,
the bytes and many proofs still follow that package; the field has eight limbs of 56 bits instead of five of 51, and
the keys follow the crate `x448`. Both repositories are under the GPL-3.0 too.

## The definitions and test vectors

[`x448/specs/Lib.antt`](x448/specs/Lib.antt) follows [RFC 7748](https://www.rfc-editor.org/rfc/rfc7748) by Adam
Langley, Mike Hamburg and Sean Turner. `tests/vector_test/src/rfc.rs` has the X448 test vectors of its sections 5.2 and
6.2. The IETF Trust's [legal provisions](https://trustee.ietf.org/documents/trust-legal-provisions/) allow code
components of RFCs to be used under the Revised BSD License.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
