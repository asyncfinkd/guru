<p align="center">
  <img src="docs/mockups/00-hero.png" alt="ГУРУ — marketing operating system" width="100%">
</p>

<p align="center">
  <b>A marketing operating system for small businesses.</b><br>
  It walks a project from «where are we now?» to «what will next month bring?» in seven gates,
  and lets no step count as done without evidence.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-axum%20·%20sqlx-173b2f?logo=rust&logoColor=white">
  <img alt="Leptos" src="https://img.shields.io/badge/Leptos-WebAssembly-173b2f?logo=webassembly&logoColor=white">
  <img alt="PostgreSQL" src="https://img.shields.io/badge/PostgreSQL-86%20migrations-173b2f?logo=postgresql&logoColor=white">
  <img alt="API" src="https://img.shields.io/badge/OpenAPI-324%20operations-173b2f?logo=openapiinitiative&logoColor=white">
  <img alt="Yandex" src="https://img.shields.io/badge/Яндекс-Директ%20·%20Метрика%20·%20Вебмастер-173b2f">
</p>

---

## Why GURU

Most small-business marketing fails quietly: ads start before the analytics goal
works, leads go missing between the form and the CRM, and «it got better» is a
feeling, not a number. GURU fixes the **order of questions** and checks each
answer against **real data** from Yandex and the CRM.

- **Evidence-first.** Choosing a tool isn't evidence that it works. A
  Direct-attributed sale isn't a payment. An unknown number stays unknown and
  never becomes 0.
- **Gated.** Each gate's readiness is computed from its blocks, and the
  Navigator always points to the next missing step.
- **Measured.** Every change gets a hypothesis, a check date and a before/after
  comparison over matching periods.
- **Learning.** Forecasts are built from your own facts, not market averages,
  and corrected by how far off the last one was.

## The seven gates

|   #   | Gate                                     | Answers                                       | Produces                                                          |
| :---: | ---------------------------------------- | --------------------------------------------- | ----------------------------------------------------------------- |
| **0** | Точка отсчёта · Starting point           | Who are we, what do we sell, what's the goal? | Catalog, strategy records, baseline, confirmed keywords           |
| **1** | Аналитика · Analytics                    | Is there demand, and what can a lead cost?    | Phrases + frequency, competitors, unit economics, **allowed CPL** |
| **2** | Готовность к трафику · Traffic readiness | Will a click turn into a counted lead?        | Metrika counter/goal, Webmaster, legal pages, CRM reconciliation  |
| **3** | Реализация · Implementation              | What do we say, and where?                    | Messages, 5A content system, Search / РСЯ / VK campaigns          |
| **4** | Оценка и оптимизация · Evaluation        | Did it work in money, not clicks?             | Period snapshots, business links, ДРР, decisions, change journal  |
| **5** | Стратегия и прогноз · Forecasting        | What happens next month?                      | 5A funnel from facts, scenarios, probability, learning loop       |
| **6** | Отчёты и журнал · Reports                | What did we do, and what changed?             | Baseline checkpoints, plan / forecast / fact, task journal        |

## A look inside

> Concept mockups built with the app's real design tokens. The business and its
> numbers are made up.

|                   Navigator: the next step, always                   |                  Traffic readiness: proved, not assumed                  |
| :------------------------------------------------------------------: | :----------------------------------------------------------------------: |
|      <img src="docs/mockups/01-navigator.png" alt="Navigator">       | <img src="docs/mockups/02-traffic.png" alt="Gate 2 · Traffic readiness"> |
|                **Before / after, in the dark theme**                 |                        **5A forecast from facts**                        |
| <img src="docs/mockups/03-evaluation.png" alt="Gate 4 · Evaluation"> |  <img src="docs/mockups/04-forecasting.png" alt="Gate 5 · Forecasting">  |

## Architecture

```mermaid
flowchart LR
  web["apps/web-rs<br/>Leptos WASM SPA"] -- "typed Rust client" --> http
  subgraph api["apps/api · one Rust binary"]
    http["crates/http<br/>axum + OpenAPI"] --> domain["crates/domain<br/>pure business logic"]
    http --> db["crates/db<br/>sqlx repositories"]
    http --> integ["crates/integrations<br/>Yandex · site checks"]
    jobs["crates/jobs<br/>Postgres queue"] --> integ
  end
  db --> pg[("PostgreSQL")]
  integ --> yandex["Яндекс Директ · Метрика<br/>Вебмастер · Wordstat"]
```

**Leptos and Axum · OpenAPI-generated clients**

```
apps/api            Rust binary (serve | migrate | openapi | create-user)
apps/web-rs         Leptos SPA (Rust/WASM, Trunk)
crates/domain       pure business logic: gates, readiness, evaluation, forecasting
crates/db           Postgres pool, migrations, repositories
crates/http         axum routes, errors, OpenAPI
crates/integrations Yandex OAuth + APIs, site and legal-page checks
crates/jobs         background job runner
crates/auth         passwords, session tokens
packages/api-client generated TS client (do not edit schema.d.ts)
packages/content    Russian UI strings and methodology content
```

## Run locally

Install Rust with the `wasm32-unknown-unknown` target, Node 22, pnpm, Docker,
and the pinned [Trunk tooling](docs/TECH.md#frontend--rust).

```bash
cp .env.example .env
docker compose up -d --wait postgres
pnpm install
cargo run -p guru-api -- serve       # API terminal
(cd apps/web-rs && node scripts/trunk.mjs serve) # frontend terminal, http://127.0.0.1:5187
```

Registration is enabled by `.env`. With [`just`](https://github.com/casey/just):
`just dev`, `just test`, `just lint`, `just gen`.

Run `cargo test --workspace` with a disposable `DATABASE_URL`. Release tooling
has [local Python tests](docs/DEPLOY.md#release-verification). After changing an
endpoint, run `pnpm gen` to update the OpenAPI contract and generated clients.

The verified Rust build publishes automatically from `main`. The pinned React
reference, historical browser tests, and retained rollback release are
documented in [docs/DEPLOY.md](docs/DEPLOY.md#historical-react-reference). The
migration checklist is in [PLAN.MD](PLAN.MD).

## Documentation

| Start here                                                 |                                                     |
| ---------------------------------------------------------- | --------------------------------------------------- |
| [docs/README.md](docs/README.md)                           | Reading order and glossary (RU ↔ EN)                |
| [docs/domain/](docs/domain/00-gates-overview.md)           | The methodology, gate by gate, with formulas        |
| [docs/TECH.md](docs/TECH.md)                               | Stack and engineering rules (**binding**)           |
| [docs/integrations/yandex.md](docs/integrations/yandex.md) | OAuth, data sources, error codes                    |
| [docs/DEPLOY.md](docs/DEPLOY.md)                           | Server, nginx, backups, Grafana / Prometheus / Loki |

## Project maintenance

GURU is available under the [MIT License](LICENSE). Send vulnerability reports
through the private channel described in [SECURITY.md](SECURITY.md).

Run [Release Please](.github/workflows/release-please.yml) manually in GitHub
Actions. Select `prepare` to open a release pull request and update the
[changelog](CHANGELOG.md). After you merge that pull request, select `publish`
to create the next tag and GitHub release. GitHub may ask a maintainer to
approve CI runs on the bot-created pull request.
