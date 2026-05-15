# Changelog

All notable changes to `pubsat` will be documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/).
Breaking changes between 0.1.x minor versions will be called out
here with migration notes; the project commits to strict semver
from 1.0 onward.

## [Unreleased]

### Changed (breaking)

- **`petgraph` upgraded `0.6` → `0.8`.** No `pubsat` function
  signatures changed, but the `graph` module's public API exposes
  `petgraph` types directly — `DependencyGraph::add_node` /
  `get_node` / `node_data` / `dependencies` / `topological_sort` /
  etc. take and return `petgraph::graph::NodeIndex` /
  `EdgeIndex`, and `DependencyGraph::inner()` returns
  `&petgraph::Graph<DependencyNode, DependencyEdge>`. The
  `petgraph` version is therefore part of `pubsat`'s public
  contract. **Migration:** consumers that name those `petgraph`
  types or call `inner()` must bump their own `petgraph`
  dependency to `0.8` so the index/`Graph` types unify. Consumers
  using only the `pubsat`-native methods (no bare `petgraph`
  types in their code) need no source changes.

### Changed

- `criterion` dev-dependency upgraded `0.5` → `0.8`; the
  deprecated `criterion::black_box` was replaced with
  `std::hint::black_box` in `benches/version_parser.rs`.
  Benchmarks only — no effect on the published crate or its
  consumers.

### Notes

- `criterion` 0.8.2 declares `rust-version = 1.86`. It is a
  dev-dependency, so `pubsat`'s consumer MSRV is unchanged
  (`petgraph` 0.8.3 remains 1.85-compatible), but contributors
  building the test/benchmark suite now need Rust ≥ 1.86. The
  crate's own `rust-version` is left at `1.85` since that is the
  floor for downstream library users.

## [0.1.0] — 2026-05-11

First publishable release. Includes the full
`graph → encoder → SAT problem → solver → resolution` pipeline,
not just the foundational primitives.

### Added

- `version` — node-semver-compatible range parser with `VersionSet`
  (caret, tilde, hyphen, partial versions, x-ranges, unions, dist
  tags) and set operations (intersection, union, satisfaction).
- `constraint` — ecosystem-independent `Constraint` enum with
  nine variants covering dependencies, conflicts, cardinality
  bounds, pinning, exclusions, implications, optional deps, and
  conditional deps.
- `registry` — `PackageRegistry` trait with a pubsat-owned
  `VersionMetadata` boundary type (registries lower their native
  range syntax to `VersionSet` at the trait edge),
  `CachedRegistry` wrapper with `OnceCell`-based single-flighting
  across all three reads, and `MockRegistry` for tests and
  examples.
- `graph` — `DependencyGraph` (petgraph-backed) with
  `DependencyNode`, `DependencyEdge`, `DependencyType`
  (Runtime / Development / Peer / Optional), cycle detection,
  topological sort, depth analysis, and DOT export.
- `encoding` — `ConstraintEncoder` that lowers `Constraint`s into
  CNF clauses. Uses pairwise at-most-one encoding for `n ≤ 4` and
  the O(n) sequential/ladder encoding for larger cardinalities.
  Supports priming a local version cache before encoding so the
  encoding phase stays in-process.
- `builder` — `DependencyGraphBuilder` that walks a registry to
  construct a graph from a root `VersionMetadata`. Per-parent
  dep fetches fan out concurrently via
  `futures::stream::StreamExt::buffer_unordered` with a
  configurable in-flight cap.
- `resolver` — `DependencyResolver` orchestrating the full
  pipeline. Greedy newest-version preferences via SAT assumptions
  with per-package fallback on UNSAT (a maximal compatible
  subset, not all-or-nothing). Excludes root packages from the
  output (they're constraint providers, not installables).
- `sat` — backend-agnostic `SatProblem` / `Clause` / `Literal` /
  `SatModel` / `SatSolution` types and the `SatSolver` trait.
- `sat::VarisatSolver` — production SAT backend behind the
  default `varisat-solver` feature, with both one-shot solving
  and incremental solving (`add_clauses` followed by
  `solve_under_assumptions`).
- `sat::BasicSolver` — pure-Rust DPLL solver included for testing
  and as a fallback when no native backend feature is enabled.
- `error` — `ResolutionError`, `SatError`, `EncodingError` types
  with `ConflictDetail` / `ConflictReason` structures ready for
  caller-side conflict reporting.
- `cadical-solver` feature placeholder for a future second SAT
  backend.
- End-to-end `examples/resolve_mock.rs` demonstrating the full
  pipeline against `MockRegistry`.
- 94 unit tests (77 example-based + 17 property-based via
  [`proptest`](https://crates.io/crates/proptest), covering
  `VersionSet` algebra, the encoder's CNF semantics, and resolver
  output invariants) plus 3 doctests. CI runs `cargo test`,
  `cargo clippy -D warnings`, and `cargo doc` with
  `RUSTDOCFLAGS=-Dwarnings`.

### Fixed (vs. the unpublished 0.0.1 scaffold)

- `sat::VarisatSolver::add_clauses` previously accepted clauses
  and silently dropped them; it now persists them for use by a
  subsequent `solve_under_assumptions` call.
- `sat::VarisatSolver::solve_under_assumptions` previously
  ignored its `assumptions` argument and returned a hardcoded
  alternating-bit model; it now builds a proper SAT problem from
  the accumulated clauses plus the given assumptions and solves
  it via Varisat.
