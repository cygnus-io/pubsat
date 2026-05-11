//! # pubsat — SAT-based dependency resolution
//!
//! `pubsat` is a backend-agnostic, input-agnostic SAT-based
//! resolver for semver-shaped dependency-constraint problems.
//! It does *not* know about npm, Cargo, or any specific
//! ecosystem — consumers describe the world to it through a
//! `PackageRegistry` trait and feed it a `DependencyGraph`;
//! `pubsat` returns a `Resolution` of `(name, version)` pairs
//! satisfying the constraints, or a structured conflict report.
//!
//! ## Status
//!
//! Pre-implementation seed. This commit lands the
//! ecosystem-independent half of the resolver: the version-range
//! parser, the constraint types, the SAT encoder + Varisat
//! backend, and the hoisting-preference encoding. The
//! ecosystem-coupled half (`registry`, `graph`, `builder`,
//! `resolver`) is being extracted next, with proper abstractions
//! at the boundary so npm-specific types stop leaking through
//! the public API.
//!
//! See [README.md](https://github.com/cygnus-io/pubsat#readme)
//! for the extraction checklist.

#![doc(html_root_url = "https://docs.rs/pubsat")]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod constraint;
pub mod error;
pub mod sat;
pub mod version;

// `encoding` + `hoisting_encoding` couple to `registry` / `graph`
// / `workspace` which haven't been extracted yet; they land in
// the next extraction commit once the boundary types are in.
//
// pub mod encoding;
// mod hoisting_encoding;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_compiles() {
        // Real tests live in each module.
    }
}
