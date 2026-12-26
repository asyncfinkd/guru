# Guru

**Open-source marketing planning and analytics for small businesses.** Set a
business goal, prepare a campaign, and see what changed after launch. Guru keeps
campaign signals, confirmed business outcomes, and gaps in the data visible
throughout the workflow.

[Open Guru](https://guru.shamiladze.com) · [Run locally](#run-locally) ·
[Latest release](https://github.com/asyncfinkd/guru/releases/latest) ·
[Methodology](docs/domain/00-gates-overview.md)

![Illustration of Guru’s seven marketing stages, from the starting point to reporting](docs/mockups/00-hero.png)

## What you can do

- **Plan for a company, product, or service.** Define goals, research search
  demand, and use unit economics to work out an affordable cost per lead.
- **Check readiness before launch.** Use the Navigator to find the next check,
  from landing pages and Metrika goals to campaign plans for Yandex Direct
  Search and the Yandex Advertising Network.
- **Compare plans with results.** Review campaign performance across comparable
  periods, record confirmed leads and payments, and keep a journal of what
  changed.
- **Forecast and report.** Use comparable evidence to review progress toward a
  goal, build a forecast, and keep historical checkpoints.

The seven stages cover project setup, analytics, traffic readiness,
implementation, evaluation, forecasting, and reporting. The app interface is in
Russian.

## Connected data

| Source           | Use it to                                                                   |
| ---------------- | --------------------------------------------------------------------------- |
| Yandex Direct    | Import campaign reports and review spend, clicks, and reported conversions. |
| Yandex Metrika   | Check counters and goals and review traffic and goal events.                |
| Yandex Webmaster | Check landing page indexing and review search visibility.                   |

Connections require
[Yandex OAuth configuration](docs/integrations/yandex.md#configuration). Guru
records confirmed business outcomes separately from analytics events.

## Run locally

From a fresh clone, you’ll need stable Rust with the WebAssembly target, Node.js
22 or newer, [pnpm](package.json), Docker Compose, and
[Trunk 0.22.3](docs/TECH.md#frontend--rust).

```bash
rustup target add wasm32-unknown-unknown
cp .env.example .env
docker compose up -d --wait postgres
pnpm install --frozen-lockfile
cargo run --locked -p guru-api -- serve
```

In another terminal at the repository root, start the frontend.

```bash
pnpm dev
```

Open [http://127.0.0.1:5187](http://127.0.0.1:5187) and register a local
account. The example configuration enables local registration, and the API
applies database migrations on startup.

## Develop or deploy

The web app uses **Leptos and WebAssembly**. The API uses **Rust and Axum** with
**PostgreSQL and SQLx**. The repository includes an OpenAPI contract and
generated Rust and TypeScript API clients.

- Run `just test` for workspace tests against your local PostgreSQL instance.
  `just lint` runs formatting, Clippy, and TypeScript checks. After API contract
  changes, run `pnpm gen` followed by `python3 crates/contracts/generate.py`.
- Verified frontend builds publish from `main`. See the
  [deployment and rollback guide](docs/DEPLOY.md) for running your own instance.
- Explore the [documentation guide](docs/README.md),
  [engineering notes](docs/TECH.md), and [project plan](PLAN.MD).
- See [releases](https://github.com/asyncfinkd/guru/releases), the
  [changelog](CHANGELOG.md), and the
  [release workflow](.github/workflows/release-please.yml).
- Report bugs or suggest improvements in
  [GitHub Issues](https://github.com/asyncfinkd/guru/issues).

Guru is licensed under the [MIT License](LICENSE). See the
[security policy](SECURITY.md) for private vulnerability reporting.
