import { spawnSync } from "node:child_process";

// Cache native outputs separately on each OS and architecture.
const result = spawnSync("turbo", process.argv.slice(2), {
  stdio: "inherit",
  env: {
    ...process.env,
    PORTFOLIO_BUILD_PLATFORM: `${process.platform}-${process.arch}`,
  },
});
if (result.error) throw result.error;
process.exit(result.status ?? 1);
