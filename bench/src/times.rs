// Copyright 2026 The substrate-bn-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times points and numbers. This file also compiles against the Rust crate `substrate-bn`, with which it compares: see
// README.md.

#[allow(unused_imports)]
use crate::names::*;
use crate::{AffineG1, Fq, Fr, G1};
use std::hint::black_box;
use std::time::Instant;

fn random(len: usize) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        data.push((state >> 56) as u8);
    }
    data
}

const RUNS: usize = 9;

fn time<T, F: Fn() -> T>(name: &str, rounds: usize, f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(f());
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    let tenths = best * 10 / rounds as u64;
    println!("{:<32} {:>8}.{} ns", name, tenths / 10, tenths % 10);
}

fn read(bytes: &[u8]) -> Fr {
    match Fr::from_slice(bytes) {
        Ok(k) => k,
        Err(_) => Fr::one(),
    }
}

// All of the crate's functions that take bytes: 32 for each coordinate, and 64 zeros for infinity
fn bytes_of(point: G1) -> [u8; 64] {
    let mut bytes = [0; 64];
    match AffineG1::from_jacobian(point) {
        Some(p) => {
            let _ = p.x().to_big_endian(&mut bytes[..32]);
            let _ = p.y().to_big_endian(&mut bytes[32..]);
        }
        None => {}
    }
    bytes
}

fn point_of(x: &[u8], y: &[u8]) -> G1 {
    match (Fq::from_slice(x), Fq::from_slice(y)) {
        (Ok(x), Ok(y)) => match AffineG1::new(x, y) {
            Ok(p) => G1::from(p),
            Err(_) => G1::one(),
        },
        _ => G1::one(),
    }
}

pub fn all() {
    let data = random(128);
    let k = read(&data[..32]);
    let m = read(&data[32..64]);
    let p = G1::one() * k;
    let q = G1::one() * m;
    let (left, right) = (bytes_of(p), bytes_of(q));
    time("G1 + G1", 20000, || black_box(p) + black_box(q));
    time("G1 * Fr", 200, || black_box(p) * black_box(m));
    time("AffineG1::from_jacobian", 1000, || AffineG1::from_jacobian(black_box(p)));
    time("G1 == G1", 1000, || black_box(p) == black_box(q));
    time("Fr * Fr", 20000, || black_box(k) * black_box(m));
    time("Fr::inverse", 1000, || black_box(k).inverse());
    time("EIP-196 addition, on bytes", 500, || {
        bytes_of(point_of(black_box(&left[..32]), &left[32..]) + point_of(black_box(&right[..32]), &right[32..]))
    });
    time("EIP-196 product, on bytes", 200, || {
        bytes_of(point_of(black_box(&left[..32]), &left[32..]) * read(black_box(&data[..32])))
    });
}
