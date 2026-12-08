#!/usr/bin/env bash
# Idempotent: add metrics + alerting to the existing Loki/Grafana/Alloy stack.
#   - Prometheus (local store, 127.0.0.1:9090, remote-write receiver, 30d)
#   - postgres_exporter (127.0.0.1:9187, read-only `metrics` role with pg_monitor)
#   - Alloy node metrics + scrape -> remote_write to Prometheus (extends config.alloy)
#   - Grafana: Prometheus datasource, overview dashboard, alert rules
# Run from the repo root on your machine: deploy/setup-metrics.sh
# Env: GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

scp -q \
  deploy/prometheus.yml deploy/prometheus.service deploy/postgres_exporter.service \
  deploy/alloy.config \
  deploy/grafana-prometheus-datasource.yaml deploy/grafana-dashboards.yaml \
  deploy/grafana-alerting.yaml deploy/dashboards/guru-overview.json \
  "$HOST:/tmp/"

ssh "$HOST" 'bash -s' <<'REMOTE'
set -euo pipefail
ARCH=$(dpkg --print-architecture)   # amd64

dl_release() {   # repo  binname  -> installs /usr/local/bin/<binname> (+promtool for prometheus)
  local repo="$1" bin="$2" tag ver base tmp
  tag=$(curl -fsSL "https://api.github.com/repos/$repo/releases/latest" | grep -oP '"tag_name": "\K[^"]+')
  ver="${tag#v}"
  base="${bin}-${ver}.linux-${ARCH}"
  tmp=$(mktemp -d)
  curl -fsSL "https://github.com/$repo/releases/download/$tag/$base.tar.gz" -o "$tmp/a.tgz"
  curl -fsSL "https://github.com/$repo/releases/download/$tag/sha256sums.txt" -o "$tmp/sums.txt"
  ( cd "$tmp" && grep " $base.tar.gz\$" sums.txt | sed "s#$base.tar.gz#a.tgz#" | sha256sum -c - )
  tar -xzf "$tmp/a.tgz" -C "$tmp"
  install -m 755 "$tmp/$base/$bin" /usr/local/bin/"$bin"
  if [ "$bin" = prometheus ]; then install -m 755 "$tmp/$base/promtool" /usr/local/bin/promtool; fi
  rm -rf "$tmp"
  echo "installed $bin $ver"
}

# --- users & dirs ---
id prometheus >/dev/null 2>&1 || useradd --system --no-create-home --shell /usr/sbin/nologin prometheus
install -d -o prometheus -g prometheus -m 750 /var/lib/prometheus
install -d -m 755 /etc/prometheus

# --- binaries (sha256-verified) ---
dl_release prometheus/prometheus prometheus
dl_release prometheus-community/postgres_exporter postgres_exporter

# --- prometheus config + unit ---
install -m 644 /tmp/prometheus.yml /etc/prometheus/prometheus.yml
install -m 644 /tmp/prometheus.service /etc/systemd/system/prometheus.service

# --- read-only postgres metrics role (pg_monitor) + exporter credential ---
if [ ! -f /etc/prometheus/pg-metrics.pass ]; then
  (umask 077; head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 24 > /etc/prometheus/pg-metrics.pass)
  chown prometheus:prometheus /etc/prometheus/pg-metrics.pass
fi
PGPASS=$(cat /etc/prometheus/pg-metrics.pass)
sudo -u postgres psql -v ON_ERROR_STOP=1 -v pw="$PGPASS" <<'SQL'
SELECT 'CREATE ROLE metrics LOGIN'
  WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'metrics')
\gexec
ALTER ROLE metrics LOGIN PASSWORD :'pw';
GRANT pg_monitor TO metrics;
SQL
umask 027
printf 'DATA_SOURCE_NAME=%s\n' "postgresql://metrics:$PGPASS@127.0.0.1:5432/postgres?sslmode=disable" > /etc/default/postgres_exporter
chown root:prometheus /etc/default/postgres_exporter
chmod 640 /etc/default/postgres_exporter
install -m 644 /tmp/postgres_exporter.service /etc/systemd/system/postgres_exporter.service

# --- alloy: install the config now carrying the metrics pipeline ---
install -m 644 /tmp/alloy.config /etc/alloy/config.alloy

# --- grafana provisioning ---
install -m 640 -o root -g grafana /tmp/grafana-prometheus-datasource.yaml /etc/grafana/provisioning/datasources/prometheus.yaml
install -m 640 -o root -g grafana /tmp/grafana-dashboards.yaml            /etc/grafana/provisioning/dashboards/guru.yaml
install -m 640 -o root -g grafana /tmp/grafana-alerting.yaml              /etc/grafana/provisioning/alerting/guru.yaml
install -d -o grafana -g grafana -m 755 /var/lib/grafana/dashboards
install -m 644 -o grafana -g grafana /tmp/guru-overview.json /var/lib/grafana/dashboards/guru-overview.json

rm -f /tmp/prometheus.yml /tmp/prometheus.service /tmp/postgres_exporter.service /tmp/alloy.config \
      /tmp/grafana-prometheus-datasource.yaml /tmp/grafana-dashboards.yaml /tmp/grafana-alerting.yaml /tmp/guru-overview.json

# --- start everything ---
systemctl daemon-reload
systemctl enable --quiet --now prometheus postgres_exporter
for i in $(seq 1 40); do curl -sf http://127.0.0.1:9090/-/ready >/dev/null && break; sleep 0.5; done
systemctl restart alloy grafana-server
for i in $(seq 1 60); do curl -sf http://127.0.0.1:3001/api/health >/dev/null && break; sleep 0.5; done

echo "=== status ==="
systemctl is-active prometheus postgres_exporter alloy grafana-server
echo "=== postgres_exporter pg_up ==="; curl -sf http://127.0.0.1:9187/metrics | grep -E '^pg_up ' || echo 'pg_up not present yet'
REMOTE
