# Deployment

Production runs on one VPS (`13.140.172.130`, Ubuntu 24.04) that also hosts other apps (nika-bank: nginx, pm2, PostgreSQL 16). GURU adds only its own pieces and never edits theirs.

| Piece | Where |
|---|---|
| Web | `https://guru.shamiladze.com` → nginx serves `/var/www/guru` (SPA fallback to `index.html`) |
| API | `https://guru-api.shamiladze.com` → nginx → `127.0.0.1:8081` → systemd `guru-api` (user `guru`) |
| Binary | `/opt/guru/bin/guru-api`, built on the server from `/opt/guru/src` |
| Config | `/etc/guru/guru.env` (root:guru 640): `DATABASE_URL`, `GURU_BIND`, `GURU_ALLOW_SIGNUP=true`, `GURU_COOKIE_SECURE=true`, `GURU_CORS_ORIGINS`, optional `GURU_SWAGGER=true` (Swagger UI at `/docs`, OpenAPI at `/openapi.json`; off by default) |
| Database | native PostgreSQL 16, role and database `guru` (password only in `guru.env`) |
| nginx | `/etc/nginx/sites-available/guru` (from `deploy/nginx-guru.conf`; certbot edits the live file) |
| TLS | certbot `--nginx` for both domains |

Migrations run automatically when the API starts.

## Deploy

```bash
just deploy
```

Same as `./deploy/deploy.sh`: builds the web app locally with `VITE_API_URL=https://guru-api.shamiladze.com`, uploads the source, builds the API on the server (`cargo build --release --locked`), restarts `guru-api`, checks `/readyz`, then uploads the web build. Needs SSH key access as root (`GURU_HOST` overrides the target).

## First-time setup

`deploy/setup-server.sh` (idempotent; run once as root on the server): build tools, rustup, `guru` system user, directories, Postgres role/database with a generated password, `/etc/guru/guru.env`. Then `just deploy`, then HTTPS:

```bash
ssh root@13.140.172.130 certbot --nginx -d guru.shamiladze.com -d guru-api.shamiladze.com
```

## Accounts

Open signup is enabled in production (decision 2026-12-05): anyone can register at the site. No email verification and no rate limiting yet. To turn signup off, set `GURU_ALLOW_SIGNUP=false` in `/etc/guru/guru.env` and `systemctl restart guru-api`.

A user can also be created on the server (prompts for the password):

```bash
ssh -t root@13.140.172.130 'set -a; . /etc/guru/guru.env; set +a; /opt/guru/bin/guru-api create-user --email you@example.com --name "Имя"'
```

## Operations

- Logs: `journalctl -u guru-api -f` (JSON).
- Log store: Loki + Grafana Alloy (Grafana apt repo), installed by `deploy/setup-logging.sh` (idempotent, run from your machine). Alloy reads the `guru-api` journal and pushes to Loki with labels `job="guru-api"`, `host`, `level`; Loki keeps 30 days in `/var/lib/loki`. Configs: `deploy/loki.yaml` → `/etc/loki/config.yml`, `deploy/alloy.config` → `/etc/alloy/config.alloy`. All listen on 127.0.0.1 only (Loki `:3100`/`:9096`, Alloy UI `:12345`).
- Grafana (same script): `127.0.0.1:3001` (`:3000` is nika-bank's), settings in the systemd drop-in `deploy/grafana.conf`, Loki datasource provisioned from `deploy/grafana-datasources.yaml`. User `admin`; the password is generated once into `/etc/grafana/admin-password` (root:grafana 640) and re-applied on every run of the script. Sign-up and anonymous access are off. Open it through an SSH tunnel, then go to `http://localhost:3001` → Explore → `{job="guru-api"}`:

  ```bash
  ssh -N -L 3001:127.0.0.1:3001 -L 3100:127.0.0.1:3100 root@13.140.172.130
  ```

  ```bash
  ssh root@13.140.172.130 cat /etc/grafana/admin-password
  ```
- Status: `systemctl status guru-api`; health `curl http://127.0.0.1:8081/readyz`.
- SSH (server-wide, 2026-12-05): key-only. `/etc/ssh/sshd_config.d/00-hardening.conf` sets `PasswordAuthentication no`, `KbdInteractiveAuthentication no`, `PermitRootLogin prohibit-password`; it is first in the include order, so it wins over `50-cloud-init.conf`. One key in `/root/.ssh/authorized_keys`: add a second (backup) key there; without SSH, use the hosting provider's VNC console. fail2ban jail `sshd` (`/etc/fail2ban/jail.d/sshd.local`): 5 failures in 10 min → 1 h ban, growing for repeat offenders; `fail2ban-client status sshd`, unban with `fail2ban-client set sshd unbanip <ip>`.
- Backups: not set up yet. Planned: nightly `pg_dump guru` copied off the server.
