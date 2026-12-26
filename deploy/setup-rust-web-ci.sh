#!/usr/bin/env bash
# Install the restricted SSH receiver used by the GitHub production environment.
set -euo pipefail

[[ $# -eq 1 && $EUID -eq 0 ]] || {
  echo "Usage: sudo $0 <deployment-public-key>" >&2
  exit 2
}

public_key=$(realpath -- "$1")
cd "$(dirname "$0")"
account=guru-rust-deploy
account_home=/var/lib/guru-rust-deploy
publisher=/usr/local/libexec/guru-rust-web-release.py
forced='/usr/bin/timeout --kill-after=10s 240s /usr/bin/python3 -I /usr/local/libexec/guru-rust-web-release.py receive'
configuration=$(mktemp -d)
trap 'find "$configuration" -depth -delete' EXIT
[[ $(wc -l < "$public_key") -eq 1 ]]
ssh-keygen -lf "$public_key" >/dev/null
read -r algorithm data _ < "$public_key"
[[ $algorithm == ssh-ed25519 && $data =~ ^[A-Za-z0-9+/=]+$ ]]

if ! getent passwd "$account" >/dev/null; then
  useradd --system --no-create-home --home-dir "$account_home" --shell /bin/sh "$account"
fi
[[ $(getent passwd "$account" | cut -d: -f6-7) == "$account_home:/bin/sh" ]]

install -d -m 755 /usr/local/libexec "$account_home" "$account_home/.ssh"
install -o root -g root -m 644 rust-web-release.py "$publisher"
printf '%s ALL=(root) NOPASSWD: %s\n' "$account" "$forced" > "$configuration/sudoers"
visudo -cf "$configuration/sudoers" >/dev/null
install -o root -g root -m 440 "$configuration/sudoers" "/etc/sudoers.d/$account"
printf 'restrict,command="/usr/bin/sudo -n %s" %s %s\n' "$forced" "$algorithm" "$data" \
  > "$configuration/authorized_keys"
install -o root -g root -m 644 "$configuration/authorized_keys" "$account_home/.ssh/authorized_keys"
