# React migration reference inventory

Initial plan revision: `91c80f38b0df3d96280eaf59742e96264ea1eada`

Reference revision: `0757f439681b8b280b9328cd1d8dd28463d22a03`

The inventory reads committed objects only. File classifications cover the
entire React application, including declaration/build files and browser
journeys. The headline counts use the initial plan's definitions: source
TS/TSX/CSS excluding declarations/tests, text occurrences of `useQuery` and
`useMutation` in those sources, and translation arrays counted as one dictionary
leaf.

Regenerate from the repository root:

```sh
python3 docs/migration/frontend_inventory.py --previous 91c80f38b0df3d96280eaf59742e96264ea1eada --revision 0757f439681b8b280b9328cd1d8dd28463d22a03 > docs/migration/react-inventory.md
```

## Reconciled counts

```text
Metric	Initial	Reference
Web source files	301	303
Web source lines	84382	85311
Web test files	88	89
Web test lines	10685	11099
Source files containing useQuery	115	116
Source files containing useMutation	51	51
OpenAPI version	3.1.0	3.1.0
API paths	329	330
API operations	385	386
Component schemas	1246	1248
Top-level oneOf schemas	37	37
Top-level allOf schemas	5	6
Documented If-Match parameters	27	27
Russian translation leaves	8727	8751
```

## Feature folders (source and test files)

```text
Folder	Initial	Reference
analytics	68	68
evaluation	32	35
forecasting	27	27
gates	8	8
implementation	88	88
navigator	15	15
passport	18	18
reports	15	15
starting-point	37	37
traffic	52	52
```

## Reference changes since the initial plan

```text
Change	File
changed	apps/web/src/features/evaluation/active-card.tsx
changed	apps/web/src/features/evaluation/active-tool.test.ts
changed	apps/web/src/features/evaluation/active-tool.ts
changed	apps/web/src/features/evaluation/analysis-blocks.tsx
changed	apps/web/src/features/evaluation/business-api.ts
added	apps/web/src/features/evaluation/business-selection.ts
changed	apps/web/src/features/evaluation/confirmed-business.tsx
changed	apps/web/src/features/evaluation/evaluation-picker.tsx
added	apps/web/src/features/evaluation/exact-direct-report.tsx
changed	apps/web/src/features/evaluation/gate4-page.tsx
changed	apps/web/src/features/evaluation/plan-api.ts
added	apps/web/src/features/evaluation/rsya-shared-selection.test.tsx
changed	apps/web/src/features/evaluation/search-workspace.test.tsx
changed	apps/web/src/features/evaluation/search-workspace.tsx
changed	apps/web/src/features/evaluation/tool-groups.tsx
changed	apps/web/src/features/reports/report-plan-forecast.tsx
changed	packages/api-client/openapi.json
changed	packages/api-client/src/schema.d.ts
changed	packages/content/locales/ru.json
```

```text
Change	Method	Path	Operation ID	If-Match
changed	GET	/api/projects/{id}/evaluation/business	get_business	False
added	GET	/api/projects/{id}/evaluation/direct-report/{report_id}	get_exact_direct_report	False
```

```text
Change	Component schema
added	BusinessPeriodView
added	EvalExactDirectReport
```

## Complete file inventory

```text
Kind	Lines	Path
browser	375	apps/web/e2e/gate-journeys.mjs
browser	160	apps/web/e2e/unit-economics-autosave.mjs
build	21	apps/web/eslint.config.js
build	24	apps/web/index.html
build	49	apps/web/package.json
declaration	2	apps/web/src/build-id.d.ts
test	117	apps/web/src/components/disclosure.test.tsx
source	194	apps/web/src/components/disclosure.tsx
test	140	apps/web/src/components/new-version.test.tsx
source	216	apps/web/src/components/new-version.tsx
source	335	apps/web/src/components/ui/index.tsx
source	125	apps/web/src/components/ui/popover.tsx
test	51	apps/web/src/features/analytics/audience-view.test.ts
source	50	apps/web/src/features/analytics/audience-view.ts
source	14	apps/web/src/features/analytics/company-comparison-model.ts
test	67	apps/web/src/features/analytics/company-comparison.test.tsx
source	1892	apps/web/src/features/analytics/company-comparison.tsx
source	14	apps/web/src/features/analytics/company-demand-model.ts
source	465	apps/web/src/features/analytics/company-demand.tsx
test	238	apps/web/src/features/analytics/comparison-view.test.ts
source	343	apps/web/src/features/analytics/comparison-view.ts
source	21	apps/web/src/features/analytics/customer-lifecycle-query.ts
test	167	apps/web/src/features/analytics/customer-lifecycle.test.tsx
source	644	apps/web/src/features/analytics/customer-lifecycle.tsx
source	14	apps/web/src/features/analytics/demand-cells-model.ts
source	92	apps/web/src/features/analytics/demand-cells.tsx
source	38	apps/web/src/features/analytics/demand-sort.ts
test	53	apps/web/src/features/analytics/demand-view.test.ts
source	51	apps/web/src/features/analytics/demand-view.ts
source	324	apps/web/src/features/analytics/gate1-page.tsx
test	84	apps/web/src/features/analytics/market-assessment.test.tsx
source	400	apps/web/src/features/analytics/market-assessment.tsx
source	431	apps/web/src/features/analytics/product-card-candidates.tsx
source	120	apps/web/src/features/analytics/product-comparison-photo.tsx
test	147	apps/web/src/features/analytics/product-comparison-view.test.ts
source	184	apps/web/src/features/analytics/product-comparison-view.ts
source	2379	apps/web/src/features/analytics/product-comparison.tsx
source	104	apps/web/src/features/analytics/product-demand-import.tsx
source	23	apps/web/src/features/analytics/product-demand-model.ts
test	124	apps/web/src/features/analytics/product-demand-view.test.ts
source	134	apps/web/src/features/analytics/product-demand-view.ts
source	1220	apps/web/src/features/analytics/product-demand.tsx
source	348	apps/web/src/features/analytics/site-audit-blog.tsx
source	976	apps/web/src/features/analytics/site-audit-categories.tsx
source	259	apps/web/src/features/analytics/site-audit-company.tsx
source	1060	apps/web/src/features/analytics/site-audit-cookie.tsx
source	319	apps/web/src/features/analytics/site-audit-delivery.tsx
source	559	apps/web/src/features/analytics/site-audit-footer.tsx
source	1041	apps/web/src/features/analytics/site-audit-generic.tsx
source	198	apps/web/src/features/analytics/site-audit-header.tsx
source	417	apps/web/src/features/analytics/site-audit-hub.tsx
source	255	apps/web/src/features/analytics/site-audit-landing.tsx
source	14	apps/web/src/features/analytics/site-audit-model.ts
source	36	apps/web/src/features/analytics/site-audit-parts-model.ts
source	1189	apps/web/src/features/analytics/site-audit-parts.tsx
source	508	apps/web/src/features/analytics/site-audit-product-parts.tsx
source	793	apps/web/src/features/analytics/site-audit-product.tsx
source	30	apps/web/src/features/analytics/site-audit-semantics-model.ts
test	127	apps/web/src/features/analytics/site-audit-semantics.test.tsx
source	701	apps/web/src/features/analytics/site-audit-semantics.tsx
source	469	apps/web/src/features/analytics/site-audit-service-media.tsx
source	858	apps/web/src/features/analytics/site-audit-service-site.tsx
source	257	apps/web/src/features/analytics/site-audit-service.tsx
source	19	apps/web/src/features/analytics/site-audit-site-model.ts
source	312	apps/web/src/features/analytics/site-audit-site.tsx
test	76	apps/web/src/features/analytics/site-audit-text.test.tsx
source	47	apps/web/src/features/analytics/site-audit-text.ts
test	134	apps/web/src/features/analytics/site-audit-tilda.test.tsx
test	152	apps/web/src/features/analytics/site-audit-view.test.ts
source	130	apps/web/src/features/analytics/site-audit-view.ts
source	905	apps/web/src/features/analytics/site-audit.tsx
source	29	apps/web/src/features/analytics/target-audience-model.ts
source	918	apps/web/src/features/analytics/target-audience.tsx
source	153	apps/web/src/features/analytics/unit-economics-autosave.ts
test	85	apps/web/src/features/analytics/unit-economics-view.test.ts
source	330	apps/web/src/features/analytics/unit-economics-view.ts
source	1669	apps/web/src/features/analytics/unit-economics.tsx
test	43	apps/web/src/features/analytics/wordstat-frequency.test.tsx
source	241	apps/web/src/features/analytics/wordstat-frequency.tsx
source	16	apps/web/src/features/analytics/wordstat-model.ts
test	99	apps/web/src/features/evaluation/active-card.test.tsx
source	372	apps/web/src/features/evaluation/active-card.tsx
test	166	apps/web/src/features/evaluation/active-tool.test.ts
source	219	apps/web/src/features/evaluation/active-tool.ts
source	696	apps/web/src/features/evaluation/analysis-blocks.tsx
test	67	apps/web/src/features/evaluation/approved-comparison.test.tsx
source	295	apps/web/src/features/evaluation/approved-comparison.tsx
source	33	apps/web/src/features/evaluation/business-api.ts
source	270	apps/web/src/features/evaluation/business-selection.ts
source	1605	apps/web/src/features/evaluation/confirmed-business.tsx
source	220	apps/web/src/features/evaluation/customer-link.tsx
source	147	apps/web/src/features/evaluation/direct-goal-facts.tsx
source	98	apps/web/src/features/evaluation/evaluation-picker.tsx
source	141	apps/web/src/features/evaluation/exact-direct-report.tsx
test	134	apps/web/src/features/evaluation/export-guide.test.ts
source	318	apps/web/src/features/evaluation/export-guide.ts
source	273	apps/web/src/features/evaluation/gate4-page.tsx
source	129	apps/web/src/features/evaluation/guide-panel.tsx
test	50	apps/web/src/features/evaluation/import-api.test.ts
source	216	apps/web/src/features/evaluation/import-api.ts
source	649	apps/web/src/features/evaluation/import-dialog.tsx
test	171	apps/web/src/features/evaluation/import-refresh.test.tsx
source	121	apps/web/src/features/evaluation/iteration-comparisons.tsx
source	434	apps/web/src/features/evaluation/journal.tsx
source	71	apps/web/src/features/evaluation/lead-economic-limits.tsx
source	92	apps/web/src/features/evaluation/metrika-landing-facts.tsx
source	124	apps/web/src/features/evaluation/plan-api.ts
source	451	apps/web/src/features/evaluation/plan-fact.tsx
test	173	apps/web/src/features/evaluation/registry-landings.test.tsx
source	367	apps/web/src/features/evaluation/registry-landings.tsx
test	221	apps/web/src/features/evaluation/rsya-shared-selection.test.tsx
test	290	apps/web/src/features/evaluation/search-workspace.test.tsx
source	1091	apps/web/src/features/evaluation/search-workspace.tsx
source	351	apps/web/src/features/evaluation/tool-groups.tsx
source	344	apps/web/src/features/evaluation/webmaster-landing-facts.tsx
test	33	apps/web/src/features/forecasting/adjusted-format.test.ts
source	34	apps/web/src/features/forecasting/adjusted-format.ts
test	68	apps/web/src/features/forecasting/baseline-facts.test.tsx
source	61	apps/web/src/features/forecasting/baseline-facts.tsx
source	184	apps/web/src/features/forecasting/campaign-forecast-lock.tsx
test	158	apps/web/src/features/forecasting/company-aladdin.test.tsx
source	831	apps/web/src/features/forecasting/company-aladdin.tsx
source	569	apps/web/src/features/forecasting/company-command.tsx
source	296	apps/web/src/features/forecasting/company-funnel.tsx
source	96	apps/web/src/features/forecasting/forecast-overview-model.ts
test	171	apps/web/src/features/forecasting/forecast-overview.test.tsx
source	178	apps/web/src/features/forecasting/forecast-overview.tsx
test	92	apps/web/src/features/forecasting/forecast-plan-context.test.tsx
source	238	apps/web/src/features/forecasting/forecast-plan-context.tsx
source	105	apps/web/src/features/forecasting/forecast-sources.tsx
source	207	apps/web/src/features/forecasting/gate5-page.tsx
test	33	apps/web/src/features/forecasting/learning-format.test.ts
source	62	apps/web/src/features/forecasting/learning-format.ts
source	860	apps/web/src/features/forecasting/learning-loop.tsx
source	219	apps/web/src/features/forecasting/priority-action.tsx
source	226	apps/web/src/features/forecasting/priority-evidence.tsx
source	75	apps/web/src/features/forecasting/priority-source-link.tsx
source	274	apps/web/src/features/forecasting/priority-target.ts
source	166	apps/web/src/features/forecasting/scope.ts
source	40	apps/web/src/features/forecasting/target-link.tsx
test	171	apps/web/src/features/forecasting/targets.test.ts
source	179	apps/web/src/features/forecasting/targets.ts
test	30	apps/web/src/features/gates/export-format.test.ts
source	28	apps/web/src/features/gates/export-format.ts
source	181	apps/web/src/features/gates/gate-exports.tsx
test	12	apps/web/src/features/gates/phases.test.ts
source	13	apps/web/src/features/gates/phases.ts
test	98	apps/web/src/features/gates/sidebar-anchors.test.ts
source	112	apps/web/src/features/gates/sidebar-anchors.ts
source	26	apps/web/src/features/gates/workflow-group.tsx
source	494	apps/web/src/features/implementation/blog-article.tsx
source	9	apps/web/src/features/implementation/blog-parts-model.ts
source	240	apps/web/src/features/implementation/blog-parts.tsx
source	51	apps/web/src/features/implementation/blog-query.ts
source	87	apps/web/src/features/implementation/company-blog.tsx
test	472	apps/web/src/features/implementation/company-launch.test.tsx
source	819	apps/web/src/features/implementation/company-launch.tsx
source	339	apps/web/src/features/implementation/company-paid-plan.tsx
source	14	apps/web/src/features/implementation/company-rsya-model.ts
test	129	apps/web/src/features/implementation/company-rsya.test.tsx
source	369	apps/web/src/features/implementation/company-rsya.tsx
source	14	apps/web/src/features/implementation/company-search-model.ts
test	223	apps/web/src/features/implementation/company-search.test.tsx
source	431	apps/web/src/features/implementation/company-search.tsx
source	14	apps/web/src/features/implementation/company-tools-model.ts
test	130	apps/web/src/features/implementation/company-tools.test.tsx
source	223	apps/web/src/features/implementation/company-tools.tsx
source	167	apps/web/src/features/implementation/content-plan-activity.tsx
source	392	apps/web/src/features/implementation/content-plan-calendar.tsx
source	285	apps/web/src/features/implementation/content-plan-direction.tsx
source	168	apps/web/src/features/implementation/content-plan-paid.tsx
test	150	apps/web/src/features/implementation/content-plan-period.test.tsx
source	106	apps/web/src/features/implementation/content-plan-period.tsx
source	322	apps/web/src/features/implementation/content-plan-query.ts
source	84	apps/web/src/features/implementation/content-plan-reveal.ts
source	335	apps/web/src/features/implementation/content-plan-visualization.tsx
source	306	apps/web/src/features/implementation/content-plan.tsx
source	206	apps/web/src/features/implementation/creative-editor.tsx
test	174	apps/web/src/features/implementation/creative-material-form.test.tsx
source	565	apps/web/src/features/implementation/creative-material-form.tsx
source	34	apps/web/src/features/implementation/creative-material-query.ts
source	144	apps/web/src/features/implementation/creative-materials.tsx
source	43	apps/web/src/features/implementation/creative-query.ts
source	87	apps/web/src/features/implementation/direct-ad-comparison.tsx
source	25	apps/web/src/features/implementation/direct-ad-links-model.ts
test	124	apps/web/src/features/implementation/direct-ad-links.test.tsx
source	254	apps/web/src/features/implementation/direct-ad-links.tsx
source	43	apps/web/src/features/implementation/direct-launch-status-model.ts
source	72	apps/web/src/features/implementation/direct-launch-status.tsx
source	224	apps/web/src/features/implementation/direct-product-gallery.tsx
source	226	apps/web/src/features/implementation/direct-search-group.tsx
test	131	apps/web/src/features/implementation/direct-strategy-summary.test.tsx
source	200	apps/web/src/features/implementation/direct-strategy-summary.tsx
source	47	apps/web/src/features/implementation/executor-reveal.ts
source	126	apps/web/src/features/implementation/gate3-page.tsx
source	53	apps/web/src/features/implementation/marketing-calendar-cards-model.ts
source	705	apps/web/src/features/implementation/marketing-calendar-cards.tsx
test	45	apps/web/src/features/implementation/marketing-calendar-format.test.ts
source	65	apps/web/src/features/implementation/marketing-calendar-format.ts
source	160	apps/web/src/features/implementation/marketing-calendar-query.ts
source	632	apps/web/src/features/implementation/marketing-calendar.tsx
source	259	apps/web/src/features/implementation/master-card.tsx
source	431	apps/web/src/features/implementation/message-block.tsx
source	579	apps/web/src/features/implementation/message-logic.tsx
source	107	apps/web/src/features/implementation/message-query.ts
source	81	apps/web/src/features/implementation/order-limit-plan.tsx
source	249	apps/web/src/features/implementation/paid-tools-query.ts
source	55	apps/web/src/features/implementation/paid-tools-step.tsx
test	128	apps/web/src/features/implementation/product-direct-link.test.ts
source	68	apps/web/src/features/implementation/product-direct-link.ts
test	211	apps/web/src/features/implementation/product-paid-tools.test.tsx
source	351	apps/web/src/features/implementation/product-paid-tools.tsx
source	378	apps/web/src/features/implementation/rsya-ads.tsx
source	10	apps/web/src/features/implementation/rsya-audience-model.ts
source	163	apps/web/src/features/implementation/rsya-audience.tsx
source	87	apps/web/src/features/implementation/rsya-card.tsx
test	83	apps/web/src/features/implementation/rsya-competitor-sites.test.tsx
source	69	apps/web/src/features/implementation/rsya-competitor-sites.tsx
source	359	apps/web/src/features/implementation/rsya-groups.tsx
source	243	apps/web/src/features/implementation/rsya-images.tsx
test	63	apps/web/src/features/implementation/rsya-launch.test.tsx
source	425	apps/web/src/features/implementation/rsya-launch.tsx
test	111	apps/web/src/features/implementation/rsya-plan.test.tsx
source	245	apps/web/src/features/implementation/rsya-plan.tsx
source	260	apps/web/src/features/implementation/rsya-query.ts
source	383	apps/web/src/features/implementation/rsya-strategy.tsx
test	146	apps/web/src/features/implementation/search-copy-phrases.test.tsx
source	71	apps/web/src/features/implementation/search-copy-phrases.tsx
source	47	apps/web/src/features/implementation/search-group-budget.tsx
source	1333	apps/web/src/features/implementation/search-groups.tsx
test	93	apps/web/src/features/implementation/search-launch.test.tsx
source	823	apps/web/src/features/implementation/search-launch.tsx
source	211	apps/web/src/features/implementation/vk-creative.tsx
source	140	apps/web/src/features/implementation/vk-query.ts
source	289	apps/web/src/features/implementation/vk-row.tsx
source	7	apps/web/src/features/implementation/vk-stage-model.ts
source	277	apps/web/src/features/implementation/vk-stage.tsx
source	260	apps/web/src/features/implementation/vk-target.tsx
source	228	apps/web/src/features/navigator/navigator-anchors.ts
source	69	apps/web/src/features/navigator/navigator-missing-model.ts
test	95	apps/web/src/features/navigator/navigator-missing.test.ts
source	84	apps/web/src/features/navigator/navigator-missing.tsx
source	370	apps/web/src/features/navigator/navigator-panel.tsx
source	14	apps/web/src/features/navigator/navigator-quick-model.ts
source	395	apps/web/src/features/navigator/navigator-quick.tsx
source	25	apps/web/src/features/navigator/navigator-route-model.ts
source	363	apps/web/src/features/navigator/navigator-route.tsx
source	170	apps/web/src/features/navigator/navigator-store.ts
test	263	apps/web/src/features/navigator/navigator.test.ts
source	43	apps/web/src/features/navigator/product-sidebar.ts
source	9	apps/web/src/features/navigator/ui.ts
source	29	apps/web/src/features/navigator/unit-title.ts
source	75	apps/web/src/features/navigator/use-open-target.ts
test	75	apps/web/src/features/passport/catalog-groups.test.ts
source	73	apps/web/src/features/passport/catalog-groups.ts
test	71	apps/web/src/features/passport/passport-direct-auxiliary.test.tsx
source	116	apps/web/src/features/passport/passport-direct-auxiliary.tsx
test	152	apps/web/src/features/passport/passport-direct-import.test.ts
source	91	apps/web/src/features/passport/passport-direct-import.ts
source	16	apps/web/src/features/passport/passport-metric-rows-model.ts
test	122	apps/web/src/features/passport/passport-metric-rows.test.tsx
source	263	apps/web/src/features/passport/passport-metric-rows.tsx
source	16	apps/web/src/features/passport/passport-metrics-model.ts
source	413	apps/web/src/features/passport/passport-metrics.tsx
source	877	apps/web/src/features/passport/passport-page.tsx
source	26	apps/web/src/features/passport/passport-source-panels-model.ts
source	505	apps/web/src/features/passport/passport-source-panels.tsx
source	54	apps/web/src/features/passport/passport-sources-model.ts
test	157	apps/web/src/features/passport/passport-sources.test.ts
source	519	apps/web/src/features/passport/passport-sources.tsx
source	56	apps/web/src/features/passport/passport-webmaster-summary.tsx
source	83	apps/web/src/features/reports/gate6-page.tsx
source	52	apps/web/src/features/reports/journal-open.ts
source	131	apps/web/src/features/reports/journal-query.ts
source	40	apps/web/src/features/reports/print.ts
source	100	apps/web/src/features/reports/quick-task.tsx
source	6	apps/web/src/features/reports/report-baseline-model.ts
test	204	apps/web/src/features/reports/report-baseline.test.tsx
source	395	apps/web/src/features/reports/report-baseline.tsx
source	136	apps/web/src/features/reports/report-page-facts.tsx
source	479	apps/web/src/features/reports/report-plan-forecast.tsx
test	276	apps/web/src/features/reports/report-sections.test.tsx
source	597	apps/web/src/features/reports/report-sections.tsx
source	1	apps/web/src/features/reports/task-journal-model.ts
test	101	apps/web/src/features/reports/task-journal.test.tsx
source	494	apps/web/src/features/reports/task-journal.tsx
source	140	apps/web/src/features/starting-point/brand-purpose.tsx
source	23	apps/web/src/features/starting-point/company-foundation-model.ts
source	465	apps/web/src/features/starting-point/company-foundation.tsx
source	26	apps/web/src/features/starting-point/company-goal-metric-link.tsx
test	52	apps/web/src/features/starting-point/cta-choices.test.ts
source	73	apps/web/src/features/starting-point/cta-choices.ts
source	17	apps/web/src/features/starting-point/field-error.ts
source	332	apps/web/src/features/starting-point/gate0-page.tsx
source	232	apps/web/src/features/starting-point/intent.tsx
test	143	apps/web/src/features/starting-point/keyword-csv.test.ts
source	204	apps/web/src/features/starting-point/keyword-csv.ts
source	684	apps/web/src/features/starting-point/keywords.tsx
source	9	apps/web/src/features/starting-point/lazy-details-model.ts
test	16	apps/web/src/features/starting-point/lazy-details.test.ts
source	83	apps/web/src/features/starting-point/lazy-details.tsx
source	546	apps/web/src/features/starting-point/marketing.tsx
source	142	apps/web/src/features/starting-point/offer-history.tsx
source	290	apps/web/src/features/starting-point/offers.tsx
test	27	apps/web/src/features/starting-point/platform-url.test.ts
source	87	apps/web/src/features/starting-point/platform-url.ts
source	1066	apps/web/src/features/starting-point/platform.tsx
source	143	apps/web/src/features/starting-point/positioning.tsx
source	250	apps/web/src/features/starting-point/product-description.tsx
source	247	apps/web/src/features/starting-point/product-foundation.tsx
test	268	apps/web/src/features/starting-point/product-goal.test.tsx
source	698	apps/web/src/features/starting-point/product-goal.tsx
source	614	apps/web/src/features/starting-point/product-offers.tsx
source	202	apps/web/src/features/starting-point/product-picker.tsx
source	707	apps/web/src/features/starting-point/product.tsx
source	502	apps/web/src/features/starting-point/project-goal.tsx
test	36	apps/web/src/features/starting-point/segment-visibility.test.ts
source	30	apps/web/src/features/starting-point/segment-visibility.ts
source	444	apps/web/src/features/starting-point/segmentation.tsx
source	193	apps/web/src/features/starting-point/skeletons.tsx
source	27	apps/web/src/features/starting-point/status-pill.tsx
source	54	apps/web/src/features/starting-point/use-keyword-draft.ts
source	225	apps/web/src/features/starting-point/usp.tsx
source	258	apps/web/src/features/traffic/company-page-traffic.tsx
test	82	apps/web/src/features/traffic/direct-passport-evidence.test.tsx
source	87	apps/web/src/features/traffic/direct-passport-evidence.tsx
source	215	apps/web/src/features/traffic/domain-block.tsx
test	57	apps/web/src/features/traffic/domain-view.test.ts
source	57	apps/web/src/features/traffic/domain-view.ts
test	172	apps/web/src/features/traffic/ecommerce-evidence.test.tsx
source	524	apps/web/src/features/traffic/ecommerce-evidence.tsx
source	1189	apps/web/src/features/traffic/gate2-page.tsx
source	938	apps/web/src/features/traffic/legal-block.tsx
test	142	apps/web/src/features/traffic/legal-view.test.ts
source	106	apps/web/src/features/traffic/legal-view.ts
source	228	apps/web/src/features/traffic/markdown-guide.tsx
test	127	apps/web/src/features/traffic/markdown.test.ts
source	243	apps/web/src/features/traffic/markdown.ts
source	105	apps/web/src/features/traffic/metrika-control-view.tsx
source	122	apps/web/src/features/traffic/metrika-field.tsx
test	68	apps/web/src/features/traffic/metrika-page-goals.test.tsx
source	509	apps/web/src/features/traffic/metrika-page-goals.tsx
source	336	apps/web/src/features/traffic/metrika-primary-goal.tsx
test	111	apps/web/src/features/traffic/product-direct-tracking.test.tsx
source	185	apps/web/src/features/traffic/product-direct-tracking.tsx
test	41	apps/web/src/features/traffic/product-metrika-goal-details.test.tsx
source	100	apps/web/src/features/traffic/product-metrika-goal-details.tsx
source	18	apps/web/src/features/traffic/product-services-model.ts
source	872	apps/web/src/features/traffic/product-services.tsx
test	56	apps/web/src/features/traffic/product-utm.test.tsx
source	98	apps/web/src/features/traffic/product-utm.tsx
test	402	apps/web/src/features/traffic/product-yandex.test.tsx
source	1162	apps/web/src/features/traffic/product-yandex.tsx
test	53	apps/web/src/features/traffic/published-content.test.tsx
source	221	apps/web/src/features/traffic/published-content.tsx
source	60	apps/web/src/features/traffic/related-settings.tsx
source	24	apps/web/src/features/traffic/retired-cards-model.ts
test	35	apps/web/src/features/traffic/retired-cards.test.ts
source	61	apps/web/src/features/traffic/retired-cards.tsx
test	97	apps/web/src/features/traffic/rsya-goal-step.test.ts
source	53	apps/web/src/features/traffic/rsya-goal-step.ts
test	132	apps/web/src/features/traffic/step-editor-view.test.ts
source	121	apps/web/src/features/traffic/step-editor-view.ts
source	592	apps/web/src/features/traffic/step-editor.tsx
source	42	apps/web/src/features/traffic/traffic-query.ts
source	133	apps/web/src/features/traffic/traffic-ui.tsx
test	189	apps/web/src/features/traffic/traffic-view.test.ts
source	149	apps/web/src/features/traffic/traffic-view.ts
source	161	apps/web/src/features/traffic/vk-field.tsx
source	1106	apps/web/src/features/traffic/webmaster-block.tsx
test	85	apps/web/src/features/traffic/webmaster-company-recrawl.test.tsx
source	233	apps/web/src/features/traffic/webmaster-company-recrawl.tsx
test	177	apps/web/src/features/traffic/webmaster-page-coverage.test.tsx
test	316	apps/web/src/features/traffic/webmaster-view.test.ts
source	261	apps/web/src/features/traffic/webmaster-view.ts
source	5	apps/web/src/gate-translations.ts
source	13	apps/web/src/i18n.ts
source	437	apps/web/src/lib/api.ts
source	42	apps/web/src/lib/autosave.ts
source	36	apps/web/src/lib/clipboard.ts
test	31	apps/web/src/lib/editable-list-keys.test.tsx
source	58	apps/web/src/lib/editable-list-keys.ts
source	13	apps/web/src/lib/list-keys.ts
test	88	apps/web/src/lib/product-selection.test.tsx
source	51	apps/web/src/lib/product-selection.ts
source	39	apps/web/src/lib/theme.ts
test	57	apps/web/src/lib/version.test.ts
source	43	apps/web/src/lib/version.ts
declaration	9	apps/web/src/locale-chunks.d.ts
source	36	apps/web/src/main.tsx
source	123	apps/web/src/router.tsx
source	71	apps/web/src/routes/app-header.tsx
test	68	apps/web/src/routes/auth-pages.test.tsx
source	193	apps/web/src/routes/auth-pages.tsx
source	70	apps/web/src/routes/gate-page.tsx
source	322	apps/web/src/routes/project-layout.tsx
source	212	apps/web/src/routes/projects-page.tsx
source	94	apps/web/src/styles.css
source	6	apps/web/src/test-setup.ts
build	7	apps/web/tsconfig.json
build	91	apps/web/vite.config.ts
```

## Complete API operation inventory

Every operation ID is unique and matches the generated TypeScript client.

```text
Method	Path	Operation ID	If-Match
POST	/api/auth/login	login	False
POST	/api/auth/logout	logout	False
GET	/api/auth/me	me	False
POST	/api/auth/register	register	False
GET	/api/gates	list_gates	False
GET	/api/projects	list_projects	False
POST	/api/projects	create_project	False
GET	/api/projects/{id}	get_project	False
PATCH	/api/projects/{id}	update_project	True
GET	/api/projects/{id}/brand-purpose	get_brand_purpose	False
PUT	/api/projects/{id}/brand-purpose	save_brand_purpose	True
GET	/api/projects/{id}/calendar	get_calendar	False
POST	/api/projects/{id}/calendar/events	add_calendar_event	False
PUT	/api/projects/{id}/calendar/events/{event}	edit_calendar_event	False
POST	/api/projects/{id}/calendar/events/{event}/actions	act_on_calendar_event	False
PUT	/api/projects/{id}/calendar/note	set_calendar_note	False
PUT	/api/projects/{id}/calendar/plans	set_calendar_plan	False
GET	/api/projects/{id}/catalog	get_catalog	False
POST	/api/projects/{id}/categories	create_category	False
DELETE	/api/projects/{id}/categories/{category_id}	delete_category	False
PATCH	/api/projects/{id}/categories/{category_id}	rename_category	True
GET	/api/projects/{id}/company-comparison	get_company_comparison	False
POST	/api/projects/{id}/company-comparison/competitors	add_company_competitor	False
PATCH	/api/projects/{id}/company-comparison/competitors/{competitor_id}	update_company_competitor	False
POST	/api/projects/{id}/company-comparison/competitors/{competitor_id}/remove	remove_company_competitor	False
POST	/api/projects/{id}/company-comparison/finish	finish_company_search	False
PUT	/api/projects/{id}/company-comparison/found	set_company_competitor_found	False
PUT	/api/projects/{id}/company-comparison/phrase	set_company_search_phrase	False
GET	/api/projects/{id}/company-demand	get_company_demand	False
POST	/api/projects/{id}/company-demand/import	import_company_demand	False
POST	/api/projects/{id}/company-demand/keywords	add_company_demand_keyword	False
POST	/api/projects/{id}/company-demand/keywords/remove	remove_company_demand_keyword	False
PUT	/api/projects/{id}/company-demand/metric	set_company_demand_metric	False
PUT	/api/projects/{id}/company-demand/wordstat	set_company_wordstat	False
GET	/api/projects/{id}/company-foundation	get_company_foundation	False
GET	/api/projects/{id}/customer-lifecycle	get_lifecycle	False
PUT	/api/projects/{id}/customer-lifecycle	save_lifecycle	True
GET	/api/projects/{id}/economics	get_economics	False
PUT	/api/projects/{id}/economics	save_economics	True
GET	/api/projects/{id}/evaluation/approved-comparisons	get_approved_comparisons	False
GET	/api/projects/{id}/evaluation/business	get_business	False
PUT	/api/projects/{id}/evaluation/business	save_business	True
PUT	/api/projects/{id}/evaluation/business/close	close_business	False
GET	/api/projects/{id}/evaluation/data	get_evaluation_data	False
GET	/api/projects/{id}/evaluation/direct-report/{report_id}	get_exact_direct_report	False
POST	/api/projects/{id}/evaluation/imports	commit_evaluation_import	False
POST	/api/projects/{id}/evaluation/imports/preview	preview_evaluation_import	False
DELETE	/api/projects/{id}/evaluation/imports/{import_id}	delete_evaluation_import	False
POST	/api/projects/{id}/evaluation/iterations	add_evaluation_iteration	False
DELETE	/api/projects/{id}/evaluation/iterations/{iteration_id}	delete_evaluation_iteration	False
PUT	/api/projects/{id}/evaluation/iterations/{iteration_id}	update_evaluation_iteration	False
PUT	/api/projects/{id}/evaluation/plan-links	set_evaluation_plan_link	False
GET	/api/projects/{id}/evaluation/registry/{campaign_id}/landings	get_campaign_landings	False
PUT	/api/projects/{id}/evaluation/registry/{campaign_id}/landings	confirm_campaign_landing	False
GET	/api/projects/{id}/evaluation/search/{import_id}	get_evaluation_search_report	False
GET	/api/projects/{id}/evaluation/tools	get_evaluation_tools	False
GET	/api/projects/{id}/export/gates/{gate}	export_gate	False
GET	/api/projects/{id}/export/project	export_project	False
GET	/api/projects/{id}/forecast/campaign-locks	get_campaign_forecasts	False
POST	/api/projects/{id}/forecast/campaign-locks	lock_campaign_forecast	False
GET	/api/projects/{id}/forecast/company	get_company_forecast	False
GET	/api/projects/{id}/forecast/company/aladdin	get_company_aladdin	False
POST	/api/projects/{id}/forecast/company/aladdin/confirm	confirm_company_recommendation	False
POST	/api/projects/{id}/forecast/company/aladdin/reset	reset_company_confirmations	False
GET	/api/projects/{id}/forecast/company/funnel	get_company_funnel	False
PUT	/api/projects/{id}/forecast/company/period	set_company_forecast_period	False
GET	/api/projects/{id}/forecast/products/{product_id}	get_product_forecast	False
GET	/api/projects/{id}/forecast/products/{product_id}/aladdin	get_product_aladdin	False
POST	/api/projects/{id}/forecast/products/{product_id}/aladdin/confirm	confirm_product_recommendation	False
POST	/api/projects/{id}/forecast/products/{product_id}/aladdin/reset	reset_product_confirmations	False
GET	/api/projects/{id}/forecast/products/{product_id}/funnel	get_product_funnel	False
GET	/api/projects/{id}/forecast/products/{product_id}/learning	get_product_learning	False
POST	/api/projects/{id}/forecast/products/{product_id}/learning/lock	lock_product_forecast	False
POST	/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/close	close_learning_cycle	False
POST	/api/projects/{id}/forecast/products/{product_id}/learning/{lock_id}/journal	add_learning_journal	False
PUT	/api/projects/{id}/forecast/products/{product_id}/period	set_product_forecast_period	False
GET	/api/projects/{id}/goals	list_goals	False
POST	/api/projects/{id}/goals	create_goal	False
PATCH	/api/projects/{id}/goals/{goal_id}	update_goal	True
POST	/api/projects/{id}/goals/{goal_id}/archive	archive_goal	False
POST	/api/projects/{id}/goals/{goal_id}/primary	make_primary	False
POST	/api/projects/{id}/goals/{goal_id}/restore	restore_goal	False
GET	/api/projects/{id}/implementation/blog	get_company_blog	False
POST	/api/projects/{id}/implementation/blog/articles	add_blog_article	False
PATCH	/api/projects/{id}/implementation/blog/articles/{article}	edit_blog_article	False
GET	/api/projects/{id}/implementation/company-launch/{placement}/{group}	get_company_launch	False
PUT	/api/projects/{id}/implementation/company-launch/{placement}/{group}	save_company_launch	False
GET	/api/projects/{id}/implementation/company-launch/{placement}/{group}/direct-status	company_direct_status	False
GET	/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan	get_company_plan	False
POST	/api/projects/{id}/implementation/company-launch/{placement}/{group}/plan	approve_company_plan	False
GET	/api/projects/{id}/implementation/company-rsya	get_company_rsya	False
POST	/api/projects/{id}/implementation/company-rsya/groups	create_company_rsya_group	False
PUT	/api/projects/{id}/implementation/company-rsya/groups/{group}	update_company_rsya_group	False
GET	/api/projects/{id}/implementation/company-search	get_company_search	False
POST	/api/projects/{id}/implementation/company-search/groups	create_company_search_group	False
PUT	/api/projects/{id}/implementation/company-search/groups/{group}	update_company_search_group	False
GET	/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}	get_links	False
PUT	/api/projects/{id}/implementation/direct-ad-links/{placement}/{group}	save_link	False
GET	/api/projects/{id}/implementation/message	get_company_message	False
PUT	/api/projects/{id}/implementation/message/choice	set_company_message_choice	False
GET	/api/projects/{id}/implementation/message/creative	get_company_creative	False
PUT	/api/projects/{id}/implementation/message/creative	approve_company_creative	False
GET	/api/projects/{id}/implementation/message/logic	get_company_message_logic	False
PUT	/api/projects/{id}/implementation/message/variant	set_company_message_variant	False
GET	/api/projects/{id}/implementation/plan	get_content_plan	False
POST	/api/projects/{id}/implementation/plan/activities	add_plan_activity	False
DELETE	/api/projects/{id}/implementation/plan/activities/{activity}	delete_plan_activity	False
PATCH	/api/projects/{id}/implementation/plan/activities/{activity}	set_plan_activity_date	False
PUT	/api/projects/{id}/implementation/plan/activities/{activity}/creative	bind_company_activity_creative	False
PUT	/api/projects/{id}/implementation/plan/articles/{article}	set_plan_article_date	False
PUT	/api/projects/{id}/implementation/plan/base	set_plan_base	False
GET	/api/projects/{id}/implementation/plan/materials	get_company_materials	False
PUT	/api/projects/{id}/implementation/plan/materials	save_company_material	False
PUT	/api/projects/{id}/implementation/plan/period	set_plan_period	False
PUT	/api/projects/{id}/implementation/plan/tools	set_plan_tool_dock	False
GET	/api/projects/{id}/implementation/plan/visualization	get_plan_visualization	False
GET	/api/projects/{id}/implementation/tools	get_company_tools	False
PUT	/api/projects/{id}/implementation/tools/service	set_company_tool_service	False
GET	/api/projects/{id}/journal	get_journal	False
GET	/api/projects/{id}/journal/export.csv	export_journal_csv	False
POST	/api/projects/{id}/journal/tasks	add_journal_task	False
DELETE	/api/projects/{id}/journal/tasks/{task_id}	delete_journal_task	False
PUT	/api/projects/{id}/journal/tasks/{task_id}/field	set_journal_field	False
PUT	/api/projects/{id}/journal/tasks/{task_id}/position	move_journal_task	False
PUT	/api/projects/{id}/journal/tasks/{task_id}/status	set_journal_status	False
DELETE	/api/projects/{id}/jtbd/{jtbd_id}	delete_jtbd	False
PATCH	/api/projects/{id}/jtbd/{jtbd_id}	update_jtbd	True
GET	/api/projects/{id}/keywords	get_keywords	False
POST	/api/projects/{id}/keywords	add_keyword	False
POST	/api/projects/{id}/keywords/generate	generate_keywords	False
POST	/api/projects/{id}/keywords/import	import_keywords	False
DELETE	/api/projects/{id}/keywords/{keyword_id}	delete_keyword	False
PATCH	/api/projects/{id}/keywords/{keyword_id}	update_keyword	True
POST	/api/projects/{id}/keywords/{keyword_id}/confirm	confirm_keyword	False
GET	/api/projects/{id}/market-assessment	get_market	False
PUT	/api/projects/{id}/market-assessment	save_market	False
GET	/api/projects/{id}/marketing-system	get_marketing_system	False
PUT	/api/projects/{id}/marketing-system	save_marketing_system	True
GET	/api/projects/{id}/navigator	get_navigator	False
GET	/api/projects/{id}/offers	list_offers	False
POST	/api/projects/{id}/offers	create_offer	False
PATCH	/api/projects/{id}/offers/{offer_id}	update_offer	True
GET	/api/projects/{id}/passport-metrics	get_passport_metrics	False
POST	/api/projects/{id}/passport-metrics/fetch	fetch_passport_metrics	False
PUT	/api/projects/{id}/passport-metrics/period	set_passport_period	False
GET	/api/projects/{id}/positioning	get_positioning	False
PUT	/api/projects/{id}/positioning	save_positioning	True
GET	/api/projects/{id}/product-offers	list_project_product_offers	False
DELETE	/api/projects/{id}/product-offers/{offer_id}	delete_product_offer	False
PATCH	/api/projects/{id}/product-offers/{offer_id}	update_product_offer	True
GET	/api/projects/{id}/product-selection	get_product_selection	False
PUT	/api/projects/{id}/product-selection	save_product_selection	False
POST	/api/projects/{id}/products	create_product	False
DELETE	/api/projects/{id}/products/{product_id}	delete_product	False
PATCH	/api/projects/{id}/products/{product_id}	update_product	True
GET	/api/projects/{id}/products/{product_id}/comparison	get_product_comparison	False
POST	/api/projects/{id}/products/{product_id}/comparison/competitors	add_product_competitor	False
DELETE	/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}	delete_product_competitor	False
PATCH	/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}	update_product_competitor	False
PUT	/api/projects/{id}/products/{product_id}/comparison/competitors/{competitor_id}/found	set_product_competitor_found	False
POST	/api/projects/{id}/products/{product_id}/comparison/finish	finish_product_phrase	False
PUT	/api/projects/{id}/products/{product_id}/comparison/own	set_product_own_answer	False
PUT	/api/projects/{id}/products/{product_id}/comparison/selected	set_product_phrase_selected	False
GET	/api/projects/{id}/products/{product_id}/demand	get_product_demand	False
PUT	/api/projects/{id}/products/{product_id}/demand/assignment	set_product_demand_assignment	False
POST	/api/projects/{id}/products/{product_id}/demand/card	add_card_candidate	False
POST	/api/projects/{id}/products/{product_id}/demand/card/generate	generate_card_candidates	False
POST	/api/projects/{id}/products/{product_id}/demand/card/import	import_card_candidates	False
POST	/api/projects/{id}/products/{product_id}/demand/import	import_product_demand	False
PUT	/api/projects/{id}/products/{product_id}/demand/metric	set_product_demand_metric	False
PUT	/api/projects/{id}/products/{product_id}/demand/not-relevant	set_product_demand_not_relevant	False
POST	/api/projects/{id}/products/{product_id}/demand/phrases	add_product_demand_phrase	False
POST	/api/projects/{id}/products/{product_id}/demand/phrases/from-page	remove_product_demand_phrase_from_page	False
POST	/api/projects/{id}/products/{product_id}/demand/phrases/rename	rename_product_demand_phrase	False
POST	/api/projects/{id}/products/{product_id}/demand/phrases/to-candidates	move_product_demand_phrase_to_candidates	False
POST	/api/projects/{id}/products/{product_id}/demand/phrases/to-page	add_product_demand_phrase_to_page	False
PUT	/api/projects/{id}/products/{product_id}/demand/relevance	set_product_demand_relevance	False
PUT	/api/projects/{id}/products/{product_id}/demand/wordstat	set_product_wordstat	False
GET	/api/projects/{id}/products/{product_id}/description	get_product_description	False
PUT	/api/projects/{id}/products/{product_id}/description	save_product_description	True
POST	/api/projects/{id}/products/{product_id}/description/approve	approve_product_description	True
GET	/api/projects/{id}/products/{product_id}/foundation	get_product_foundation	False
GET	/api/projects/{id}/products/{product_id}/goal	get_product_goal	False
PUT	/api/projects/{id}/products/{product_id}/goal	save_product_goal	True
GET	/api/projects/{id}/products/{product_id}/implementation/direct-status/{placement}	product_direct_status	False
PUT	/api/projects/{id}/products/{product_id}/implementation/master/field	set_master_field	False
PUT	/api/projects/{id}/products/{product_id}/implementation/master/segment	set_master_segment	False
GET	/api/projects/{id}/products/{product_id}/implementation/message	get_product_message	False
PUT	/api/projects/{id}/products/{product_id}/implementation/message/choice	set_product_message_choice	False
GET	/api/projects/{id}/products/{product_id}/implementation/message/creative	get_product_creative	False
PUT	/api/projects/{id}/products/{product_id}/implementation/message/creative	approve_product_creative	False
GET	/api/projects/{id}/products/{product_id}/implementation/message/logic	get_product_message_logic	False
PUT	/api/projects/{id}/products/{product_id}/implementation/message/variant	set_product_message_variant	False
GET	/api/projects/{id}/products/{product_id}/implementation/paid-tools	get_product_paid_tools	False
GET	/api/projects/{id}/products/{product_id}/implementation/plan	get_product_content_plan	False
POST	/api/projects/{id}/products/{product_id}/implementation/plan/activities	add_product_plan_activity	False
DELETE	/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}	delete_product_plan_activity	False
PATCH	/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}	set_product_plan_activity_date	False
PUT	/api/projects/{id}/products/{product_id}/implementation/plan/activities/{activity}/creative	bind_product_activity_creative	False
PUT	/api/projects/{id}/products/{product_id}/implementation/plan/base	set_product_plan_base	False
GET	/api/projects/{id}/products/{product_id}/implementation/plan/materials	get_product_materials	False
PUT	/api/projects/{id}/products/{product_id}/implementation/plan/materials	save_product_material	False
PUT	/api/projects/{id}/products/{product_id}/implementation/plan/period	set_product_plan_period	False
GET	/api/projects/{id}/products/{product_id}/implementation/plan/visualization	get_product_plan_visualization	False
PUT	/api/projects/{id}/products/{product_id}/implementation/rsya/checks	set_rsya_check	False
PUT	/api/projects/{id}/products/{product_id}/implementation/rsya/field	set_rsya_field	False
POST	/api/projects/{id}/products/{product_id}/implementation/rsya/groups	add_rsya_group	False
DELETE	/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}	delete_rsya_group	False
PUT	/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}	edit_rsya_group	False
POST	/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}/duplicate	duplicate_rsya_group	False
PUT	/api/projects/{id}/products/{product_id}/implementation/rsya/groups/{group}/fixed	set_rsya_group_fixed	False
POST	/api/projects/{id}/products/{product_id}/implementation/rsya/placements	add_rsya_placement	False
DELETE	/api/projects/{id}/products/{product_id}/implementation/rsya/placements/{placement}	delete_rsya_placement	False
PUT	/api/projects/{id}/products/{product_id}/implementation/rsya/placements/{placement}	edit_rsya_placement	False
POST	/api/projects/{id}/products/{product_id}/implementation/rsya/plan-versions	approve_rsya_plan	False
GET	/api/projects/{id}/products/{product_id}/implementation/rsya/plan-versions/{version_id}	get_rsya_plan_version	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/checks	set_search_check	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/exclusions	set_search_exclusion	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/field	set_search_field	False
POST	/api/projects/{id}/products/{product_id}/implementation/search/groups	add_search_group	False
DELETE	/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}	delete_search_group	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}	edit_search_group	False
POST	/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/duplicate	duplicate_search_group	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/fixed	set_search_group_fixed	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/groups/{group}/phrase	set_search_group_phrase	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/plan-period	set_search_plan_period	False
POST	/api/projects/{id}/products/{product_id}/implementation/search/plan-versions	approve_search_plan	False
GET	/api/projects/{id}/products/{product_id}/implementation/search/plan-versions/{version_id}	get_search_plan_version	False
PUT	/api/projects/{id}/products/{product_id}/implementation/search/segment	set_search_segment	False
GET	/api/projects/{id}/products/{product_id}/implementation/vk	get_vk_ads	False
POST	/api/projects/{id}/products/{product_id}/implementation/vk/creatives	add_vk_creative	False
DELETE	/api/projects/{id}/products/{product_id}/implementation/vk/creatives/{creative}	delete_vk_creative	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/creatives/{creative}	edit_vk_creative	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/field	set_vk_field	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/launch	set_vk_launch	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/plan	set_vk_plan	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/stage-status	set_vk_stage_status	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/target/field	set_vk_target_field	False
PUT	/api/projects/{id}/products/{product_id}/implementation/vk/target/segment	set_vk_target_segment	False
GET	/api/projects/{id}/products/{product_id}/jtbd	list_jtbd	False
POST	/api/projects/{id}/products/{product_id}/jtbd	create_jtbd	False
GET	/api/projects/{id}/products/{product_id}/keywords	get_product_keywords	False
POST	/api/projects/{id}/products/{product_id}/keywords	add_product_keyword	False
POST	/api/projects/{id}/products/{product_id}/keywords/generate	generate_product_keywords	False
POST	/api/projects/{id}/products/{product_id}/keywords/import	import_product_keywords	False
POST	/api/projects/{id}/products/{product_id}/keywords/{keyword_id}/owner	set_keyword_owner	False
GET	/api/projects/{id}/products/{product_id}/metrika/ecommerce-item	get_item	False
POST	/api/projects/{id}/products/{product_id}/metrika/ecommerce-item	verify_items	False
PUT	/api/projects/{id}/products/{product_id}/metrika/ecommerce-item	confirm_item	False
GET	/api/projects/{id}/products/{product_id}/metrika/ecommerce-visits	get_visits	False
GET	/api/projects/{id}/products/{product_id}/offers	list_product_offers	False
POST	/api/projects/{id}/products/{product_id}/offers	create_product_offer	False
DELETE	/api/projects/{id}/products/{product_id}/positioning	delete_product_positioning	True
GET	/api/projects/{id}/products/{product_id}/positioning	get_product_positioning	False
PUT	/api/projects/{id}/products/{product_id}/positioning	save_product_positioning	True
GET	/api/projects/{id}/products/{product_id}/segments	get_product_segments	False
PUT	/api/projects/{id}/products/{product_id}/segments	save_product_segments	True
GET	/api/projects/{id}/products/{product_id}/traffic-readiness	get_product_traffic	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/event	set_product_event	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/outcome	set_product_outcome	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/route	set_product_route	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/services/{service_id}/steps/{step_id}	set_product_step	False
GET	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-tracking	get_product_direct_tracking	False
POST	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/direct-utm-check	run_product_direct_utm_check	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/goal	set_product_yandex_goal	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/values	set_product_yandex_values	False
POST	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-check	run_product_webmaster_check	False
POST	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/webmaster-recrawl	act_on_product_webmaster_recrawl	False
PUT	/api/projects/{id}/products/{product_id}/traffic-readiness/yandex/{service_id}/steps/{step_id}	set_product_yandex_review	False
GET	/api/projects/{id}/products/{product_id}/unit-economics	get_product_unit_economics	False
PUT	/api/projects/{id}/products/{product_id}/unit-economics	save_product_unit_economics	True
DELETE	/api/projects/{id}/products/{product_id}/usp	delete_product_usp	True
GET	/api/projects/{id}/products/{product_id}/usp	get_product_usp	False
PUT	/api/projects/{id}/products/{product_id}/usp	save_product_usp	True
GET	/api/projects/{id}/profile	get_profile	False
PUT	/api/projects/{id}/profile	save_profile	True
GET	/api/projects/{id}/report	get_project_report	False
GET	/api/projects/{id}/report/baseline	get_report_baseline	False
POST	/api/projects/{id}/report/baseline/checkpoints	capture_report_baseline	False
GET	/api/projects/{id}/report/export.csv	export_report_csv	False
POST	/api/projects/{id}/report/forecast-changes	link_forecast_change	False
GET	/api/projects/{id}/segments	list_segments	False
POST	/api/projects/{id}/segments	create_segment	False
PATCH	/api/projects/{id}/segments/{segment_id}	update_segment	True
POST	/api/projects/{id}/segments/{segment_id}/archive	archive_segment	False
POST	/api/projects/{id}/segments/{segment_id}/primary	make_segment_primary	False
POST	/api/projects/{id}/segments/{segment_id}/restore	restore_segment	False
GET	/api/projects/{id}/sidebar	get_sidebar	False
GET	/api/projects/{id}/site-audit	get_site_audit	False
POST	/api/projects/{id}/site-audit/cards/{card}/cases	add_site_audit_case	False
PATCH	/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}	update_site_audit_case	False
POST	/api/projects/{id}/site-audit/cards/{card}/cases/{case_id}/remove	remove_site_audit_case	False
PUT	/api/projects/{id}/site-audit/cards/{card}/decision	set_site_audit_decision	False
PATCH	/api/projects/{id}/site-audit/cards/{card}/fields	set_site_audit_field	False
PUT	/api/projects/{id}/site-audit/cards/{card}/links	set_site_audit_links	False
POST	/api/projects/{id}/site-audit/cards/{card}/links/approve	approve_site_audit_links	False
PUT	/api/projects/{id}/site-audit/cards/{card}/page-needed	set_site_audit_page_needed	False
PUT	/api/projects/{id}/site-audit/categories/{category_id}/description	set_site_audit_category_description	False
POST	/api/projects/{id}/site-audit/categories/{category_id}/move	move_site_audit_category	False
POST	/api/projects/{id}/site-audit/categories/{category_id}/products/{product_id}/move	move_category_product	False
POST	/api/projects/{id}/site-audit/category-pages	add_category_page	False
PATCH	/api/projects/{id}/site-audit/category-pages/{page}/fields	set_category_page_field	False
POST	/api/projects/{id}/site-audit/category-pages/{page}/links	edit_category_page_links	False
PUT	/api/projects/{id}/site-audit/category-pages/{page}/name	rename_category_page	False
PUT	/api/projects/{id}/site-audit/category-pages/{page}/page-needed	set_category_page_needed	False
POST	/api/projects/{id}/site-audit/category-pages/{page}/remove	remove_category_page	False
POST	/api/projects/{id}/site-audit/cookie/approve	approve_site_audit_cookie	False
POST	/api/projects/{id}/site-audit/landing-pages	add_landing_page	False
PATCH	/api/projects/{id}/site-audit/landing-pages/{page}/fields	set_landing_page_field	False
PUT	/api/projects/{id}/site-audit/landing-pages/{page}/name	rename_landing_page	False
PUT	/api/projects/{id}/site-audit/landing-pages/{page}/page-needed	set_landing_page_needed	False
POST	/api/projects/{id}/site-audit/landing-pages/{page}/remove	remove_landing_page	False
PUT	/api/projects/{id}/site-audit/product-cards/{kind}/decision	set_product_card_decision	False
POST	/api/projects/{id}/site-audit/product-pages/{product}	add_product_page	False
POST	/api/projects/{id}/site-audit/product-pages/{product}/conditions	add_product_page_condition	False
PATCH	/api/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}	set_product_page_condition	False
POST	/api/projects/{id}/site-audit/product-pages/{product}/conditions/{condition}/remove	remove_product_page_condition	False
POST	/api/projects/{id}/site-audit/product-pages/{product}/copy	copy_product_page_block	False
PATCH	/api/projects/{id}/site-audit/product-pages/{product}/fields	set_product_page_field	False
POST	/api/projects/{id}/site-audit/product-pages/{product}/photos	add_product_page_photos	False
PUT	/api/projects/{id}/site-audit/product-pages/{product}/photos/main	set_product_page_main_photo	False
POST	/api/projects/{id}/site-audit/product-pages/{product}/photos/remove	remove_product_page_photo	False
PUT	/api/projects/{id}/site-audit/product-pages/{product}/sections/{section}/decision	set_product_page_decision	False
PUT	/api/projects/{id}/site-audit/semantics	set_page_semantics	False
POST	/api/projects/{id}/site-audit/semantics/analyze	analyze_page_semantics	False
POST	/api/projects/{id}/site-audit/semantics/import	import_page_semantics	False
POST	/api/projects/{id}/site-audit/semantics/import/preview	preview_page_semantics_import	False
POST	/api/projects/{id}/site-audit/semantics/pick	pick_page_semantic	False
GET	/api/projects/{id}/site-audit/semantics/sources	get_page_semantic_sources	False
POST	/api/projects/{id}/site-audit/service-pages/{product}	add_service_page	False
PATCH	/api/projects/{id}/site-audit/service-pages/{product}/fields	set_service_page_field	False
PUT	/api/projects/{id}/site-audit/service-pages/{product}/page-needed	set_service_page_needed	False
PUT	/api/projects/{id}/site-audit/tilda	set_site_tilda_codes	False
POST	/api/projects/{id}/site-images	upload_site_image	False
GET	/api/projects/{id}/site-images/{image}	get_site_image	False
GET	/api/projects/{id}/starting-point/status	get_status	False
GET	/api/projects/{id}/target-audience	get_target_audience	False
POST	/api/projects/{id}/target-audience/segments	add_audience_segment	False
PATCH	/api/projects/{id}/target-audience/segments/{segment_id}	update_audience_segment	False
POST	/api/projects/{id}/target-audience/segments/{segment_id}/approve	approve_audience_offer	False
POST	/api/projects/{id}/target-audience/segments/{segment_id}/duplicate	duplicate_audience_segment	False
PUT	/api/projects/{id}/target-audience/segments/{segment_id}/link	link_audience_segment	False
POST	/api/projects/{id}/target-audience/segments/{segment_id}/remove	remove_audience_segment	False
GET	/api/projects/{id}/traffic-readiness	get_traffic_readiness	False
GET	/api/projects/{id}/traffic-readiness/company-direct-pages	get_company_page_traffic	False
POST	/api/projects/{id}/traffic-readiness/company-direct-pages	check_company_page_traffic	False
GET	/api/projects/{id}/traffic-readiness/company-direct-pages/tracking	get_company_page_tracking	False
POST	/api/projects/{id}/traffic-readiness/legal/check	run_legal_check	False
PUT	/api/projects/{id}/traffic-readiness/legal/scope	set_legal_scope	False
PUT	/api/projects/{id}/traffic-readiness/legal/steps/{step_id}	set_legal_step	False
PUT	/api/projects/{id}/traffic-readiness/metrika	set_metrika_fields	False
GET	/api/projects/{id}/traffic-readiness/metrika/control-view	get_metrika_control_view	False
POST	/api/projects/{id}/traffic-readiness/metrika/control-view	act_on_metrika_control_view	False
GET	/api/projects/{id}/traffic-readiness/metrika/goals	get_metrika_goals	False
GET	/api/projects/{id}/traffic-readiness/metrika/page-goals	get_page_goals	False
POST	/api/projects/{id}/traffic-readiness/metrika/page-goals	act_page_goal	False
PUT	/api/projects/{id}/traffic-readiness/metrika/primary-goal	set_metrika_primary_goal	False
GET	/api/projects/{id}/traffic-readiness/page-content/{page}	get_comparison	False
POST	/api/projects/{id}/traffic-readiness/page-content/{page}	check_comparison	False
PUT	/api/projects/{id}/traffic-readiness/services/{service_id}/layout	set_service_layout	False
PUT	/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}	set_service_step	False
PUT	/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}/fields/{field_id}	set_step_field	False
POST	/api/projects/{id}/traffic-readiness/site-check	run_site_check	False
PUT	/api/projects/{id}/traffic-readiness/vk	set_vk_fields	False
POST	/api/projects/{id}/traffic-readiness/webmaster/audit	run_webmaster_audit	False
POST	/api/projects/{id}/traffic-readiness/webmaster/pages	run_webmaster_pages	False
POST	/api/projects/{id}/traffic-readiness/webmaster/recrawl	act_on_company_webmaster_recrawl	False
PUT	/api/projects/{id}/traffic-readiness/webmaster/steps/{step_id}	set_webmaster_step	False
GET	/api/projects/{id}/unit-economics	get_unit_economics	False
GET	/api/projects/{id}/usp	get_usp	False
PUT	/api/projects/{id}/usp	save_usp	True
POST	/api/projects/{id}/usp/archive	archive_usp	True
GET	/api/projects/{id}/yandex	get_yandex_sources	False
PUT	/api/projects/{id}/yandex/direct/advertiser	set_direct_advertiser	False
GET	/api/projects/{id}/yandex/direct/import	get_direct_import	False
POST	/api/projects/{id}/yandex/direct/import	start_direct_import	False
GET	/api/projects/{id}/yandex/webmaster/summary	get_webmaster_summary	False
DELETE	/api/projects/{id}/yandex/{source}	disconnect_yandex_source	False
POST	/api/projects/{id}/yandex/{source}/check	check_yandex_access	False
POST	/api/projects/{id}/yandex/{source}/connect	connect_yandex_source	False
POST	/api/projects/{id}/yandex/{source}/discover	discover_yandex_resource	False
PUT	/api/projects/{id}/yandex/{source}/resource	bind_yandex_resource	False
POST	/api/spreadsheet/rows	spreadsheet_rows	False
GET	/api/traffic-readiness/guides/{service_id}/{step_id}	get_step_guide	False
GET	/healthz	healthz	False
GET	/readyz	readyz	False
```
