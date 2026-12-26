# Guru Effort 2 browser evidence

The baseline is the deployed #443 build `ef6f2e1c0656-51955492412-1`. The candidate is the standalone #448 build `314c2718047b-51960306600-1` from PR head `bbc2159c9d717f7e9bcb60064ceab3e2067b83c6`. Chromium used local synthetic accounts and projects. The suites covered 390px and 1440px.

| Issue | Verified behavior | Screenshots |
| --- | --- | --- |
| #292 | A failed exact product page attempt appeared separately from a successful site refresh. Existing company and product metrics remained visible, category no-statistics stayed distinct from an observed service zero, and failure and successful timestamps were shown independently. | [Passport Webmaster](292-passport-webmaster) |
| #297 | Both scopes started with the strategy summary. Product goal disclosure persisted across products and reloads. Source links opened the specific editor or selected Passport product. CPL showed a reason when unconfirmed and retained verified values with sources. | [Gate 0 layout and sources](297-gate-zero-layout) |
| #298 | The previous page and sidebar showed 6% and 11% for the same selected product. The candidate showed 11% in both. Selecting the empty service brought both to 6%, including after reload. | [Gate progress and product readiness](298-301-307-gate-readiness) |
| #301, #307 | Each supported gate loaded catalog readiness in one request. The picker applied known states to the filter, retained the selected service, and showed the total without readiness filters on Reports or when readiness was unavailable. | [Gate progress and product readiness](298-301-307-gate-readiness) |
| #306, #313 | Product and service links opened Forecasting with the intended scope. Aladdin focused the existing selector for comparable approved plans, kept historical plans available, and showed scoped guidance when no plan matched. | [Forecasting and Aladdin](306-313-forecast) |
| #315 | Existing product index and recrawl evidence remained visible after a technical timeout. The UI showed the applicable retry, kept the company HTTP error separate, and displayed the URL field within the mobile picker. | [Product Webmaster](315-product-webmaster) |

The PostgreSQL regression for #299 verified 13 phrases with 11 assigned to JTBD and two outside that grouping. The browser independently verified the display using a synthetic count of 11. Webmaster browser scenarios use mocked or simulated provider responses. The hosted PostgreSQL API suite passed 132 tests.
