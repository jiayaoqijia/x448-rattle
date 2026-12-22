// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

/// What `times.rs` uses, over the Rust crate.
mod api {
    pub use x448::{PublicKey, Secret, X448_BASEPOINT_BYTES, x448};

    pub struct Fixed {
        pub bytes: [u8; 56],
    }

    impl rand_core::RngCore for Fixed {
        fn next_u32(&mut self) -> u32 {
            0
        }
        fn next_u64(&mut self) -> u64 {
            0
        }
        fn fill_bytes(&mut self, dst: &mut [u8]) {
            for i in 0..dst.len() {
                dst[i] = self.bytes[i % 56];
            }
        }
        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), rand_core::Error> {
            self.fill_bytes(dst);
            Ok(())
        }
    }

    impl rand_core::CryptoRng for Fixed {}
}

fn main() {
    times::all();
}
