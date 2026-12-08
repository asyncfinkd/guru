#!/usr/bin/env bash
# Idempotent: install the nightly database backup (script + systemd timer).
# Run from the repo root on your machine: deploy/setup-backups.sh
# Env: GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

scp -q deploy/backup-db.sh deploy/guru-backup.service deploy/guru-backup.timer "$HOST:/tmp/"
ssh "$HOST" 'set -euo pipefail
  install -m 755 /tmp/backup-db.sh /usr/local/bin/guru-backup-db
  install -m 644 /tmp/guru-backup.service /etc/systemd/system/guru-backup.service
  install -m 644 /tmp/guru-backup.timer   /etc/systemd/system/guru-backup.timer
  rm -f /tmp/backup-db.sh /tmp/guru-backup.service /tmp/guru-backup.timer
  install -d -m 750 /var/backups/guru
  systemctl daemon-reload
  systemctl enable --now guru-backup.timer
  systemctl list-timers guru-backup.timer --no-pager
'
