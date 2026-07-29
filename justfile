# Common developer commands for pubsat.
#
# Run `just` (no args) to see the full recipe list.
#
# These recipes used to say `cargo +stable` so that a passing local
# `just check` matched CI even if the contributor's default toolchain
# was nightly (whose rustfmt formats subtly differently). That pinning
# is now handled one level down by rust-toolchain.toml, which rustup
# honours over any global default — and it had to go, because the
# `+toolchain` syntax is a rustup proxy feature that does not exist in
# the flake's dev shell, where cargo comes from rust-overlay.

# Show this help.
default:
    @just --list

# Run every check CI runs, in CI order.
check: fmt-check clippy test doc

# Format the workspace with stable rustfmt (matches CI).
fmt:
    cargo fmt --all

# Verify formatting without writing changes (mirrors the CI step).
fmt-check:
    cargo fmt --all -- --check

# Lint with all warnings denied (mirrors the CI step).
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Run unit + property + doc tests.
test:
    cargo test --all-features

# Build docs with the same flags CI uses.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features

# Generate an HTML coverage report and open it (cargo-llvm-cov).
coverage:
    cargo llvm-cov --all-features --html --open

# Emit lcov report to lcov.info (what CI uploads to Codecov).
coverage-lcov:
    cargo llvm-cov --all-features --lcov --output-path lcov.info

# Run all criterion benchmarks (slow — for measurement, not routine).
bench:
    cargo bench --all-features

# Regenerate CHANGELOG.md from conventional commits (git-cliff).
changelog:
    git-cliff --output CHANGELOG.md

# Preview the next release's entry without writing to disk.
changelog-preview:
    git-cliff --unreleased

# Verify the crate is publish-ready (no upload).
publish-dry-run:
    cargo publish --dry-run
