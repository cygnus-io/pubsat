{
  description = "pubsat — building blocks for SAT-based dependency resolvers";

  # ─────────────────────────────────────────────────────────────────────────
  # Scoped dev flake (cf. munsell / simulacra): one `direnv allow` gives the
  # exact Rust toolchain plus every tool the justfile and CI invoke, frozen by
  # flake.lock. Pure library crate — no wasm, no services — so there is no
  # trunk / stylance / process-compose layer here.
  #
  # The package list is derived from what actually gets run, not from taste:
  # cargo-llvm-cov backs `just coverage` and the CI coverage job, git-cliff
  # backs `just changelog`, and `just` itself is here so the recipes work
  # inside the shell without a global install.
  #
  # rust-toolchain.toml is the single source of truth for channel + components
  # and includes llvm-tools-preview, which cargo-llvm-cov requires — CI
  # requests that same component explicitly in its coverage job.
  # ─────────────────────────────────────────────────────────────────────────

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "aarch64-darwin" "x86_64-darwin" "aarch64-linux" "x86_64-linux" ];

      perSystem = { system, pkgs, lib, ... }:
        let
          rustToolchain =
            pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        in
        {
          # rust-overlay's packages need to be on `pkgs`.
          _module.args.pkgs = import inputs.nixpkgs {
            inherit system;
            overlays = [ inputs.rust-overlay.overlays.default ];
          };

          devShells.default = pkgs.mkShell {
            packages = [
              rustToolchain

              # Task runner — recipes in ./justfile (cf. munsell / cygnus).
              pkgs.just

              # `just coverage` / `just coverage-lcov`, and the CI coverage
              # job. Needs the llvm-tools-preview component, which
              # rust-toolchain.toml supplies.
              pkgs.cargo-llvm-cov

              # `just changelog` / `just changelog-preview`; config in cliff.toml.
              pkgs.git-cliff

              # ── Pre-publish gates ──────────────────────────────────────
              # Supersedes the `cargo audit` CI job: same RustSec database,
              # plus license policy and duplicate-version `bans` from one
              # deny.toml. CI still installs its own cargo-audit — migrating
              # that job to `cargo deny check advisories` is a separate change.
              pkgs.cargo-deny

              # Published crate with a feature-gated public API
              # (varisat-solver / cadical-solver) and docs.rs building
              # all-features — the case where a breaking change is easiest to
              # ship by accident. Compares rustdoc JSON against the last
              # release; nothing in CI currently checks this.
              pkgs.cargo-semver-checks
            ] ++ lib.optionals pkgs.stdenv.isDarwin [ pkgs.libiconv ];

            shellHook = ''
              echo "pubsat dev shell — run \`just\` for the recipe list"
            '';
          };
        };
    };
}
