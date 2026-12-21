// Copyright 2026 The substrate-bn-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use substrate_bn::{AffineG1, FieldError, Fq, Fr, G1, eip196};
use word::U256;

fn number(word: &Vec<u8>) -> U256 {
    U256::read_padded(word, U256::from_u64(0))
}

fn put_fr(out: &mut Vec<u8>, it: Fr) {
    let mut bytes = [0; 32];
    if it.to_big_endian(&mut bytes).is_ok() {
        put(out, &bytes);
    }
}

fn fr(out: &mut Vec<u8>, words: &Vec<Vec<u8>>) {
    match (Fr::from_slice(&words[0]), Fr::from_slice(&words[1])) {
        (Ok(x), Ok(y)) => {
            put_fr(out, x);
            put_fr(out, y);
            put_fr(out, x + y);
            put_fr(out, x - y);
            put_fr(out, -x);
            put_fr(out, x * y);
            match x.inverse() {
                Some(it) => {
                    put_flag(out, true);
                    put_fr(out, it);
                }
                None => {
                    put_flag(out, false);
                    put_fr(out, Fr::zero());
                }
            }
            put_flag(out, x == y);
            put_flag(out, x.is_zero());
        }
        _ => {}
    }
    put_flag(out, Fr::new(number(&words[0])).is_some());
}

fn put_fq(out: &mut Vec<u8>, it: Fq) {
    let mut bytes = [0; 32];
    if it.to_big_endian(&mut bytes).is_ok() {
        put(out, &bytes);
    }
}

fn fq(out: &mut Vec<u8>, words: &Vec<Vec<u8>>) {
    match (Fq::from_slice(&words[0]), Fq::from_slice(&words[1])) {
        (Ok(x), Ok(y)) => {
            put_fq(out, x);
            put_fq(out, y);
            put_fq(out, x + y);
            put_fq(out, x - y);
            put_fq(out, -x);
            put_fq(out, x * y);
            match x.inverse() {
                Some(it) => {
                    put_flag(out, true);
                    put_fq(out, it);
                }
                None => {
                    put_flag(out, false);
                    put_fq(out, Fq::zero());
                }
            }
            put_flag(out, x == y);
            put_flag(out, x.is_zero());
        }
        _ => {}
    }
    put_flag(out, Fq::from_u256(number(&words[0])).is_ok());
}

fn put_point(out: &mut Vec<u8>, it: G1) {
    let mut bytes = [0; 64];
    if let Some(p) = AffineG1::from_jacobian(it) {
        p.x().into_u256().write(&mut bytes, 0);
        p.y().into_u256().write(&mut bytes, 32);
    }
    put(out, &bytes);
}

fn status(it: Result<Fq, FieldError>) -> u8 {
    match it {
        Ok(_) => 1,
        Err(FieldError::NotMember) => 2,
        Err(FieldError::InvalidSliceLength) => 0,
    }
}

// The point that 64 bytes stand for, or infinity
fn point(word: &Vec<u8>) -> G1 {
    match (Fq::from_slice(&word[..32]), Fq::from_slice(&word[32..])) {
        (Ok(x), Ok(y)) => match AffineG1::new(x, y) {
            Ok(it) => G1::from(it),
            Err(_) => G1::zero(),
        },
        _ => G1::zero(),
    }
}

// What this library gives for a case.
fn answer(kind: u8, words: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut list = Vec::new();
    let out = &mut list;
    if kind == b'r' {
        fr(out, words);
    } else if kind == b'q' {
        fq(out, words);
    } else if kind == b'n' {
        put_flag(out, Fr::from_slice(&words[0]).is_ok());
        put(out, &[status(Fq::from_slice(&words[0]))]);
    } else if kind == b'c' {
        let status = match (Fq::from_slice(&words[0]), Fq::from_slice(&words[1])) {
            (Ok(x), Ok(y)) => 1 + AffineG1::new(x, y).is_ok() as u8,
            _ => 0,
        };
        put(out, &[status]);
    } else if kind == b'g' {
        let p = point(&words[0]);
        let q = point(&words[1]);
        let k = match Fr::from_slice(&words[2]) {
            Ok(k) => k,
            Err(_) => Fr::zero(),
        };
        put_point(out, p + q);
        put_point(out, p - q);
        put_point(out, -p);
        put_point(out, p * k);
        put_point(out, (p + q) * k - p);
        put_flag(out, p == q);
        put_flag(out, p.is_zero());
    } else {
        let (x, y) = (number(&words[0]), number(&words[1]));
        let result = if kind == b'a' {
            eip196::add(x, y, number(&words[2]), number(&words[3]))
        } else {
            eip196::mul(x, y, number(&words[2]))
        };
        if let Some(bytes) = result {
            put(out, &bytes);
        }
    }
    list
}

// The bytes that a word of the file spells in hexadecimal digits. `-` is none.
fn bytes(word: &[u8]) -> Vec<u8> {
    let mut list = Vec::new();
    let mut i = 0;
    while i + 1 < word.len() {
        list.push(digit(word[i]) * 16 + digit(word[i + 1]));
        i += 2;
    }
    list
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// Writes bytes as the file does.
fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    if !out.is_empty() {
        out.push(b' ');
    }
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(b"0123456789abcdef"[(b / 16) as usize]);
        out.push(b"0123456789abcdef"[(b % 16) as usize]);
    }
}

fn put_flag(out: &mut Vec<u8>, flag: bool) {
    put(out, &[flag as u8]);
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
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
    let mut from = 0;
    while from < data.len() {
        let start = from;
        let kind = data[from];
        let mut words: Vec<Vec<u8>> = Vec::new();
        from += 2;
        while data[from] != b'=' {
            let first = from;
            while data[from] != b' ' {
                from += 1;
            }
            words.push(bytes(&data[first..from]));
            from += 1;
        }
        let first = from + 2;
        while data[from] != b'\n' {
            from += 1;
        }
        let out = answer(kind, &words);
        if out.as_slice() == &data[first..from] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", start);
        }
        from += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed == 0 {
        std::process::exit(1);
    }
}
