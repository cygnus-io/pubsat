# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What this is

`pubsat` is a backend-agnostic, ecosystem-agnostic SAT-based dependency
resolver for semver-shaped constraint problems (npm/Cargo/Composer/pip-style
caret/tilde/hyphen ranges). It is a library crate — no binary. Edition 2024,
MSRV 1.85.

The deep design rationale (why SAT not PubGrub, prior-art comparison, scope
boundary) lives in `docs/design/architecture.md`, and the public-API tour in
`README.md`. Read those before large changes; this file is the operational
layer and the list of invariants that are easy to break.

## Commands

Use the `justfile` — `just check` runs every CI gate in CI order. Key recipes:

- `just check` — fmt-check + clippy + test + doc (run this before declaring work done)
- `just fmt` / `just fmt-check` — format / verify formatting
- `just clippy` — `cargo clippy --all-targets --all-features -- -D warnings`
- `just test` — `cargo test --all-features` (unit + proptest + doctests)
- `just doc` — `RUSTDOCFLAGS=-D warnings cargo doc --no-deps --all-features`
- `just coverage` — HTML llvm-cov report; `just coverage-lcov` emits the `lcov.info` CI uploads
- `just bench` — all criterion benches (slow; for measurement only)

**Toolchain pinning matters.** `just fmt`/`fmt-check`/`check` invoke
`cargo +stable fmt`. The default contributor toolchain here may be nightly,
and nightly rustfmt produces subtly different output than CI's stable
rustfmt. Always format via the `just` recipe (or `cargo +stable fmt`),
never bare `cargo fmt`, or CI's fmt gate will fail on output that looked
clean locally.

### Running a single test

Tests are inline `#[cfg(test)] mod tests` blocks at the bottom of each
`src/*.rs` module (and `src/sat/varisat_solver.rs`). Many are
`#[tokio::test]`. Run one by name:

```
cargo test --all-features resolver::tests::resolves_chalk   # substring filter
cargo test --all-features --doc                             # doctests only
cargo test --all-features -- --nocheck-ignored --exact path::to::test
```

`--all-features` matters: the SAT backend (`VarisatSolver`) is behind the
`varisat-solver` feature, so resolver/sat tests are gated on it.

## Architecture (the pipeline)

The crate is a strict layering — each module is usable standalone, the full
pipeline runs top to bottom:

```
resolver   orchestrates: graph → encoder → SAT problem → solver → Resolution
builder    walks a PackageRegistry concurrently into a DependencyGraph
graph      petgraph-backed DependencyGraph (cycles, toposort, DOT)
encoding   ConstraintEncoder: Constraint → CNF clauses
constraint ecosystem-independent Constraint vocabulary (9 variants)
registry   PackageRegistry trait + CachedRegistry + MockRegistry
sat        backend-agnostic SatProblem/SatSolver; VarisatSolver impl
version    node-semver-compatible range parser + VersionSet algebra
error      cross-cutting ResolutionError/SatError/ConflictDetail
```

Callers implement `PackageRegistry`, hand `DependencyResolver` a root
`VersionMetadata`, and get a `Resolution` of `(name, version)` pairs or a
structured conflict report. Ecosystem-specific concepts (npm `workspace:`,
hoisting, lockfile I/O, install/fetch) are deliberately out of scope and
lower into the generic `Constraint` vocabulary in caller code.

Version preference ("newest wins") is expressed as **SAT assumptions**, not
branching strategy; on UNSAT the resolver drops assumptions one at a time
in deterministic order (greedy fallback).

## Invariants that are easy to break

These are the bugs the architecture doc calls out from the prior-art
resolver this crate grew out of. Preserve them when touching the relevant
module:

1. **Prime the encoder's version cache before encoding.** The resolver
   calls `set_local_versions` to populate `ConstraintEncoder`'s
   `local_versions` map from its own cache before `encode_constraint`. Skip
   this and the encoder falls back to `registry.get_satisfying_versions`
   per `(package, version, dep_edge)` tuple — ~7000 redundant fetches on an
   `express`-sized graph.

2. **`CachedRegistry` must intercept all three reads.** The single-flight
   cache is correct only because `get_package_versions`,
   `get_satisfying_versions`, and `get_version_metadata` all route through
   the wrapper. Overriding one without the others silently bypasses the
   cache. Trait default impls route through the primary read to protect
   this — don't break that routing.

3. **Sort before SAT variable allocation.** Varisat's branching is
   order-sensitive; iterating `HashMap`s directly makes resolutions flap
   between runs. The encoder and resolver sort package names before
   iteration. Any new iteration feeding variable allocation must be sorted.

4. **Greedy (not all-or-nothing) preference fallback.** On UNSAT with all
   newest-version assumptions, drop them one at a time in deterministic
   order, keeping each that stays SAT. Do not drop all preferences on the
   first conflict.

5. **`^0.x.y` caret has three regimes.** `^1.2.3` ⇒ `>=1.2.3 <2.0.0`;
   `^0.2.3` ⇒ `>=0.2.3 <0.3.0`; `^0.0.3` ⇒ exact `0.0.3`. `VersionSet`
   caret satisfaction handles all three — easy to flatten in a naïve
   refactor.

6. **At-most-one encoding is cardinality-sensitive.** Pairwise for small
   n, sequential/ladder (O(n) clauses + aux vars) for larger. Don't
   replace with naïve pairwise — a 20-candidate package would emit 190
   binary clauses.

## Features

- `varisat-solver` (default) — pure-Rust Varisat CDCL backend
- `cadical-solver` — placeholder only; no Rust CaDiCaL binding exposes the
  needed surface yet. The feature flag + trait abstraction exist so adding
  it later is a small feature-table change.

## Conventions

Commits follow Conventional Commits (`feat:`, `fix:`, `chore:`, `test:`,
`style:`, …) — `CHANGELOG.md` is generated from them by git-cliff
(`just changelog`; `just changelog-preview` for the unreleased section). Use
conventional-commit subjects so the changelog stays accurate.

This is a pre-1.0 crate (currently `0.2.0-dev`); the CNF/literal/clause
shapes are the most stable surface, the `PackageRegistry` trait and
`Constraint` vocabulary the most likely to grow. Call out breaking changes
between minor versions in `CHANGELOG.md` with migration notes.
