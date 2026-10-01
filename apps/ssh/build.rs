use std::{env, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let content = manifest.join("../../packages/content/dist/terminal-content.json");
    println!("cargo:rerun-if-changed={}", content.display());
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("content.json");
    fs::copy(&content, output).unwrap_or_else(|error| {
        panic!("Cannot embed {}: {error}. Run `pnpm --filter @portfolio/content build` inside the Nix devshell first.", content.display())
    });
}
