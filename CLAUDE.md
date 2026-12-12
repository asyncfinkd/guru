# GURU — agent instructions

Read `docs/README.md` first, then the doc for the gate you touch.

- Port behaviours from `docs/domain`, not from old code. The `legacy/` reference
  app was removed from `main`; it lives on the `main_with_legacy` branch.
- Stack and rules: `docs/TECH.md` (binding). Plan and phase order:
  `docs/PLAN.md`.
- Gate ids: use `GateSlug` from `crates/domain`; legacy `gate-N` ids differ from
  displayed numbers (see `docs/domain/00-gates-overview.md`).
- Rust: `crates/domain` is pure (no IO). Errors typed with `thiserror`. SQL via
  runtime `sqlx::query_as` + `FromRow`; every query needs a `sqlx::test` (ADR
  0001). After changing endpoints run `pnpm gen`.
- Web: strings via i18n (`packages/content/locales/ru.json`); no domain math in
  components.
- Every formula gets a unit test named after its doc section. Update docs in the
  same PR.
