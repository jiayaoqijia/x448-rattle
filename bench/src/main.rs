// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod fixed;
mod times;

/// What `times.rs` uses, over the proved library.
mod api {
    pub use crate::fixed::Fixed;
    pub use x448::{PublicKey, Secret, X448_BASEPOINT_BYTES, x448};
}

fn main() {
    times::all();
}
