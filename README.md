<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">substrate-bn-rattle</h1>

<p align="center">
  <strong>The first group of BN254, proved correct</strong>
  <br />
  A part of the Rust crate <a href="https://github.com/paritytech/bn"><code>substrate-bn</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20substrate--bn%200.6.0-11%2C055%20cases-blue" alt="tested against substrate-bn 0.6.0: 11,055 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/paritytech/bn"><img src="https://img.shields.io/badge/port%20of-substrate--bn-dea584?logo=rust&amp;logoColor=white" alt="port of: substrate-bn" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody has
> audited this code for security. It doesn't run in constant time, so never multiply a point by a secret number. The
> interface may change without notice.

> [!IMPORTANT]
> **There is no pairing and no second group.** `G2`, `Gt`, `pairing` and `Fq2` of the Rust crate are missing, so this
> library alone can't check a zero-knowledge proof. See [what is missing](#what-is-missing).
>
> **Not proved:** that adding points is associative, and that the curve has r points. The definition says how k P is
> computed, by doubling and adding along the binary digits of k, and the code gives that point. Laws such as (a + b) P =
> a P + b P rest on those two facts, which are well known. See [what is not proved](#what-is-not-proved).

BN254 is the curve of Ethereum's contracts for zero-knowledge proofs, where it is also called alt_bn128. Its first group
has points with two coordinates modulo a prime p, and such points are added and multiplied by numbers
([EIP-196](https://eips.ethereum.org/EIPS/eip-196)). This library does that with the names of the Rust crate: `G1` for
points, `Fr` for the numbers that multiply them, and `Fq` for coordinates. Each contract says which point comes out, by
the textbook rules, and each build proves it.

```rust
let two = Fr::one() + Fr::one();
let g = G1::one();
assert!(g + g == g * two);
assert!((g - g).is_zero());
assert!(g * (two - two) == G1::zero());

// (1, 2) is on the curve, and (1, 1) isn't.
assert!(AffineG1::new(Fq::one(), Fq::one() + Fq::one()).is_ok());
assert!(AffineG1::new(Fq::one(), Fq::one()).is_err());

// Bytes are read modulo r for a multiplier, and have to be below p for a coordinate.
assert!(Fr::from_slice(&[255; 32]).is_ok());
assert!(Fq::from_slice(&[255; 32]).is_err());
```

| Claim | Basis |
|:--|:--|
| Adding, negating, subtracting and multiplying points gives the point of [the definition](weierstrass/specs/Lib.antt) | **Proved**, for all points and numbers |
| `AffineG1::new` accepts exactly the points of the curve | **Proved** |
| `eip196::add` and `eip196::mul` accept exactly the inputs that EIP-196 allows, and give its 64 bytes | **Proved**, for all inputs, with multiples as defined here |
| `Fr` and `Fq` compute modulo r and p, and both are primes | **Proved** |
| (a + b) P = a P + b P, and r P is infinity | **Not proved.** It follows from well known facts |
| The results are those of the Rust crate | **Tested**, in 11,055 cases |
| How fast it is beside the Rust crate. See [below](#benchmarks) | **Measured**, on one machine |

**Related work.** The arithmetic here comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/bn254), which uses
it for Ethereum's contracts 0x06 and 0x07. That repository also has the second group and the pairing, but those are
tested there and not proved, so they aren't here. [k256-rattle](https://github.com/jiayaoqijia/k256-rattle) and
[p256-rattle](https://github.com/jiayaoqijia/p256-rattle) use the same packages for other curves.
[Rattle-Solana-Client](https://github.com/RattleSolana/Rattle-Solana-Client/tree/3527d4f10bc48b5024f413d5d74911910d9c6e9a)
has code for BN254 too. We saw no contracts there. No code comes from it.

## Features

- **Proved from the textbook rules**, in the words of SEC 1, for all points: also for infinity, for a point added to
  itself and for P - P.
- **Types that keep their promise.** An `AffineG1` is always on the curve if it comes from `new`, and an `Fr` or `Fq` is
  always below its prime.
- **Ethereum's two contracts**, from numbers to 64 bytes, in `eip196`.
- **The whole way down**: the arithmetic modulo both primes, inverses and the formulas for points are proved too, and so
  is that p and r are primes.
- **No `unsafe`** and no axiom.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/substrate-bn-rattle.git
cd substrate-bn-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/substrate-bn.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/substrate-bn.txt
```

The first build also checks the proofs of Rattle's standard library. On a machine with 32 cores that others were using
too, `bazel build //...` took 16 minutes for a fresh clone, and most of that was the standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "substrate_bn_rattle")
local_path_override(module_name = "substrate_bn_rattle", path = "../substrate-bn-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@substrate_bn_rattle//substrate_bn",
        "@substrate_bn_rattle//word",
    ],
)
```

The second package has `U256`, which `Fr::new` and `eip196` take. Rust code would name the crate `substrate_bn` as well.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is a part of the definition
that the contracts rest on, from [`weierstrass/specs/Lib.antt`](weierstrass/specs/Lib.antt). `plus`, `minus`, `times`
and `over` compute modulo p:

```
add _ infinity Q = Q
add _ (affine x y) infinity = affine x y
add C (affine x1 y1) (affine x2 y2) =
  cond (eqb x1 x2) (cond (eqb y1 y2) (double C (affine x1 y1)) infinity)
    (third C.p (over C.p (minus C.p y2 y1) (minus C.p x2 x1)) x1 y1 x2)

multiple _ zero _ _ = infinity
multiple C (suc digits) k P =
  let Q = double C (multiple C digits (k / 2) P) in cond (eqb (k % 2) 0) Q (add C Q P)
```

A contract refers to it. This is the product of a point and an `Fr`:

```
ghost gives = { λ a k result. result ≡ multiple specs.curve 256 k a };
```

```mermaid
flowchart LR
    src["<b>substrate_bn/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>substrate_bn/specs</b><br/>the curve and EIP-196"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>substrate_bn/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `+`, `-` and negation of `G1` | The point by the rules of SEC 1, for every two points |
| `G1 * Fr` | `multiple curve 256 k P`: doubling and adding along the binary digits of k |
| `==`, `is_zero` of `G1` | Whether two points are the same, and whether one is infinity, whatever their coordinates are inside |
| `AffineG1::new` | The point if it is on the curve, and `NotOnCurve` if it isn't |
| `AffineG1::from_jacobian` | The two coordinates, or `None` for infinity |
| `+`, `-`, `*`, negation, `inverse` of `Fr` and `Fq` | The number modulo r or p. Only 0 has no inverse |
| `Fr::new`, `Fq::from_u256` | The number if it is below r or p |
| `Fr::from_slice`, `Fr::new_mul_factor` | The number modulo r |
| `Fq::from_slice` | The number if there are 32 bytes and it is below p, and else which of the two is wrong |
| `eip196::add`, `eip196::mul` | The 64 bytes of the result, or `None` for a coordinate of p or more and for a point off the curve |

Nothing panics, and every call ends.

### What is not proved

- **That adding points is associative.** So k P is the point that doubling and adding gives, and that it is P + .. + P,
  k times, isn't proved. Neither is (a + b) P = a P + b P.
- **That the curve has r points.** `Fr` reduces a number modulo r, as the crate does. That k P and (k % r) P are the
  same point rests on it. `eip196::mul` doesn't reduce k, so its contract needs no such fact.
- **That sums stay on the curve** isn't part of the contracts of `+` and `*`.

These are known facts of the curve. The tests check them on many points, by comparing with the Rust crate.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you want.
  They are the part to review: the ones in [`substrate_bn/src`](substrate_bn/src), the [rules for
  points](weierstrass/specs/Lib.antt), and the [curve and EIP-196](substrate_bn/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that it
  has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

| Lines, without comments and blank ones | Code | Contracts and definitions | Proofs |
|:--|--:|--:|--:|
| `substrate_bn` | 657 | 137 | 157 |
| `weierstrass`, from evm-rattle with additions | 318 | 137 | 756 |
| `field` and `word`, from evm-rattle | 909 | 291 | 2,643 |

Most was proved already, in evm-rattle. New here are the types with the names of the crate, negation and equality of
points, and their proofs.

## Design

```mermaid
flowchart TB
    api["<b>G1</b>, <b>AffineG1</b>, <b>Fr</b>, <b>Fq</b>, <b>eip196</b><br/><code>substrate_bn</code>"]
    point["points and their multiples<br/><code>weierstrass</code>"]
    field["numbers modulo a prime<br/><code>field</code>"]
    word["numbers of 256 bits<br/><code>word</code>"]
    api --> point
    point --> field
    field --> word
    api --> word
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class api,point,field,word part
```

- **Points** are in Jacobian coordinates, so a sum needs no inverse. Comparing two of them needs two.
- **Coordinates** are in Montgomery's form while points are computed. An `Fr` or `Fq` holds the plain number.
- **Multiples** go through the 256 binary digits with one doubling for each, as the definition does. Windows or the
  curve's endomorphism would be faster, but proving them right needs the group law.
- **Inverses** are powers, by Fermat's little theorem. That p and r are primes is proved.
- **Every operation sets up its field again**, since a point doesn't carry it along. That costs time for single sums.

## API

| Part | Available |
|:--|:--|
| `G1` | `zero`, `one`, `is_zero`, `+`, `-`, negation, `* Fr`, `==`, `from` an `AffineG1`, `Clone`, `Copy` |
| `AffineG1` | `new`, `x`, `y`, `from_jacobian`, `==`, `Clone`, `Copy` |
| `Fr` | `zero`, `one`, `is_zero`, `new`, `new_mul_factor`, `from_slice`, `into_u256`, `to_big_endian`, `inverse`, `+`, `-`, `*`, negation, `==` |
| `Fq` | `zero`, `one`, `is_zero`, `from_u256`, `from_slice`, `into_u256`, `to_big_endian`, `modulus`, `inverse`, `+`, `-`, `*`, negation, `==` |
| Errors | `FieldError::{InvalidSliceLength, NotMember}`, `GroupError::NotOnCurve` |
| Not in the Rust crate | `eip196::add` and `eip196::mul`, from numbers to bytes as Ethereum's contracts give them |

### What is missing

- **The pairing**: `pairing`, `pairing_batch`, `miller_loop_batch` and `Gt`.
- **The second group**: `G2`, `AffineG2` and `Fq2`.
- `G1::new` from three coordinates, `x`, `y` and `z` of a `G1`, the setters and `normalize`.
- `G1::from_compressed`, `Fq::sqrt`, `pow`, `from_str`, `interpret`, `set_bit` and `random`.
- The trait `Group`. Its functions for `G1` are methods here.
- A `no_std` build.

### What differs from the Rust crate

- **`U256` is the one of the package `word`** in this repository, and not `arith::U256`.
- **A `G1` can't be built from coordinates that aren't on the curve.** The crate has `G1::new` and setters for that.
- **`Fr::to_big_endian`** writes the number itself here. In 0.6.0 of the crate it writes the number times 2^256 modulo
  r, which is how the crate stores it: for 1 the bytes start with 0e 0a 77 c1. `into_u256` gives the number in both, and
  so does `to_big_endian` of `Fq`.

Where both have another function, the results are the same in all cases of the test.

## Use it with an AI model

[`skills/substrate-bn-rattle`](skills/substrate-bn-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/substrate-bn-rattle
/plugin install substrate-bn-rattle@substrate-bn-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/substrate-bn-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a Pedersen commitment on BN254 with this library, and prove that it is a G + b H.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`substrate_bn/src`](substrate_bn/src) | The types and `eip196`, with their contracts |
| [`substrate_bn/specs`](substrate_bn/specs) | The curve, its two primes, and EIP-196 |
| [`substrate_bn/proofs`](substrate_bn/proofs) | The proofs |
| [`weierstrass`](weierstrass) | Points of curves y² = x³ + a x + b, and the rules for adding them |
| [`field`](field) | Numbers modulo an odd number, in Montgomery's form |
| [`word`](word) | Numbers of 256 bits |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 11,055 cases, and compares each with what the Rust crate 0.6.0 gave: the arithmetic of `Fr`
and `Fq`, what `from_slice` makes of bytes of any length, which coordinates are a point, and for two points P and Q and
a number k all of P + Q, P - Q, -P, k P and (P + Q) k - P. Among the points are infinity, a point twice, and a point
with its negative. For `eip196` the cases have coordinates of p and more, and points off the curve. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Nineteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `AffineG1::new` takes a point off the curve
- `from_jacobian` swaps the coordinates
- -P is P
- P - Q is P + Q
- a multiple of infinity is the generator
- two points with the same x are equal
- the generator is (2, 1)
- `Fr` reduces modulo p
- `Fr::new` takes r itself
- `Fq::from_u256` refuses the numbers from r to p
- -0 is r
- a - b wraps modulo 2^256 before it is reduced
- `Fr::from_slice` takes a longer slice
- EIP-196: a y of p or more is taken
- EIP-196: (0, 0) isn't infinity
- the constant b of the curve is 4
- the highest bit of a multiplier is left out
- the inverse of an `Fr` is computed modulo p
- a point and its negative add up to twice the point

For each, a contract stayed open or a proof failed over the wrong value. Four more were refused as well, but they aren't
listed: there the build stopped because a proof names a step that the bug had removed or renamed, and that alone says
nothing about a contract.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `substrate-bn` 0.6.0, compiled by rustc 1.97 with LTO. Rattle always
assumes an x86-64-v3 processor, and the last column lets rustc assume it too.

| Call | This library | Rust | Rust with AVX2 and BMI2 |
|:--|--:|--:|--:|
| `G1 + G1` | 826 ns | 712 ns | **625 ns** |
| `G1 * Fr` | **126 µs** | 184 µs | 168 µs |
| `AffineG1::from_jacobian` | 9.63 µs | 4.11 µs | **3.24 µs** |
| `G1 == G1` | 19.7 µs | 167 ns | **146 ns** |
| `Fr * Fr` | 127 ns | 47.4 ns | **42.1 ns** |
| `Fr::inverse` | 9.59 µs | 4.08 µs | **3.22 µs** |
| EIP-196 addition, on bytes | 12.2 µs | 5.35 µs | **4.46 µs** |
| EIP-196 product, on bytes | **143 µs** | 203 µs | 186 µs |

Multiplying a point takes about three quarters of the crate's time or less, and the crate is faster in the other rows.
The largest gap is `==` on two points, since this library first finds the coordinates of both, with an inverse for each.
The rows with EIP-196 go from bytes to bytes through the types `AffineG1` and `G1` in both libraries.

These are the best of many runs on a shared cloud machine (Intel Xeon at 2.2 GHz) where other work was running, so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I check a Groth16 or PLONK proof with it?

Not with it alone. The last step of both is a pairing, which is missing here.

### Can I use it for secret numbers?

No. A multiple adds a point for each digit that is 1, so its time depends on the number. The Rust crate makes no promise
about that either.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `substrate-bn` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None is
listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //substrate_bn:substrate_bn.dev` is faster than a build and lists
the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine before
it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/substrate-bn-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

substrate-bn-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7), commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author and under the same license. `word` and `field` are
unchanged but for one comment, `weierstrass` has `neg` and `is_infinity` added, and `eip196` is its `bn254`. The types
`G1`, `AffineG1`, `Fr` and `Fq` and their proofs are new.

The interface follows [`substrate-bn`](https://github.com/paritytech/bn), copyright 2016 Zcash Electric Coin Company, by
Sean Bowe and Parity Technologies, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part
in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
