# SSH deployment

Cloudflare Pages' GitHub integration deploys the website on pushes to `master`, using the
existing `pnpm build` command and `apps/web/dist` output. GitHub Actions checks the pnpm/Cargo
workspace, builds the Rust CLI and Rust SSH gateway through Turborepo and Nix, tests both,
and deploys their portable Linux x64 release to Compute Engine through IAP. GitHub uses
OIDC; no service account key or new repository secret is required.

The public gateway binds IPv6 port 22 and accepts any SSH username without a password or
individual SSH key. Every PTY launches the portfolio under systemd's fixed, unprivileged
`portfolio` user. The gateway passes commands to the app as literal route text. File transfer,
forwarding, environment changes and nonterminal sessions are rejected. Administrative SSH
remains on private IPv4 through IAP.

```sh
ssh ssh.luismario.me
ssh -t ssh.luismario.me /blog
```

Visitors need IPv6 connectivity. Four simultaneous TUI sessions, ten minutes per session,
animations off at startup, and systemd's 750 MiB memory limit are preserved. The native gateway
also limits accepted connections to 32 and requires sessions to start within 15 seconds.
Resource limits do not guarantee GCP's outbound allowance cannot be exceeded.

## Provisioning

Create a dedicated GCP project linked to billing, then use an authenticated gcloud installation:

```sh
GCP_PROJECT_ID=your-project bash deploy/ssh/provision-gcp.sh
```

The script creates the existing infrastructure: an `e2-micro` in `us-east1-b`, a 20 GB standard
disk, dedicated VPC, external IPv6 and firewall rules for public IPv6 SSH and private IAP access.
It limits GitHub federation to this repository's numeric IDs and `master`. The VM has no service
account or external IPv4. Bootstrap creates the unprivileged account and persistent host key;
no application compilation or Python environment is needed on the VM.

Keep these existing GitHub repository variables:

- `GCP_PROJECT_ID`
- `GCP_VM_NAME`
- `GCP_ZONE`
- `GCP_DEPLOY_SERVICE_ACCOUNT`
- `GCP_WORKLOAD_IDENTITY_PROVIDER`

Keep the DNS-only Cloudflare `AAAA` record for `ssh.luismario.me`, website records and Pages
build configuration. This migration requires no GCP, DNS, GitHub secret, or Cloudflare change.

## Releases and rollback

The archive contains `portfolio`, `portfolio-ssh-server`, the systemd unit, and the font license.
Linux binaries are statically linked with musl, so they do not reference a developer's Nix store
or require Node.js, Bun, Python, Rust or Cargo on the host. CI runs the release in a fresh,
non-root Debian container with no network access outside loopback.

Each release is installed under `/opt/portfolio/releases/<commit>`. The installer validates
archive entries and executables, changes the `current` symlink atomically, installs the service
unit, restarts the gateway, and checks a local SSH exchange including a rendered terminal frame
and clean exit. The check pins `/var/lib/portfolio/ssh_host_ed25519_key`, preserving visitors'
existing SSH host-key trust.

A failed restart or health check restores the previous symlink and its service unit. Retained
pre-migration Python releases can still roll back on existing hosts; the new service does not
use that Python installation. Existing system packages are not removed during this migration.
Deployments disconnect visitor sessions; visitors can reconnect. The three newest releases and
current/previous rollback candidates are retained.

To restore a retained release through administrative SSH:

```sh
gcloud compute ssh portfolio-ssh --project=your-project --zone=us-east1-b --tunnel-through-iap
sudo ln -sfn /opt/portfolio/releases/COMMIT /opt/portfolio/current
sudo cp /opt/portfolio/current/portfolio-ssh.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl restart portfolio-ssh
sudo /opt/portfolio/current/portfolio-ssh-server --check
```

For a pre-migration release, use its `sudo python3 /opt/portfolio/current/smoke_test.py` probe.

## Local verification

```sh
nix develop -c pnpm check
nix develop -c pnpm test
nix develop -c pnpm build
nix develop -c pnpm build:ssh
nix develop -c python3 deploy/ssh/test_server.py
bash deploy/ssh/test-install-release.sh
```

The Python entry point tests the real Rust binaries using AsyncSSH as an independent client.
It covers usernames, routes, PTYs, resize, clipboard, forwarding restrictions, session capacity,
timeouts, host-key preservation, shutdown cleanup and the native health check. Python exists
only in the development/test environment. The compatibility `smoke_test.py` delegates to the
native probe when invoked from a release directory containing the gateway.
