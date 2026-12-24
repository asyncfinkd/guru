# Gate 3 ads and launch contracts (G03Ba)

This increment types the 52 operations of G03B: the paid tools of a product
(Search, РСЯ, «Мастер кампаний» and VK Ads), the company's Search and РСЯ groups
with their launch and plan, and what GURU reads from Direct about them.

| React consumer                 | Typed operations                                                                                                                                                                                 |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| «Инструменты» of a product     | `get_product_paid_tools`                                                                                                                                                                         |
| Product Search groups          | `add_search_group`, `edit_search_group`, `delete_search_group`, `duplicate_search_group`, `set_search_group_fixed`, `set_search_group_phrase`, `set_search_exclusion`                            |
| Product Search launch and plan | `set_search_field`, `set_search_segment`, `set_search_check`, `set_search_plan_period`, `approve_search_plan`, `get_search_plan_version`                                                         |
| Product РСЯ groups             | `add_rsya_group`, `edit_rsya_group`, `delete_rsya_group`, `duplicate_rsya_group`, `set_rsya_group_fixed`                                                                                         |
| Product РСЯ launch and plan    | `set_rsya_field`, `set_rsya_check`, `add_rsya_placement`, `edit_rsya_placement`, `delete_rsya_placement`, `approve_rsya_plan`, `get_rsya_plan_version`                                           |
| «Мастер кампаний»              | `set_master_field`, `set_master_segment`                                                                                                                                                         |
| VK Ads                         | `get_vk_ads`, `set_vk_field`, `set_vk_launch`, `set_vk_plan`, `set_vk_stage_status`, `set_vk_target_field`, `set_vk_target_segment`, `add_vk_creative`, `edit_vk_creative`, `delete_vk_creative` |
| Company Search groups          | `get_company_search`, `create_company_search_group`, `update_company_search_group`                                                                                                               |
| Company РСЯ groups             | `get_company_rsya`, `create_company_rsya_group`, `update_company_rsya_group`                                                                                                                     |
| Company launch and plan        | `get_company_launch`, `save_company_launch`, `get_company_plan`, `approve_company_plan`                                                                                                          |
| Facts of Direct                | `company_direct_status`, `product_direct_status`, `get_links`, `save_link`                                                                                                                       |

The selected generator closure now covers 373 of 386 operation IDs and 1213
schemas; 13 operations stay in F02.2.

## Generator policies

- **Unions:** also tagged with `status` (`DirectBudgetComparison`) and `at`
  (`RsyaAdIssue`).
- **Flattened parts:** the plan snapshots contain their source, a company РСЯ
  update its draft and an ad candidate its selection, as in the server's DTOs.
- **Defaults:** 19 fields: the server fills them in for a request, leaves them
  out when empty, or an ad saved earlier does not have them. A missing button is
  «none».
- **View query:** `from_direct` is an `Option`, left out when not set. With it
  the server asks Direct for the links again.
- `placement` of a РСЯ placement row is text. The one of a launch is the enum
  `CompanyLaunchPlacement`.

## Shared queries

| Query                            | Key                                                            |
| -------------------------------- | -------------------------------------------------------------- |
| `paid_tools`, `vk_ads`           | `ProductKey`                                                   |
| `company_rsya`, `company_search` | `ProjectKey`                                                   |
| `company_launch`                 | `AdGroupKey<()>` (scope, placement, group), always stale       |
| `company_paid_plan`              | `AdGroupKey<String>` with the launch version, page and goal    |
| `direct_ad_links`                | `AdGroupKey<String>` with the local ads and landing            |
| `direct_group_facts`             | `AdGroupKey<()>`                                               |
| `direct_launch_status`           | `DirectStatusKey` (a company group or a product, and the page) |

The other queries use the default policy. The writes follow the React handlers:

- `paid_tools_saved` (Search and РСЯ): the product's plan visualization.
  `master_saved`, `vk_saved`, `company_rsya_saved`, `company_search_saved` and
  `company_launch_saved` refresh no other feature.
- `company_plan_approved`: the launch status of the same group.
- `ad_links_saved` and `group_facts_read` refresh each other, for the same
  group.
- `Invalidation::AdGroupFamily` limits the last two effects to one group of one
  placement and scope, in any page state, as React's key prefix does.

Every write also refreshes the sidebar. After a refused save React reads the
exact query again for the plan approvals, the company groups and the company
launch. The UI slices do that where they send the save.

## Verification

The typed native and WASM probes exercise all 52 operations on two synthetic
projects.

- **Without Yandex:** a product and its Search, РСЯ, «Мастер кампаний» and VK
  Ads; the company's groups and launches. Covered are moved and excluded
  phrases, fixed groups that refuse edits, copies, removals, unsafe images,
  unknown values, old versions, and approvals and links refused without a goal
  or an account.
- **With Yandex:** the connected project of the G02 probe, whose Search campaign
  is confirmed for the product's page. Search and РСЯ plans are approved and
  read back by version, a campaign budget is shared by two company plans, a
  saved ad is linked to the ad in Direct and compared, and the facts of its
  group are read again without asking Direct.
- **Access:** logout 401, and a second account's 404 for all 52 operations.

All Yandex answers come from the loopback stub. It now also has the ad group and
the keyword of the product's campaign. Not exercised: shopping and listing ads,
callouts and quick links read from Direct.

The probe's steps are boxed. In a debug WASM build the stack frames of its
nested futures added up to more than the 1 MiB stack and Chromium's tab crashed.
`ProductPaidTools` alone is about 5 KB, so UI code should keep it behind the
query's shared value and not hold copies across an `await`.

```sh
GURU_CONTRACT_API_ORIGIN=http://127.0.0.1:58206 \
GURU_CONTRACT_BROWSER_ORIGIN=http://127.0.0.1:58207 \
  pnpm --filter @guru/web test:rust-g03-ads-contract
```

The native test needs a seed, used once, and the stub:
`GURU_ADS_SEED_ONLY=1 GURU_ADS_FIXTURE_OUTPUT=/tmp/guru-ads.json` with the same
command, then `cargo test --test real_api g03_ads -- --ignored` with that
`GURU_ADS_FIXTURE_OUTPUT`, as for [G02](rust-g02-traffic-contracts.md).

2026-12-25, disposable PostgreSQL 16/API, Chromium 160.0.8195.19: native 2/2;
Chromium 327 API requests. The G02 probe, whose seed is now shared, still passes
with 227 requests.

CI serves the probes on ports below 32768. Linux may give the higher ones to an
outgoing connection, which once made the stub's port busy.
