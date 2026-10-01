import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("../", import.meta.url)));
const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { target: { type: "string" }, outdir: { type: "string" } },
});
const app = positionals[0];
if (!["portfolio", "portfolio-ssh-server"].includes(app))
  throw new Error(`Unknown Rust app: ${app}`);
const native = `${process.platform === "darwin" ? "darwin" : process.platform}-${process.arch === "x64" ? "x64" : process.arch}`;
const targets =
  values.target === "all"
    ? [...new Set([native, "linux-x64", "linux-arm64"])]
    : [values.target ?? native];
const output = resolve(
  values.outdir ?? join(root, "apps", app === "portfolio" ? "ssh" : "ssh-server", "dist"),
);
mkdirSync(output, { recursive: true });

for (const target of targets) {
  const result = spawnSync(
    "nix",
    [
      "build",
      "--impure",
      "--no-link",
      "--print-out-paths",
      "--file",
      join(root, "nix/ssh-release.nix"),
      "--argstr",
      "source",
      root,
      "--argstr",
      "target",
      target,
    ],
    { cwd: root, stdio: ["inherit", "pipe", "inherit"], encoding: "utf8" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
  const store = result.stdout.trim().split("\n").at(-1);
  const destination = join(output, `${app}-${target}`);
  copyFileSync(join(store, "bin", app), destination);
  chmodSync(destination, 0o755);
  console.log(`Built ${destination}`);
}
