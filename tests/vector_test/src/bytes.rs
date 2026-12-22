// Copyright 2026 The x448-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The numbers that pick a line's calls, and the digest of what they gave. tests/oracle compiles this file too.

/// SplitMix64, by Sebastiano Vigna (public domain).
pub struct Random {
    pub state: u64,
}

impl Random {
    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

/// What a line keeps of everything that the calls gave: 64-bit FNV-1a, and then a last mix.
pub struct Digest {
    state: u64,
}

impl Digest {
    pub fn new() -> Digest {
        Digest { state: 0xcbf29ce484222325 }
    }

    pub fn bytes(&mut self, data: &[u8]) {
        for &byte in data {
            self.state = (self.state ^ byte as u64).wrapping_mul(0x100000001b3);
        }
    }

    pub fn number(&mut self, number: u64) {
        for i in 0..8 {
            self.state = (self.state ^ (number >> (8 * i) & 255)).wrapping_mul(0x100000001b3);
        }
    }

    pub fn finish(&self) -> u64 {
        Random { state: self.state }.next()
    }
}
