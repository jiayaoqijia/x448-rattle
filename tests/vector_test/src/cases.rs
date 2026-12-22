// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// One case: inputs that a script number picks, the calls of the interface on them, and the digest of what they gave.
// tests/oracle compiles this file too, over the Rust crate. `zero_case` checks that a shared secret of 56 zero bytes is
// refused, as RFC 7748, section 6.2, allows.

use crate::api::{Fixed, PublicKey, Secret, X448_BASEPOINT_BYTES, x448, x448_unchecked};
use crate::bytes::{Digest, Random};

fn fill(random: &mut Random, out: &mut [u8]) {
    for i in 0..out.len() {
        out[i] = random.next() as u8;
    }
}

/// Random bytes whose upper half is all ones: numbers from p on, but for few.
fn high(random: &mut Random, out: &mut [u8; 56]) {
    fill(random, out);
    for i in 28..56 {
        out[i] = 255;
    }
}

/// Whether all 56 bytes are 0.
fn all_zero(bytes: &[u8; 56]) -> bool {
    let mut any = 0u8;
    for i in 0..56 {
        any |= bytes[i];
    }
    any == 0
}

/// A u-coordinate of one of eight kinds.
fn point(random: &mut Random, out: &mut [u8; 56]) {
    let kind = random.next() % 8;
    if kind < 4 {
        fill(random, out);
    } else if kind == 4 {
        for i in 0..56 {
            out[i] = 0;
        }
        let low = random.next() % 3;
        if low == 1 {
            out[0] = 1;
        } else if low == 2 {
            for i in 0..56 {
                out[i] = 255;
            }
            out[0] = 254;
            out[28] = 254;
        }
    } else if kind == 5 {
        high(random, out);
    } else if kind == 6 {
        *out = X448_BASEPOINT_BYTES;
    } else {
        fill(random, out);
        out[55] = 0;
    }
}

fn option(digest: &mut Digest, value: Option<[u8; 56]>) {
    match value {
        Some(bytes) => {
            digest.number(1);
            digest.bytes(&bytes);
        }
        None => digest.number(0),
    }
}

fn key(digest: &mut Digest, value: Option<PublicKey>) {
    option(digest, bytes_of(value))
}

fn bytes_of(value: Option<PublicKey>) -> Option<[u8; 56]> {
    match value {
        Some(key) => Some(*key.as_bytes()),
        None => None,
    }
}

/// The digest of everything that the calls of one script gave.
pub fn digest(script: u64) -> u64 {
    let mut random = Random { state: script };
    let mut digest = Digest::new();
    let mut k = [0u8; 56];
    let mut u = [0u8; 56];
    let mut other = [0u8; 56];
    fill(&mut random, &mut k);
    point(&mut random, &mut u);
    fill(&mut random, &mut other);

    // The two functions on bytes.
    let plain = x448_unchecked(k, u);
    digest.bytes(&plain);
    option(&mut digest, x448(k, u));

    // Keys from bytes of several lengths.
    let mut long = [0u8; 57];
    for i in 0..56 {
        long[i] = u[i];
    }
    long[56] = k[0];
    let length = 54 + (random.next() % 4) as usize;
    let length = if length == 54 { 56 } else { length };
    key(&mut digest, PublicKey::from_bytes(&long[..length]));
    key(&mut digest, PublicKey::from_bytes_unchecked(&long[..length]));
    match Secret::from_bytes(&long[..length]) {
        Some(secret) => {
            digest.number(1);
            digest.bytes(secret.as_bytes());
        }
        None => digest.number(0),
    }

    // A secret key, its public key, and the exchange with u as it is.
    let secret = Secret::from(k);
    digest.bytes(secret.as_bytes());
    let public = PublicKey::from(&secret);
    digest.bytes(public.as_bytes());
    match PublicKey::from_bytes_unchecked(&u) {
        Some(theirs) => {
            key(&mut digest, secret.as_diffie_hellman(&theirs));
        }
        None => digest.number(2),
    }

    // Two parties from the generator: both get the same secret.
    let mut rng = Fixed { bytes: other };
    let bob = Secret::new(&mut rng);
    digest.bytes(bob.as_bytes());
    let bob_public = PublicKey::from(&bob);
    let alice_shared = bytes_of(secret.as_diffie_hellman(&bob_public));
    let bob_shared = bytes_of(bob.to_diffie_hellman(&public));
    option(&mut digest, alice_shared);
    option(&mut digest, bob_shared);
    match (alice_shared, bob_shared) {
        (Some(a), Some(b)) => digest.number((a == b) as u64),
        _ => digest.number(7),
    }
    digest.finish()
}

/// 0 if the script's shared secret isn't 56 zero bytes; else 1 if `x448` and `as_diffie_hellman` both refuse it, and
/// 2 if one of them doesn't.
pub fn zero_case(script: u64) -> u64 {
    let mut random = Random { state: script };
    let mut k = [0u8; 56];
    let mut u = [0u8; 56];
    fill(&mut random, &mut k);
    point(&mut random, &mut u);
    if !all_zero(&x448_unchecked(k, u)) {
        return 0;
    }
    let by_bytes = match x448(k, u) {
        Some(_) => false,
        None => true,
    };
    let by_keys = match PublicKey::from_bytes_unchecked(&u) {
        Some(theirs) => match Secret::from(k).as_diffie_hellman(&theirs) {
            Some(_) => false,
            None => true,
        },
        None => false,
    };
    if by_bytes && by_keys { 1 } else { 2 }
}
