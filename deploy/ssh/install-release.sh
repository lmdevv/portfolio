#!/usr/bin/env bash
set -euo pipefail

archive=${1:?release archive required}
revision=${2:?git revision required}
[[ "$revision" =~ ^[0-9a-f]{40}$ ]] || { echo 'Invalid revision' >&2; exit 1; }
release="/opt/portfolio/releases/$revision"
previous=$(readlink /opt/portfolio/current || true)

healthcheck() {
  if [[ -x "$1/portfolio-ssh-server" ]]; then
    "$1/portfolio-ssh-server" --check
  else
    # Retained pre-migration releases on existing hosts can still roll back.
    python3 "$1/smoke_test.py"
  fi
}

if [[ "$previous" == "$release" ]]; then
  healthcheck "$release"
  echo "Already deployed $revision"
  exit 0
fi

# Only the files produced by CI belong in this root-owned release directory.
while IFS= read -r member; do
  case "$member" in
    ./|./portfolio|./portfolio-ssh-server|./portfolio-ssh.service|./OpenTUI-LICENSE.txt) ;;
    *) echo "Unexpected archive entry: $member" >&2; exit 1 ;;
  esac
done < <(tar -tzf "$archive")
install -d -m 0755 "$release"
tar -xzf "$archive" --directory "$release" --no-same-owner --no-same-permissions
chmod 0755 "$release/portfolio" "$release/portfolio-ssh-server"
chmod 0644 "$release/portfolio-ssh.service" "$release/OpenTUI-LICENSE.txt"
"$release/portfolio" --version
"$release/portfolio-ssh-server" --version

rollback() {
  local status=$?
  trap - ERR
  journalctl -u portfolio-ssh --no-pager -n 30 >&2 || true
  if [[ -n "$previous" && -d "$previous" ]]; then
    ln -sfn "$previous" /opt/portfolio/current.rollback
    mv -Tf /opt/portfolio/current.rollback /opt/portfolio/current
    install -m 0644 /opt/portfolio/current/portfolio-ssh.service /etc/systemd/system/portfolio-ssh.service
    systemctl daemon-reload
    systemctl restart portfolio-ssh
    echo "Restored $previous" >&2
  else
    systemctl stop portfolio-ssh || true
  fi
  exit "$status"
}
trap rollback ERR
install -m 0644 "$release/portfolio-ssh.service" /etc/systemd/system/portfolio-ssh.service
ln -sfn "$release" /opt/portfolio/current.next
mv -Tf /opt/portfolio/current.next /opt/portfolio/current
systemctl daemon-reload
systemctl enable portfolio-ssh
systemctl restart portfolio-ssh

healthy=false
for _ in $(seq 1 15); do
  if healthcheck "$release"; then
    healthy=true
    break
  fi
  sleep 1
done
if [[ "$healthy" != true ]]; then
  false # Trigger the same rollback used for restart failures.
fi
trap - ERR
echo "Deployed $revision"

# Keep the three newest releases plus current/previous rollback candidates.
mapfile -t revisions < <(find /opt/portfolio/releases -mindepth 1 -maxdepth 1 -type d \
  -printf '%T@ %f\n' | sort -nr | awk '{print $2}')
for index in "${!revisions[@]}"; do
  candidate="/opt/portfolio/releases/${revisions[$index]}"
  if (( index >= 3 )) && [[ "${revisions[$index]}" =~ ^[0-9a-f]{40}$ ]] \
    && [[ "$candidate" != "$release" && "$candidate" != "$previous" ]]; then
    rm -rf -- "$candidate"
  fi
done
