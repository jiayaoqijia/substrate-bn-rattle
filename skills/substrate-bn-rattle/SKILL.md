---
name: substrate-bn-rattle
description: "Use substrate-bn-rattle, proved arithmetic on the first group of the curve BN254 (alt_bn128, bn128) for Rattle. Use when Rattle code (.rt files) adds points of G1 or multiplies them by numbers, computes Ethereum's contracts 0x06 and 0x07, or is ported from Rust code that uses `substrate-bn` or `bn`. It has no pairing and no G2."
license: GPL-3.0-only
---

# substrate-bn-rattle

Points of BN254's first group and the numbers modulo its two primes, with the names of the Rust crate `substrate-bn`.
The contracts are proved, so your own proofs can build on them. **There is no pairing and no `G2`.** If the task needs
them, say so to the user, and don't write a pairing without a proof under this library's name.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `substrate-bn-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/substrate-bn-rattle.git` beside the project.
2. Add the lines below to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.
3. Add `"@substrate_bn_rattle//substrate_bn"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`. Add `"@substrate_bn_rattle//word"` too if you use `U256`.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "substrate_bn_rattle")
local_path_override(module_name = "substrate_bn_rattle", path = "../substrate-bn-rattle")
```

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use substrate_bn::{AffineG1, Fq, Fr, G1, eip196};
use word::U256;

let k = Fr::from_slice(&[7; 32]).unwrap();                // 32 bytes, highest first, modulo r
let p = G1::one() * k + G1::one();                        // the generator is (1, 2)
let same = p == p - G1::zero();                           // compares points, with two inverses

let q = AffineG1::from_jacobian(p).unwrap();              // None for infinity
let (x, y) = (q.x().into_u256(), q.y().into_u256());      // coordinates are Fq, and these are numbers
let back = G1::from(q);
let off = AffineG1::new(Fq::one(), Fq::one());            // Err(GroupError::NotOnCurve)

// Ethereum's contracts: coordinates as U256, 64 bytes out, None if an input isn't a point
let sum = eip196::add(x, y, x, y);
let product = eip196::mul(x, y, U256::from_u64(5));
```

- **`Fq::from_slice` refuses numbers of p and more**, and `Fr::from_slice` takes them modulo r. Both need 32 bytes.
- **The functions of the crate's trait `Group`** are methods of `G1`, so there is nothing to import for them.
- **`==`, `from_jacobian` and `inverse` are slow** beside a sum. Compare at the end.
- **`Fr::to_big_endian` writes the number**, highest byte first. The Rust crate 0.6.0 writes its Montgomery form there,
  so bytes that a Rust program stored that way are another number here.
- **`eip196` has (0, 0) for infinity**, and `None` means that Ethereum's contract fails.
- **It isn't for secret numbers**, because the time of a multiple depends on them.

## Prove with it

In a contract, an `Fr` or `Fq` is its number, a `ℕ` below the prime. A `G1` and an `AffineG1` are a `Point`, which is
`infinity` or `affine x y`. The words are in `Rattle.weierstrass.specs` and `Rattle.substrate_bn.specs`:

| Word | Meaning |
|:--|:--|
| `curve` | BN254, from `Rattle.substrate_bn.specs`, with `p`, `r` and `G` beside it |
| `add curve P Q`, `negative curve P` | Adding and negating points |
| `multiple curve 256 k P` | k P, by doubling and adding |
| `is_on curve x y`, `is_infinity P` | Tests |
| `alt_bn128_add x1 y1 x2 y2`, `alt_bn128_mul x y k` | What `eip196` gives |

The default tactic proves contracts that name these directly:

```rattle
ghost { from Rattle.substrate_bn.specs use curve };
ghost { from Rattle.weierstrass.specs use add, multiple };

#[total]
pub fn commit(a: Fr, g: G1, b: Fr, h: G1) -> G1
    ensures { result ≡ add curve (multiple curve 256 a g) (multiple curve 256 b h) }
{
    g * a + h * b
}
```

**No lemma says that `add` is associative**, that `multiple` distributes over sums, or that r P is infinity. A goal that
needs one of these can't be closed with this library. State the contract with `add` and `multiple` in the order in which
the code uses them, and tell the user.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which can take half an hour.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
