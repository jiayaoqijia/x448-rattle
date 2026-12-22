// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Checks the RFC's vectors, then runs each script of the file named on the command line, which tests/oracle wrote,
// and compares the digest with the Rust crate's.

mod bytes;
mod cases;
mod fixed;
mod rfc;

/// What `cases.rs` uses, over the proved library.
mod api {
    pub use crate::fixed::Fixed;
    pub use x448::{PublicKey, Secret, X448_BASEPOINT_BYTES, x448, x448_unchecked};
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let (rfc_passed, rfc_failed) = rfc::check_all();
    println!("RFC 7748: {} checks passed, {} failed", rfc_passed, rfc_failed);
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut refused = 0;
    let mut kept = 0;
    let mut from = 0;
    while from < data.len() {
        let (script, next) = number(&data, from);
        let (expected, next) = number(&data, next);
        if cases::digest(script) == expected {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: script {}", script);
        }
        let zero = cases::zero_case(script);
        if zero == 1 {
            refused += 1;
        } else if zero == 2 {
            kept += 1;
            println!("a zero shared secret is not refused: script {}", script);
        }
        from = next;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    println!("zero shared secrets: {} refused, {} not refused", refused, kept);
    if failed != 0 || passed < 2 || kept != 0 || refused < 1 || rfc_failed != 0 || rfc_passed != 9 {
        std::process::exit(1);
    }
}
