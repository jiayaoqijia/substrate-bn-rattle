# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7) at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author, under GPL-3.0.

| Files here | From there | Changes |
|:--|:--|:--|
| `word`, `field` | `word`, `field` | One comment in `word/src/division.rt` |
| `weierstrass/src/lib.rt` | `weierstrass` | `neg` and `is_infinity` are new |
| `weierstrass/specs/Lib.antt`, `weierstrass/specs/Lemmas/Formulas.antt`, `weierstrass/proofs/Points.antt` | `weierstrass` | More for those two |
| The rest of `weierstrass` | `weierstrass` | None |
| `substrate_bn/src/eip196.rt` | `bn254/src/lib.rt` | It is a module of its own now. The code is the same |
| `substrate_bn/src/tests.rt` | `bn254` | The imports |
| `substrate_bn/src/lib.rt`, `substrate_bn/specs/Lib.antt`, `substrate_bn/proofs/Lib.antt` | `bn254` | The constant r and more definitions and proofs are new |
| `substrate_bn/src/fields.rt`, `substrate_bn/src/groups.rt`, `substrate_bn/proofs/Fields.antt`, `substrate_bn/proofs/Groups.antt`, `substrate_bn/proofs/Impls.antt` | | New |

evm-rattle's code for the second group and the pairing isn't here.

`word/src/division.rt` divides as Möller and Granlund describe in *Improved division by invariant integers* (2011), and
`field` has the product of Peter L. Montgomery, *Modular multiplication without trial division* (1985).

## The Rust crate `substrate-bn`

[`substrate-bn`](https://github.com/paritytech/bn) 0.6.0 is copyright 2016 Zcash Electric Coin Company, by Sean Bowe and
Parity Technologies, under the [MIT](licenses/substrate-bn/LICENSE-MIT) or
[Apache-2.0](licenses/substrate-bn/LICENSE-APACHE) license, as you choose. The names of the types and functions in
`substrate_bn/src` are the crate's, with what each does. The code is new. `tests/oracle` and `bench/rust` depend on the
crate, and `cargo` downloads it.

## Standards

`weierstrass/specs/Lib.antt` writes the rules of [SEC 1](https://www.secg.org/sec1-v2.pdf), version 2.0, by Certicom
Research. `substrate_bn/specs/Lib.antt` follows [EIP-196](https://eips.ethereum.org/EIPS/eip-196) and Ethereum's
[execution-specs](https://github.com/ethereum/execution-specs/tree/10b6ce9c664e44099bca63387faf88504fa68e1f), which are
under CC0 1.0. They copy no text from there.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
