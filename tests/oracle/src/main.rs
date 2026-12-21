// Copyright 2026 The substrate-bn-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `substrate-bn` 0.6.0.
//!
//! A case is a line `KIND WORD … = WORD …`. Before the `=` are the arguments, and after it is what comes out. A word is a
//! list of bytes in hexadecimal digits, and `-` is an empty one. A flag is `00` or `01`. The kinds are:
//!
//! - `r`: two numbers of 32 bytes as `Fr`: what `from_slice` makes of both, then `+`, `-`, `-a`, `*`, `inverse`, `==`,
//!   `is_zero`, and whether `new` takes the first
//! - `q`: the same for `Fq`, or only whether `from_u256` takes the first, if `from_slice` refuses one of them
//! - `n`: how `from_slice` ends for a number of any length: for `Fr` 1 if it takes it, and for `Fq` 0 for a wrong
//!   length, 1 if it takes it, and 2 if the number is too large
//! - `c`: whether two numbers are the coordinates of a point: 0 if one isn't below p, 1 if not, and 2 if they are
//! - `g`: two points and a number k: P + Q, P - Q, -P, k P, (P + Q) k - P, `==` and `is_zero` of P
//! - `a`: the same sum as EIP-196's contract gives it, for four numbers, and `m`: the product, for three. There is no
//!   answer if a number isn't below p or if there is no such point.
//!
//! A point is its two coordinates in 64 bytes, and infinity is 64 zeros.

use substrate_bn::arith::U256;
use substrate_bn::{AffineG1, Fq, Fr, FieldError, G1, Group};
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

struct Cases {
    file: std::io::BufWriter<std::fs::File>,
    count: usize,
}

fn word(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { bytes.iter().map(|b| format!("{b:02x}")).collect() }
}

impl Cases {
    fn write(&mut self, kind: char, arguments: &[&[u8]], results: &[Vec<u8>]) {
        let left: Vec<String> = arguments.iter().map(|it| word(it)).collect();
        let right: Vec<String> = results.iter().map(|it| word(it)).collect();
        writeln!(self.file, "{kind} {} = {}", left.join(" "), right.join(" ")).unwrap();
        self.count += 1;
    }
}

fn number(it: U256) -> Vec<u8> {
    let mut bytes = vec![0; 32];
    it.to_big_endian(&mut bytes).unwrap();
    bytes
}

fn flag(it: bool) -> Vec<u8> {
    vec![it as u8]
}

fn show(point: G1) -> Vec<u8> {
    match AffineG1::from_jacobian(point) {
        Some(p) => [number(p.x().into_u256()), number(p.y().into_u256())].concat(),
        None => vec![0; 64],
    }
}

/// A point from its 64 bytes, or `None` if there is none
fn point(bytes: &[u8]) -> Option<G1> {
    let x = Fq::from_slice(&bytes[..32]).ok()?;
    let y = Fq::from_slice(&bytes[32..]).ok()?;
    if x.is_zero() && y.is_zero() { Some(G1::zero()) } else { AffineG1::new(x, y).ok().map(G1::from) }
}

/// p or r in 32 bytes, plus a small number
fn near(modulus: U256, more: i64) -> Vec<u8> {
    let mut bytes = number(modulus);
    let low = u64::from_be_bytes(bytes[24..].try_into().unwrap());
    bytes[24..].copy_from_slice(&low.checked_add_signed(more).unwrap().to_be_bytes());
    bytes
}

impl Cases {
    /// All of `Fr` for two numbers in 32 bytes
    fn fr(&mut self, a: &[u8], b: &[u8]) {
        let show = |it: Fr| number(it.into_u256());
        let mut all = vec![];
        if let (Ok(x), Ok(y)) = (Fr::from_slice(a), Fr::from_slice(b)) {
            let inverse = x.inverse();
            all = vec![show(x), show(y), show(x + y), show(x - y), show(-x), show(x * y)];
            all.extend([flag(inverse.is_some()), show(inverse.unwrap_or(Fr::zero()))]);
            all.extend([flag(x == y), flag(x.is_zero())]);
        }
        let known = matches!(Fr::new(U256::from_slice(a).unwrap()), Some(_));
        all.push(flag(known));
        self.write('r', &[a, b], &all);
    }

    /// All of `Fq` for two numbers in 32 bytes
    fn fq(&mut self, a: &[u8], b: &[u8]) {
        let show = |it: Fq| number(it.into_u256());
        let mut all = vec![];
        if let (Ok(x), Ok(y)) = (Fq::from_slice(a), Fq::from_slice(b)) {
            let inverse = x.inverse();
            all = vec![show(x), show(y), show(x + y), show(x - y), show(-x), show(x * y)];
            all.extend([flag(inverse.is_some()), show(inverse.unwrap_or(Fq::zero()))]);
            all.extend([flag(x == y), flag(x.is_zero())]);
        }
        let known = matches!(Fq::from_u256(U256::from_slice(a).unwrap()), Ok(_));
        all.push(flag(known));
        self.write('q', &[a, b], &all);
    }

    fn lengths(&mut self, bytes: &[u8]) {
        let status = match Fq::from_slice(bytes) {
            Err(FieldError::NotMember) => 2,
            Err(_) => 0,
            Ok(_) => 1,
        };
        self.write('n', &[bytes], &[flag(Fr::from_slice(bytes).is_ok()), vec![status]]);
    }

    fn coordinates(&mut self, x: &[u8], y: &[u8]) {
        let status = match (Fq::from_slice(x), Fq::from_slice(y)) {
            (Ok(x), Ok(y)) => 1 + AffineG1::new(x, y).is_ok() as u8,
            _ => 0,
        };
        self.write('c', &[x, y], &[vec![status]]);
    }

    fn points(&mut self, p: G1, q: G1, k: &[u8]) {
        let f = Fr::from_slice(k).unwrap();
        let all = [
            show(p + q),
            show(p - q),
            show(-p),
            show(p * f),
            show((p + q) * f - p),
            flag(p == q),
            flag(p.is_zero()),
        ];
        self.write('g', &[&show(p), &show(q), k], &all);
    }

    fn contracts(&mut self, p: &[u8], q: &[u8], k: &[u8]) {
        let sum = match (point(p), point(q)) {
            (Some(a), Some(b)) => vec![show(a + b)],
            _ => vec![],
        };
        self.write('a', &[&p[..32], &p[32..], &q[..32], &q[32..]], &sum);
        let product = match point(p) {
            Some(a) => vec![show(a * Fr::from_slice(k).unwrap())],
            None => vec![],
        };
        self.write('m', &[&p[..32], &p[32..], k], &product);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut cases = Cases { file, count: 0 };
    let mut random = Random { state: 20261221 };
    let p = Fq::modulus();
    // r is one more than -1 modulo r.
    let r = {
        let mut bytes = number((-Fr::one()).into_u256());
        bytes[31] += 1;
        U256::from_slice(&bytes).unwrap()
    };

    let mut edges: Vec<Vec<u8>> = Vec::new();
    for more in -2..3 {
        edges.push(near(p, more));
        edges.push(near(r, more));
    }
    for small in 0..5 {
        edges.push(near(U256::zero(), small));
    }
    edges.push(vec![255; 32]);
    for a in &edges {
        for b in &edges {
            cases.fr(a, b);
            cases.fq(a, b);
            cases.coordinates(a, b);
        }
    }
    for _ in 0..3000 {
        let mut a = random.bytes(32);
        let mut b = random.bytes(32);
        a[0] &= 0x3f;
        b[0] &= 0x3f;
        cases.fr(&a, &b);
        cases.fq(&a, &b);
    }
    for len in 0..70 {
        cases.lengths(&random.bytes(len));
        cases.lengths(&vec![0; len]);
    }

    // Points: infinity, the multiples 1 to 9 and -1 to -9 of the generator, and random ones
    let mut points = vec![G1::zero()];
    let mut sum = G1::zero();
    for _ in 0..9 {
        sum = sum + G1::one();
        points.push(sum);
        points.push(-sum);
    }
    for _ in 0..12 {
        points.push(G1::one() * Fr::from_slice(&random.bytes(32)).unwrap());
    }
    for i in 0..points.len() {
        for j in 0..points.len() {
            let k = if (i + j) % 3 == 0 { edges[(i * 7 + j) % edges.len()].clone() } else { random.bytes(32) };
            cases.points(points[i], points[j], &k);
            cases.contracts(&show(points[i]), &show(points[j]), &k);
        }
    }
    for k in &edges {
        cases.points(points[19], points[20], k);
        cases.contracts(&show(points[21]), &show(points[22]), k);
    }
    for bit in 0..256 {
        let mut k = vec![0; 32];
        k[bit / 8] = 128 >> (bit % 8);
        cases.points(points[19 + bit % 12], points[bit % 31], &k);
    }
    // Coordinates that are too large by p, or that are off the curve
    for i in 1..points.len() {
        let good = show(points[i]);
        cases.coordinates(&good[..32], &good[32..]);
        for at in [31, 63, 0, 32, random.below(64)] {
            let mut bad = good.clone();
            bad[at] ^= 1 << random.below(8);
            cases.coordinates(&bad[..32], &bad[32..]);
            cases.contracts(&bad, &good, &[1; 32]);
            cases.contracts(&good, &bad, &[1; 32]);
        }
        for start in [0, 32] {
            let mut large = good.clone();
            let mut carry = 0;
            for k in (0..32).rev() {
                let digit = good[start + k] as u32 + number(p)[k] as u32 + carry;
                large[start + k] = digit as u8;
                carry = digit >> 8;
            }
            assert!(carry == 0);
            cases.coordinates(&large[..32], &large[32..]);
            cases.contracts(&large, &good, &[1; 32]);
        }
    }
    println!("{} cases in {}", cases.count, path);
}
