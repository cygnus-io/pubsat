# pubsat architecture

**Status:** Living document — 2026-05-11
**Owner:** julian.bravard@gmail.com
**Targets:** 0.0.x extraction → 0.1.0 stable public API

This document captures the architectural decisions behind
`pubsat`, the trait-boundary plan for the remaining extractions
from `zpm-rs/zpm`, and the hot-path lessons learned in the
original codebase. Future contributors (including
future-Julian) should be able to pick the work up cold by
reading this plus the README's "Status of the extraction"
checklist.

## What pubsat is

`pubsat` is a **SAT-based dependency resolver** for
semver-shaped constraint problems, written as a generic library
that doesn't know about npm, Cargo, or any specific ecosystem.
Callers describe their world to it through trait
implementations (`PackageRegistry`, `Manifest`) and feed it a
`DependencyGraph`; pubsat returns a `Resolution` or a structured
conflict report.

The same engine should serve:

- A JS package manager (the original zpm use case)
- A capability-bound package registry (Cygnus)
- Private artifact registries (corporate)
- Build-tool internal resolvers
- Anywhere semver constraints meet a "pick the right versions"
  problem

## Why SAT (and not PubGrub)

Cargo and uv use [PubGrub][pubgrub], a conflict-driven
backtracking algorithm specifically designed for version
resolution. `pubsat` uses a general-purpose SAT solver
(Varisat by default) over a CNF encoding instead. The trade-off:

[pubgrub]: https://github.com/pubgrub-rs/pubgrub

**Why SAT:**

- **Soft preferences are clean.** Version-preference (newest
  wins) is expressed as a set of *assumptions* on the solver,
  not as part of the algorithm's branching strategy. On UNSAT
  with all preferences, we drop preferences one at a time in
  deterministic order and let the solver re-check. PubGrub
  bakes its preference order into the search; ours is
  swappable.
- **Adding ecosystem-specific constraints is mechanical.**
  Workspace protocols, hoisting preferences, security
  exclusions, conditional deps — anything that lowers to CNF
  plugs in as another `Constraint` variant. PubGrub requires
  reshaping the term language for each new constraint kind.
- **Conflict reporting is dataflow, not search-history.** A
  CNF UNSAT core gives us a minimal clause set; we walk it
  back to the original `Constraint`s and produce a structured
  conflict report that doesn't depend on which order the
  solver tried things.

**Trade-offs we accept:**

- SAT is asymptotically worse than PubGrub on pathological
  inputs (NP-complete in the worst case). In practice, real
  npm dep graphs solve in 200–500 ms on a modern machine —
  validated against `express` (68 transitive deps), `lodash`,
  `chalk` in the zpm-rs work.
- CNF encodings are less human-readable than PubGrub's
  incompatibility terms when something does go wrong; the
  conflict-report layer is what compensates.

## Layering

```
                ┌────────────────────────────────┐
                │  caller (zpm-rs, Cygnus, etc.) │
                └──────────────┬─────────────────┘
                               │
                  implements:  ▼
              PackageRegistry, Manifest, ...
                               │
            ┌──────────────────┴──────────────────┐
            │             pubsat                  │
            │                                     │
            │   resolver       (orchestrator)     │
            │      ▲                              │
            │   builder        (graph builder,    │
            │      ▲            concurrent meta)  │
            │   graph          (dep graph)        │
            │      ▲                              │
            │   encoding       (Constraint→CNF)   │
            │      ▲                              │
            │   constraint     (vocabulary)       │
            │      ▲                              │
            │   sat            (solver abstraction)│
            │      ▲                              │
            │   version        (semver ranges)    │
            │   error          (cross-cutting)    │
            └─────────────────────────────────────┘
```

Each layer can be used standalone (e.g. consume just `version`
to parse npm-flavour range strings), or composed up through
`resolver` for the full pipeline.

## What's landed (as of this writing)

- **`version`** — node-semver-compatible range parser. Caret,
  tilde, hyphen ranges, partial versions, `>=`/`<=`/`>`/`<`
  with optional whitespace, x-ranges, unions, dist tags.
  Battle-tested in zpm against real npm constraints like
  `>= 2.1.2 < 3.0.0` that fail strict node-semver grammar.
- **`constraint`** — ecosystem-independent vocabulary. Nine
  variants: `Dependency`, `Conflict`, `AtMostOne`,
  `AtLeastOne`, `Exactly`, `Exclude`, `Implies`,
  `OptionalDependency`, `ConditionalDependency`. The original
  zpm version had 11 more variants for npm-style workspaces
  and hoisting — those were dropped here because they're
  caller-domain concerns, not SAT primitives.
- **`sat`** — backend-agnostic SAT problem types
  (`SatProblem`, `Clause`, `Literal`, `SatModel`,
  `SatSolution`, `SolverConfig`) and the `SatSolver` trait.
  A `VarisatSolver` impl ships behind the default
  `varisat-solver` feature. A `cadical-solver` placeholder
  feature is declared so adding a second backend later is a
  one-line table change.
- **`error`** — `ResolutionError`, `SatError`,
  `EncodingError`, and their `Result` aliases.

## What's left, and what to do at each boundary

The remaining extractions all involve decoupling from
zpm-specific types. The plan, in dependency order:

### `registry` — decouple `PackageVersion` leak

The current `PackageRegistry` trait in zpm has:

```rust
async fn get_version_metadata(
    &self,
    package_name: &str,
    version: &str,
) -> ResolutionResult<zpm_registry_npm::PackageVersion>;
```

That return type is an npm-shaped struct from
`zpm-registry-npm` — wrong shape for pubsat's public API.

**Boundary plan:**

Option A — pubsat-owned `VersionMetadata` (preferred):

```rust
pub struct VersionMetadata {
    pub name: String,
    pub version: Version,
    pub dependencies: BTreeMap<String, String>,
    pub peer_dependencies: BTreeMap<String, String>,
    pub optional_dependencies: BTreeMap<String, String>,
    pub conditional_dependencies: Vec<ConditionalDep>,
}

pub trait PackageRegistry: Send + Sync {
    async fn get_package_versions(
        &self,
        name: &str,
    ) -> ResolutionResult<Vec<Version>>;

    async fn get_version_metadata(
        &self,
        name: &str,
        version: &Version,
    ) -> ResolutionResult<VersionMetadata>;

    async fn package_exists(&self, name: &str)
        -> ResolutionResult<bool>;
}
```

Callers convert their npm/Cargo/whatever-shaped data to
`VersionMetadata` in their registry impl. The trait stays
focused on what pubsat needs.

Option B — associated types:

```rust
pub trait PackageRegistry {
    type VersionData;
    type DependencyIter<'a>: Iterator<Item = (&'a str, &'a VersionSet)>;
    fn dependencies_of(&self, v: &Self::VersionData) -> Self::DependencyIter<'_>;
    // ...
}
```

More flexible but more rope. Start with A; promote to B
later if multiple consumer crates have legitimate need to
keep their native shape.

**Also transfers cleanly when this lands:** `CachedRegistry`
(the single-flight-via-`OnceCell` wrapper) and `MockRegistry`
(for tests + examples). Both are generic over the trait
already.

### `graph` — caller-provided manifest trait

`DependencyGraph` currently stores
`Option<zpm_package::PackageManifest>` per node. The manifest
is the source of "what does this version depend on" before the
graph builder has fetched registry data.

**Boundary plan:**

```rust
pub trait Manifest: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> Option<&Version>;
    fn runtime_dependencies(&self)
        -> impl Iterator<Item = (&str, &str)>;
    fn dev_dependencies(&self)
        -> impl Iterator<Item = (&str, &str)>;
    fn peer_dependencies(&self)
        -> impl Iterator<Item = (&str, &str)>;
    fn optional_dependencies(&self)
        -> impl Iterator<Item = (&str, &str)>;
    fn is_workspace_root(&self) -> bool { false }
}

pub struct DependencyNode<M: Manifest> {
    pub name: String,
    pub version: Option<Version>,
    pub manifest: Option<M>,
    // …
}
```

Callers implement `Manifest` for their own type (zpm's
`PackageManifest`, Cargo's `Manifest`, whatever).
`DependencyGraph` and downstream types become generic over `M`.

**Care to take:** the graph builder currently visits manifests
during recursion. Generic-over-`M` ripples through `builder`,
`resolver`, and the SAT encoder's bridge to graph nodes. Worth
considering whether to type-erase via `dyn Manifest` at the
graph boundary to keep the downstream API surface
non-generic — at the cost of a few `Box<dyn Manifest>`
allocations per node.

### `encoding` + `hoisting_encoding` — comes with `registry` + `graph`

The encoder's interface is `ConstraintEncoder<R: PackageRegistry>`.
It pulls from a `version_cache` primed before encoding starts (one
of the hot paths — see below). Lands cleanly once `registry` is
in.

`hoisting_encoding` is npm-specific: the variants it encodes
(`HoistingPreference`, `HoistingLevel`, `HoistingConsistency`,
`HoistingOptimization`) were stripped from `constraint` in this
extraction. The file becomes either (a) part of a `pubsat-npm`
companion crate, or (b) consumer-defined extension. Decide when
we get there; for now it's deferred.

### `builder` — concurrent metadata fetching

`DependencyGraphBuilder` walks the manifest tree, BFS-style
across siblings with `buffer_unordered(METADATA_FETCH_CONCURRENCY)`.
This is the depth-first sequentialisation problem noted in
zpm's history — see also the "BFS / speculative metadata fetch"
backlog entry in zpm's `repo_cleanup_backlog.md`. Worth
revisiting the walk strategy as we transfer.

### `resolver` — top-level orchestrator

`DependencyResolver::resolve(graph) -> Result<Resolution>`.
Sets up `ResolutionContext`, calls the encoder, asks the SAT
solver, extracts the resolution from the model, applies
version preferences via assumptions with greedy fallback on
UNSAT. The "version-preference assumptions + greedy fallback"
pattern is one of the hot paths.

Doesn't need new abstraction work — just transfers once the
deps above are in.

## Hot paths (lessons learned from zpm)

These are the bugs that bit in production during the zpm work;
preserve the patterns when transferring.

### Encoder must prime its version cache before encoding

`ConstraintEncoder.local_versions` is primed from the
resolver's `version_cache` *before* the encoder runs. If you
skip this and let `get_versions_for_set` fall back to the
registry per `(package, version, dep_edge)` tuple, you get
~7000 redundant HTTP fetches on a 68-package express graph
and a 281-second wall-clock encoding phase. The encoder must
filter the local map; only fall back to the registry when
the package isn't cached.

### `CachedRegistry` must intercept all three reads

`CachedRegistry` wraps an inner `PackageRegistry`. It must
intercept `get_package_metadata`, `get_package_versions`,
*and* `get_version_metadata`. The latter two route through
the metadata cache to derive their answers locally — if any
of them bypass the cache, the network-fetch count
double-counts.

### Greedy fallback for version preferences

When using assumptions to pin "newest version" preferences,
try all-at-once first (the fast path). On UNSAT, drop
preferences one at a time in *deterministic order*, keeping
each only if SAT remains. All-or-nothing fallback was the
original bug — it dropped every preference on a single
conflict, leading to non-newest selections.

### HashMap iteration order must be sorted before SAT encoding

Varisat's branching is deterministic given a deterministic
variable-allocation order. Iterating `HashMap`s directly
makes the resolution output flap between runs. Sort keys
before iteration in the encoder.

### `^0.x.y` semantics differ by component

Node-semver:
- `^0.2.3` ⇒ `>=0.2.3 <0.3.0` (caret with major=0, minor≥1)
- `^0.0.3` ⇒ exact `0.0.3` (caret with major=0, minor=0)

The check in `VersionSet::Caret::satisfies` handles all
three regimes (major>0, minor>0, patch). Easy to break if
naïvely refactored.

## Comparison with prior art

| Property                         | pubsat        | pubgrub-rs    | cargo's resolver |
|----------------------------------|---------------|---------------|------------------|
| Algorithm                        | SAT (Varisat) | PubGrub       | Backtracking     |
| Backend-swappable                | yes           | no            | no               |
| Ecosystem-agnostic               | yes (goal)    | yes           | Cargo-specific   |
| Soft preferences                 | assumptions   | search order  | search order     |
| Workspace-aware                  | caller        | caller        | built-in         |
| Public release on crates.io      | planned       | yes           | (in cargo)       |

## Roadmap

| Milestone                             | Status      |
|---------------------------------------|-------------|
| Crate scaffold                        | ✅ done      |
| `version` + `constraint` + `sat` + `error` | ✅ done |
| `registry` + boundary types           | ⏳ next      |
| `graph` + `Manifest` trait            | ⏳           |
| `encoding` + `hoisting_encoding`      | ⏳           |
| `builder`                             | ⏳           |
| `resolver`                            | ⏳           |
| `examples/` end-to-end with `MockRegistry` | ⏳     |
| First 0.0.1 publish to crates.io      | ⏳           |
| Public API stability + 0.1.0          | ⏳           |

When `0.0.1` ships, it's the inflection point: from that
moment pubsat is a thing other projects can depend on, and
the public-API surface needs explicit versioning discipline
(breaking changes go in 0.0.x bumps until 0.1.0 then strict
semver).

## See also

- [README.md](../../README.md) — landing page + status checklist
- [Original resolver source in zpm-rs/zpm](https://github.com/zpm-rs/zpm/tree/main/crates/resolver)
- [pubgrub-rs](https://github.com/pubgrub-rs/pubgrub) — alternative algorithm
- [Varisat](https://crates.io/crates/varisat) — current default SAT backend
