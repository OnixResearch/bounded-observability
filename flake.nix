{
  description = "Bounded product-neutral observability admission and adapters";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/20535e48e12c86043b577b8518234ff5dbb26957";
    flake-utils.url = "github:numtide/flake-utils/11707dc2f618dd54ca8739b309ec4fc024de578b";
    rust-overlay = {
      url = "github:oxalica/rust-overlay/3c38e1e1ba9c8d7030f7b5a801398ea7d8a6fdc0";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane/b556d7bbae5ff86e378451511873dfd07e4504cd";
    octet = {
      url = "git+ssh://git@github.com/OnixResearch/octet.git?rev=07b96f6f75ea081d1fe1d7163372af37128b3a91";
      inputs.crane.follows = "crane";
    };
    nickel-1-17-0.url = "github:nickel-lang/nickel/1320a983e6c3d1e2fb53dd2464b084b4903b1426";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      rust-overlay,
      crane,
      octet,
      nickel-1-17-0,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };
        rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;
        nickel = nickel-1-17-0.packages.${system}.default;
        source = pkgs.lib.cleanSourceWith {
          src = self;
          filter = path: type: craneLib.filterCargoSources path type;
        };
        commonArgs = {
          pname = "bounded-observability";
          version = "0.1.0";
          src = source;
          strictDeps = true;
        };
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        octetConfig = (builtins.fromJSON (builtins.readFile ./config/octet-deny-all.json)).config;
        octetFlags = builtins.concatStringsSep " " (map (lint: "-D ${lint}") octetConfig.lints);
        octetRunner = pkgs.writeShellApplication {
          name = "octet-deny-all";
          runtimeInputs = [ octet.packages.${system}.cargo-octet ];
          text = ''
            export DYLINT_RUSTFLAGS=${pkgs.lib.escapeShellArg octetFlags}
            exec cargo-octet check "$@"
          '';
        };
        octetCheck =
          (octet.lib.mkConsumerCheck {
            inherit system;
            src = self;
            cargoLock = ./Cargo.lock;
          }).overrideAttrs
            (_old: {
              DYLINT_RUSTFLAGS = octetFlags;
            });
      in
      {
        packages = {
          default = craneLib.buildPackage (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoTestExtraArgs = "--workspace --all-targets --all-features";
            }
          );
          octet-deny-all = octetRunner;
        };

        checks = {
          cargo-test = craneLib.cargoTest (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoTestExtraArgs = "--workspace --all-targets --all-features";
            }
          );
          cargo-clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--workspace --all-targets --all-features -- -D warnings";
            }
          );
          cargo-format = craneLib.cargoFmt {
            pname = "bounded-observability-format";
            src = source;
          };
          core-no-std-wasm = craneLib.cargoBuild (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoExtraArgs = "-p bounded-observability-core --target wasm32-unknown-unknown";
            }
          );
          nickel-profile = pkgs.runCommand "bounded-observability-nickel-profile" {
            nativeBuildInputs = [ nickel pkgs.diffutils ];
          } ''
            test '${nickel-1-17-0.rev}' = '1320a983e6c3d1e2fb53dd2464b084b4903b1426'
            test "$(nickel --version)" = 'nickel-lang-cli nickel 1.17.0 (rev 1320a98)'
            cd ${self}
            nickel typecheck profiles/default.ncl
            nickel export --format json profiles/default.ncl > "$TMPDIR/profile.json"
            diff --unified profiles/generated/default.json "$TMPDIR/profile.json"
            nickel export --format json profiles/fixtures/valid/minimal.ncl > /dev/null
            for fixture in profiles/fixtures/invalid/*.ncl; do
              if nickel export --format json "$fixture" > /dev/null 2>&1; then
                echo "invalid observability profile passed: $fixture" >&2
                exit 1
              fi
            done
            touch "$out"
          '';
          octet-deny-all = octetCheck;
        };

        devShells.default = pkgs.mkShell {
          packages = [
            nickel
            octetRunner
            pkgs.nixfmt
            pkgs.pre-commit
            rustToolchain
          ];
        };

        formatter = pkgs.nixfmt;
      }
    );
}
