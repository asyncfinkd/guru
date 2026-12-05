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
- Status: `systemctl status guru-api`; health `curl http://127.0.0.1:8081/readyz`.
- Backups: not set up yet. Planned: nightly `pg_dump guru` copied off the server.
