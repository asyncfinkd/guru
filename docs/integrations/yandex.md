# Yandex connection (passport «Подключение источников данных»)

Ported 2026-12-06. This doc covers the OAuth connection of a project to Yandex
Webmaster, Metrika and Direct, the Wordstat Cloud client, and the passport cards
that drive them (docs/domain/01-gates-0-2.md, «Project passport» item 3). The
Direct import into Gate 4 and the passport fetch of «Показатели проекта» are
described below.

Code:

- `crates/domain/src/yandex.rs`: sources, scopes, target and site matching, card
  state, guide note.
- `crates/integrations/src/yandex/`: `oauth`, `webmaster`, `metrika`, `direct`,
  `wordstat`.
- `crates/integrations/src/secrets.rs`: token encryption.
- `crates/db/src/oauth_accounts.rs`
- `crates/http/src/routes/yandex.rs`
- `apps/web/src/features/passport/passport-sources.tsx` and
  `passport-source-panels.tsx`

## Configuration

The API starts without any of these variables. In that case the cards read «Не
настроено: на сервере нет OAuth-приложения Яндекса или ключа шифрования
токенов.» and «Подключить» is disabled. Values are never logged: at start the
API logs only whether each part is configured.

| Variable                                                 | Meaning                                                                                                                                                                                                                                                     |
| -------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `YANDEX_CLIENT_ID`, `YANDEX_CLIENT_SECRET`               | The Yandex OAuth application. It needs the scopes `webmaster:hostinfo`, `webmaster:verify`, `metrika:read` and `direct:api`. Enable `metrika:write` for the optional Gate 2 page-goal management flow. Ordinary Metrika sign-in requests read access only.  |
| `YANDEX_DIRECT_CLIENT_ID`, `YANDEX_DIRECT_CLIENT_SECRET` | Optional separate application for Direct (legacy used one). If unset, Direct uses the main application.                                                                                                                                                     |
| `YANDEX_REDIRECT_URI`                                    | Defaults to `https://guru-api.shamiladze.com/api/integrations/yandex/callback`. It must be registered in the application(s).                                                                                                                                |
| `GURU_TOKEN_KEY`                                         | Base64 of 32 random bytes (`openssl rand -base64 32`). Required to store tokens: without it «Подключить» is refused (`not_configured`). An invalid value stops the API at start. Changing it makes stored grants unreadable, so they must be re-authorized. |
| `YANDEX_CLOUD_API_KEY`, `YANDEX_CLOUD_FOLDER_ID`         | The Wordstat (Search API) key of the server. Without them Wordstat is «не настроено» (`cloud_setup_required`).                                                                                                                                              |
| `GURU_WEB_ORIGIN`                                        | Fallback callback origin for same-origin, missing or no-longer-allowed initiating origins. Defaults to the first `GURU_CORS_ORIGINS` origin.                                                                                                                |
| `YANDEX_API_BASE`                                        | Hidden, for tests and local stubs only. Sends every Yandex endpoint to one base URL.                                                                                                                                                                        |

## Flow

1. **«Подключить»** calls `POST /api/projects/{id}/yandex/{source}/connect`.
   This requires a project member, a project site, the OAuth app and
   `GURU_TOKEN_KEY`. The call:
   - creates a random state and a PKCE S256 verifier;
   - stores the state's SHA-256 in `oauth_states`, with a 10-minute expiry, the
     user, project and source, the SHA-256 of a random binding, and the
     initiating browser origin when it matches `GURU_CORS_ORIGINS`;
   - sets the binding as an HttpOnly, `SameSite=Lax` cookie
     `guru_yandex_oauth_<8 bytes of the state hash>`, limited to the callback
     path. Each attempt has its own cookie, so several sources can be authorized
     at once;
   - returns the authorize URL with the source scope and the S256 challenge.

   The web opens that URL in the same tab. Legacy opened a new tab and polled
   for the result.

2. **Callback** `GET /api/integrations/yandex/callback`:
   - Takes the state once (delete-returning). An unknown or reused state returns
     an HTML page with the `invalid_state` text.
   - Then checks, in this order: expiry (`authorization_expired`), the cookie
     (`invalid_state`), that the signed-in user is the one who started the flow
     (`invalid_state`), and membership.
   - Maps a Yandex error parameter: `access_denied` becomes
     `authorization_denied`; anything else becomes `oauth_callback_failed`.
   - Exchanges the code with the verifier and checks that the granted scope
     covers the source (`invalid_scope`).
   - Identifies the account: Webmaster user id, Metrika login
     (`login.yandex.ru/info`), or Direct `Clients.get` login, role and
     representative role.
   - Replaces the project grant for that source with the tokens sealed.
   - Redirects to the initiating origin if it is still in the configured CORS
     allowlist, otherwise `GURU_WEB_ORIGIN` (including existing attempts without
     an origin), at
     `/projects/{id}/passport?yandex=<source>&result=authorized|<code>`.

   The code, tokens and state are never logged.

3. **Discover** `POST …/{source}/discover` finds the project resource. It reads
   no statistics.
   - **Webmaster:** the host whose `exact_site` equals the project target. The
     host must be verified (`host_not_verified`) and its main mirror must be the
     target (`main_mirror_mismatch`). Owner = the Yandex uid.
   - **Metrika:** if Gate 2 has «ID счётчика», that counter, which must match
     the site (`resource_mismatch`). Otherwise the counters whose site matches
     the target. Owner = the counter owner login.
   - **Direct:** see «Direct advertiser» below. The bound resource is the
     advertiser (ClientId as a string, owner = its login, label «<site> ·
     <login> · №<ClientId>»), with the `Client-Login` to send and the proven
     project campaigns.

   One match is bound at once. Several matches are returned for «Выберите ресурс
   проекта» and bound with `PUT …/{source}/resource`. No match leaves the reason
   code.

### Metrika page-goal write authorization

The Gate 2 page-goal panel explicitly requests `metrika:read metrika:write`. The
**owner of the existing GURU OAuth application** must first enable
`metrika:write` in its [Yandex OAuth cabinet](https://oauth.yandex.ru/), keeping
all existing scopes, Client ID and redirect URI. See
[Yandex Metrika API authorization](https://yandex.ru/dev/metrika/ru/intro/quick-start)
for the scope requirements. An application lacking that permission returns
`invalid_scope` even before the user can grant consent.

The application then asks the user to consent under the already connected Yandex
account. The OAuth upgrade verifies the same account, grant, counter and target
before storing the new tokens. Rejection preserves the existing read grant. The
passport shows a dedicated recovery explanation for rejected write scope or
missing counter edit access. Return to Gate 2 and repeat «Разрешить запись в
Яндекс Метрике» after correcting the provider settings.

For a controlled page-goal test, open each exact marked URL in a fresh private
browser session, enable analytics cookies if the website requires consent, and
visit that page only. Robot filtering can exclude automated browser traffic; use
ordinary human browser sessions for production acceptance. The provider normally
needs time to process the pageview before it appears in the report. Click the
GURU verification action after that processing. A positive reach can be
confirmed when the marked visit and goal reach are reported. A negative zero
requires the currently bound counter's visit timeout plus the provider's
processing delay, measured from the first confirmed check of the marked
pageview. The panel displays the reported counter timeout and the earliest
possible negative recheck time in UTC, when these facts are available.

### Direct advertiser

Legacy `directDiscover` / `discoverDirectProject` (`yandex-passport.cjs`),
ported 2026-12-06. Code: `domain::yandex::{direct_route, direct_project_href}`,
`routes::yandex::direct_project`, `integrations::yandex::direct`.

1. **Which advertiser.** The login named in «Подробности» → «Логин рекламодателя
   в Директе» (`PUT …/yandex/direct/advertiser`, stored on the grant as
   `direct_advertiser` and kept when the source is authorized again). Without
   it, the one account of the Gate 4 campaign registry (`evaluation_campaigns`,
   family `yandex_direct`, numeric ids), as legacy `guruPassportDirectInputs`.
   Legacy only had the registry; the field is a rewrite addition so a
   representative can connect before any import. The card opens «Подробности»
   after a Direct discovery that found nothing.
2. **Route** (`direct_route`), after `Clients.get` of the token (v5; another
   ClientId than the grant → `account_mismatch`):
   - no name, or the token's own login / ClientId → the token's own account; an
     agency without a name → `confirm_direct_binding`;
   - an agency → `AgencyClients.get` (v5, at most 4 pages of 100) for exactly
     that `SUBCLIENT`; none → `advertiser_not_delegated`;
   - a `CLIENT` whose representative role is `CHIEF` → `Clients.get` **v501 with
     `Client-Login: <login>`**; it must answer one client with exactly that
     login, another ClientId, not an agency, else `advertiser_not_delegated`;
   - anyone else → `advertiser_outside_account`.
3. **Campaigns** (v501, with the `Client-Login` of another advertiser): the
   registry ids of that account by `Ids` (a missing one →
   `campaign_access_missing`), else the whole inventory (none →
   `direct_cabinet_empty`; more than 50 → `inventory_partial`).
4. **Ad-URL proof** (`Ads.get` v501, 10 campaigns per call, 4 pages of 250,
   `Href` of the seven legacy ad types): an ad with one link on exactly the
   project origin (`direct_project_href`: same scheme and host, no credentials
   or fragment; tracking parameters allowed) proves its campaign. Registry
   campaigns must all be proven; inventory campaigns keep the proven ones. None
   → `direct_project_campaigns_not_found`.
5. The bound resource stores `resource_client_login` (null = own account) and
   `resource_campaigns` (migration
   `20270147000000_yandex_direct_advertiser.sql`). «Проверить права» runs the
   same discovery; a report import must send `resource_client_login` as
   `Client-Login` and read only `resource_campaigns`.

6. **«Проверить права»** `POST …/{source}/check` re-reads the bound resource.
   - Denials (`authorization_revoked`, `permission_missing`, `host_not_found`,
     `resource_mismatch`, …) set access to `forbidden`.
   - Outages (`api_unavailable`, `network_unavailable`, `rate_limit`) only
     record the code.
   - When the project site changes, the binding no longer matches the target and
     the card goes back to `authorized` and «Подключить» finds the resource
     again.
7. **«Отключить»** `DELETE …/{source}` deletes the grant and revokes the token
   at Yandex (best effort).
8. `GET …/webmaster/summary` returns the indexing basics of the bound host (SQI,
   pages in search, excluded, problems). It is not shown in the passport yet.

Tokens:

- A read refreshes the token when it expires within 60 s, and retries once on
  a 401.
- A refused refresh marks the grant `reauthorize`. The card then offers
  «Авторизовать заново» with the line «Доступ истёк или отозван. Войдите в
  Яндекс заново.»

## Card state

`domain::yandex::connection_state` is computed in this order:

| State            | Condition                                                                           | Badge / button                                              |
| ---------------- | ----------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| `not_configured` | No OAuth app or no `GURU_TOKEN_KEY` (Wordstat: no Cloud key)                        | «Не подключён» / «Подключить», disabled                     |
| `not_connected`  | No grant                                                                            | «Не подключён» / «Подключить»                               |
| `reauthorize`    | The refresh was refused                                                             | «Не подключён» / «Подключить» (re-authorize)                |
| `authorized`     | A grant, but no bound resource matching the target, or the last check denied access | «Не подключён» / «Подключить» (finds or binds the resource) |
| `connected`      | A bound resource, matching the target, with access not denied                       | «Подключён» / «Обновить» (checks rights)                    |

Wordstat runs no request from the passport. With the Cloud key it is
`authorized`, and the button shows `budget_required` (the budget and consent
screen is not ported). Without the key it shows `cloud_setup_required`. Either
way the guide opens.

Guide note (`guide_note`):

- `no_site`: «Укажите адрес сайта проекта.»
- `denied`: «Текущая проверка не подтвердила доступ.» plus the code text
- `confirmed`: «Права подтверждены через API. Повторно предоставлять их не
  нужно.»
- `not_checked`: «Права ещё не проверены для текущих настроек.»
- `needs_account`: «Для проверки нужен авторизованный аккаунт…»

## Storage

Migration `20270135000000_oauth_accounts.sql`.

- `oauth_accounts`: one grant per (project, source).
  - Account: client id, account id, login, Direct role and representative role,
    scopes.
  - Tokens: `access_token` / `refresh_token` sealed with AES-256-GCM. The key is
    HKDF-SHA256 from `GURU_TOKEN_KEY`, with a random 12-byte nonce and AAD =
    account row id + field name.
  - Status and resource: `expires_at`, `status authorized|reauthorize`, the
    bound resource (`resource_id`, name, owner, target),
    `access available|forbidden`, `checked_at`, `last_error`.
  - Deleting the project cascades; deleting the connecting user keeps the grant
    (`connected_by` set to null).
- `oauth_states`: state hash, binding hash, project, user, source, PKCE
  verifier, `expires_at`. Taken once. Expired rows are deleted by the hourly
  cleanup.

## Provider clients

Every call goes through `Yandex::send`:

- rustls, with no redirects followed;
- a 12 s timeout;
- a 1 MiB body cap (`api_schema` past it);
- a `governor` limiter per provider;
- 429 with `Retry-After` maps to `rate_limit`.

Int64 ids (counters, ClientId, campaign ids) are kept as strings.

| Client      | Calls                                                                                                                                                                                                                                                                                                                                                                                                                       |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `oauth`     | `authorize_url`, `exchange_code`, `refresh`, `revoke`, `identity`                                                                                                                                                                                                                                                                                                                                                           |
| `webmaster` | `webmaster_user`, `webmaster_discover`, `webmaster_verification`, `webmaster_summary`, `webmaster_setup_audit`                                                                                                                                                                                                                                                                                                              |
| `metrika`   | `metrika_discover`, `metrika_goals`, `metrika_totals`                                                                                                                                                                                                                                                                                                                                                                       |
| `direct`    | `direct_principal`, `direct_managed_client` (v501, `Client-Login`), `direct_agency_client`, `direct_campaigns_by_ids`, `direct_ads` (v501), `direct_campaigns` and `direct_report` (API **v501**, legacy `DIRECT_EXTENDED`: v5 does not return «Единая перфоманс-кампания», the default type of new cabinets; `direct_report` 201/202 → `ReportOutcome::Pending { retry_after }` clamped to 30…900 s), `direct_poll_report` |
| `wordstat`  | `wordstat_dynamics` (Search API, behind the Cloud config)                                                                                                                                                                                                                                                                                                                                                                   |

Direct error mapping:

| Direct code        | Our code                     |
| ------------------ | ---------------------------- |
| 53                 | `authorization_revoked`      |
| 54, 58, 3000, 3001 | `direct_access_required`     |
| 513                | `advertiser_outside_account` |
| 152, 506           | `rate_limit`                 |

The texts of all codes are the legacy `GURU_PASSPORT_SOURCE_ACTIONS`, in
`passportSources.actions`. The HTTP error is `yandex` with the code: 503 not
configured, 429 rate limit (`details.retry_after`), 502 outage, 409 otherwise.

## Saved Search group in Gate 3

A refresh of a Search group uses the account, campaign, external group and page
already verified through the saved Gate 3 ad association. The read uses
`AdGroups.get`, `Campaigns.get`, `Keywords.get`, `Ads.get`, and the selected
sets from `Sitelinks.get` and `AdExtensions.get`. Group and campaign minus
phrases are separate. The keyword operators and all responsive text variants are
retained. Missing provider values stay unknown, and an unavailable refresh
retains the last successful observation with its timestamp.

## Campaign strategy in Gate 3

The existing Passport Direct refresh reads `BiddingStrategy` and
`PackageBiddingStrategy` with `Campaigns.get`. Gate 3 displays the saved
observation for the linked page and placement, including the advertiser currency
and the time of the read. Weekly limits and exact dated limits are kept
distinct. The unified Search and network setting and package strategies carry
their original scope, so their limits are never compared as placement budgets.
Direct budget limits are before VAT.

## Direct report import

For project-bound campaigns with a confirmed Gate 2 Metrika goal in the
campaign's registered scope, the same import can request a
`CAMPAIGN_PERFORMANCE_REPORT` with `Goals`, `AttributionModels=["LC"]` and
`AdNetworkType`. Direct returns `Conversions_<goal>_LC` in place of
`Conversions`. GURU keeps the existing all-goal performance report and attaches
the goal results by campaign and placement. The additional read contributes no
cost, clicks or impressions to the ledger. Goal selection changes invalidate the
import receipt for the same dates; older values remain in import history.

The passport Direct card «Обновить» (connected and bound) starts the import of
the Direct statistics into Gate 4 (domain/02-gates-3-5.md «API import»). Metrika
and Webmaster «Обновить» = re-check, then the passport fetch (below).

- `POST /api/projects/{id}/yandex/direct/import` → 202 `DirectImportStatus`.
  Refusals: 503 `not_configured` (no Direct app or no `GURU_TOKEN_KEY`), 409
  `authorization_required` (no grant), `authorization_revoked` (grant needs
  «Авторизовать заново»), `binding_required` (no advertiser bound to the current
  project site). One unfinished import per project
  (`dedupe_key = direct_report_import:<project>`): a second click returns the
  running one.
- `GET /api/projects/{id}/yandex/direct/import` →
  `{ job, updated_at, data_through }`: the newest job (`status` queued / running
  / done / failed, `note` `report_pending`, `error` code, `exhausted`,
  `imports[] {slice, import_id, outcome, failed}`) and «Последнее обновление»
  from the newest `source = 'api'` import.
- The job `direct_report_import` (`crates/http/src/jobs/direct_import.rs`,
  payload with the fixed report dates and optional requested period end): checks
  the grant and binding again, reads `Clients.get` (must be the bound
  `ClientId`, else `binding_mismatch`; an agency → `confirm_direct_binding`),
  requests both reports (`/json/v501/reports`, `processingMode=auto`). 201/202 →
  the job is queued again after `retryIn` (note `report_pending`, «Директ
  формирует отчёт, повтор запланирован.»), for at most 2 h. 200 → the TSVs are
  validated and committed per slice. Every token read goes through `with_token`
  (refresh before expiry, one retry on 401, a refused refresh marks the grant
  `reauthorize`); the grant is re-read before each call. Tokens are never
  logged; the job logs row counts only.
- The import uses the confirmed company evaluation period from the passport,
  plus the distinct baseline and completed evaluation windows of confirmed
  product/category landings. The company passport totals retain their own
  campaign report and comparable baseline calculation. All dates stop at the
  last completed Moscow day, and the original requested end is retained. The
  company fallback remains the last 30 completed days. A scoped window already
  covered by complete exact facts or disjoint complete daily facts is reused.
  The same existing import job polls and commits each missing window, remembers
  completed windows across retries, and reuses the active receipt for completed
  periods of the same advertiser. Overlapping aggregates are never clipped or
  added. The scoped coverage denominator for the current period is elapsed
  completed days; auxiliary goal and gallery results remain independent of core
  reports.
- Retryable codes (legacy `GURU_PASSPORT_RETRYABLE`): `network_unavailable`,
  `api_unavailable`, `rate_limit` (after `Retry-After`), `report_pending`,
  `api_schema`, `database`; backoff 30 s doubling to 1 h, 5 attempts, then
  «Ошибка получения: автоматические повторы исчерпаны. …». Other codes fail at
  once («Ошибка получения: …»).
- Web: «Обновляем…» while the job runs (the card polls every 2 s), then «Данные
  обновлены.» / the error line; «Подробности» «Последнее обновление: <время> ·
  данные по <дата>» or «Не выполнялось».
- Not built: Metrika and Webmaster imports into Gate 4, the agency sub-client
  choice, a trigger from the Gate 4 card.

## Passport fetch («Показатели проекта»)

For Gate 4, refreshing the bound Метрика counter also imports entry-page totals
for the confirmed company evaluation period. The source groups on
[`ym:s:startURL`](https://yandex.ru/dev/metrika/ru/stat/attributes/visitsbehavior_/start_url)
within the connected host. The importer matches the saved company or product
page by its exact path and functional parameters, discarding UTM parameters and
the Yandex click ID. When several observed URLs match, a second report requests
their combined totals so the same visitor is counted once. Target visits require
the active goal confirmed for that scope.

These reports use the evaluation import history and carry the counter, page,
period, completeness date and refresh time. Sampled, truncated or incomplete
data yields an unsuccessful refresh for that page. Its last complete report
remains available alongside file imports.

Legacy `passport-fetch` with `assessmentOnly` (`yandex-passport.cjs` `metrika`,
`directPassportReports`, `directCampaignTotals`), ported 2026-12-06 for the
**company** scope (Webmaster added 2026-12-07). It fills the passport
«Показатели проекта» rows (domain/01-gates-0-2.md «Facts and dynamics»).

Code: `crates/domain/src/passport_assessment.rs` (windows, pair, comparison,
coverage, status, Direct TSV totals),
`crates/integrations/src/yandex/metrika.rs` (`metrika_zone`,
`metrika_site_stat`), `direct.rs` (`ReportRequest::campaigns`), `webmaster.rs`
(`webmaster_query_history`), `crates/db/src/passport_facts.rs`,
`crates/http/src/jobs/passport_fetch.rs`,
`crates/http/src/routes/passport_metrics.rs`,
`apps/web/src/features/passport/passport-metric-rows.tsx`.

- **When.** `GET /api/projects/{id}/passport-metrics` (and a change of the
  company periods) queues the fetch of every «Подключён» Webmaster / Metrika /
  Direct source when the company periods are confirmed and the evaluation has
  started, and the newest fetch of that source is older than today (Moscow) or
  was for other periods (legacy daily sync). «Обновить» of a connected Metrika
  or Webmaster card = access check, then
  `POST /api/projects/{id}/passport-metrics/fetch {source: "metrika" | "webmaster"}`;
  of a connected Direct card = the Gate 4 import above plus
  `{source: "direct"}`. 202 `PassportMetrics`; 409 `binding_required` when the
  source is not «Подключён»; 404 for `wordstat`. One unfinished fetch per
  project and source (`dedupe_key = passport_fetch_<source>:<project>`); payload
  `{basis}` = the company periods asked for.
- **Windows** (legacy `GuruPassportPeriods.windows/pair`): the whole baseline;
  the available evaluation days `[after.start, min(after.end, yesterday)]`; the
  pair = the last d baseline days and the first d evaluation days, d = the days
  the source is complete through. Stored roles `baseline`, `before` (the pair's
  baseline side), `after`.
- **Metrika** (job `passport_fetch_metrika`): `GET /management/v1/counter/{id}`
  (the counter must still be the site's, its `time_zone_name` gives «today»),
  then `GET /stat/v1/data` with `ids`, `metrics=ym:s:visits,ym:s:users`,
  `filters=ym:s:startURLDomain=='<host>'`, `attribution=lastsign`,
  `accuracy=full`, `lang=ru`, `date1/date2`. The answer must echo the counter,
  dates, metrics and filter; `sample_share` must be in (0, 1] when sampled.
  Complete through = the counter-zone day of `now − data_lag` minus one. A slice
  is stored only when unsampled and complete through its end. Values: `traffic`
  = visits, `visitors` = users. With a confirmed company goal (Gate 2 «Главная
  цель» «Работает» for the bound counter, domain/01-gates-0-2.md) the job first
  reads `GET /management/v1/counter/{id}/goals`; a goal still active there adds
  `ym:s:goal<id>visits`, `ym:s:goal<id>reaches` to the same read:
  `target_visits`, `goal_reaches`, `metrika_conversion` = 100 · target visits /
  visits (visits > 0) (legacy `siteDataset`). A slice stores the goal it was
  read with (`passport_metric_facts.goal_id`); goal values count only for the
  current goal, and the Metrika fetch basis includes the goal, so another goal
  fetches again.
- **Webmaster** (job `passport_fetch_webmaster`; legacy `webmasterRead` /
  `webmasterHistory` / `webmasterPrefix`): the bound host of the bound Webmaster
  user, `GET /v4/user/{uid}/hosts/{host}/search-queries/all/history` with
  `date_from`, `date_to`, `device_type_indicator=ALL`,
  `query_indicator=TOTAL_SHOWS, TOTAL_CLICKS, AVG_SHOW_POSITION` (Moscow days).
  Days outside the period are skipped; a repeated day, a non-integer count, a
  negative position or more clicks than shows → `api_schema`; a day counts only
  with both shows and clicks. Order: the available evaluation days first — the
  slice ends at the last day of the unbroken run from the evaluation start
  (Webmaster lags a few days), and that day sets the pair; then the whole
  baseline; then the pair's baseline side when it is not the whole baseline. A
  slice covers the days the answer has (`complete` only when they are the asked
  period); a gap inside them → no slice (never zero). Values:
  `organic_impressions` = Σ shows, `organic_clicks` = Σ clicks, `organic_ctr` =
  100 · clicks / shows (shows > 0), `organic_position` = Σ(position · shows) /
  shows when every day with shows has a position ≥ 1. `HOST_NOT_INDEXED` /
  `HOST_NOT_LOADED` (`no_statistics`) → nothing stored. The same refresh
  independently requests the exact Gate 0 company and product URLs through
  `POST /v4/user/{uid}/hosts/{host}/query-analytics/list` (`URL`, `TEXT_MATCH`,
  `WEB_LOCATION`, all devices, all regions). The path and query are compared as
  published, with fragments ignored. Only the completed days in the provider's
  two-week window with both clicks and impressions are saved. Gate 4 retains one
  active import per URL, scope, source filters and month, updating days returned
  again and retaining older days missing from a refresh. This page history is
  independent of the site's aggregate Passport metrics.
- **Direct** (job `passport_fetch_direct`): `Clients.get` must be the bound
  advertiser (as the import); the proven project campaigns of the binding
  (`resource_campaigns`; none → `direct_project_campaigns_not_found`). Per
  window one `CAMPAIGN_PERFORMANCE_REPORT`
  (`CampaignId, Impressions, Clicks, Cost` + `ClientLogin` for a managed
  advertiser), `Filter CampaignId IN …` (+ `ClientLogin EQUALS`), without VAT,
  name `GURU_C_<fnv64>` of advertiser, login, dates and campaigns. 201/202 →
  queued again after `retryIn` (note `report_pending`, 2 h at most). Totals:
  every row a project campaign, once; `--` → `partial_statistics`; cost summed
  in kopecks; CTR = clicks / impressions. A window ending after today − 4 with a
  missing campaign or all zeros → `direct_statistics_settling`; a window
  starting before the 1st of the month three years back → `partial_statistics`.
  Moscow days; currency from `Clients.get`.
- **Storage.** `passport_metric_facts` (migration `20270152000000`): one row per
  scope, source, role and metric with the period, value (`numeric(20,6)`),
  completeness, currency, the resource id it was read from and `received_at`. A
  fetched role replaces its rows. Only facts of the currently bound counter /
  advertiser are shown. Not exported (`NOT_EXPORTED`).
- **State in the rows.** A queued or running fetch → «Получение данных» (status
  and values); queued with `report_pending` / a retry code → that code's text;
  failed → «Ошибка получения» (cell) and «Ошибка получения: <code text>»
  (Динамика); done with a Direct note (e.g. `direct_statistics_settling`) → its
  text; otherwise «Ожидается статистика». The page polls every 3 s while a fetch
  is queued or running (`fetching`).
- Logs: roles and counts only; no tokens, counter, host, advertiser or campaign
  ids.
- Not built: category / product page scopes (legacy `metrikaProduct`: entry-URL
  and page-hit filters; Direct per-ad ownership), Metrika goal rows of category
  / product pages, Заявки / Звонки (legacy: Gate 6 reports and manual results,
  not Metrika), traffic-source breakdown, Webmaster page rows (`url-monitoring`)
  and the popular queries / indexed pages details, legacy retry limits per
  scope.

## Webmaster setup audit

Gate 2 «Яндекс Вебмастер · Компания» (rules: domain/01-gates-0-2.md «Яндекс
Вебмастер · автоматические проверки»).

- `POST /api/projects/{id}/traffic-readiness/webmaster/audit` («Проверить
  Вебмастер», «Проверить Яндекс»): the API read and the public crawl in
  parallel; `POST …/webmaster/pages` (a step's «Проверить»): the crawl only.
  Both store the reads in `webmaster_checks` (migration
  `20270151000000_webmaster_checks.sql`, one row per project and kind) and
  return the Gate 2 view. 422 when the block is «Не требуется» or the project
  has no usable main address.
- The API read (`webmaster_setup_audit`) uses the bound host, else discovery for
  the main address (none → `host_not_found`, several → `binding_ambiguous`); an
  unverified host → `host_not_verified`. It reads
  `/user/{uid}/hosts/{host}/diagnostics` and `/sitemaps?limit=100` through
  `with_token`; a failed part is stored as unavailable, only
  `authorization_revoked` stops the read. Provider codes become an «unavailable»
  audit with that code, never a 5xx. Nothing but codes and counts is logged.
- The passport Webmaster card shows «Сводка Яндекса»
  (`GET …/yandex/webmaster/summary`) when connected: «В поиске N, исключено M.»,
  «ИКС», «Проблемы сайта: фатальные …».

## Gaps against legacy

- Legacy shares one Yandex account across projects. Here a grant belongs to a
  project and source, so a second project connects again.
- Direct: legacy took the advertiser only from imported reports (the campaign
  registry); the rewrite also accepts a typed login. Without registry campaigns
  the whole inventory of the advertiser is checked by the ad-URL proof (legacy
  asked for registry campaigns when a login was named).
- Webmaster asks for `webmaster:hostinfo webmaster:verify`, as the legacy
  central flow (a token with only `hostinfo` got `403 ACCESS_FORBIDDEN` in
  production, 2026-12-06).
- Wordstat: the budget and consent screen and the passport check are not built
  (client only).
- Same-tab redirect instead of the legacy new tab with polling.
