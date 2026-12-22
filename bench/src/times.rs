// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times X448. This file also compiles against the Rust crate `x448`, with which it compares: see README.md.

use crate::api::*;
use std::hint::black_box;
use std::time::Instant;

fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<44} {:>12}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 7 runs of `rounds` calls.
macro_rules! time {
    ($name:expr, $rounds:expr, $body:expr) => {{
        let rounds: u64 = $rounds;
        let mut best = u64::MAX;
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..rounds {
                $body;
            }
            best = best.min(start.elapsed().as_nanos() as u64);
        }
        line($name, best, rounds);
    }};
}

pub fn all() {
    let mut rng = Fixed { bytes: [7u8; 56] };
    let alice = Secret::new(&mut rng);
    let bob = Secret::from([9u8; 56]);
    let bob_public = PublicKey::from(&bob);
    time!("Secret::new", 1_000, {
        black_box(Secret::new(black_box(&mut rng)));
    });
    time!("PublicKey::from(&Secret)", 300, {
        black_box(PublicKey::from(black_box(&alice)));
    });
    time!("as_diffie_hellman", 300, {
        black_box(alice.as_diffie_hellman(black_box(&bob_public)).is_some());
    });
    time!("x448", 300, {
        black_box(x448(black_box([3u8; 56]), black_box(X448_BASEPOINT_BYTES)).is_some());
    });
    time!("PublicKey::from_bytes", 10_000, {
        black_box(PublicKey::from_bytes(black_box(bob_public.as_bytes())).is_some());
    });
}
