#!/usr/bin/env bash
# Interactive: fill /etc/guru/board-notify.env and start the board notifier.
# Run from the repo root on your machine, after deploy/setup-board-notify.sh:
#   deploy/board-notify-secrets.sh
# You paste the GitHub token and the Telegram bot token on the server (hidden);
# the Telegram group's chat id is looked up from the bot's updates.
# Env: GURU_HOST (default root@13.140.172.130)
set -euo pipefail
cd "$(dirname "$0")/.."

HOST="${GURU_HOST:-root@13.140.172.130}"

scp -q deploy/board-notify-secrets-remote.sh "$HOST:/tmp/board-notify-secrets.sh"
ssh -t "$HOST" 'bash /tmp/board-notify-secrets.sh; status=$?; rm -f /tmp/board-notify-secrets.sh; exit $status'
