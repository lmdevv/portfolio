{ source ? toString ../., target ? "linux-x64" }:

let
  flake = builtins.getFlake (toString ../.);
  pkgs = import flake.inputs.nixpkgs { system = builtins.currentSystem; };
  platforms = {
    linux-x64 = if pkgs.stdenv.hostPlatform.system == "x86_64-linux" then pkgs.pkgsStatic else pkgs.pkgsCross.gnu64.pkgsStatic;
    linux-arm64 = if pkgs.stdenv.hostPlatform.system == "aarch64-linux" then pkgs.pkgsStatic else pkgs.pkgsCross.aarch64-multiplatform.pkgsStatic;
    darwin-arm64 = pkgs;
    darwin-x64 = pkgs;
  };
  buildPkgs = platforms.${target} or (throw "Unsupported release target: ${target}. Use linux-x64, linux-arm64 or the current macOS architecture.");
  relative = path: pkgs.lib.removePrefix (source + "/") (toString path);
  src = pkgs.lib.cleanSourceWith {
    src = builtins.toPath source;
    filter = path: _type:
      let
        rel = relative path;
        files = [
          "Cargo.toml" "Cargo.lock" "apps" "apps/ssh" "apps/ssh/Cargo.toml"
          "apps/ssh/build.rs" "apps/ssh-server" "apps/ssh-server/Cargo.toml"
          "packages" "packages/content" "packages/content/dist"
          "packages/content/dist/terminal-content.json"
        ];
        trees = [ "apps/ssh/src" "apps/ssh/assets" "apps/ssh-server/src" ];
      in
      toString path == source || builtins.elem rel files
      || pkgs.lib.any (tree: rel == tree || pkgs.lib.hasPrefix (tree + "/") rel) trees;
  };
in
assert pkgs.lib.hasPrefix "linux-" target || target == "darwin-${if pkgs.stdenv.hostPlatform.isAarch64 then "arm64" else "x64"}";
buildPkgs.rustPlatform.buildRustPackage {
  pname = "portfolio-ssh";
  version = "0.1.0";
  inherit src;
  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [ "--workspace" ];
  doCheck = false; # Workspace tests and SSH integration run before packaging in CI.
  strictDeps = true;
  meta.mainProgram = "portfolio";
}
