# pubsat

[![CI](https://github.com/cygnus-io/pubsat/actions/workflows/ci.yml/badge.svg)](https://github.com/cygnus-io/pubsat/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-blue.svg)](https://www.rust-lang.org)

**Status: pre-implementation seed.** The crate is being extracted from
`zpm-rs/zpm`'s resolver; the public API is not stable yet. Track the
0.0.x line for breaking changes until 0.1.0.

`pubsat` is a SAT-based dependency resolver for semver-shaped
constraint problems — the kind that show up in npm, Cargo,
Composer, pip, and every other package ecosystem with caret /
tilde / hyphen / range syntax.

It is **backend-agnostic** (defaults to
[Varisat](https://crates.io/crates/varisat)) and **input-agnostic**
(consumers implement a `PackageRegistry` trait to describe how to
look up versions for a package name).

## Why

Most ecosystem-specific package managers ship a bespoke resolver
written from scratch. The interesting work — encoding semver
constraints as CNF, single-flighting the registry, picking
version-preference heuristics that survive UNSAT, keeping
iteration deterministic — is the same problem each time.

`pubsat` is that work, extracted, with the abstractions at the
boundary so a Rust-built JS package manager, a private artifact
registry, an offline-first build tool, or whatever else has a
"resolve these version constraints" sub-problem can drop it in.

## Quick example

```rust,no_run
// (Coming soon — the source extraction from zpm-rs/zpm is in
// progress. This README will get a real working snippet once
// the crate compiles.)
```

## Algorithm

`pubsat` encodes each `(package, version)` pair as a SAT variable,
adds clauses for dependency edges and version-set membership, and
asks a SAT solver for a model. Version-preference (newest-wins) is
expressed as a set of *assumptions* rather than hard clauses, so
on UNSAT the resolver falls back to a greedy add-one-at-a-time
pass that keeps a maximal compatible subset.

Hot paths the implementation cares about:

- Single-flighted registry cache — concurrent callers for the same
  package share one HTTP round-trip.
- Encoder primes its local version map from the cache before
  encoding, so it doesn't make one round-trip per
  `(package, version, dep_edge)` tuple.
- Deterministic iteration — `HashMap`s are sorted before use so
  variable allocation order is reproducible.

## Status of the extraction

The resolver source lived in
[`zpm-rs/zpm`](https://github.com/zpm-rs/zpm/tree/main/crates/resolver)
through April 2026 and is being split out here.

**Landed so far** (this commit):

- [x] **`version`** — node-semver-compatible range parser:
      caret, tilde, hyphen ranges, partial versions, `>=`/`<=`,
      x-ranges, unions, dist tags.
- [x] **`constraint`** — ecosystem-independent `Constraint`
      vocabulary (dependencies, conflicts, exclusions, implies,
      at-most/at-least-one, optional, conditional). JS-specific
      variants (`Workspace*`, `Hoisting*`) were dropped from the
      original zpm version; they belong in consumer crates.
- [x] **`sat`** — backend-agnostic SAT problem + solution types,
      with a Varisat backend behind the `varisat-solver` default
      feature.
- [x] **`error`** — `ResolutionError`, `SatError`,
      `EncodingResult` and friends.

Total at this checkpoint: 36 tests passing; fmt + clippy
(`-D warnings`) + cargo-doc (`RUSTDOCFLAGS=-Dwarnings`) all clean.

**Still in flight**:

- [ ] `encoding` — the SAT encoder. Couples to `registry` and
      `graph`; lands with those.
- [ ] `registry` — `PackageRegistry` trait + `CachedRegistry` +
      `MockRegistry`, with the boundary types decoupled from
      `zpm-registry-npm::PackageVersion`.
- [ ] `graph` — `DependencyGraph` parametrised over a
      caller-provided manifest trait (decoupled from
      `zpm-package`).
- [ ] `builder` — `DependencyGraphBuilder` with concurrent
      metadata fetches.
- [ ] `resolver` — top-level `DependencyResolver` orchestrator.
- [ ] First `examples/` showing end-to-end use with
      `MockRegistry`.
- [ ] Publish 0.0.1 to crates.io.

## Design + roadmap

[`docs/design/architecture.md`](docs/design/architecture.md) is
the living design doc:

- Why SAT (and not PubGrub)
- The trait-boundary plan for each remaining extraction
  (`registry`, `graph`, `builder`, `encoding`, `resolver`)
- Hot-path lessons learned in the original zpm codebase
  (cache-priming before encoding, greedy fallback for version
  preferences, sorted HashMap iteration for SAT determinism,
  `^0.x.y` edge cases)
- Comparison with `pubgrub-rs` and cargo's resolver

Read that before picking up a new extraction — the boundary
design is meaningful and the hot-path notes are the bugs that
bit in production.

## License

MIT — see [LICENSE](LICENSE).
