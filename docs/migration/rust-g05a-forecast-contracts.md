# Gate 5 forecasting contracts (G05Aa)

This increment types the 18 operations of Gate 5: the periods, funnels and
recommendations of the company and a product, the campaign forecast locks and a
product's learning loop.

| React consumer                       | Typed operations                                                                                                       |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------------------- |
| Overview, command panel and sources  | `get_company_forecast`, `set_company_forecast_period`, `get_product_forecast`, `set_product_forecast_period`           |
| «Маркетинговая воронка 5A»           | `get_company_funnel`, `get_product_funnel`                                                                             |
| «Прогноз» and «Рекомендации Aladdin» | `get_company_aladdin`, `confirm_company_recommendation`, `reset_company_confirmations` and the same three of a product |
| Campaign forecast lock               | `get_campaign_forecasts`, `lock_campaign_forecast`                                                                     |
| «Цикл обучения»                      | `get_product_learning`, `lock_product_forecast`, `add_learning_journal`, `close_learning_cycle`                        |

The selected generator closure now covers 304 of 386 operation IDs and 849
schemas; 82 operations stay in F02.2. `link_forecast_change` belongs to the
reports (G06).

## Generator policies

- **Defaults:** 18 request fields that the server fills in when they are left
  out: the period's value, the learning lock's plan, the closing note and all
  fields of a journal entry.
- **View queries:** `campaign_id` of the campaign forecasts is the campaign the
  user picked, an `Option` argument left out of the address when not set.

## Shared queries

| Query                | Key                                             |
| -------------------- | ----------------------------------------------- |
| `forecast`           | `CompanyProductKey`                             |
| `forecast_funnel`    | `CompanyProductKey`                             |
| `forecast_aladdin`   | `CompanyProductKey`                             |
| `forecast_learning`  | `ProductKey`                                    |
| `campaign_forecasts` | `CampaignForecastKey` (picked campaign or none) |

All use the default policy. React keeps the five reads under one key prefix,
`['project', id, 'forecast', …]`. `QueryFamily::FORECAST` names them together,
and every earlier refresh of the forecasts (product goal, market, lifecycle,
calendar and Unit Economics saves) now covers all five.

The writes follow the React handlers:

- `forecast_period_saved`: the recommendations and campaign locks of the same
  scope; for a product also its learning loop and all reads of the company,
  whose budget sums the products'. As in React, the funnel of the same scope is
  not read again.
- `forecast_aladdin_saved` and `forecast_learning_saved`: the answer replaces
  the block.
- `campaign_forecast_locked`: the locks of the same scope at every picked
  campaign.

## Verification

The typed native and WASM probes create a synthetic account, project and
product. All 18 operations are exercised, the scoped ones for the company and
the product.

- **Period:** the empty state, wrong duration, date, length and plan errors, a
  week starting tomorrow, and separate periods of the company and the product.
- **Goal:** a product lead goal for that week gives its budget and cost, and the
  company's budget sums it.
- **Recommendations:** none can be confirmed without a period; one confirmed,
  read again, not confirmed in the other scope, and reset; an unknown one is
  refused.
- **Funnel:** the five stages in order.
- **Campaign lock:** without a chosen plan the read names that reason, with and
  without a picked campaign, and a lock is refused.
- **Learning loop:** no goal, a rate over 100 % and a repeated lock are refused;
  a lock with its hypotheses, a journal entry, wrong and empty entries, closing
  before the period has ended, and an unknown lock.
- **Access:** logout 401, and a second account's 404 for all 18 operations.

Not exercised here: a stored campaign lock, which needs an approved paid plan
and a Direct report, and a closed cycle, which needs a past period. The API's
own tests cover both.
