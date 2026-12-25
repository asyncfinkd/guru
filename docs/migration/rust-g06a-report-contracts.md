# Gate 6 report contracts (G06a)

This increment types the 10 operations of Gate 6 that were still untyped (the
journal's read and new task came with the shell), and the three operations that
belong to no gate: a stored site image and the two health probes.

| React consumer                       | Typed operations                                                                                            |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------- |
| «Точка отсчёта»                      | `get_report_baseline`, `capture_report_baseline`                                                            |
| Report sections, «Отчёт PDF» / «CSV» | `get_project_report`, `export_report_csv`                                                                   |
| «План, прогноз и факт»               | `link_forecast_change`                                                                                      |
| «Все задачи проекта»                 | `set_journal_field`, `set_journal_status`, `move_journal_task`, `delete_journal_task`, `export_journal_csv` |
| Site audit images                    | `get_site_image`; the pages load it through the image's address                                             |
| None; deployment and CI              | `healthz`, `readyz`                                                                                         |

The selected generator closure now covers 334 of 386 operation IDs and 1019
schemas; 52 operations, all of Gate 3's ads and launch (G03B), stay in F02.2.

## Generator policies

- **Files:** the two CSV exports and the site image answer with a
  `FileResponse`: the exact bytes and the media type. OpenAPI names WebP for
  every site image; the server answers with the type of the uploaded file. The
  page names the CSV files itself, as React does.
- **Status only:** the health probes document no content, so their methods
  return nothing and ignore the short text.
- **Defaults:** `page_facts` and `campaign_comparisons`, which the server leaves
  out while they are empty.
- **View queries:** `product` chooses the product's report; the company's has no
  query.

## Shared queries

| Query             | Key                 |
| ----------------- | ------------------- |
| `report_baseline` | `CompanyProductKey` |
| `report_sections` | `CompanyProductKey` |

The writes follow the React handlers:

- `journal_saved`, also used by a new task: the answer replaces the journal, and
  the report sections of every scope are read again.
- `report_captured`: the answer replaces the baseline of its scope, and the
  report sections are read again, also when nothing had changed.
- `report_changed`: a change linked to a campaign forecast.
- A product goal now also refreshes that product's baseline, which shows the
  goal. It already refreshed the product's report sections.

## Verification

The typed native and WASM probes create a synthetic account, project and
product.

- **Journal:** order by dropping before and after a row, a row of another
  section and an unknown one; title, date and result with a wrong date and a
  title that is too long; every status, the record of a completed daily task,
  the progress and deletion.
- **CSV:** the BOM, header, quoting and formula guard of the journal; the
  project, area and row count of both reports.
- **Baseline:** empty, with a goal, a recorded checkpoint and an unchanged one,
  separately for the company and the product.
- **History:** the source of a moved task and of a deleted one, the initial
  goal, and the product's own history.
- **Site image:** the same bytes and type back, and an unknown image. The server
  marks images immutable for a year, so a browser answers one it has already
  read from its cache; the second account asks for an image that was not read.
- **Access:** logout 401, and a second account's 404 for all 11 project
  operations. The health probes answer without a session.

Not exercised here: a linked forecast change, page facts and campaign
comparisons, which need an approved plan and an imported report; an unknown
forecast is refused. The API's own tests cover them.
