#!/usr/bin/env bash
# Build and deploy GURU to the server: API (built on the server) + web (built locally).
# Usage: deploy/deploy.sh            (from the repo root)
# Env:   GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"
API_URL="https://guru-api.shamiladze.com"

echo "==> web: build"
VITE_API_URL="$API_URL" pnpm --filter @guru/web build

echo "==> api: upload source"
# Compare by content and do not copy timestamps: a changed file gets a fresh mtime on the server,
# so cargo always sees it as newer than the last build (copied local mtimes can be older).
rsync -rlz --checksum --delete \
  --exclude .git --exclude target --exclude node_modules --exclude legacy --exclude 'apps/web/dist' --exclude 'apps/web-rs/dist' --exclude 'apps/web-rs/.generated' --exclude 'apps/web-rs/.trunk.local.toml' --exclude .env \
  ./ "$HOST:/opt/guru/src/"

echo "==> api: build on server, install, restart"
ssh "$HOST" 'set -euo pipefail
  export PATH="$HOME/.cargo/bin:$PATH"
  cd /opt/guru/src
  # Link with mold when present (~10s/deploy faster linking; falls back to the default linker).
  if command -v mold >/dev/null 2>&1; then export RUSTFLAGS="-C link-arg=-fuse-ld=mold"; fi
  cargo build --release --locked -p guru-api
  install -m 755 target/release/guru-api /opt/guru/bin/guru-api.new
  mv /opt/guru/bin/guru-api.new /opt/guru/bin/guru-api
  install -m 644 deploy/guru-api.service /etc/systemd/system/guru-api.service
  install -d /etc/nginx/snippets /var/www/guru-acme
  install -m 644 deploy/nginx-guru-rust.conf /etc/nginx/snippets/guru-rust-web.conf
  install -m 644 deploy/nginx-guru-react.conf /etc/nginx/snippets/guru-react-web.conf
  if [ ! -e /etc/nginx/sites-available/guru-old ]; then
    install -m 644 deploy/nginx-guru-old.conf /etc/nginx/sites-available/guru-old
    ln -sf /etc/nginx/sites-available/guru-old /etc/nginx/sites-enabled/guru-old
  fi
  install -m 644 deploy/nginx-guru.conf /etc/nginx/sites-available/guru.new
  if [ ! -e /etc/nginx/sites-available/guru ]; then
    mv /etc/nginx/sites-available/guru.new /etc/nginx/sites-available/guru
    ln -sf /etc/nginx/sites-available/guru /etc/nginx/sites-enabled/guru
  else
    rm /etc/nginx/sites-available/guru.new   # keep the certbot-edited live file
  fi
  systemctl daemon-reload
  systemctl enable --quiet guru-api
  systemctl restart guru-api
  nginx -t -q && systemctl reload nginx
  for i in $(seq 1 20); do curl -sf http://127.0.0.1:8081/healthz >/dev/null && break; sleep 0.5; done
  curl -sf http://127.0.0.1:8081/readyz >/dev/null && echo "api ready" || { journalctl -u guru-api -n 30 --no-pager; exit 1; }'

echo "==> web: upload"
# Set owner and modes on the server instead of copying the local ones: a build made under a strict umask
# (e.g. 0007) would otherwise leave files nginx (www-data) cannot read, and every page returns 500.
# version.json goes last: open tabs see the new build id only once index.html and every asset are in place,
# so «Обновить» in the «Доступна новая версия» dialog always loads a complete build (docs/DEPLOY.md).
rsync -az --delete --filter="P /assets/***" --exclude version.json --chown=root:root --chmod=D755,F644 apps/web/dist/ "$HOST:/var/www/guru/"
rsync -az --chown=root:root --chmod=F644 apps/web/dist/version.json "$HOST:/var/www/guru/version.json"
echo "==> done"
