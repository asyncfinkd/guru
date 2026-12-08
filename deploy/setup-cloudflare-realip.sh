#!/usr/bin/env bash
# Idempotent: restore the real client IP for requests coming through Cloudflare,
# so nginx access logs and fail2ban see the visitor IP, not a Cloudflare edge IP.
# Fetches Cloudflare's current published ranges and writes an http-level nginx snippet
# (applies to every server block on the box). Run from the repo root:
#   deploy/setup-cloudflare-realip.sh
# Env: GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."
HOST="${GURU_HOST:-root@13.140.172.130}"

ssh "$HOST" 'bash -s' <<'REMOTE'
set -euo pipefail
conf=/etc/nginx/conf.d/cloudflare-realip.conf
tmp=$(mktemp)
{
  echo "# Cloudflare real client IP restore — managed by deploy/setup-cloudflare-realip.sh"
  echo "# Regenerated $(date -u +%FT%TZ). Re-run the script if Cloudflare changes its ranges."
  for u in https://www.cloudflare.com/ips-v4 https://www.cloudflare.com/ips-v6; do
    curl -fsSL "$u" | while read -r cidr; do [ -n "$cidr" ] && echo "set_real_ip_from $cidr;"; done
  done
  echo "real_ip_header CF-Connecting-IP;"
  echo "real_ip_recursive on;"
} > "$tmp"

# Sanity: must have fetched a realistic number of ranges before touching nginx.
n=$(grep -c "^set_real_ip_from" "$tmp")
if [ "$n" -lt 10 ]; then echo "only $n ranges fetched — aborting, not overwriting"; rm -f "$tmp"; exit 1; fi

install -m 644 "$tmp" "$conf"
rm -f "$tmp"
nginx -t
systemctl reload nginx
echo "installed $conf with $n Cloudflare ranges; nginx reloaded"
REMOTE
