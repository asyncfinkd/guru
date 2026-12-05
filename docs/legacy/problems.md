# Why we are rewriting: the problem list

Sources: independent audit report (26 Nov 2026, `legacy/GURU-audit-report-ru.pdf`) and our own code analysis. Audit verdict: **20/100 engineering quality** — «functionality is there, the foundation is almost absent».

## Audit scores (out of 10)
| Area | Score |
|---|---|
| Security (server) | 1.5 |
| Architecture / code structure | 1.5 |
| Technology foundation (framework, server, types) | 1 |
| Ease of making changes | 2 |
| Data safety | 2.5 |
| Tests | 0 |
| Speed / load weight | 3.5 |
| Readability of individual functions | 4 |

## The seven main problems

1. **Open server (CRITICAL).** 6 Vercel endpoints with no auth, CORS `*`, holding the Supabase service-role key. Anyone with the URL can read/overwrite/delete every project, read clients' Yandex stats, spend OpenAI credits. The app no longer even uses them. → *Fix now: delete the Vercel deployment and rotate keys, independent of the rewrite.*
2. **«Lasagna» layering.** Features are added by monkey-patching globals (`const prev = fn; fn = function(){…}`). `prepareSystemCards` is overridden 52 times, the data-update function 40 times, `recalculateStatusForCard` 31 times, 611 overrides in `app.js` alone; 914 functions carry version numbers in their names (`…V183`). Only the last assignment is live; nobody can say which.
3. **Backup silently broken.** The 5-minute backup was disabled by a later layer; docs still claim it works.
4. **Data lives in one browser.** localStorage/IndexedDB only; no server copy; multi-tab protection fails on large projects.
5. **No real tests.** 286 «smoke» files depend on the author's machine (fixed ports, Chrome paths, temp folders), 166 copies of the same helper, no runner, no CI; some test disabled features.
6. **Outdated xlsx library** (SheetJS loaded from CDN with known CVEs; newer version declared but unused).
7. **Heavy.** 8.6 MB / 120 files loaded on every open, no bundling, no code splitting; the whole project re-serialised to storage on every keystroke.

## Numbers
89,070 lines in one file (`app.js`) · 611 function overrides · 914 versioned function names · 4 simultaneous «version numbers» (1.1.11 / 1.2.0 / 2.3.526 / seed 0.1.0) · 41 empty `catch` blocks · 308 `typeof fn === 'function'` guards · 174 MB of screenshots in the repo · 0 CI · 0 types · 0 linters.

## Structural problems we found beyond the audit

- **Gate numbering is split-brain.** Storage ids ≠ displayed numbers; seed, comments and file prefixes disagree. (`docs/domain/00-gates-overview.md`)
- **Three generations of Forecasting** coexist; the README documents the dead one.
- **`project.*` is a second hidden database** (catalog, EAV strategy table, goals, bindings, 25 migration logs) inside the passport object.
- **Categories are called `productRegistry`** and have `product-` ids; products are `catalogItems`.
- **Stores keyed by product *name slug*** (`gate4SearchBuild`, `gate4Rsya`).
- **Evidence keyed by slug of a Russian label** (`sharedEvidence`).
- **Base64 media inside the JSON** (up to 10 MB per asset).
- **No schema versioning**; migrations are idempotent passes run on every load and render; superseded data never deleted.
- **Card status is derived via 31 layered rules** yet persisted.
- **Logic dispatches on card ids and Russian titles** (`card-7`, title regexes).
- **Hard-coded per-client repairs** in code (`g1CompanyRestoreSearchLinksV603` for one project id; `gate2-vk-company.js` special-cases «коричное яблоко»).
- **Error conventions differ by API family** (HTTP 200 + `ok:false` vs real codes).
- **Backend is macOS/localhost-only**: Keychain, `localhost:3000` redirect URI, Codex CLI subprocess, `~/Downloads` reads/writes.
- **Dev tooling leaked into the product**: `/__guru-update` multi-tab bundle protocol, live reload, hot module swap.
- **Duplicated content**: 26 `.md` guides copied byte-for-byte into `*-copy.js`.
- **Access control** = `"1111"` in localStorage.

## What is genuinely good (keep the ideas)
- Quota-aware save with localStorage → IndexedDB promotion and read-back verification.
- `gate-order.js`: one source of truth for gate order — «how the whole system should be structured».
- Explanatory comments on *why*.
- Evidence-first discipline in newer modules (nothing unverified counts as a fact).
- Dev-server hardening (host allow-list, path containment) and site-check SSRF protection.
- The PKCE Webmaster OAuth flow.
- The AI pipeline design (generate → deterministic filter → review → rewrite; never write unverified text).
- The Evaluation import model (axis, dedupe, supersede, canonical snapshots, non-overlap chains).
- Formula-injection guard on CSV export.
