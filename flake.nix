{
  description = "Replica";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
      in
      {
        formatter = pkgs.alejandra;

        devShells.default = import ./shell.nix { inherit pkgs; };

        # packages.default = pkgs.callPackage ./. {inherit pkgs;};
      }
    );
}
