# Luis Mario Agreda Portfolio

Personal portfolio and resume, as a website and an SSH terminal app.

## Workspace

Turborepo coordinates a pnpm workspace and a Cargo workspace. Enter `nix develop`
(or `direnv allow`) for the pinned Node.js, pnpm, Rust, Cargo, Clippy and rustfmt tools.

| Path               | Purpose                                                                       |
| ------------------ | ----------------------------------------------------------------------------- |
| `apps/web`         | Astro, React and Tailwind website deployed to Cloudflare Pages                |
| `apps/ssh`         | Native Rust terminal client, using Ratatui and Crossterm                      |
| `apps/ssh-server`  | Native Rust SSH gateway, using russh and Unix PTYs                            |
| `packages/content` | Shared profile, projects, experience, contacts, articles and images           |
| `scripts`          | Workspace adapters for Turborepo, Cargo development and Nix releases          |
| `deploy/ssh`       | GCP provisioning, systemd service, release installation and integration tests |

Edit content once in `packages/content`. Published posts go in `articles`, and unpublished
posts in `drafts`. The content build exports published posts and local image bytes to JSON;
Cargo embeds that snapshot and the terminal font data in the CLI. The deployed apps require
no Node.js, Bun, Python, Cargo, content files, or Nix installation.

React and TypeScript versions remain in the pnpm catalog. Rust dependency versions and
release optimization are shared in the root `Cargo.toml`, with `Cargo.lock` checked in.

## Commands

Run these inside the Nix devshell:

```sh
pnpm install
pnpm dev               # website development server
pnpm build             # website only -> apps/web/dist (Cloudflare's existing command)
pnpm build:all         # website, Rust terminal client, and SSH server
pnpm preview           # build if needed, then serve the website
pnpm dev:ssh           # interactive Rust CLI
pnpm dev:ssh:drafts    # interactive CLI with unpublished drafts
pnpm build:ssh         # portable Rust CLI + SSH server
pnpm dev:ssh-server    # local SSH on 127.0.0.1:2222
pnpm typecheck
pnpm test
pnpm check
```

Pass terminal options through the existing development command:

```sh
pnpm dev:ssh -- /blog --images ascii --no-motion
ssh -p 2222 localhost
```

The CLI development commands run directly so they retain terminal input. Turborepo handles
builds, type checking, tests, and the website dev server. Builds follow workspace dependencies:
shared content first, then the CLI, then the gateway. Its cache includes content changes, the
Rust lockfile, the pinned Nix toolchain, build scripts, and the host OS and architecture. The
local cache lives in `.turbo/`. Use `pnpm build:all --force` to rebuild without reading the
cache. Website builds require only Node.js and pnpm, including on Cloudflare.

The public Linux release keeps the existing artifact path:

```text
apps/ssh/dist/portfolio-linux-x64
apps/ssh-server/dist/portfolio-ssh-server-linux-x64
```

Linux releases use statically linked musl binaries built by the pinned Nixpkgs Rust toolchain.
Run `pnpm content:ssh` before building platform releases directly.
`pnpm --filter @portfolio/ssh build:all` builds Linux x64, Linux arm64, and the current macOS
architecture when running on macOS. Cross-building macOS from Linux and Windows releases
are not supported by this Unix SSH deployment. See [the CLI README](apps/ssh/README.md).

## Checks

```sh
pnpm lint          # Oxlint plus Cargo Clippy, warnings rejected
pnpm lint:fix
pnpm format        # Oxfmt plus rustfmt
pnpm format:check
pnpm check         # lint, formatting and workspace type checks
pnpm test          # content export and Rust UI/server unit tests
```

Oxlint checks web and build-script JavaScript/TypeScript. The web app retains React and JSX
accessibility checks. Oxfmt formats supported files, while rustfmt handles Rust. Generated
content, build outputs, dependencies and caches are excluded. Oxc's Astro template support
is limited, so `astro check` also checks the website's Astro and React components.

After `pnpm build:ssh`, run the real SSH interoperability tests locally:

```sh
python3 deploy/ssh/test_server.py
```

Python/AsyncSSH are development-only test clients provided by the devshell. Releases use
the gateway's native `--check` probe. CI also checks the portable release in a fresh Debian
container and tests installation, legacy rollback, native rollback, and restart failures.

## Deployment

Pushes to `master` keep deploying the website through Cloudflare Pages' GitHub integration.
GitHub Actions checks the workspace, builds both native apps, tests the packaged release,
and deploys it to the existing GCP host through IAP using GitHub OIDC. The existing GitHub
variables, DNS records, Pages build command (`pnpm build`) and output (`apps/web/dist`) stay
valid. No service account key is added.

Visitors use `ssh ssh.luismario.me`. The gateway keeps the existing host key and the four-session,
ten-minute and 750 MiB service limits. Provisioning, restrictions and rollback are documented
in [the deployment README](deploy/ssh/README.md).
