// Copyright 2026 The substrate-bn-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use substrate_bn::{AffineG1, Fq, Fr, G1};

pub mod names {
    pub use substrate_bn::Group;
}

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
}
