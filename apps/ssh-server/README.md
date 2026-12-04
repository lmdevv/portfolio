# @portfolio/ssh-server

Native Rust public SSH gateway using russh. Each accepted PTY launches the separate
`portfolio` CLI with a sanitized environment and literal route text. It never
runs a command shell or selects an OS user from the SSH username.

`pnpm build:ssh` builds both apps. `pnpm dev:ssh-server` runs an isolated development
listener at `127.0.0.1:2222`, with a temporary key under `/tmp`. Connect with
`ssh -p 2222 localhost` or `ssh -t -p 2222 localhost /projects`.

## Configuration

Flags also accept the existing deployment environment variables:

| Flag                | Environment                 | Default                                   |
| ------------------- | --------------------------- | ----------------------------------------- |
| `--bind`            | `PORTFOLIO_BIND`            | `::` (IPv6 only)                          |
| `--port`            | `PORTFOLIO_PORT`            | `22`                                      |
| `--binary`          | `PORTFOLIO_BINARY`          | Sibling `portfolio` executable            |
| `--host-key`        | `PORTFOLIO_HOST_KEY`        | `/var/lib/portfolio/ssh_host_ed25519_key` |
| `--max-sessions`    | `PORTFOLIO_MAX_SESSIONS`    | `4`                                       |
| `--max-connections` | `PORTFOLIO_MAX_CONNECTIONS` | `32`                                      |
| `--session-seconds` | `PORTFOLIO_SESSION_SECONDS` | `600`                                     |
| `--setup-seconds`   | `PORTFOLIO_SETUP_SECONDS`   | `15`                                      |

The server requires an existing private host key by default. `--generate-host-key` is an
explicit development convenience which creates a missing Ed25519 key with mode 0600.
An existing key is never overwritten. Production keeps the key provisioned on the VM.

`--check` probes loopback, pins that existing host key, requests a PTY, responds to terminal
queries, waits for a completed rendered frame, sends `q`, and requires a successful exit.
The release installer uses this native probe without Python.

## Session lifecycle

The connection limit applies before SSH negotiation. Abandoned handshakes or sessions
which do not launch the TUI within the setup deadline close automatically. Each connection
can open one application channel. Session permits remain held until the child has been
terminated and reaped; closing a channel cannot bypass the four-process limit.

PTY input has a bounded queue. Output uses nonblocking PTY reads and SSH flow control,
with cancellation and the session deadline active even if a remote reader stalls. Terminal
dimensions are bounded to 1000×400. Disconnect, timeout and service shutdown cancel the
child supervisor and reap the child. SIGTERM and Ctrl+C stop the listener.

PTYs are required. Exec requests accept up to 512 characters of route text and reject control
characters. The CLI reads the route from `SSH_ORIGINAL_COMMAND`. Visitors can request zlib
compression with `ssh -C`. Environment requests, SFTP, TCP/Unix socket
forwarding, agent forwarding and X11 remain disabled. SSH authentication intentionally
accepts arbitrary usernames because this is a public portfolio, under systemd's fixed
unprivileged `portfolio` account.

CI tests real SSH exchanges using an independent AsyncSSH client. Python is used only
for development tests, and is not packaged or required on the VM. See
[deployment](../../deploy/ssh/README.md) for systemd limits, installation and rollback.
