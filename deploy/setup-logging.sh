#!/usr/bin/env bash
# Idempotent: install Loki, Grafana Alloy and Grafana from the Grafana apt repo; ship guru-api logs to Loki.
# Run from the repo root on your machine: deploy/setup-logging.sh
# Env: GURU_HOST (default root@13.140.172.130)
# All listen on 127.0.0.1 only (Loki :3100/:9096, Alloy UI :12345, Grafana :3001); no firewall change.
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

scp -q deploy/loki.yaml deploy/alloy.config deploy/grafana.conf deploy/grafana-datasources.yaml "$HOST:/tmp/"
ssh "$HOST" 'set -euo pipefail
  if [ ! -f /etc/apt/keyrings/grafana.gpg ]; then
    install -d -m 755 /etc/apt/keyrings
    curl -fsSL https://apt.grafana.com/gpg.key | gpg --dearmor -o /etc/apt/keyrings/grafana.gpg
  fi
  echo "deb [signed-by=/etc/apt/keyrings/grafana.gpg] https://apt.grafana.com stable main" \
    > /etc/apt/sources.list.d/grafana.list
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq loki alloy grafana >/dev/null

  install -d -o loki -g nogroup -m 750 /var/lib/loki
  install -m 644 /tmp/loki.yaml /etc/loki/config.yml
  install -m 644 /tmp/alloy.config /etc/alloy/config.alloy
  install -d -m 755 /etc/systemd/system/grafana-server.service.d
  install -m 644 /tmp/grafana.conf /etc/systemd/system/grafana-server.service.d/guru.conf
  install -m 640 -o root -g grafana /tmp/grafana-datasources.yaml /etc/grafana/provisioning/datasources/guru.yaml
  rm -f /tmp/loki.yaml /tmp/alloy.config /tmp/grafana.conf /tmp/grafana-datasources.yaml

  # Grafana admin password: generated once, kept only on the server.
  if [ ! -f /etc/grafana/admin-password ]; then
    (umask 027; head -c 32 /dev/urandom | base64 | tr -dc "A-Za-z0-9" | head -c 24 > /etc/grafana/admin-password)
    chown root:grafana /etc/grafana/admin-password
  fi

  # Alloy reads the journal; UI on localhost only; no usage reporting.
  usermod -aG systemd-journal alloy
  sed -i "s|^CUSTOM_ARGS=.*|CUSTOM_ARGS=\"--server.http.listen-addr=127.0.0.1:12345 --disable-reporting\"|" /etc/default/alloy

  systemctl daemon-reload
  systemctl enable --quiet loki alloy grafana-server
  systemctl restart loki
  for i in $(seq 1 40); do curl -sf http://127.0.0.1:3100/ready >/dev/null && break; sleep 0.5; done
  systemctl restart alloy grafana-server
  for i in $(seq 1 60); do curl -sf http://127.0.0.1:3001/api/health >/dev/null && break; sleep 0.5; done
  # GF_SECURITY_ADMIN_PASSWORD__FILE only applies when the database is created, so always enforce it.
  sudo -u grafana /usr/share/grafana/bin/grafana cli --homepath /usr/share/grafana --config /etc/grafana/grafana.ini \
    admin reset-admin-password --password-from-stdin cfg:default.paths.data=/var/lib/grafana \
    < /etc/grafana/admin-password >/dev/null
  curl -sf -o /dev/null -u "admin:$(cat /etc/grafana/admin-password)" http://127.0.0.1:3001/api/user && echo "grafana admin password set"
  curl -sf http://127.0.0.1:3100/ready && echo " loki ready"
  systemctl is-active alloy grafana-server
'
