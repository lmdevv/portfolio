#!/usr/bin/env bash
set -euo pipefail

installer=$(realpath "$(dirname "$0")/install-release.sh")
image=${PORTFOLIO_TEST_IMAGE:-debian:12-slim}

# Test root-owned install paths in an isolated filesystem with mocked systemd.
docker run --rm -i --network none --cap-drop ALL --pids-limit 64 \
  --mount "type=bind,src=$installer,dst=/app/install-release.sh,readonly" "$image" bash -se <<'SH'
set -euo pipefail
mkdir -p /mock /opt/portfolio/releases /etc/systemd/system /var/lib/portfolio
export PATH="/mock:$PATH"
cat > /mock/systemctl <<'MOCK'
#!/bin/sh
echo "$*" >> /tmp/systemctl.log
if [ "$1" = restart ] && [ -f /tmp/fail-restart ] && [ "$(readlink /opt/portfolio/current)" = "$(cat /tmp/fail-restart)" ]; then exit 1; fi
MOCK
printf '#!/bin/sh\nexit 0\n' > /mock/journalctl
printf '#!/bin/sh\nexit 0\n' > /mock/sleep
printf '#!/bin/sh\necho legacy-probe >> /tmp/legacy.log\nexit 0\n' > /mock/python3
chmod +x /mock/*

make_archive() {
  local name=$1 status=$2
  mkdir -p "/tmp/$name"
  printf '#!/bin/sh\necho portfolio-test\n' > "/tmp/$name/portfolio"
  printf '#!/bin/sh\nif [ "$1" = --check ]; then exit %s; fi\necho server-test\n' "$status" > "/tmp/$name/portfolio-ssh-server"
  printf '[Service]\nExecStart=/opt/portfolio/current/portfolio-ssh-server\n' > "/tmp/$name/portfolio-ssh.service"
  printf 'Font license\n' > "/tmp/$name/OpenTUI-LICENSE.txt"
  chmod +x "/tmp/$name/portfolio" "/tmp/$name/portfolio-ssh-server"
  tar -czf "/tmp/$name.tar.gz" -C "/tmp/$name" .
}

legacy=$(printf 'a%.0s' {1..40})
good=$(printf 'b%.0s' {1..40})
bad=$(printf 'c%.0s' {1..40})
restart=$(printf 'd%.0s' {1..40})
mkdir -p "/opt/portfolio/releases/$legacy"
printf '[Service]\nExecStart=/usr/bin/python3 /opt/portfolio/current/server.py\n' > "/opt/portfolio/releases/$legacy/portfolio-ssh.service"
touch "/opt/portfolio/releases/$legacy/smoke_test.py"
ln -s "/opt/portfolio/releases/$legacy" /opt/portfolio/current
printf 'existing host key\n' > /var/lib/portfolio/ssh_host_ed25519_key

make_archive bad 1
if bash /app/install-release.sh /tmp/bad.tar.gz "$bad"; then echo 'Failed probe unexpectedly deployed' >&2; exit 1; fi
test "$(readlink /opt/portfolio/current)" = "/opt/portfolio/releases/$legacy"
grep -q 'ExecStart=/usr/bin/python3' /etc/systemd/system/portfolio-ssh.service

make_archive good 0
bash /app/install-release.sh /tmp/good.tar.gz "$good"
test "$(readlink /opt/portfolio/current)" = "/opt/portfolio/releases/$good"
grep -q 'ExecStart=/opt/portfolio/current/portfolio-ssh-server' /etc/systemd/system/portfolio-ssh.service
before=$(wc -l < /tmp/systemctl.log)
bash /app/install-release.sh /tmp/good.tar.gz "$good"
test "$(wc -l < /tmp/systemctl.log)" = "$before"

if bash /app/install-release.sh /tmp/bad.tar.gz "$bad"; then exit 1; fi
test "$(readlink /opt/portfolio/current)" = "/opt/portfolio/releases/$good"
make_archive restart 0
printf '/opt/portfolio/releases/%s\n' "$restart" > /tmp/fail-restart
if bash /app/install-release.sh /tmp/restart.tar.gz "$restart"; then exit 1; fi
test "$(readlink /opt/portfolio/current)" = "/opt/portfolio/releases/$good"

touch /tmp/good/unexpected
tar -czf /tmp/unexpected.tar.gz -C /tmp/good .
if bash /app/install-release.sh /tmp/unexpected.tar.gz "$bad"; then exit 1; fi
if bash /app/install-release.sh /tmp/good.tar.gz invalid-revision; then exit 1; fi
test "$(cat /var/lib/portfolio/ssh_host_ed25519_key)" = 'existing host key'
echo 'Install tests passed: legacy/native rollback, restart failure, idempotency, archive validation, host-key preservation'
SH
