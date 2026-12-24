# Gate 4 evaluation contracts (G04Aa)

This increment types the 17 operations of Gate 4 that were left; `get_business`
came with Unit Economics.

| React consumer                     | Typed operations                                                                         |
| ---------------------------------- | ---------------------------------------------------------------------------------------- |
| Page, tool cards and their facts   | `get_evaluation_tools`, `get_evaluation_data`                                            |
| Report imports and their history   | `preview_evaluation_import`, `commit_evaluation_import`, `delete_evaluation_import`      |
| Search workspace, exact report     | `get_evaluation_search_report`, `get_exact_direct_report`                                |
| Campaign registry with landings    | `get_campaign_landings`, `confirm_campaign_landing`                                      |
| Plan link and approved comparisons | `get_approved_comparisons`, `set_evaluation_plan_link`                                   |
| Change journal                     | `add_evaluation_iteration`, `update_evaluation_iteration`, `delete_evaluation_iteration` |
| Confirmed business                 | `save_business`, `close_business`                                                        |
| Ecommerce visits (Gates 4 and 5)   | `get_visits`                                                                             |

The selected generator closure now covers 321 of 386 operation IDs and 986
schemas; 65 operations stay in F02.2.

## Generator policies

- **Required queries:** a required ID, date or string enum in the address is a
  plain typed argument, such as the placement of a campaign's landings.
- **View queries:** optional booleans, and enums that OpenAPI marks optional
  only by leaving them out of `required`, are `Option` arguments.
- **`If-Match`:** `save_business` declares its version as an integer, the other
  operations as a string. Both are `version: i64`.
- **Defaults:** 17 fields that the server fills in, or leaves out of an answer
  when empty. `EvalImportMode` defaults to `skip` and absent Webmaster query
  evidence is empty, as in the server.
- **`EvalHistoryItem.error`** stays an open object. The server stores several
  kinds of refusal there, and no screen reads it.

## Shared queries

| Query                  | Key                                                                 |
| ---------------------- | ------------------------------------------------------------------- |
| `evaluation_tools`     | `CompanyProductKey`                                                 |
| `evaluation_data`      | `CompanyProductKey`                                                 |
| `approved_comparisons` | `ApprovedComparisonsKey` (placement, company only, version, report) |
| `campaign_landings`    | `CampaignLandingsKey` (campaign, placement, read from Direct)       |
| `search_report`        | `SearchReportKey` (upload, campaign)                                |
| `exact_direct_report`  | `ExactDirectReportKey` (report, campaign, placement, page, period)  |
| `ecommerce_visits`     | `EcommerceVisitsKey` (counter, items, period, traffic)              |

`exact_direct_report` is read on every mount, without retries or a refresh on
focus. `ecommerce_visits` stays fresh for five minutes and does not retry. The
others use the default policy.

`QueryFamily::EVALUATION` names the six reads that React keeps under
`['project', id, 'evaluation', …]`; the business periods are now
`QueryFamily::Business`. The earlier refreshes of the evaluation (Unit Economics
saves and a Webmaster passport fetch) cover all six.

The writes follow the React handlers. Where React sends a request outside a
mutation, the sidebar is not refreshed:

- `evaluation_imported`: the evaluation; after an accepted file also the
  forecasts, the sidebar and the navigator.
- `evaluation_changed` (removed import, journal, plan link of a campaign) and
  `approved_plan_linked`: the evaluation; only the second refreshes the sidebar.
- `campaign_landing_saved`: the answer replaces the landings, and the business
  periods are read again.
- `business_saved`: the evaluation, the forecasts, the lifecycle and the message
  logic of every scope. `business_closed` and `business_refused`: only the
  business periods.
- `ecommerce_item_saved`: Gate 2's confirmed items now also refresh the visits.

## Verification

The typed native and WASM probes create a synthetic account, project and product
with their pages, and import a synthetic Direct report of one Search campaign.
All 17 operations are exercised.

- **Import:** an unknown file refused in the preview, unconfirmed properties
  refused at the import, a first import, the same file again, a replaced
  revision, and a removed upload with its 404.
- **Reports:** the replaced upload of the Search workspace opened, both
  revisions of the campaign's report as exact Direct reports with their scope,
  and the 404 of an unknown upload and of another period.
- **Landings:** a group confirmed for the product's page and read again, and an
  unknown group refused.
- **Plan:** the comparison rows of the product and the company, an unknown plan
  refused and a link cleared.
- **Journal:** a change without its new value and one checked before it was made
  are refused; one is added, edited, compared and deleted.
- **Business:** a lead outside the period, a saved one, the same lead saved
  again without a conflict, an old version and an old profit basis (409), wrong
  costs, and the closed profit.
- **Visits:** a reversed period and the missing counter.
- **Access:** logout 401, and a second account's 404 for all 17 operations.

Not exercised here: approved plans and their comparison, landings read live from
Direct, and visits answered by Metrika. They need an approved paid plan or a
connected Yandex account; the API's own tests cover them.
