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
        nativeBuildInputs = with pkgs; [
          cmake # Required for llama-cpp-sys-2
          python312
        ] ++ lib.optionals stdenv.isDarwin [
          libiconv # Provides iconv binary for build scripts
        ];
        buildInputs = with pkgs;
          lib.optionals stdenv.isLinux [
            libtommath
            vulkan-headers
            vulkan-loader
            cudaPackages.cudatoolkit
            cudaPackages.cudnn
            cudaPackages.nccl
            cudaPackages.cuda_cccl
          ]
          ++ lib.optionals stdenv.isDarwin [
            # apple-sdk_26 bundles Metal, MetalKit, Accelerate, CoreVideo, CoreGraphics
            # frameworks automatically (new SDK pattern per NixOS/nixpkgs#346043)
            pkgs.apple-sdk_26
            # Explicit libiconv for linking (belt-and-suspenders with SDK propagation)
            pkgs.libiconv
          ];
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
          # Default includes real-llm (CPU inference)
          # For GPU: use --features metal (macOS) or --features cuda (NVIDIA)
          cargoExtraArgs = "--locked " + pkgs.lib.optionalString pkgs.stdenv.isDarwin "--features metal";
          doCheck = false; # Tests run separately via packages.tests
          inherit cargoArtifacts;

          # Force cmake to reconfigure (workaround for crane cache path mismatch)
          preBuild = ''
            find target -name "CMakeCache.txt" -delete 2>/dev/null || true
          '';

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
          # Force cmake to reconfigure (workaround for crane cache path mismatch)
          preBuild = ''
            find target -name "CMakeCache.txt" -delete 2>/dev/null || true
          '';
        });

      # Test - runs all tests with default features (mock-llm)
      packages.tests = craneLib.cargoTest (commonArgs
        // {
          inherit cargoArtifacts;
          cargoTestExtraArgs = "";
          # Force cmake to reconfigure (workaround for crane cache path mismatch)
          preBuild = ''
            find target -name "CMakeCache.txt" -delete 2>/dev/null || true
          '';
        });

      # Format check
      packages.fmt = craneLib.cargoFmt (commonArgs
        // {
          inherit cargoArtifacts;
          # Force cmake to reconfigure (workaround for crane cache path mismatch)
          preBuild = ''
            find target -name "CMakeCache.txt" -delete 2>/dev/null || true
          '';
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
          cmake
        ];

        RUST_LOG = "mdenhance=debug";

        # Fix iconv and libc++ linking on Darwin
        LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.isDarwin
          (pkgs.lib.makeLibraryPath [
            pkgs.libiconv
            pkgs.llvmPackages.libcxx
          ]);

        # Add libc++ headers to include path for C++ compilation
        CPLUS_INCLUDE_PATH = pkgs.lib.optionalString pkgs.stdenv.isDarwin
          "${pkgs.llvmPackages.libcxx.dev}/include/c++/v1";

        # Metal toolchain access for macOS dev shells
        shellHook = pkgs.lib.optionalString pkgs.stdenv.isDarwin ''
          # Prepend /usr/bin to override nix's xcrun wrapper
          export PATH="/usr/bin:$PATH"
          export DEVELOPER_DIR="/Applications/Xcode.app/Contents/Developer"
          export SDKROOT="$(/usr/bin/xcrun --show-sdk-path 2>/dev/null || echo "")"

          # Check Metal Toolchain availability
          if ! /usr/bin/xcrun metal --version &>/dev/null; then
            echo "Warning: Metal toolchain not found. Run: xcodebuild -downloadComponent MetalToolchain"
          fi
        '';
      };
    });
}
