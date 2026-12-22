// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The X448 test vectors of RFC 7748: sections 5.2 and 6.2, and the first 1000 steps of the iteration.

use crate::api::{PublicKey, Secret, X448_BASEPOINT_BYTES, x448, x448_unchecked};

fn hex(text: &[u8]) -> [u8; 56] {
    let mut out = [0u8; 56];
    for i in 0..56 {
        out[i] = digit(text[2 * i]) * 16 + digit(text[2 * i + 1]);
    }
    out
}

fn digit(c: u8) -> u8 {
    if c >= b'a' { c - b'a' + 10 } else { c - b'0' }
}

const SCALAR_1: &[u8] = b"3d262fddf9ec8e88495266fea19a34d28882acef045104d0d1aae121700a779c984c24f8cdd78fbff44943eba368f54b29259a4f1c600ad3";
const U_1: &[u8] = b"06fce640fa3487bfda5f6cf2d5263f8aad88334cbd07437f020f08f9814dc031ddbdc38c19c6da2583fa5429db94ada18aa7a7fb4ef8a086";
const OUT_1: &[u8] = b"ce3e4ff95a60dc6697da1db1d85e6afbdf79b50a2412d7546d5f239fe14fbaadeb445fc66a01b0779d98223961111e21766282f73dd96b6f";
const SCALAR_2: &[u8] = b"203d494428b8399352665ddca42f9de8fef600908e0d461cb021f8c538345dd77c3e4806e25f46d3315c44e0a5b4371282dd2c8d5be3095f";
const U_2: &[u8] = b"0fbcc2f993cd56d3305b0b7d9e55d4c1a8fb5dbb52f8e9a1e9b6201b165d015894e56c4d3570bee52fe205e28a78b91cdfbde71ce8d157db";
const OUT_2: &[u8] = b"884a02576239ff7a2f2f63b2db6a9ff37047ac13568e1e30fe63c4a7ad1b3ee3a5700df34321d62077e63633c575c1c954514e99da7c179d";
const ALICE: &[u8] = b"9a8f4925d1519f5775cf46b04b5800d4ee9ee8bae8bc5565d498c28dd9c9baf574a9419744897391006382a6f127ab1d9ac2d8c0a598726b";
const ALICE_PUBLIC: &[u8] = b"9b08f7cc31b7e3e67d22d5aea121074a273bd2b83de09c63faa73d2c22c5d9bbc836647241d953d40c5b12da88120d53177f80e532c41fa0";
const BOB: &[u8] = b"1c306a7ac2a0e2e0990b294470cba339e6453772b075811d8fad0d1d6927c120bb5ee8972b0d3e21374c9c921b09d1b0366f10b65173992d";
const BOB_PUBLIC: &[u8] = b"3eb7a829b0cd20f5bcfc0b599b6feccf6da4627107bdb0d4f345b43027d8b972fc3e34fb4232a13ca706dcb57aec3dae07bdc1c67bf33609";
const SHARED: &[u8] = b"07fff4181ac6cc95ec1c16a94a0f74d12da232ce40a77552281d282bb60c0b56fd2464c335543936521c24403085d59a449a5037514a879d";
const AFTER_1: &[u8] = b"3f482c8a9f19b01e6c46ee9711d9dc14fd4bf67af30765c2ae2b846a4d23a8cd0db897086239492caf350b51f833868b9bc2b3bca9cf4113";
const AFTER_1000: &[u8] = b"aa3b4749d55b9daf1e5b00288826c467274ce3ebbdd5c17b975e09d4af6c67cf10d087202db88286e2b79fceea3ec353ef54faa26e219f38";

fn check(passed: &mut u64, failed: &mut u64, ok: bool) {
    if ok {
        *passed += 1;
    } else {
        *failed += 1;
    }
}

/// How many of the nine checks pass and fail.
pub fn check_all() -> (u64, u64) {
    let mut passed = 0;
    let mut failed = 0;
    check(&mut passed, &mut failed, x448(hex(SCALAR_1), hex(U_1)) == Some(hex(OUT_1)));
    check(&mut passed, &mut failed, x448(hex(SCALAR_2), hex(U_2)) == Some(hex(OUT_2)));

    let alice = Secret::from_bytes(&hex(ALICE)).unwrap();
    let bob = Secret::from_bytes(&hex(BOB)).unwrap();
    let alice_public = PublicKey::from(&alice);
    let bob_public = PublicKey::from(&bob);
    check(&mut passed, &mut failed, *alice_public.as_bytes() == hex(ALICE_PUBLIC));
    check(&mut passed, &mut failed, *bob_public.as_bytes() == hex(BOB_PUBLIC));
    let one = alice.as_diffie_hellman(&bob_public).unwrap();
    let other = bob.as_diffie_hellman(&alice_public).unwrap();
    check(&mut passed, &mut failed, *one.as_bytes() == hex(SHARED));
    check(&mut passed, &mut failed, *other.as_bytes() == hex(SHARED));

    // Section 6.2: a party may refuse a shared secret of 56 zero bytes, which the u-coordinate 0 gives.
    let zero = [0u8; 56];
    check(&mut passed, &mut failed, x448(hex(ALICE), zero) == None);
    let refused = match PublicKey::from_bytes_unchecked(&zero) {
        Some(theirs) => match alice.as_diffie_hellman(&theirs) {
            Some(_) => false,
            None => true,
        },
        None => false,
    };
    check(&mut passed, &mut failed, refused);

    // k and u start as 5; then u takes k's value, and k the result's.
    let mut k = X448_BASEPOINT_BYTES;
    let mut u = X448_BASEPOINT_BYTES;
    let mut first = [0u8; 56];
    for i in 0..1000 {
        let result = x448_unchecked(k, u);
        u = k;
        k = result;
        if i == 0 {
            first = result;
        }
    }
    check(&mut passed, &mut failed, first == hex(AFTER_1) && k == hex(AFTER_1000));
    (passed, failed)
}
