import { spawnSync } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../", import.meta.url));
const [app, ...args] = process.argv.slice(2);
const drafts = args[0] === "--drafts";
if (drafts) args.shift();
if (args[0] === "--") args.shift();

function run(command, arguments_) {
  const result = spawnSync(command, arguments_, { cwd: root, stdio: "inherit" });
  if (result.error) throw result.error;
  if (result.status !== 0) process.exit(result.status ?? 1);
}

run("pnpm", ["--filter", "@portfolio/content", drafts ? "build:drafts" : "build"]);
if (app === "portfolio-ssh-server") {
  run("cargo", ["build", "--package", "portfolio", "--locked"]);
  const state = mkdtempSync(join(tmpdir(), "portfolio-ssh-dev-"));
  run("cargo", [
    "run",
    "--package",
    app,
    "--locked",
    "--",
    "--bind",
    "127.0.0.1",
    "--port",
    "2222",
    "--host-key",
    join(state, "ssh_host_ed25519"),
    "--generate-host-key",
    "--binary",
    join(root, "target/debug/portfolio"),
    ...args,
  ]);
} else if (app === "portfolio") {
  run("cargo", ["run", "--package", app, "--locked", "--", ...args]);
} else {
  throw new Error(`Unknown Rust app: ${app}`);
}
