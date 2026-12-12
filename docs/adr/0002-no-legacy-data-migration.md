# ADR 0002 — No legacy data migration

Date: 2026-12-05 · Status: accepted

## Context

PLAN.md originally had a legacy importer (v0 blob import, then v1–v4 splitting
legacy stores into tables) and a Phase 6 migration of every real project.

## Decision

Legacy data is not imported. The new app starts from a clean slate; users create
projects anew. `legacy/` stays only as a reference for behaviour until it is
deleted.

## Consequences

- No `legacy-import` crate, no `legacy_workspaces` table, no importer steps in
  phases 2–6.
- New schemas are designed from `docs/domain` without legacy key compatibility
  (no `…V189` naming, no name-slug keys).
- `docs/legacy/data-model.md` was background on what the old app stored, not an
  import contract; it was later removed from `main` (preserved on the
  `main_with_legacy` branch).
