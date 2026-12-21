# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Points are added, negated, subtracted and multiplied by the rules of the definition.** That holds for all points and
numbers. The contracts are in [`substrate_bn/src/groups.rt`](substrate_bn/src/groups.rt), and the rules in
[`weierstrass/specs/Lib.antt`](weierstrass/specs/Lib.antt). They are those of SEC 1, section 2.2.1.

**`Fr` and `Fq` compute modulo r and p**, and both numbers are primes. Only 0 has no inverse.

**`eip196::add` and `eip196::mul` give the bytes of EIP-196**, or nothing if a coordinate is p or more or if there is no
such point on the curve.

**`AffineG1::new` accepts exactly the points of the curve.**

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` here. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is there a pairing? | No, and no second group. evm-rattle has both, tested and not proved |
| Is adding points associative, and is k P the sum of k times P? | It is well known, and not proved. The definition says how k P is computed: by doubling and adding along 256 binary digits |
| Is (a + b) P = a P + b P? | The same |
| Has the curve r points, and is k P = (k % r) P? | The same. `Fr` reduces its number modulo r as the crate does, so `G1 * Fr` speaks of the reduced number. `eip196::mul` takes all 256 bits |
| Is the sum of two points of the curve on the curve? | The same. The contracts of `+` and `*` don't say it |
| Is the time independent of the data? | No. Never multiply by a secret number |
| Does it behave as the Rust crate does? | 11,055 cases give the same results, but for [`Fr::to_big_endian`](README.md#what-differs-from-the-rust-crate). The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** `substrate_bn/specs/Lib.antt` has the curve and EIP-196, and `weierstrass/specs/Lib.antt` and
  `field/specs/Lib.antt` have the rules for points and for numbers modulo p. In each, `Lemmas` can be skipped.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new, and no person has read its kernel line by line.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **Constants.** The compiler works out those that call a function, such as p and r. Proofs see only the value that
  comes out, and compare it with the definition's.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only if
every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There should be
none.
