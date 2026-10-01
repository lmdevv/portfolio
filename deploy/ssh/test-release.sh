#!/usr/bin/env bash
set -euo pipefail

release=$(realpath "${1:?release directory required}")
image=${PORTFOLIO_TEST_IMAGE:-debian:12-slim}

# A fresh, non-root Debian filesystem has no Nix store, Node, Bun, Python or
# Cargo. Loopback SSH works with --network none and no public listener.
docker run --rm --network none --read-only --cap-drop ALL --pids-limit 64 \
  --memory 256m --user 1000:1000 --tmpfs /tmp:rw,nosuid,nodev,noexec,size=16m \
  --mount "type=bind,src=$release,dst=/app,readonly" "$image" sh -eu -c '
    /app/portfolio --images blocks --snapshot 120 40 > /tmp/screen.json
    test -s /tmp/screen.json
    /app/portfolio-ssh-server --bind 127.0.0.1 --port 2222 \
      --host-key /tmp/host_key --generate-host-key &
    server=$!
    trap '\''kill "$server"; wait "$server" || true'\'' EXIT
    sleep 1
    /app/portfolio-ssh-server --check --bind 127.0.0.1 --port 2222 --host-key /tmp/host_key
  '
