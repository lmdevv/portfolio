{
  description = "Portfolio workspace: Node.js, pnpm and Rust";

  inputs.nixpkgs.url = "https://flakehub.com/f/NixOS/nixpkgs/0.1"; # unstable Nixpkgs

  outputs =
    { self, ... }@inputs:

    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forEachSupportedSystem =
        f:
        inputs.nixpkgs.lib.genAttrs supportedSystems (
          system:
          f {
            inherit system;
            pkgs = import inputs.nixpkgs {
              inherit system;
            };
          }
        );
    in
    {
      devShells = forEachSupportedSystem (
        { pkgs, system }:
        {
          default = pkgs.mkShell {
            # Keep cached native binaries separate across development platforms.
            PORTFOLIO_BUILD_PLATFORM = system;

            packages = with pkgs; [
              nodejs_22
              pnpm_10
              cargo
              rustc
              rustfmt
              clippy
              pkg-config
              (python3.withPackages (pythonPackages: [ pythonPackages.asyncssh ]))
            ];
          };
        }
      );
    };
}
