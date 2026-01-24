# flake.nix
{
  nixConfig = {
    extra-substituters = [
      "https://cache.nixos.org"
      "https://nix-community.cachix.org"
      "https://zmre.cachix.org"
    ];
    extra-trusted-public-keys = [
      "cache.nixos.org-1:6NCHdD59X431o0gWypbMrAURkbJ16ZPMQFGspcDShjY="
      "nix-community.cachix.org-1:mB9FSh9qf2dCimDSUo8Zy7bkq5CX+/rkCWyvRCYg3Fs="
      "zmre.cachix.org-1:WIE1U2a16UyaUVr+Wind0JM6pEXBe43PQezdPKoDWLE="
    ];
  };
  description = "mdenhance markdown metadata enhancer";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-25.11-darwin";
    rust-overlay.url = "github:oxalica/rust-overlay";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
    crane,
    flake-utils,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      overlays = [(import rust-overlay)];
      pkgs = import nixpkgs {
        inherit system overlays;
        config.allowUnfree = true;
      };

      # Get rust toolchain from rust-toolchain.toml
      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

      # Create crane lib with our toolchain
      craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

      # Read version from Cargo.toml - single source of truth
      cargoToml = fromTOML (builtins.readFile ./Cargo.toml);
      version = cargoToml.package.version;

      # Common arguments shared between builds
      commonArgs = {
        src = ./.;
        strictDeps = true;
        pname = "mdenhance";
        inherit version;
      };

      # Build dependencies only (cached separately from source changes)
      cargoArtifacts = craneLib.buildDepsOnly (commonArgs
        // {
          # Dummy source for dependency-only build
          src = craneLib.cleanCargoSource ./.;
        });
    in rec {
      # Core CLI binary (all platforms) - no app bundle, no QuickLook
      packages.mdenhance = craneLib.buildPackage (commonArgs
        // {
          cargoExtraArgs = "--locked --all-features";
          doCheck = false; # Tests run separately via packages.tests
          inherit cargoArtifacts;
          meta = with pkgs.lib; {
            description = "mdenhance markdown metadata enhancer tui";
            homepage = "https://github.com/zmre/mdenhance";
            license = licenses.mit;
            mainProgram = "mdenhance";
            platforms = platforms.unix;
          };
        });

      # Clippy check - runs lints without full build
      packages.clippy = craneLib.cargoClippy (commonArgs
        // {
          inherit cargoArtifacts;
          cargoClippyExtraArgs = "--all-targets -- -D warnings";
        });

      # Test - runs all tests with all features enabled
      packages.tests = craneLib.cargoTest (commonArgs
        // {
          inherit cargoArtifacts;
          cargoTestExtraArgs = "--all-features";
        });

      # Format check
      packages.fmt = craneLib.cargoFmt (commonArgs
        // {
          inherit cargoArtifacts;
        });

      packages.default = packages.mdenhance;

      # Checks run by `nix flake check`
      checks = {
        inherit (packages) mdenhance clippy fmt tests;
      };

      # Apps
      apps.mdenhance = flake-utils.lib.mkApp {drv = packages.mdenhance;};
      apps.default = apps.mdenhance;

      # Development shell
      devShells.default = craneLib.devShell {
        # Include checks to ensure dev environment matches CI
        checks = self.checks.${system};

        # Build inputs from common + dev tools
        inputsFrom = [packages.mdenhance];
        packages = with pkgs; [
          cargo-watch
        ];

        RUST_LOG = "mdenhance=debug";

        # shellHook = ''
        #   # Configure git hooks if in a git repo and not already set
        #   if git rev-parse --git-dir > /dev/null 2>&1; then
        #     current_hooks_path=$(git config --local core.hooksPath 2>/dev/null || echo "")
        #     if [[ "$current_hooks_path" != ".githooks" ]]; then
        #       git config --local core.hooksPath .githooks
        #       echo "Configured git hooks: core.hooksPath = .githooks"
        #     fi
        #   fi
        # '';
      };
    });
}
