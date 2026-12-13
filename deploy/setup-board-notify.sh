#!/usr/bin/env bash
# Idempotent: install the project-board → Telegram notifier (script + systemd timer).
# Run from the repo root on your machine: deploy/setup-board-notify.sh
# Env: GURU_HOST (default root@13.140.172.130)
#
# Tokens live only in /etc/guru/board-notify.env on the server (root:guru 640).
# The first run creates it empty; fill it in, then run this script again to start the timer.
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

scp -q deploy/board-notify.mjs deploy/guru-board-notify.service deploy/guru-board-notify.timer "$HOST:/tmp/"
ssh "$HOST" 'set -euo pipefail
  install -d -m 755 /usr/local/lib/guru
  install -m 644 /tmp/board-notify.mjs /usr/local/lib/guru/board-notify.mjs
  install -m 644 /tmp/guru-board-notify.service /etc/systemd/system/guru-board-notify.service
  install -m 644 /tmp/guru-board-notify.timer   /etc/systemd/system/guru-board-notify.timer
  rm -f /tmp/board-notify.mjs /tmp/guru-board-notify.service /tmp/guru-board-notify.timer
  ENV=/etc/guru/board-notify.env
  if [ ! -f "$ENV" ]; then
    printf "PROJECT_TOKEN=\nTELEGRAM_BOT_TOKEN=\nTELEGRAM_CHAT_ID=\n" > "$ENV"
    chown root:guru "$ENV"
    chmod 640 "$ENV"
  fi
  systemctl daemon-reload
  if grep -q "^PROJECT_TOKEN=." "$ENV" && grep -q "^TELEGRAM_BOT_TOKEN=." "$ENV" && grep -q "^TELEGRAM_CHAT_ID=." "$ENV"; then
    systemctl enable --now guru-board-notify.timer
    systemctl list-timers guru-board-notify.timer --no-pager
  else
    echo "Fill in $ENV (PROJECT_TOKEN, TELEGRAM_BOT_TOKEN, TELEGRAM_CHAT_ID), then run this script again."
  fi
'
