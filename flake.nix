{
  description = "Development environment for lazyshortcut";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      overlays = [ (import rust-overlay) ];
      supportedSystems = [ "aarch64-linux" "x86_64-linux" "aarch64-darwin" "x86_64-darwin" ];
      forEachSupportedSystem = f: nixpkgs.lib.genAttrs supportedSystems (system: f {
        pkgs = import nixpkgs { inherit overlays system; };
        inherit system;
      });
    in
    {
      devShells = forEachSupportedSystem ({ pkgs, system }: {
        default = let
          rustToolchain = (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml).override {
            extensions = [
              "rust-src"
              "rust-analyzer"
            ];
          };

          buildInputs = with pkgs; [
            openssl
            pkg-config
            openapi-generator-cli
            just
            jdk
          ];

          nativeBuildInputs = with pkgs; [
            rustToolchain
            cmake
            pkg-config
          ];
          
          stdenvOverride = if pkgs.stdenv.hostPlatform.isDarwin 
            then pkgs.clangStdenv
            else pkgs.stdenvAdapters.useMoldLinker pkgs.clangStdenv;
        in
        pkgs.mkShell.override {
          stdenv = stdenvOverride;
        } {
          inherit buildInputs nativeBuildInputs;
          
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
          OPENSSL_DIR = "${pkgs.openssl.dev}";
          OPENSSL_LIB_DIR = "${pkgs.openssl.out}/lib";
          
          RUSTFMT = "${rustToolchain}/bin/rustfmt";
            
          shellHook = ''
            echo "Lazyshortcut development environment loaded"
          '';
        };
      });
    };
} 