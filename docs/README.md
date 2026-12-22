# GURU docs

Context for humans and AI agents working on the rewrite. Read in this order.

| #   | File                                                                       | What it is                                                                                                                                             |
| --- | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1   | [domain/00-gates-overview.md](domain/00-gates-overview.md)                 | The methodology, the gate numbering trap, cross-cutting concepts (scope, confirmation, readiness, 5A, periods, evidence-first).                        |
| 2   | [domain/01-gates-0-2.md](domain/01-gates-0-2.md)                           | Starting point, Analytics, Traffic readiness — blocks, workflows, formulas, outputs.                                                                   |
| 3   | [domain/02-gates-3-5.md](domain/02-gates-3-5.md)                           | Implementation, Evaluation (import pipeline, before/after, decisions), Forecasting (engine + learning loop).                                           |
| 4   | [domain/03-calendar-reports-tools.md](domain/03-calendar-reports-tools.md) | Calendar, Reports & journal, gate-independent tools.                                                                                                   |
| 4b  | [domain/05-navigator.md](domain/05-navigator.md)                           | «Навигатор»: goal catalog model, step addresses and readiness, quick routes. Canonical catalog: [domain/navigator-spec.md](domain/navigator-spec.md).  |
| 4a  | [domain/04-live-inventory.md](domain/04-live-inventory.md)                 | **Porting checklist:** every block the live legacy site shows, per gate and scope, with rewrite status and doc gaps. Check it before starting a block. |
| 4b  | [integrations/yandex.md](integrations/yandex.md)                           | Yandex OAuth and data-source connections: configuration (env vars), flow, storage, error codes, import hooks.                                          |
| 8   | [TECH.md](TECH.md)                                                         | Stack, crates, packages, rules, CI, deployment. **Binding.**                                                                                           |
| 9   | [PLAN.md](PLAN.md)                                                         | Phased rewrite plan with deliverables and definition of done.                                                                                          |

## Project planning

- [Issue prioritization](PROJECTS.md)
- [Rust frontend migration — execution stages and handoffs](../PLAN.MD)
- [Paired React/Rust visual verification harness](migration/rust-visual-harness.md)

## Rules for AI agents

- **Port behaviours from `docs/domain`, never functions from `legacy/`.** If you
  need a behaviour that is not documented, read the legacy code, document it in
  `docs/domain` first, then implement.
- `legacy/` is read-only reference. Never import from it, never copy code from
  it. Copy _content_ (Russian texts, guides, error-code tables) into
  `packages/content`.
- Legacy gate ids ≠ displayed numbers. Use slugs from `crates/domain::GateSlug`.
  Mapping table in `domain/00-gates-overview.md`.
- Follow [TECH.md](TECH.md). A deviation needs an ADR in `docs/adr/`.
- Every formula implemented must have a unit test whose name references the doc
  section.
- Keep Russian UI strings in `packages/content/locales/ru.json`; keep docs and
  code in English.
- Update the relevant doc in the same PR as the code.

## Glossary

| RU                        | EN                            | Meaning                                                 |
| ------------------------- | ----------------------------- | ------------------------------------------------------- |
| Ворота / Gate             | gate                          | A stage of the methodology                              |
| Блок / Карточка           | block / card                  | A unit inside a gate with fields, status, evidence      |
| Доказательство            | evidence                      | Proof that a block is done (URL, screenshot, number)    |
| Компания / Продукт-Услуга | company / product scope       | Whole project vs one catalog item                       |
| Точка отсчёта             | starting point / baseline     | Gate 0                                                  |
| Готовность                | readiness                     | Computed completeness of a block/gate                   |
| Снимок периода            | period snapshot               | Metrics of one campaign over one period from one report |
| Связка с бизнесом         | business link                 | Orders/revenue tied to a period                         |
| Итерация                  | iteration                     | A recorded change with hypothesis and check date        |
| ДРР                       | ad-cost share of revenue      | spend / revenue                                         |
| УТП                       | USP                           |                                                         |
| JTBD                      | jobs to be done               | «Когда…, я хочу…, чтобы…»                               |
| 5A                        | Aware/Appeal/Ask/Act/Advocate | Kotler funnel                                           |
| Сейчас                    | Now guide                     | Next-action navigator                                   |
| Нужно подтвердить         | needs confirmation            | Status of inherited or imported values                  |
