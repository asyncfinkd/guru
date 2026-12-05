#!/usr/bin/env bash
# One-time, idempotent server setup for GURU (Ubuntu 24.04, shared with other apps).
# Run as root on the server: bash setup-server.sh
# Adds only: a `guru` system user, /opt/guru, /etc/guru/guru.env, a `guru` Postgres role+database,
# Rust toolchain for root, the guru-api systemd unit and two nginx sites. Touches nothing else.
set -euo pipefail

apt-get update -qq
apt-get install -y -qq build-essential pkg-config curl rsync >/dev/null

if ! command -v cargo >/dev/null && [ ! -x "$HOME/.cargo/bin/cargo" ]; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none >/dev/null
fi

id guru >/dev/null 2>&1 || useradd --system --home /opt/guru --shell /usr/sbin/nologin guru
install -d -o root -g root -m 755 /opt/guru /opt/guru/bin /opt/guru/src /var/www/guru
install -d -o root -g guru -m 750 /etc/guru

# Database: role and db `guru`, password generated once and kept only in /etc/guru/guru.env.
if [ ! -f /etc/guru/guru.env ]; then
  pw="$(head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 32)"
  sudo -u postgres psql -q -v ON_ERROR_STOP=1 -v pw="$pw" <<'SQL'
select format('create role guru login password %L', :'pw') where not exists (select 1 from pg_roles where rolname = 'guru') \gexec
select 'create database guru owner guru' where not exists (select 1 from pg_database where datname = 'guru') \gexec
SQL
  umask 027
  cat > /etc/guru/guru.env <<ENV
DATABASE_URL=postgres://guru:${pw}@127.0.0.1:5432/guru
GURU_BIND=127.0.0.1:8081
GURU_ALLOW_SIGNUP=false
GURU_COOKIE_SECURE=true
GURU_CORS_ORIGINS=https://guru.shamiladze.com
GURU_LOG_JSON=true
RUST_LOG=info,tower_http=info
ENV
  chown root:guru /etc/guru/guru.env
  chmod 640 /etc/guru/guru.env
fi
echo "setup done"
