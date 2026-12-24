# Gate 3 content and calendar contracts (G03Aa)

This increment types the 43 operations of G03A: messages and creatives, the
content plan with its materials and visualization, the company blog and the
marketing calendar. G03Ac added the two operations of the company's tools. Paid
tools, Search, РСЯ, VK and launches come with G03B.

| React consumer              | Typed operations                                                                                                                                                                                                                     |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| «Что мы доносим до клиента» | `get_company_message`, `set_company_message_variant`, `set_company_message_choice`, `get_company_message_logic` and the same four of a product                                                                                       |
| Creative editor             | `get_company_creative`, `approve_company_creative`, `get_product_creative`, `approve_product_creative`                                                                                                                               |
| «Контент-план»              | `get_content_plan`, `set_plan_period`, `set_plan_base`, `add_plan_activity`, `set_plan_activity_date`, `bind_company_activity_creative`, `delete_plan_activity` and the same seven of a product; `set_plan_tool_dock` (company only) |
| Company tools (G03Ac)       | `get_company_tools`, `set_company_tool_service`                                                                                                                                                                                      |
| Creative materials          | `get_company_materials`, `save_company_material`, `get_product_materials`, `save_product_material`                                                                                                                                   |
| Plan visualization          | `get_plan_visualization`, `get_product_plan_visualization`, `set_plan_article_date`                                                                                                                                                  |
| «Блог · Компания»           | `get_company_blog`, `add_blog_article`, `edit_blog_article`                                                                                                                                                                          |
| «Маркетинговый календарь»   | `get_calendar`, `add_calendar_event`, `edit_calendar_event`, `act_on_calendar_event`, `set_calendar_plan`, `set_calendar_note`                                                                                                       |

The selected generator closure now covers 286 of 386 operation IDs and 729
schemas; 100 operations stay in F02.2.

## Generator policies

- **Unions:** `BlogEdit` is tagged with `op`, next to `kind` and `action`.
- **View queries:** `VIEW_QUERIES` names the optional view settings of the plan,
  visualization and calendar reads. They are `Option` arguments, left out of the
  address when not set, so the server keeps choosing the default.
- **Defaults:** 18 fields that the server fills in when a request leaves them
  out, or leaves out of an answer when empty or false.
- `guru_contracts` re-exports `NaiveDate`, which the client's arguments use.

## Shared queries

| Query                | Key                                                     |
| -------------------- | ------------------------------------------------------- |
| `message`            | `CompanyProductKey`                                     |
| `message_logic`      | `CompanyProductKey`                                     |
| `creative`           | `CompanyProductKey`                                     |
| `creative_materials` | `CompanyProductKey`                                     |
| `company_tools`      | `ProjectKey`                                            |
| `content_plan`       | `ContentPlanKey` (priority)                             |
| `visualization`      | `VisualizationKey` (priority, week)                     |
| `company_blog`       | `ProjectKey`                                            |
| `calendar`           | `CalendarKey` (scope, range, product, tool, chosen day) |

All use the default policy. React keeps the shown plan, visualization and
calendar while another view is being read; the panels do that, not the queries.

The writes follow the React handlers. `Invalidation::ScopeFamily` limits an
effect to the company's own queries or to one product's, as React's key prefix
does.

- `message_saved`: the plan, visualization and materials of the same scope.
- `creative_saved`: also the message and its logic.
- `material_saved` and `plan_changed`: the same plan reads and the calendar.
- `blog_saved` and `article_dated`: the company's plan reads. As in React, not
  the calendar.
- `calendar_changed`: the calendar, every scope's visualization and materials,
  the forecasts and the journal.
- `lifecycle_saved` now also refreshes the message logic of every scope, which
  F02.2 left open.

## Verification

The typed native and WASM probes create a synthetic account, project and
product. All 45 operations are exercised, the scoped ones for the company and
the product.

- **Message:** trimmed text, the empty text and empty choice errors, choices and
  a cleared choice, the logic, an approved creative and the conflict of an old
  source revision.
- **Plan:** every priority, period and base with the zero period error, an
  activity with its day, bank, next week and creative, a repeated topic, another
  scope's creative, removal and its 404. A tool opened at an activity, closed,
  and refused for another group.
- **Tools:** a service trimmed, read again and cleared; a tool with a fixed
  service and a name over 200 characters are refused.
- **Materials:** a new one, a moved one with a stage, and the conflict of an old
  revision. The calendar lists it.
- **Blog:** all twelve edits, the last heading, wrong block field, last block
  and unknown product errors, and the article's day in the plan.
- **Calendar:** day, product and tool views; an event added, edited and set to
  «В работе», with the field, source, action and old revision errors; an
  occasion's plan stored and removed; the note and its length error.
- **Access:** logout 401, and a second account's 404 for all 45 operations.

Not exercised here: AI drafts, the calendar's task and yearly series actions,
prepared ads and paid placements, which need a connected Direct account.
