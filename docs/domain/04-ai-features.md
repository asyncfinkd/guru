# AI features

All AI in GURU is **assistive and gated**: the model proposes, a deterministic filter and a second model review check, the user accepts. Nothing is written without «Принять»; everything written is marked source «GPT» + status «Нужно подтвердить»; one-click undo.

There is **no free chat** in the UI. `api/gpt.js` chat mode is dead code.

## Where AI is used

| Surface | Mode / domain | What it does |
|---|---|---|
| Gate 0 «ИИ» panel (`gpt-panel.js`) | `gate0_fill`, `gate0_analyze`, `gate0_improve`, `gate0_changes`, `gate0_gaps` | **Контекст** (what the AI will use); **Заполнить пустые** (fill only empty fields for company or one product); **Проанализировать и улучшить** (summary, contradictions, generic wording, fact questions, per-field evaluation, proposed rewrites with Принять/Отклонить; answers saved to `aiGate0V1.facts`); **Изменения в системе** (dependency map `GURU_AI_LINKS`, e.g. `product:usp ← product:positioning, product:jtbd`, with fingerprinted sources; changed sources flag «Источники изменились», AI clears or proposes targeted edit). One scope at a time, no batch. |
| Gate 0 «Заполнить с GPT» (`gpt-fill.js`) | `gate0_fill` | Fills empty fields; also creates JTBD, offer records and keyword candidates as drafts. Per-field «ИИ» buttons blocked until earlier gates ready. |
| Gate 1 product card / pages (`gpt-card.js`) | `product_card` with `phase analyze|draft`, `action fill|rework|variant`, `profile product_card | blog_hub | delivery_page | legal_page` | Builds a dossier (Gate 0 foundation, verified facts, JTBD demand, competitors, card fields, price). Flow: brief → pause for questions → texts → 8-criteria editor. Writes 13 product fields (H1, hero description, delivery/guarantee, meaning, creation process, trust H2, final CTA, page title/description, SEO title/description) with word limits. Legal pages: реквизиты, privacy, consent, offer, returns, user agreement, cookie banner, footer. Delivery/legal drafts fetch published site text. |
| Gate 1 unit economics | `unit_economics` (`complete_plan`, autofill; web search live) | Completes cost plan; reads receipts. |
| Gate 2 legal | `legal_compliance` | Legal-conclusion draft per jurisdiction. |
| Implementation message | `marketing_audit` (exactly 10 questions), `message_copy` | Audit + message variants. |
| Implementation content | `company_content_idea`, `product_content_idea` | Content ideas. |
| Evaluation Search analysis | `gate4_optimization` phase `analyze` | Actions/findings/questions that cite known source ids; ad-copy validation. |
| Calendar | `gate7_calendar` | Event suggestions (≤18). |
| Passport | `project_passport` | Passport improve. |

## The pipeline (keep exactly)

1. **Generate** — schema-constrained JSON. For Gate 0: `facts[]`, `strategy_analysis` (Kotler / Jobs (JTBD) / Jung / Bernays: conclusion, applicability high|medium|low, why; decisions per block), `fields[{id, variants[≤3], why}]`. Variants are different strategic hypotheses, not permutations. For product card: `facts, archetype, archetype_why, big_idea, fields[{id, variants, why, strategy_fit}]`.
2. **Deterministic filter** (no model):
   - `CLICHES` regex list (Russian marketing clichés — see [../legacy/backend.md](../legacy/backend.md) §3 for the full list).
   - `LONG_DASH` (`—` or spaced `–`) = hard fail.
   - Per-field length limits.
   - Prompt-level bans: methodology jargon (ценность, архетип, позиционирование, сегмент, УТП, целевая аудитория), three adjectives in a row.
3. **Editor review** — second model call scores each variant 1–5 on 8 criteria: `concrete, vivid, persuasive, distinct (substitution test), strategic, grounded, natural, literate`; returns `chosen, issues, value`. **Pass = all ≥4 and no filter hits.**
4. **Rewrite rounds** — up to 3; failed text gets `quality.passed = false` and is **never written**.

Prompts, schemas, cliché list, criteria → **data files** (`crates/ai/prompts/*.md`, `*.schema.json`), versioned, not inlined in code.

## Runtime semantics to preserve
- Single-flight per server with request de-duplication (identical body joins in-flight job) and cancellation.
- Progress snapshot with ETA, polled by the client.
- Memo cache keyed by (scope, prompt, schema, effort), `force_refresh` bypass.
- Client rejects responses whose `mode` ≠ request.
- Explanation strings sanitised with `noLongDash`.

## What changes in the rewrite
- Transport: Codex CLI subprocess (ChatGPT subscription, local-only) → hosted LLM API with structured output (see [../TECH.md](../TECH.md)). Everything above stays.
- Jobs become rows in `ai_jobs` with status, progress JSON, result JSON; the client polls or subscribes (SSE).
- Per-user/project cost accounting (model calls, tokens) in `ai_jobs`.
