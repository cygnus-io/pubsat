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
//! Pre-implementation seed. The crate compiles as an empty
//! library; the resolver source is being extracted from
//! [`zpm-rs/zpm`](https://github.com/zpm-rs/zpm)'s
//! `crates/resolver/` and will land in subsequent commits.
//!
//! See [README.md](https://github.com/cygnus-io/pubsat#readme)
//! for the extraction checklist.

#![doc(html_root_url = "https://docs.rs/pubsat")]
#![cfg_attr(docsrs, feature(doc_cfg))]

// Public modules — to be populated by the extraction from
// zpm-rs/zpm. Order roughly mirrors the layering:
//
//   version → constraint → encoding → registry → graph
//                                            → builder → resolver
//
// Each module landing here will arrive with its own tests
// preserved from the original location.
//
// pub mod version;
// pub mod constraint;
// pub mod encoding;
// pub mod registry;
// pub mod graph;
// pub mod builder;
// pub mod resolver;
// pub mod sat;

#[cfg(test)]
mod tests {
    #[test]
    fn crate_compiles() {
        // Sanity check that the crate scaffold builds. Real tests
        // arrive with each module in the extraction.
    }
}
