# Legacy data model

What the current app stores, where, and how it maps to the new PostgreSQL schema. Source: `legacy/app.js`, `legacy/seed-data.js`, `legacy/workspace-idb.js`, `legacy/platform-relations.js`, `legacy/platform-deletion.js`.

## Key facts

- **One project = one JSON blob (the «workspace»)**, held in global `state`, fully `JSON.stringify`-ed on every save. No partial persistence. Real projects are several MB to tens of MB (bare seed ≈ 192 KB) mostly because **media is embedded as base64** (gallery photos ≤900 KB each, РСЯ images/video ≤10 MB each).
- **The model grew by accretion.** Most stores carry a version suffix (`…V130`, `…V185`, `…V194`, `…V523`); old and new shapes live side by side (`demandRoute` + `demandV130`, `painOfferRoute` + `painV130`). Superseded data is kept, not deleted (`legacy*` keys).
- **`schemaVersion` is not a schema version.** Always overwritten with `PLATFORM_VERSION = "v1.1.11"`. No code compares versions; migrations are idempotent `ensure*/normalize*` passes run on every load and on every gate render. Applied migrations are logged in ~25 `project._*MigrationLog` arrays + `gate5.migrationLog` + `gate8Forecast.migrationLog`.
- **Card `status` is computed, not entered** — `recalculateAllStatuses` on every save, with 31 monkey-patched overrides of `recalculateStatusForCard`. Do not persist it as source of truth.
- **Cloud sync is dead.** Client never calls `/api/workspace-sync`. Live storage = localStorage → IndexedDB fallback in one browser.
- **The only «auth»** is `ACCESS_CODE = "1111"` stored in localStorage.

## Storage locations today

| Where | Key | Content |
|---|---|---|
| localStorage | `guru-platform-projects-v02` | Project registry `[{id, name, icon, archived, lifecycleStatus, createdAt, updatedAt, legacy passport fields}]` |
| localStorage | `guru-platform-workspace-v02-<pid>` | Full workspace JSON |
| localStorage | `guru-workspace-idb-v1-<pid>` | Marker «workspace lives in IndexedDB» |
| localStorage | `guru-platform-project-deletions-v01` | Tombstones `{[pid]: ISO}` |
| localStorage | `guru-backup-<ts>`, `guru-rescue-<pid>-<ts>`, `guru-search-intent-backup-v1-<pid>` | Backups (the 5-min backup is broken per audit) |
| localStorage | `brown-roi-calculator-v1:<productKey>` | Brown calculator model — **not project-scoped** |
| localStorage | `guru-platform-direct-*-<pid>`, `*-section-open-v1-*`, `guru-gate6-view:<pid>`, `guru-platform-product-selection-v1-<pid>` | UI mirrors |
| IndexedDB `guru-workspaces-v1` / `workspaces` | pid → `{serialized}` | Workspace when > localStorage quota; CAS on previous serialized string |
| IndexedDB `guru-smm-media-v1` / `files` | asset id → Blob | Product SMM media |
| macOS Keychain | `com.guru-platform.yandex-webmaster.oauth.v1` | OAuth tokens, accounts, bindings, resource claims, Direct client secret, Wordstat key+budget |
| Supabase (dormant) | `guru_workspaces`, `guru_workspace_versions`, `guru_yandex_tokens`, `guru_yandex_*_cache` | See backend.md |

Local concurrency: save dedupe (skip if only `updatedAt`/`_guruTabId` changed); per-tab id, a non-editing tab adopts newer stored data; `storage` event invalidates queued saves; calendar/passport writes are CAS on last confirmed serialized basis (`save_conflict`).

## Workspace top-level keys

### Core
| Key | Holds |
|---|---|
| `project` | Passport scalars **plus a hidden second database** (below) |
| `gates[]` | `{id, title, cards[]}` × 9 (gate-0…gate-8) |
| `sharedEvidence` | `{[slug(label)]: string}` — evidence values keyed by **slug of the Russian label**, shared across cards with the same label. A label rename breaks the link. |
| `linkBank[]` | Project URL registry auto-harvested from card rows: `{id, url, comment, source, status, seo, pageRefV1:{group,id}}` |
| `tools[]` | 8 fixed marketing tools on/off |
| `metrics[]` | Legacy manual metrics table |
| `ui` | Persisted UI state (accordions, filters, selected product, nowGuide) |
| `updatedAt`, `schemaVersion`, `_guruTabId`, `_guruDurableMutationAt`, `_gate*Open*`, `_*Migrated` | bookkeeping |

### `project.*` — the hidden database
| Key | Holds |
|---|---|
| passport scalars | `id, name, description, niche, website, geography, owner, offer, usp, mainCta, whatSell, targetSegment, clientResult, positioningStatement, currentOffers, currentCtas, timezone, goals, primaryTargetAction, after{…}` |
| `productRegistryV185[]` | **Categories** (despite the name; ids `product-…`) `{id, name, legacyNames[], createdAt}` |
| `catalogItemsV189[]` | **Products / positions** `{id, name, continuum, categoryId?, createdAt, source{kind, key, cardId, rowId}}` |
| `gate-0 card-7 .megaMarketing.platformV2.relationsV1` | Product↔category: `categoryIdsByProduct, productOrderByCategory, primaryByProduct, additionalByProduct` |
| `gate0ScopedValuesV194[]` | **EAV strategy table**: `{id, project_id, category_id, product_id, scope: product|category|project, field, value, confirmation_status: draft|needs_confirmation|confirmed, source{type, label, inherited_from_id}, created_at, updated_at, archived_at}`. Fields: `jtbd, segments, positioning, usp, offers, keyword_foundation, cta, product_description, company_offer, brand_purpose`. Keyword entries `{id, value, source: manual|generated|imported, status: draft|confirmed|rejected}`. |
| `companyGoalsV360[]` | Goals (one primary) |
| `offersV2`, `keywordOwnershipV1`, `productBindingsV185`, `productScopedOverridesV194`, `productAudienceSelectionV1` | misc product-keyed maps |
| `passportSourcesV1` | Yandex binding proofs `{entries:{webmaster|metrika|direct|wordstat:{target, connectionId, resource{id, account}, directOwnership[]}}, assessment}` |
| `aiGate0V1`, `aiGate1CardV1`, `aiUnitEconomicsV1` | AI fill state and facts |
| `gate2StepLayoutsV1`, `tildaBlockDraftsV1`, `tildaBlockCodesV528`, `categoryOrderFromAuditV541` | per-project config |
| `_*MigrationLog[]` (~25) | `{id, at, status, note}` |

### Per-gate stores
| Key | Gate | Holds |
|---|---|---|
| `targetAudience` | 1 | `{segments[]}` |
| `projectComparison` | 1 | `{competitors[], criteria[], summary, productsById{pid:{competitors[]}}}` |
| `demandRoute` (legacy), `demandV130` | 1 | `{search:{steps…, clusters{clusterRows[]}}, banner:{…}}` |
| `painOfferRoute` (legacy), `painV130` | 1 | `{steps{search, competitors, pain, jtbd, segments, offer, collaboration}, productMaps[{items{pid}}], companySemanticsV264}` |
| `unitEconomicsRoute` (legacy), `unitV130` | 1 | `{items[{type, productKey, product_id, period, model, steps{revenue, ltv, margin, adLimits, decision}}]}` |
| `gate1WebmasterV295`, `gate1BlogV304`, `gate1SeoInteractiveToolV305` | 1 | |
| `gate3_5a`, `gate3ProductJourneyV210`, `gate3Gate4StructureV290` | 5 (gate-3) | `{byProduct}` |
| `gate4` (legacy), `gate4Production` | 3 (gate-4) | `{semanticCore, groupRows, adsRows, sitelinkRows, campaigns{key:{product, tool, planHistoryV1}}, readinessV225{byProduct}, messagingV1{byProduct}, forecastAssumptionsByProduct}` |
| `gate4SearchBuild`, `gate4Rsya` | 3 | **Keyed by `normalizeAspectKey(product name or id)`** — needs re-keying to product_id. РСЯ ads embed base64 media. |
| `gate4SmmStrategyV298`, `gate4SmmContentV299`, `gate4ProductSmmV523`, `gate4FiveAV523`, `gate4PaidSmmV1` | 3 | |
| `gate5` | 4 (gate-5) | `{setup{campaigns, groups, ads, phrases}, reports{perf[], query[], placement[]}, imports, importsByProduct, campaignRegistry[], periodSnapshots[], assessments[], goals[], links[], iterations[], comparisons[], finalDecisions[], yandexDirect{structureSnapshots[], imports[{fileName, sourceRecords, supersededBy, previousData}]}, migrationLog[]}` |
| `gate6Calendar` | 7 | `{context, events{"q1__key":{…}}, byProduct, forecastActions, decisions}` |
| `gate7Journal` | 8 | `{tasks[{id, task, where, date, result, status, sectionId, order, isRecurringTemplate, directControlV1, campaign_id}]}` |
| `gate8Forecast` | 5 | `{resultMetric, manual{…}, history[], byProduct{pid:{history, learningLoopV1}}, companyForecast, modelVersion, migrationLog}` |
| `gate8WorkbenchV3` | 5 | read-only old history |

### Gate / card structure
- Seed: 9 gates, **237 cards**, ids globally unique `card-1…card-228` + named ids (`gate0-product-diagnostic`, `card-site-header-v497`, `g2-metrika-company-counter`, …). `sourceRow` = row in `data/original-guru.csv`.
- Card keys: `id, title, instruction, status, evidence, pages, notes, fields, sourceRow, evidenceFields[{key, label, required}], diagnosticScope, isAutoSummary, hidden, inert, _merged, gateId (denormalized)`.
- `fields` is a per-module bag of versioned sub-stores (`metrikaQualityV360`, `g2SetupWizardV1`, `pageRefV1`, …) — **no shared schema**.
- Other row collections on cards: `pageRows[]` (page audit / product pages incl. `productGalleryPhotos[{dataUrl}]`, `cwvData`), `linkRows[]`, `comparisonRows[]`, `toolItems[]`, `currentResults[]`, `megaMarketing{…}`, technical blocks `robotsV130, redirectV130, sslV130, …`.
- Logic dispatches by **card id or title** (`card-7` = platform, `card-11` = company diagnostic, pain cards 55–87 by number).

## Cross-gate dependencies (who reads what)
- Gate 1 ← Gate 0 `gate0ScopedValuesV194` (keywords, segments, offers), catalog.
- Gate 1 competitor table ← `gate4SearchBuild`, `gate4Rsya`, `painV130`.
- Implementation ← `demandV130.clusters`, `painV130`, `unitV130`, `projectComparison`, `gate3Gate4StructureV290`, `gate5` snapshots, `companyGoalsV360`, Gate 2 card statuses.
- Evaluation ← catalog, goals, strategy values, `painV130.productMaps`, `unitV130`, Implementation campaigns/builds; writes tasks to `gate7Journal`; reads `gate8Forecast.byProduct.history`.
- Forecasting ← `gate5.periodSnapshots`, `campaignRegistry`, `unitV130`, `gate6Calendar.events`, `gate7Journal`, `gate4Production.forecastAssumptionsByProduct`, goal card.
- Passport ← `gate5.campaignRegistry`, `gate5.yandexDirect.imports`, `gate4Production.campaigns`.
- Now-guide ← nearly everything + Brown calculator localStorage.

`platform-deletion.js:36-460` lists every product-keyed store — the best map of `product_id` foreign keys.

## Target PostgreSQL schema (proposal)

Hybrid: relational where there are real identities and FKs; JSONB for module-specific bags that churn. See [../PLAN.md](../PLAN.md) for phasing (phase 1 keeps the whole workspace as one JSONB row; normalisation is phase 2).

| Table | Maps from | Notes |
|---|---|---|
| `users`, `organizations`, `memberships` | — (new) | Auth did not exist |
| `projects` | registry + `project.id/name` + tombstones | `deleted_at`, `lifecycle_status` |
| `project_profiles` | passport scalars | 1:1 |
| `categories` | `productRegistryV185` | rename on import |
| `products` | `catalogItemsV189` | |
| `product_categories` | `relationsV1` | `is_primary`, `position` |
| `site_pages` | `platformV2.urlsV1`, fundamental/landings/extra | `group: fixed|category|product|custom` |
| `strategy_values` | `gate0ScopedValuesV194` | already EAV; add `strategy_value_versions` for offer/CTA history |
| `company_goals` | `companyGoalsV360` + goal fields | |
| `gate_definitions` (static) | `gate-order.js` | slug, display number, title |
| `cards` | `gates[].cards[]` | `gate_slug, card_key, title, instruction, position, data jsonb`; status computed |
| `evidence_values`, `card_evidence_fields` | `sharedEvidence`, `evidenceFields` | key by stable id, not label slug |
| `page_audit_rows` | `pageRows` | FK product/category |
| `media_assets` | every base64 `dataUrl`, SMM blobs | object storage (S3-compatible) + metadata row |
| `links` | `linkBank` | |
| `project_tools` | `tools` | |
| `audience_segments` | `targetAudience.segments` | |
| `competitors`, `comparison_criteria`, `product_comparisons` | `projectComparison` | |
| `demand_models`, `search_clusters` | `demandV130` | legacy `demandRoute` → jsonb archive |
| `pain_maps`, `pain_map_items` | `painV130` | |
| `unit_economics`, `unit_calculator_models` | `unitV130`, Brown localStorage | project-scoped at last |
| `blog_articles`, `article_products` | `gate1BlogV304` | |
| `campaign_plans`, `search_builds`, `rsya_builds`, `smm_ideas`, `smm_publications`, `product_messaging`, `five_a_items`, `paid_social_plans` | all `gate4*` | re-key name slugs → product_id |
| `ad_campaigns` (registry), `report_imports`, `period_snapshots`, `report_rows`, `business_links`, `iterations`, `comparisons`, `final_decisions`, `direct_structure_snapshots`, `optimization_cycles` | `gate5.*` | the core relational payload |
| `calendar_events`, `calendar_suggestions` | `gate6Calendar` | |
| `tasks` | `gate7Journal.tasks` | |
| `report_checkpoints` | Gate 7 baseline snapshots | |
| `forecasts`, `forecast_history`, `learning_loops` | `gate8Forecast` | |
| `ui_preferences` | `ui`, `_gate0Open*`, all `*-open-*` localStorage | `(user_id, project_id, key, value jsonb)` |
| `data_source_bindings`, `oauth_accounts` (encrypted) | `passportSourcesV1`, Keychain | |
| `ai_jobs`, `ai_facts` | `aiGate0V1` etc. | |
| `migration_log` | all migration logs | |
| `workspace_snapshots` | `guru_workspace_versions`, backups | audit + restore |

## Import risks
1. **Re-key name-slug stores** (`gate4SearchBuild`, `gate4Rsya`) to `product_id`.
2. **Id collisions**: category ids look like `product-…`; `byProduct` maps may contain either kind.
3. **Do not persist card `status`** — recompute.
4. **`sharedEvidence` label-slug keys** — map to stable ids during import.
5. **Strip base64 media first**; it is the size driver.
6. **The importer must run the full legacy normalisation chain** (`migrateWorkspace` + every `ensure*`) to get a canonical blob — run the legacy JS headless (Node + vm) once per workspace, then split into tables.
