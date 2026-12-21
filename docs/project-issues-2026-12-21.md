# Guru issue assessment — 2026-12-21

[Guru GitHub Project](https://github.com/users/asyncfinkd/projects/5)

Initial snapshot of 109 project items. 99 Done, 8 In progress, and 2 Review by Luka.
During configuration, #212 moved to Done and #211 returned to In progress,
leaving 100 Done and 9 In progress at verification.
The following initial scores are estimates based on issue descriptions and
remaining work. Target dates require agreement.

| Issue | Status | Gates | Priority | Impact | Urgency | Effort | Score |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| [#223](https://github.com/asyncfinkd/guru/issues/223) Creative adaptation | In progress | 3 | P0 | 5 | 5 | 5 | 5.00 |
| [#138](https://github.com/asyncfinkd/guru/issues/138) Acquisition, order, payment and profit linkage | In progress | 4, 5, 6 | P1 | 5 | 5 | 5 | 5.00 |
| [#167](https://github.com/asyncfinkd/guru/issues/167) Online journey losses | In progress | 2, 4, 5 | P1 | 5 | 4 | 5 | 4.00 |
| [#210](https://github.com/asyncfinkd/guru/issues/210) Forecast and main obstacle | In progress | 5 | P1 | 5 | 4 | 5 | 4.00 |
| [#211](https://github.com/asyncfinkd/guru/issues/211) Recommended 5A action | In progress | 5 | P1 | 5 | 4 | 2 | 10.00 |
| [#212](https://github.com/asyncfinkd/guru/issues/212) Goal, forecast and next step display | Done | 5 | P1 | 4 | 4 | 2 | 8.00 |
| [#164](https://github.com/asyncfinkd/guru/issues/164) Published page comparison | In progress | 1, 2 | P2 | 4 | 3 | 3 | 4.00 |
| [#244](https://github.com/asyncfinkd/guru/issues/244) Market size and share | In progress | 1, 5 | P2 | 4 | 3 | 5 | 2.40 |
| [#250](https://github.com/asyncfinkd/guru/issues/250) Metrika goal management | In progress | 2 | P2 | 3 | 3 | 5 | 1.80 |
| [#245](https://github.com/asyncfinkd/guru/issues/245) Purchase timing and LTV | In progress | 1, 4, 5 | P2 | 4 | 3 | 8 | 1.50 |

Effort for #211 and #212 reflects the initial review estimate and should be
reassessed for #211 after its return to In progress. #212 is retained here as
a completed item from the initial assessment.

## Recommended sequence

1. Finish #223's independently deliverable creative, video attachment and calendar
   workflow.
2. Finish #138 and #167's confirmed business and online journey facts in parallel.
3. Complete #210's forecast from confirmed facts, with explicit limitations.
4. Complete #211 using #210 results. #212 has been closed.
5. Address #164, #244, #250 and #245 in score order, subject to readiness and
   actual dependencies.

## Dependencies and sources

| Issue | Required evidence or prerequisite | Additional context |
| --- | --- | --- |
| #138 | Confirmed business-event linkage | Existing financial accounting has already been accepted. |
| #167 | Confirmed same-visit events | Measures the independent online journey. |
| #210 | Available confirmed #138 and #167 facts | #244 and #245 enrich the forecast when available. Limited forecasts may proceed with explicit uncertainty. |
| #211 | #210 forecast and obstacle for final acceptance | Uses available #138, #167, #244, #245 facts. |
| #212 | #210 and #211 results for final acceptance | UI work and review can progress with existing data. |
| #223 | Approved creative and selected object data | Uses #211 action and #245 LTV where available. |
| #244 | Market evidence and existing semantics | Expected sales from #210. |
| #245 | Confirmed #138 and #167 linkages | Requires linked multi-visit and repeat-purchase evidence. |
| #250 | Counter already verified in #242 | #242 is closed. Check write permission. |
| #164 | Approved Gate 1 content and published page | Independent comparison. |

The native blocking dependency captures final acceptance of #211 by #210.
Other data relationships are documented as evidence requirements or optional
inputs, allowing partial work to proceed. #212 is closed.

See [project prioritization rules](PROJECTS.md).
