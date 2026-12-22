// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with what the Rust crate `x448` 0.6.0 gives, and checks the RFC's vectors on it.
//!
//! A line is `SCRIPT DIGEST`, in base 10. SCRIPT picks the inputs (`cases.rs`).

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;
#[path = "../../vector_test/src/cases.rs"]
mod cases;
#[path = "../../vector_test/src/rfc.rs"]
mod rfc;

/// What `cases.rs` uses, over the Rust crate.
mod api {
    pub use x448::{PublicKey, Secret, X448_BASEPOINT_BYTES, x448, x448_unchecked};

    /// A generator that gives these bytes again and again.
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

use std::io::Write;

const SCRIPTS: u64 = 3000;

fn main() {
    let (passed, failed) = rfc::check_all();
    println!("RFC 7748 on the crate: {} checks passed, {} failed", passed, failed);
    let path = std::env::args().nth(1).unwrap_or("tests/vectors/cases.txt".to_string());
    if let Some(folder) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut seed = bytes::Random { state: 20261223 };
    for _ in 0..SCRIPTS {
        let script = seed.next();
        writeln!(out, "{} {}", script, cases::digest(script)).unwrap();
    }
    println!("wrote {} cases to {}", SCRIPTS, path);
}
