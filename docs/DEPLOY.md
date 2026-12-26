# Deployment

Production runs on one VPS (`13.140.172.130`, Ubuntu 24.04) that also hosts
other apps (nika-bank: nginx, pm2, PostgreSQL 16). GURU adds only its own pieces
and never edits theirs.

| Piece     | Where                                                                                                                                       |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust web  | `https://guru.shamiladze.com` → nginx serves `/var/www/guru-rust` (active versioned release)                                                |
| React web | `https://old.guru.shamiladze.com` → nginx serves `/var/www/guru`                                                                            |
| API       | `https://guru-api.shamiladze.com` → nginx → `127.0.0.1:8081` → systemd `guru-api` (user `guru`)                                             |
| Binary    | `/opt/guru/bin/guru-api`, built on the server from `/opt/guru/src`                                                                          |
| Config    | `/etc/guru/guru.env` (root:guru 640): `DATABASE_URL`, `GURU_BIND`, `GURU_ALLOW_SIGNUP=true`, `GURU_COOKIE_SECURE=true`, `GURU_CORS_ORIGINS` |
| Database  | native PostgreSQL 16, role and database `guru` (password only in `guru.env`)                                                                |
| nginx     | `/etc/nginx/sites-available/guru` (from `deploy/nginx-guru.conf`; certbot edits the live file)                                              |
| TLS       | certbot `--nginx` for both domains                                                                                                          |

Migrations run automatically when the API starts.

## Deploy

```bash
just deploy
```

Same as `./deploy/deploy.sh`: builds the web app locally with
`VITE_API_URL=https://guru-api.shamiladze.com`, uploads the source, builds the
API on the server (`cargo build --release --locked`), restarts `guru-api`,
checks `/readyz`, then uploads the web build (always as `root:root`, directories
`755`, files `644`, whatever the local umask, so nginx can read it). Needs SSH
key access as root (`GURU_HOST` overrides the target). The server links the
release binary with **mold** when it is installed (`apt install mold`; ~10s
faster per deploy, measured) and falls back to the default linker otherwise —
set server-side via `RUSTFLAGS` in `deploy.sh`, not committed to
`.cargo/config`, so local/dev builds are untouched. Switching linker invalidates
`target/` once (a full rebuild), so keep it consistent.

### Independent Rust frontend release

A successful `Rust web` workflow on a push to `main` publishes that commit’s
verified production-origin build to `guru.shamiladze.com`. It uploads the same
prepared artifact that passed static smoke and release verification. The server
checks that the uploaded commit is still at the head of `main` before switching
the active release. Re-running an already published commit preserves a manual
rollback.

The `guru-rust-production` GitHub environment allows deployments from `main`.
Set `GURU_DEPLOY_KEY` to a dedicated Ed25519 private key and `GURU_KNOWN_HOSTS`
to the server's pinned SSH host key. On the host, run
`sudo bash deploy/setup-rust-web-ci.sh /path/to/deployment-key.pub` to install
the root-owned receiver and limit the deployment account to receiving a verified
static release. Rotate the key by replacing the environment secret and rerunning
the setup with its matching public key.

Use the following commands after verifying the intended Rust build.

```bash
just deploy-rust-web
deploy/deploy-rust-web.sh status
deploy/deploy-rust-web.sh rollback
deploy/deploy-rust-web.sh rollback <build-id>
deploy/deploy-rust-web.sh rollback react
```

The default command builds a release-mode Trunk artifact with the production API
origin, prepares a SHA-256 file manifest, stages the complete directory over SSH
and verifies the manifest, HTML assets, integrity attributes and embedded build
ID on the server. It then atomically switches the `/var/www/guru-rust` symlink
to a verified directory in `/var/www/guru-rust-releases`. The previous
activation is recorded durably, and publication and rollback share a server-side
lock. Builds with reused IDs and changed contents or conflicting asset
fingerprints are rejected. The frontend command does not restart the API.

The previous activation can be restored by ID or by the recorded predecessor.
Rollback to `react` activates a directory containing retained immutable assets
and no entry HTML/version; nginx redirects navigation to the old React host.
Retained Rust assets are hardlinked into the active release, including the
fallback directory, to serve older open tabs while using shared disk space. The
existing React deploy similarly retains its previous hashed `/assets/` files.
Monitor storage usage and explicitly plan any retirement of releases and their
assets after the supported old-tab lifetime.

The nginx snippets are `deploy/nginx-guru-rust.conf` and
`deploy/nginx-guru-react.conf`. They serve deep links, give HTML and versions
fresh cache policies, preserve original-domain React chunk access, serve missing
static files as 404, and enable gzip for WASM on the Rust host. First-time setup
installs them under `/etc/nginx/snippets/` and creates the old host HTTP server
from `deploy/nginx-guru-old.conf`. On an existing server, keep the
Certbot-managed TLS and API server configuration, replace the frontend roots and
locations with the corresponding snippet includes, and run `nginx -t` before
reloading. The existing deploy command preserves its Certbot-edited site files.
Both origins need credentialed API CORS as specified in the migration plan.

Local release tests use temporary directories and perform no network upload.

```bash
PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s deploy/tests -v
```

Run the browser rollback check against a disposable API and temporary release
store. Build React and Rust with a same-origin API proxy. Serve both on the same
loopback hostname at separate ports so the test session cookie is shared. Apply
the Rust nginx snippet to the temporary deployment, pointing its Rust and React
roots at the temporary release store and local React bundle, and changing the
React fallback redirect to the local React origin.

```bash
stage=$(mktemp -d)
python3 deploy/rust-web-release.py prepare apps/web-rs/dist "$stage/prepared"
python3 deploy/rust-web-release.py --root "$stage/www" publish "$stage/prepared"
GURU_ROLLBACK_ROOT="$stage/www" \
  GURU_ROLLBACK_RUST_ORIGIN=http://127.0.0.1:5188 \
  GURU_ROLLBACK_REACT_ORIGIN=http://127.0.0.1:5187 \
  pnpm --filter @guru/web test:rust-release-rollback
```

The check signs in through Rust, opens a seeded product's Unit Economics block,
activates the React fallback, and confirms that the same URL, account and
selected product work on both frontends. It checks retained WASM assets and
restores the previous Rust release.

### Новая версия

Every web build gets a unique id (`<commit>-<build time>`, or `GURU_BUILD_ID`),
compiled into the bundle and written to `apps/web/dist/version.json`
(`{"build": "<id>"}`). Two builds of the same commit still differ, so every
deploy counts.

An open tab (production builds only, `components/new-version.tsx`) reads
`/version.json?t=<now>` with `cache: "no-store"` right away, every 30 s while
visible, on return to the tab, on focus and when the network is back. A
readable, different id (or a failed lazy chunk, `vite:preloadError`) shows the
dialog «Доступна новая версия GURU». The dialog cannot be closed (no Escape, no
backdrop click; the app under it is `inert`). «Обновить» waits ~0.7 s for
debounced autosaves to start, then for every save in flight (`useIsMutating`),
then reloads; `index.html` is `no-cache`, so the reload gets the new build. A
network error, an HTTP error or a body that is not the JSON above (e.g. the SPA
fallback before the first deploy with this file) never shows the dialog.

The Rust frontend follows the same manifest and dialog contract. The typed API
client tracks pending writes across its clones until each response body has been
consumed or the request is cancelled. This lets the reload wait for active saves
and gives debounced forms their grace period to start a save.

`deploy.sh` uploads `version.json` after `index.html` and the assets, so a tab
never sees the new id before the new files are served.

## First-time setup

`deploy/setup-server.sh` (idempotent; run once as root on the server): build
tools, rustup, `guru` system user, directories, Postgres role/database with a
generated password, `/etc/guru/guru.env`. Then `just deploy`, then HTTPS:

```bash
ssh root@13.140.172.130 certbot --nginx -d guru.shamiladze.com -d guru-api.shamiladze.com -d old.guru.shamiladze.com
```

## Accounts

Open signup is enabled in production (decision 2026-12-05): anyone can register
at the site. No email verification and no rate limiting yet. To turn signup off,
set `GURU_ALLOW_SIGNUP=false` in `/etc/guru/guru.env` and
`systemctl restart guru-api`.

A user can also be created on the server (prompts for the password):

```bash
ssh -t root@13.140.172.130 'set -a; . /etc/guru/guru.env; set +a; /opt/guru/bin/guru-api create-user --email you@example.com --name "Имя"'
```

## Operations

- Logs: `journalctl -u guru-api -f` (JSON).
- Log store: Loki + Grafana Alloy (Grafana apt repo), installed by
  `deploy/setup-logging.sh` (idempotent, run from your machine). Alloy reads the
  `guru-api` journal and pushes to Loki with labels `job="guru-api"`, `host`,
  `level`; Loki keeps 30 days in `/var/lib/loki`. Configs: `deploy/loki.yaml` →
  `/etc/loki/config.yml`, `deploy/alloy.config` → `/etc/alloy/config.alloy`. All
  listen on 127.0.0.1 only (Loki `:3100`/`:9096`, Alloy UI `:12345`).
- Grafana (same script): `127.0.0.1:3001` (`:3000` is nika-bank's), settings in
  the systemd drop-in `deploy/grafana.conf`, Loki datasource provisioned from
  `deploy/grafana-datasources.yaml`. User `admin`; the password is generated
  once into `/etc/grafana/admin-password` (root:grafana 640) and re-applied on
  every run of the script. Sign-up and anonymous access are off. Open it through
  an SSH tunnel, then go to `http://localhost:3001` → Explore →
  `{job="guru-api"}`:

  ```bash
  ssh -N -L 3001:127.0.0.1:3001 -L 3100:127.0.0.1:3100 root@13.140.172.130
  ```

  ```bash
  ssh root@13.140.172.130 cat /etc/grafana/admin-password
  ```

- Metrics & alerts: Prometheus (local store, `127.0.0.1:9090`, remote-write
  receiver, 30-day retention) + `postgres_exporter` (`127.0.0.1:9187`, read-only
  `metrics` role with `pg_monitor`, credential in
  `/etc/default/postgres_exporter`), installed by `deploy/setup-metrics.sh`
  (idempotent). Alloy also collects host metrics (built-in node exporter +
  systemd collector) and scrapes the exporter, remote-writing to Prometheus —
  see the metrics block appended to `deploy/alloy.config`. Grafana (same tunnel
  as above) has a **Prometheus** datasource, the **GURU → Server overview**
  dashboard (folder `GURU`), and 6 alert rules in folder `GURU`: disk >85%,
  memory <10%, swap >512MB, `guru-api` down, Postgres down, Postgres
  connections >80. Files: `deploy/prometheus.{yml,service}`,
  `deploy/postgres_exporter.service`,
  `deploy/grafana-prometheus-datasource.yaml`,
  `deploy/grafana-dashboards.yaml` + `deploy/dashboards/guru-overview.json`,
  `deploy/grafana-alerting.yaml`. **Alert delivery is not wired yet** — rules
  fire into Grafana's default policy with no contact point; add a Telegram or
  email contact point + notification policy (in `deploy/grafana-alerting.yaml`
  or the Grafana UI) to actually get notified.
- Board notifications (2026-12-13): changes on the GitHub project board "Guru"
  (`users/asyncfinkd/projects/5`) go to the Telegram group «Guru Board ·
  Notifications» via bot `@guru_board_notify_bot`. The board is user-owned, so
  GitHub sends no webhook for it: systemd timer `guru-board-notify.timer` runs
  `deploy/board-notify.mjs` (→ `/usr/local/lib/guru/board-notify.mjs`, Node from
  the system) every 30 seconds as user `guru`; it diffs the board with the last
  snapshot in `/var/lib/guru-board-notify/snapshot.json` and sends status,
  field, title, open/closed, assignee, label, archive and add/remove changes,
  plus new comments on board issues and PRs (author and the first 300
  characters; edits are not sent; up to 10 new comments per item per run). The
  first run only saves the snapshot; a failed Telegram send keeps the old
  snapshot, so the change is sent again on the next run. Installed by
  `deploy/setup-board-notify.sh` (idempotent, run from your machine). Secrets
  only in `/etc/guru/board-notify.env` (root:guru 640): `PROJECT_TOKEN` (classic
  PAT, `read:project`), `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`; the script
  creates the file empty and starts the timer only once all three are set. To
  fill it, run `deploy/board-notify-secrets.sh`: it asks on the server (hidden
  input) for the GitHub token and the bot token, checks the token can read the
  board, finds the group's chat id from the bot's `getUpdates`, writes the file
  and starts the timer. Logs `journalctl -u guru-board-notify`; schedule
  `systemctl list-timers guru-board-notify.timer`; to stop,
  `systemctl disable --now guru-board-notify.timer`.
- Status: `systemctl status guru-api`; health
  `curl http://127.0.0.1:8081/readyz`.
- SSH (server-wide, 2026-12-05): key-only.
  `/etc/ssh/sshd_config.d/00-hardening.conf` sets `PasswordAuthentication no`,
  `KbdInteractiveAuthentication no`, `PermitRootLogin prohibit-password`; it is
  first in the include order, so it wins over `50-cloud-init.conf`. One key in
  `/root/.ssh/authorized_keys`: add a second (backup) key there; without SSH,
  use the hosting provider's VNC console. fail2ban jail `sshd`
  (`/etc/fail2ban/jail.d/sshd.local`): 5 failures in 10 min → 1 h ban, growing
  for repeat offenders; `fail2ban-client status sshd`, unban with
  `fail2ban-client set sshd unbanip <ip>`.
- Backups: nightly `pg_dump -Fc` via systemd timer `guru-backup.timer` (03:30
  Asia/Tbilisi, `Persistent=true`), installed by `deploy/setup-backups.sh`
  (script `deploy/backup-db.sh` → `/usr/local/bin/guru-backup-db`, units
  `deploy/guru-backup.{service,timer}`). Dumps go to
  `/var/backups/guru/guru-<UTC-timestamp>.dump` (root:root 640), verified with
  `pg_restore -l`, kept 30 days. Logs: `journalctl -u guru-backup`; run on
  demand `systemctl start guru-backup.service`; schedule
  `systemctl list-timers guru-backup.timer`. Copy a dump off the server with
  `scp`; no off-site rotation yet.
