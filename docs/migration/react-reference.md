# S0.2 — Isolated React reference

Reference revision: `0757f439681b8b280b9328cd1d8dd28463d22a03`. The migration
inventory commit adds documentation only. The API, migrations, React source,
contracts and package versions match the reference revision.

## Reproduction

Run in the `migration/rust-frontend-baseline` worktree. Use a disposable,
loopback-only database and the current API. The existing browser scripts create
synthetic accounts and projects themselves. Do not copy production data or
provider credentials. The normal Docker Compose setup is documented in
[TECH.md](../TECH.md). On the local host, Docker is unavailable, so PostgreSQL
16's native tools were used:

```sh
pg_bin=/usr/lib/postgresql/16/bin
pg_dir=$(mktemp -d /tmp/guru-rust-s02-pg.XXXXXX)
"$pg_bin/initdb" -D "$pg_dir" -U guru --auth-local=trust --auth-host=trust --no-locale --encoding=UTF8
"$pg_bin/pg_ctl" -D "$pg_dir" -l "$pg_dir/postgres.log" -o '-h 127.0.0.1 -p 55496' -w start
"$pg_bin/createdb" -h 127.0.0.1 -p 55496 -U guru guru_rust_web_e2e
```

Install and build from the worktree root:

```sh
pnpm install --frozen-lockfile
cargo build --locked -p guru-api
pnpm --filter @guru/web exec playwright install --with-deps chromium
```

On the local host the existing shared Cargo target was reused, with
`CARGO_TARGET_DIR=/tmp/guru-inbox-cargo`, `CARGO_INCREMENTAL=0` and
`CARGO_BUILD_JOBS=3`, under `/tmp/guru-inbox-cargo.lock`. Chromium was already
installed, but some shared libraries were missing from the host. A previously
extracted Ubuntu Chromium dependency set at
`/tmp/guru-ci-browser-deps/root/usr/lib/x86_64-linux-gnu` was used through
`LD_LIBRARY_PATH` for the local Playwright process. With the normal Playwright
system dependency installation, this override is unnecessary.

Run the API and React frontend in separate terminals. Use the actual target path
from the build. The fresh API environment contains no inherited provider
credentials:

```sh
env -i PATH="$PATH" \
  DATABASE_URL=postgres://guru@127.0.0.1:55496/guru_rust_web_e2e \
  GURU_BIND=127.0.0.1:58137 GURU_ALLOW_SIGNUP=true GURU_COOKIE_SECURE=false \
  target/debug/guru-api serve
```

```sh
GURU_API_URL=http://127.0.0.1:58137 \
  GURU_BUILD_ID=0757f439681b-react-reference \
  pnpm --filter @guru/web dev --host 127.0.0.1 --port 5187 --strictPort
```

Verify the API health/readiness and same-origin proxy before running both
unmodified browser scripts. Keep `TMPDIR` pointed to a dedicated evidence folder
so the gate journey's JSON report can be retained:

```sh
curl -fsS http://127.0.0.1:58137/healthz
curl -fsS http://127.0.0.1:58137/readyz
curl -fsS http://127.0.0.1:5187/healthz
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5187 pnpm --filter @guru/web test:journeys
GURU_JOURNEY_ORIGIN=http://127.0.0.1:5187 pnpm --filter @guru/web test:unit-economics-autosave
```

When finished, stop the test frontend and API, then stop only the isolated
PostgreSQL instance with `"$pg_bin/pg_ctl" -D "$pg_dir" -m fast -w stop`.

## Run results

Executed 2026-12-22 in the isolated local stack; both unmodified suites exited
with status 0. The API build completed in 6m 16s. All 125 database migrations
succeeded, direct and proxied health checks and `/readyz` returned `ok`. The
database was empty before the tests and contained two synthetic projects and
zero OAuth accounts afterward. All test services were stopped after
verification. PR #329 was merged during the run
(`501256601dbd09c73eefcf7b9fad635b1eedfbd9`); its change is documentation only,
and the executable reference tree is identical to `0757f439681b`.

| Test                           | Result                                                                                                                                                                                  |
| ------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `test:journeys`                | PASS: 25 gate checks, 4 history checks, 6 scripted selector actions, 0 manual actions, 5 product-selection writes, 0 business writes, no page errors. 222,851 ms elapsed in the script. |
| `test:unit-economics-autosave` | PASS: immediate reload, concurrent-tab conflict and draft recovery, retry after failed request, newer edit preserved during an in-flight response.                                      |

Environment: Rust 1.100.1, Node 22.22.3, pnpm 12.23.0, Vite 6.4.6, Playwright
1.66.0, Chromium 160.0.8195.19, PostgreSQL 16.16. Gate journeys used 1440 × 900
viewport and the autosave suite used Playwright's default viewport.

Evidence retained on the shared host in
`/var/lib/rex/projects/guru-rust-baseline-evidence/S0.2/`:

- `environment.txt`, `api-build.log`, `postgres-init.log`, `api.log`, `web.log`,
  and `database-summary.txt` record setup and the disposable fixture.
- `gate-journeys.log` and `guru-gate-journeys-gFFolP/results.json` contain all
  checks and scope/reload/history evidence. SHA-256 of `results.json`:
  `18151a848aa7bd68ffbe7814166f5a787346e631c30e5baa0d146ce7609d292f`.
- `unit-economics-autosave.log` contains all four scenario results. SHA-256:
  `339c51d7efd159533a9f6d3bc58ff63536f9c733a9b0a341e2a9727a4bac493a`.

These are the existing React behavior baselines. S0.3 will capture deterministic
desktop/narrow and light/dark screenshots, production-style bundle sizes, and
browser performance measurements. Paired React/Rust visual verification begins
when the relevant Rust UI exists.
