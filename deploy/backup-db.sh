#!/usr/bin/env bash
# Nightly GURU database backup. Installed to /usr/local/bin/guru-backup-db,
# run by the guru-backup.service / guru-backup.timer systemd units (run as root).
# Writes a custom-format pg_dump to /var/backups/guru, verifies it, then prunes
# dumps older than the retention window.
set -euo pipefail

set -a; . /etc/guru/guru.env; set +a

dir=/var/backups/guru
retention_days=30

install -d -m 750 "$dir"
ts=$(date -u +%Y%m%d-%H%M%SZ)
out="$dir/guru-$ts.dump"
tmp="$out.partial"

# Dump to a .partial file first, so a crash never leaves a half-written .dump.
pg_dump -Fc "$DATABASE_URL" -f "$tmp"
pg_restore -l "$tmp" >/dev/null   # fail loudly if the archive is unreadable
mv "$tmp" "$out"
chmod 640 "$out"

# Retention: drop old dumps and any stale partials.
find "$dir" -name 'guru-*.dump' -type f -mtime "+$retention_days" -delete
find "$dir" -name 'guru-*.dump.partial' -type f -mmin +180 -delete

echo "backup ok: $out ($(du -h "$out" | cut -f1)); kept $(ls -1 "$dir"/guru-*.dump | wc -l) dump(s), ${retention_days}d retention"
