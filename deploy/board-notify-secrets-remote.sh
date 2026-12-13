#!/usr/bin/env bash
# Runs on the server (as root), started by deploy/board-notify-secrets.sh.
# Asks for the two tokens (hidden), finds the Telegram group's chat id, writes
# /etc/guru/board-notify.env (root:guru 640) and starts guru-board-notify.timer.
# Tokens never appear in arguments, output or logs.
set -euo pipefail

ENV=/etc/guru/board-notify.env
GROUP_TITLE="Guru Board · Notifications"
BOT_USERNAME="guru_board_notify_bot"

read -rsp "GitHub token (classic PAT, read:project): " PAT
echo
printf 'header = "Authorization: bearer %s"\n' "$PAT" |
  curl -fsS -K - -H "Content-Type: application/json" \
    -d '{"query":"{ user(login: \"asyncfinkd\") { projectV2(number: 5) { title } } }"}' \
    https://api.github.com/graphql |
  grep -q '"title":"Guru"' || {
  echo "This GitHub token cannot read the Guru board."
  exit 1
}
echo "GitHub token OK."

read -rsp "Telegram bot token (from BotFather): " BOT
echo
CHAT=""
for _ in 1 2 3; do
  UPDATES=$(printf 'url = "https://api.telegram.org/bot%s/getUpdates"\n' "$BOT" | curl -fsS -K -) || {
    echo "Telegram rejected the bot token."
    exit 1
  }
  CHAT=$(GROUP_TITLE="$GROUP_TITLE" node -e '
    const updates = JSON.parse(require("fs").readFileSync(0, "utf8")).result || [];
    let id = "";
    for (const u of updates)
      for (const m of [u.message, u.edited_message, u.my_chat_member, u.chat_member])
        if (m && m.chat && m.chat.title === process.env.GROUP_TITLE) id = String(m.chat.id);
    process.stdout.write(id);
  ' <<<"$UPDATES")
  [ -n "$CHAT" ] && break
  echo "Group not found yet. In Telegram, send /start@$BOT_USERNAME in «$GROUP_TITLE», then press Enter."
  read -r _
done
[ -n "$CHAT" ] || {
  echo "Could not find the group's chat id."
  exit 1
}
echo "Group chat id: $CHAT"

TMP=$(mktemp /etc/guru/.board-notify.XXXXXX)
printf 'PROJECT_TOKEN=%s\nTELEGRAM_BOT_TOKEN=%s\nTELEGRAM_CHAT_ID=%s\n' "$PAT" "$BOT" "$CHAT" >"$TMP"
unset PAT BOT
chown root:guru "$TMP"
chmod 640 "$TMP"
mv "$TMP" "$ENV"

systemctl enable --now guru-board-notify.timer
systemctl start guru-board-notify.service
journalctl -u guru-board-notify -n 3 --no-pager -o cat
