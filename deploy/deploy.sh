#!/usr/bin/env bash
# Build and deploy the GURU API on the server.
# Usage: deploy/deploy.sh            (from the repo root)
# Env:   GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

echo "==> api: upload source"
# Compare by content and do not copy timestamps: a changed file gets a fresh mtime on the server,
# so cargo always sees it as newer than the last build (copied local mtimes can be older).
rsync -rlz --checksum --delete \
  --exclude .git --exclude target --exclude node_modules --exclude legacy --exclude 'apps/web-rs/dist' --exclude 'apps/web-rs/.generated' --exclude 'apps/web-rs/.trunk.local.toml' --exclude .env \
  ./ "$HOST:/opt/guru/src/"

echo "==> api: build on server, install, restart"
ssh "$HOST" 'bash -se' <<'REMOTE'
  set -euo pipefail
  export PATH="$HOME/.cargo/bin:$PATH"
  cd /opt/guru/src
  # Link with mold when present (~10s/deploy faster linking; falls back to the default linker).
  if command -v mold >/dev/null 2>&1; then export RUSTFLAGS="-C link-arg=-fuse-ld=mold"; fi
  cargo build --release --locked -p guru-api

  install -d /etc/nginx/snippets
  site=/etc/nginx/sites-available/guru
  enabled=/etc/nginx/sites-enabled/guru
  legacy_site=/etc/nginx/sites-enabled/guru-old
  snippet=/etc/nginx/snippets/guru-rust-web.conf
  if [ -e "$site" ] && {
    ! grep -Eq '^[[:space:]]*include[[:space:]]+/etc/nginx/snippets/guru-rust-web\.conf;' "$site" ||
      grep -Eq 'old\.guru\.shamiladze\.com|^[[:space:]]*root[[:space:]]+/var/www/guru[[:space:];]' "$site"
  }; then
    echo "Update the frontend server block in $site to include $snippet before deploying." >&2
    exit 1
  fi
  if { [ -e "$enabled" ] || [ -L "$enabled" ]; } &&
    { [ ! -L "$enabled" ] || [ "$(readlink -f "$enabled")" != "$site" ]; }; then
    echo "Unexpected nginx entry $enabled. Review it before deploying." >&2
    exit 1
  fi
  legacy_target=''
  if [ -e "$legacy_site" ] || [ -L "$legacy_site" ]; then
    if [ ! -L "$legacy_site" ] ||
      [ "$(readlink -f "$legacy_site")" != /etc/nginx/sites-available/guru-old ] ||
      ! awk '
        $1 == "server_name" {
          found = 1
          if ($2 != "old.guru.shamiladze.com;" || (NF > 2 && $3 !~ /^#/)) custom = 1
        }
        END { exit !(found && !custom) }
      ' "$legacy_site"; then
      echo "Unexpected nginx entry $legacy_site. Review it before deploying." >&2
      exit 1
    fi
    legacy_target=$(readlink "$legacy_site")
  fi

  backup=$(mktemp -d /etc/nginx/snippets/.guru-deploy.XXXXXX)
  if [ -e "$snippet" ] || [ -L "$snippet" ]; then
    cp -a "$snippet" "$backup/previous"
  fi
  new_site=false
  new_link=false
  nginx_active=false
  cleanup_nginx() {
    if ! "$nginx_active"; then
      if [ -e "$backup/previous" ] || [ -L "$backup/previous" ]; then
        mv -Tf "$backup/previous" "$snippet"
      elif [ -e "$snippet" ]; then
        unlink "$snippet"
      fi
      if "$new_link" && [ -L "$enabled" ]; then unlink "$enabled"; fi
      if "$new_site" && [ -f "$site" ]; then unlink "$site"; fi
      if [ -n "$legacy_target" ] && [ ! -L "$legacy_site" ]; then
        ln -s "$legacy_target" "$legacy_site"
      fi
    fi
    for file in previous next; do
      if [ -e "$backup/$file" ] || [ -L "$backup/$file" ]; then unlink "$backup/$file"; fi
    done
    rmdir "$backup"
  }
  trap cleanup_nginx EXIT
  install -m 644 deploy/nginx-guru-rust.conf "$backup/next"
  mv -Tf "$backup/next" "$snippet"
  if [ ! -e "$site" ]; then
    new_site=true
    install -m 644 deploy/nginx-guru.conf "$site"
  fi
  if [ ! -L "$enabled" ]; then
    new_link=true
    ln -s "$site" "$enabled"
  fi
  if [ -n "$legacy_target" ]; then unlink "$legacy_site"; fi
  nginx -t -q
  nginx -T -q | awk '
    $1 == "server_name" {
      for (i = 2; i <= NF; i++) {
        end = sub(/;$/, "", $i)
        if ($i == "old.guru.shamiladze.com") legacy = 1
        if (end) break
      }
    }
    END {
      if (legacy) {
        print "Disable the custom nginx site for old.guru.shamiladze.com before deploying." > "/dev/stderr"
        exit 1
      }
    }
  '
  systemctl reload nginx
  nginx_active=true

  install -m 755 target/release/guru-api /opt/guru/bin/guru-api.new
  mv /opt/guru/bin/guru-api.new /opt/guru/bin/guru-api
  install -m 644 deploy/guru-api.service /etc/systemd/system/guru-api.service
  systemctl daemon-reload
  systemctl enable --quiet guru-api
  systemctl restart guru-api
  for i in $(seq 1 20); do curl -sf http://127.0.0.1:8081/healthz >/dev/null && break; sleep 0.5; done
  curl -sf http://127.0.0.1:8081/readyz >/dev/null && echo "api ready" || { journalctl -u guru-api -n 30 --no-pager; exit 1; }
REMOTE

echo "==> done"
