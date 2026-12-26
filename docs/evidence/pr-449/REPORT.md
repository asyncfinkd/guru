# Guru Effort 3 verification

The baseline is the deployed #448 build `eef090e918ce-51962951131-1`. The candidate is the standalone #449 build `ba5514010c68-51968154208-1` from PR head `f16eafc3d625412302bd8f7122df9ac3b07adfb3`. All browser accounts and projects were synthetic. The private API build used for runtime checks has the same behavior and OpenAPI as the final head.

| Issue | Verified behavior | Evidence |
| --- | --- | --- |
| #294 | PostgreSQL Passport reads use the latest verified ledger revisions, attribute product and category facts to sold positions, count a mixed order once at company level, and include refunds in the window where they happened. Incomplete costs leave profit unknown. | Targeted PostgreSQL and domain tests |
| #295 | In Chromium, each of four company and product fields returned to its original value after the first response was delayed. The value also matched after reload. Independent profile edits and retry after a simulated save error passed. A change date followed by a seven-day duration persisted both values and recomputed the period. Real PostgreSQL contention tests verified same-scope changes and independent company, category, and product scopes. | [Passport autosave](295-passport-autosave) |
| #314 | Search and РСЯ actions opened the intended product, placement, group, and control at 390px and 1440px. The approval action remained separate. | [Direct launch checks](314-direct) |
| #316 | Company Webmaster distinguished complete, partial, missing, and observed zero results. The exact company URL and query opened the relevant view, and unrelated product evidence stayed out of the company result. Tested at 390px and 1440px. | [Company Webmaster](316-webmaster) |
| #319 | Mixed, empty, incomplete, and confirmed-zero cases followed the visible report selection at 390px and 1440px in company and product scopes. The recommendation opened the corresponding source. A private PostgreSQL check independently verified placement isolation and the final recommendation downgrade. | [Gate 4 decision](319-decision) |

Browser scenarios used a private PostgreSQL fixture and, where needed, simulated provider or report data. GitHub CI passed the Rust workspace, web, contract, WASM, standalone, and isolated proxy checks on the final head.
