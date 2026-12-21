# Guru project prioritization

[Guru GitHub Project](https://github.com/users/asyncfinkd/projects/5)

Use the project to decide which work delivers the most value, which work depends
on other issues, and what can be completed with the available capacity.

## Project fields

| Field | Type | Values |
| --- | --- | --- |
| Priority | Single select | P0, P1, P2, P3 |
| Business Impact | Number | 1–5 |
| Urgency | Number | 1–5 |
| Effort | Number | 1, 2, 3, 5, 8 |
| Score | Number | Impact × Urgency / Effort |
| Gate | Single select | Gate 0–6, Multiple, System |
| Target date | Date | Agreed delivery date |
| Blocked by | Native issue dependency | Prerequisite issue |

Use Multiple for work spanning several gates and identify the specific gates in
the issue description. Keep the existing Status, Assignees, Labels and Parent issue
fields.

## Priority and scoring

| Level | Criteria |
| --- | --- |
| P0 | A current workflow is blocked, data is lost, or materially incorrect results are presented. |
| P1 | Direct contribution to a business goal or a required foundation for important work. |
| P2 | Improvement to efficiency, analytics, or user experience. |
| P3 | Future opportunity or minor improvement. |

| Score | Business Impact | Urgency |
| --- | --- | --- |
| 1 | Minor convenience | Can be deferred |
| 2 | Improvement to one small workflow | Can be planned later |
| 3 | Significant feature improvement | Needed next work cycle |
| 4 | Important to business results or several features | Needed this work cycle |
| 5 | Critical to business goals or data correctness | Current work is blocked or deadline is imminent |

Estimate Effort based on remaining implementation, testing, and review.
Use 1 for very small changes, 2 for small changes, 3 for medium changes, 5 for
large multi-component changes, and 8 for complex cross-component or data-linkage
changes.

Calculate **Score = Business Impact × Urgency / Effort**, rounded to two decimal
places. Update this numeric field when changing its inputs. Leave unknown
estimates and dates blank until agreed.

## Work ordering

- Address P0 first, followed by P1, P2, and P3.
- Within each priority, rank ready work by descending Score.
- Respect actual implementation and acceptance dependencies. Optional data
  sources belong in the issue description. Use the native Blocked by relation
  when a prerequisite is necessary for implementation or final acceptance.
- Review by Luka can progress concurrently when the implementation allows.
  Final acceptance requires the relevant confirmed upstream results.
- Reassess remaining effort, priority, dependencies and dates weekly.

## Views

| View | Layout | Purpose |
| --- | --- | --- |
| Guru | Board | Existing status board |
| Prioritized Backlog | Table | Active issues with priority and score |
| Blocked | Table | Issues with unresolved blocking dependencies |
| By Gate | Table | Active work with gate and priority |
| Review by Luka | Table | Issues awaiting acceptance |
| Roadmap | Roadmap | Agreed target dates |

For backlog ordering, sort by Priority then descending Score. Group By Gate by
Gate. Configure the Roadmap using Target date. These settings can be managed in
the GitHub Projects UI.

## Issue description

Include the user problem, relevant gates, expected business outcome, acceptance
criteria, data sources and dependencies. Enter initial priority and scoring
fields in the project, assign an owner when work starts, and record agreed dates
when available.

See the [2026-12-21 issue assessment](project-issues-2026-12-21.md) for the initial
scoring and dependency rationale.
