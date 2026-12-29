{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs =
    { nixpkgs, treefmt-nix, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      formatter.${system} = treefmt-nix.lib.mkWrapper nixpkgs.legacyPackages.x86_64-linux {
        projectRootFile = "flake.nix";
        # see for more options https://flake.parts/options/treefmt-nix
        programs = {
          nixfmt-rfc-style.enable = true;
          rustfmt.enable = true;
        };
      };
      packages.${system} = {
        mfd-gauge = pkgs.rustPlatform.buildRustPackage (finalAttrs: {
          version = "0.1.0";
          pname = "ratatui_mfd_gauge";
          src = ./ratatui_mfd_gauge;
          cargoHash = "sha256-4KTWWUbFfaS1E0R2ks7r6t7w2M2HBTQ93/QEsdrgzaw=";
        });
      };
      devShell.${system} = pkgs.mkShell {
        name = "rust-playground";
        buildInputs = with pkgs; [
          rustc
          cargo
        ];
      };
    };
}
