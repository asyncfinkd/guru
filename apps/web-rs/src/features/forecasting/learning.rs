//! «Цикл обучения» (docs/domain/02-gates-3-5.md «Цикл обучения ·
//! Продукт/Услуга»): the fixed campaign forecasts of any object and the
//! learning cycles of a product. Port of `learning-loop.tsx`.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    LearningCloseInput, LearningForecast, LearningGoalView, LearningJournalEntry,
    LearningJournalInput, LearningKnowledgeRow, LearningLockInput, LearningLockView, LearningYesNo,
    PassportRange, ProductLearning, Uuid,
};
use guru_ui::{Alert, Card, Disclosure, Skeleton, use_controlled_select};
use leptos::{html, prelude::*};

use super::campaign_lock::CampaignForecastCapture;
use super::learning_format::{Kind, LINKS, date, fmt, fmt_or, none, range_text};
use super::learning_review::review_text;
use super::page::ForecastScope;
use crate::features::evaluation::format::fmt_date_time;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::service::latest;
use crate::queries::{ProductKey, use_api_queries};

const INPUT: &str = "w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm";
const BUTTON: &str =
    "rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-60";
pub(super) const METHOD: &str = "text-sm text-ink-muted";
const PANEL: &str = "rounded-lg border border-line px-4 py-3";

pub(super) fn tl(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("forecasting.learning.{key}"), args)
}

fn dates(period: &PassportRange) -> String {
    let unknown = tl("undefined", &[]);
    let day = |value| date(value, &unknown);
    format!("{} – {}", day(&period.start), day(&period.end))
}

#[derive(Clone, Copy)]
struct Scope {
    project: Uuid,
    product: Uuid,
}

/// A step of the loop: it answers with the whole loop.
#[derive(Clone, Copy)]
struct Step {
    scope: Scope,
    save: Save,
    done: RwSignal<bool>,
}

impl Step {
    fn new(scope: Scope) -> Self {
        Self {
            scope,
            save: Save::new(scope.project),
            done: RwSignal::new(false),
        }
    }

    fn send(
        self,
        request: impl AsyncFnOnce(ApiClient) -> Result<ProductLearning, ApiError> + 'static,
        saved: impl FnOnce() + 'static,
    ) {
        let Some(ready) = self.save.prepare() else {
            return;
        };
        self.done.set(false);
        let product_id = self.scope.product;
        ready.send_then(
            request,
            async move |queries, project, next| {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.forecast_learning_saved(key, next);
            },
            move || {
                self.done.set(true);
                saved();
            },
        );
    }

    /// The refusal, or that it is saved.
    fn outcome(self, success: &'static str) -> impl IntoView {
        move || match self.save.error.get() {
            Some(error) => Some(
                view! {
                    <p role="alert" class="text-xs text-status-problem">{error_message(&error)}</p>
                }
                .into_any(),
            ),
            None => self.done.get().then(|| {
                view! { <p role="status" class="text-xs text-status-ready">{tl(success, &[])}</p> }
                    .into_any()
            }),
        }
    }
}

#[component]
pub fn LearningLoop(scope: ForecastScope) -> impl IntoView {
    let own = scope.product.map(|product| Scope {
        project: scope.project,
        product,
    });
    view! {
        <Card id="learning-loop" class_name="flex flex-col gap-4 p-6">
            <h2 class="text-lg font-semibold">{tl("title", &[])}</h2>
            <CampaignForecastCapture scope />
            {own.map(|scope| view! { <ProductCycles scope /> })}
        </Card>
    }
}

#[component]
fn ProductCycles(scope: Scope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .forecast_learning
        .observe(move || cache.product_key(Some(scope.project), Some(scope.product)));
    let failure = Memo::new(move |_| query.failure().map(|error| error_message(&error)));
    let shown = Memo::new(move |_| query.data());
    let ready = Memo::new(move |_| shown.with(Option::is_some));
    (move || match failure.get() {
        Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
        None if !ready.get() => view! { <Skeleton class_name="h-48" /> }.into_any(),
        None => {
            let data = latest(move || shown.get());
            let ids =
                move || data.with(|data| data.locks.iter().map(|lock| lock.id).collect::<Vec<_>>());
            let unlocked = Memo::new(move |_| data.with(|data| data.locks.is_empty()));
            let knowledge = Memo::new(move |_| data.with(|data| data.knowledge.clone()));
            view! {
                <p class=METHOD>{tl("method", &[])}</p>
                <LockForm scope data unlocked />
                <Show when=move || unlocked.get()>
                    <p class=METHOD>{tl("noLocks", &[])}</p>
                </Show>
                <For each=ids key=|id| *id let:id>
                    <LockView scope view=latest(move || {
                        data.with(|data| data.locks.iter().find(|lock| lock.id == id).cloned())
                    }) />
                </For>
                <Knowledge rows=knowledge />
            }
            .into_any()
        }
    })
    .into_any()
}

fn heads(names: &'static [&'static str]) -> impl IntoView {
    let last = names.len() - 1;
    let cells = names.iter().enumerate().map(move |(i, name)| {
        let class = if i == last {
            "py-1 font-medium"
        } else {
            "py-1 pr-3 font-medium"
        };
        view! { <th class=class>{tl(name, &[])}</th> }
    });
    view! { <thead class="text-ink-muted"><tr>{cells.collect_view()}</tr></thead> }
}

fn stage_text(stage: Option<&str>) -> String {
    stage.map_or_else(|| "—".into(), |stage| tl(&format!("stages.{stage}"), &[]))
}

fn lock_note(
    forecast: &LearningForecast,
    goal: &LearningGoalView,
    period: Option<&PassportRange>,
) -> String {
    let target = goal.target.filter(|_| goal.valid);
    let goal = target.map_or_else(none, |target| {
        let metric = goal.metric.map(|metric| {
            let metric = metric.as_str();
            ta(&format!("forecasting.goal.metric.{metric}"), &[])
        });
        let text = format!(
            "{} {}",
            metric.unwrap_or_default(),
            fmt(Some(target), Kind::Count)
        );
        text.trim().to_owned()
    });
    let factor = (forecast.factor > 1.0).then(|| {
        let factor = fmt(Some(forecast.factor), Kind::Count);
        tl("calibrated", &[("factor", &factor)])
    });
    tl(
        "lockNote",
        &[
            (
                "period",
                &period.map_or_else(|| tl("undefined", &[]), dates),
            ),
            ("goal", &goal),
            ("factor", &factor.unwrap_or_default()),
            ("niche", &forecast.niche),
            ("channel", &forecast.channel),
            (
                "hypothesis",
                &fmt(Some(forecast.weights.hypothesis), Kind::Rate),
            ),
            ("aladdin", &fmt(Some(forecast.weights.aladdin), Kind::Rate)),
        ],
    )
}

/// «1. Фиксация до запуска».
#[component]
fn LockForm(scope: Scope, data: Memo<ProductLearning>, unlocked: Memo<bool>) -> impl IntoView {
    let hypotheses = RwSignal::new(vec![String::new(); LINKS.len()]);
    let plan = RwSignal::new(String::new());
    let step = Step::new(scope);
    let block = Memo::new(move |_| data.with(|data| data.block));
    let send = move |_| {
        let body = LearningLockInput {
            decision_plan: plan.get_untracked(),
            hypotheses: hypotheses.get_untracked(),
        };
        step.send(
            async move |api| {
                api.lock_product_forecast(scope.project, scope.product, &body)
                    .await
            },
            || (),
        );
    };
    let rows = LINKS
        .into_iter()
        .enumerate()
        .map(|(i, (link, kind, stage))| {
            let name = tl(&format!("links.{}", link.as_str()), &[]);
            let unit = if kind == Kind::Rate { ", %" } else { "" };
            let label = tl("hypothesisLabel", &[("link", &name), ("unit", unit)]);
            let range = move || {
                data.with(|data| {
                    let band = data.forecast.chain.get(i).and_then(Option::as_ref);
                    range_text(band, kind)
                })
            };
            view! {
                <tr class="border-t border-line">
                    <td class="py-1 pr-3">{name}</td>
                    <td class="py-1 pr-3">{stage_text(stage)}</td>
                    <td class="py-1 pr-3">
                        <input inputmode="decimal" class=INPUT aria-label=label
                            placeholder=tl(&format!("unit.{}", kind.as_str()), &[])
                            prop:value=move || hypotheses.with(|all| all[i].clone())
                            on:input=move |event| {
                                hypotheses.update(|all| all[i] = event_target_value(&event));
                            } />
                    </td>
                    <td class="py-1">{range}</td>
                </tr>
            }
        });
    let rows = rows.collect_view();
    view! {
        <Disclosure preference="learning-loop:LockForm" open=unlocked class_name=PANEL>
            <summary class="cursor-pointer text-sm font-semibold">{tl("lockStep", &[])}</summary>
            <div class="mt-3 flex flex-col gap-3">
                <p class=METHOD>
                    {move || data.with(|data| lock_note(&data.forecast, &data.goal, data.period.as_ref()))}
                </p>
                <div class="overflow-x-auto">
                    <table class="w-full text-left text-sm">
                        {heads(&["link", "stage", "hypothesis", "aladdin"])}
                        <tbody>{rows}</tbody>
                    </table>
                </div>
                <label class="flex flex-col gap-1 text-sm">
                    <span class="text-ink-muted">{tl("plan", &[])}</span>
                    <textarea rows="2" class=INPUT prop:value=plan
                        on:input=move |event| plan.set(event_target_value(&event))></textarea>
                </label>
                <p class="flex flex-wrap items-center gap-3">
                    <button type="button" class=BUTTON on:click=send
                        disabled=move || block.get().is_some() || step.save.pending.get()>
                        {tl("lock", &[])}
                    </button>
                    <span class=METHOD>{move || {
                        let block = block.get().map_or("none", |block| block.as_str());
                        tl(&format!("block.{block}"), &[])
                    }}</span>
                </p>
                {step.outcome("locked")}
            </div>
        </Disclosure>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Date,
    Number,
    YesNo,
    Text,
}

/// The journal fields in order.
const JOURNAL: [(&str, Field); 15] = [
    ("date", Field::Date),
    ("spend", Field::Number),
    ("launch_date", Field::Date),
    ("publications", Field::Number),
    ("moderation", Field::YesNo),
    ("goal_ok", Field::YesNo),
    ("test_lead_ok", Field::YesNo),
    ("impressions", Field::Number),
    ("clicks", Field::Number),
    ("leads", Field::Number),
    ("sales", Field::Number),
    ("revenue", Field::Number),
    ("bounce", Field::Number),
    ("external", Field::Text),
    ("note", Field::Text),
];

fn journal_text(entry: &LearningJournalEntry) -> String {
    let number = |value: Option<f64>| value.map(|value| value.to_string());
    let answer = |value: Option<LearningYesNo>| {
        value.map(|value| tl(&format!("yesno.{}", value.as_str()), &[]).to_lowercase())
    };
    let shown = [
        ("spend", number(entry.spend)),
        ("launch_date", entry.launch_date.clone()),
        ("publications", number(entry.publications)),
        ("moderation", answer(entry.moderation)),
        ("goal_ok", answer(entry.goal_ok)),
        ("test_lead_ok", answer(entry.test_lead_ok)),
        ("impressions", number(entry.impressions)),
        ("clicks", number(entry.clicks)),
        ("leads", number(entry.leads)),
        ("sales", number(entry.sales)),
        ("revenue", number(entry.revenue)),
        ("bounce", number(entry.bounce)),
        ("external", entry.external.clone()),
        ("note", entry.note.clone()),
    ];
    let parts = shown.into_iter().filter_map(|(key, value)| {
        let value = value.filter(|value| !value.is_empty())?;
        Some(format!("{} — {value}", tl(&format!("journal.{key}"), &[])))
    });
    parts.collect::<Vec<_>>().join("; ")
}

/// One fixed forecast.
#[component]
fn LockView(scope: Scope, view: Memo<LearningLockView>) -> impl IntoView {
    let id = view.with_untracked(|view| view.id);
    let intact = Memo::new(move |_| view.with(|view| view.intact));
    let closed = Memo::new(move |_| view.with(|view| view.closed.is_some()));
    let reviewed = Memo::new(move |_| view.with(|view| view.review.is_some()));
    let journal = Memo::new(move |_| view.with(|view| view.journal.clone()));
    let title = move || {
        let day = view.with(|view| view.locked_at.format("%d.%m.%Y").to_string());
        tl("lockTitle", &[("date", &day)])
    };
    let summary = move || view.with(lock_summary);
    let entries = move || {
        journal.with(|journal| {
            if journal.is_empty() {
                return view! { <p class=METHOD>{tl("noEntries", &[])}</p> }.into_any();
            }
            let rows = journal.iter().map(|item| {
                let created = item.created_at.format("%Y-%m-%d").to_string();
                let day = date(item.entry.date.as_deref().unwrap_or(&created), &none());
                view! { <li>{day}{":"}{" "}{journal_text(&item.entry)}</li> }
            });
            view! { <ul class="flex list-disc flex-col gap-1 pl-5 text-sm">{rows.collect_view()}</ul> }
                .into_any()
        })
    };
    let later = move || {
        let end = view.with(|view| date(&view.lock.period.end, &none()));
        tl("reviewLater", &[("date", &end)])
    };
    view! {
        <Disclosure preference=format!("forecast-lock:{id}") class_name=PANEL>
            <summary class="cursor-pointer text-sm"><b>{title}</b>{summary}</summary>
            <div class="mt-3 flex flex-col gap-3">
                <Show when=move || !intact.get()><p class=METHOD>{tl("tampered", &[])}</p></Show>
                <p class=METHOD>{move || view.with(locked_at)}</p>
                <div class="overflow-x-auto">
                    <table class="w-full text-left text-sm">
                        {heads(&["link", "stage", "hypothesisShort", "aladdinRange", "fact"])}
                        <tbody>{move || view.with(chain_rows)}</tbody>
                    </table>
                </div>
                <h3 class="text-sm font-semibold">{tl("journalStep", &[])}</h3>
                {entries}
                <Show when=move || !closed.get()><JournalForm scope lock=id /></Show>
                <h3 class="text-sm font-semibold">{tl("reviewStep", &[])}</h3>
                <Show when=move || reviewed.get()
                    fallback=move || view! { <p class=METHOD>{later}</p> }>
                    <Review scope view closed />
                </Show>
            </div>
        </Disclosure>
    }
}

fn lock_summary(view: &LearningLockView) -> String {
    let state = if view.closed.is_some() {
        "closed"
    } else if view.ended {
        "ended"
    } else {
        "waiting"
    };
    tl(
        "lockSummary",
        &[
            ("period", &dates(&view.lock.period)),
            (
                "leads",
                &range_text(Some(&view.lock.derived.leads), Kind::Count),
            ),
            ("state", &tl(&format!("state.{state}"), &[])),
        ],
    )
}

fn or_dash(text: &str) -> &str {
    if text.is_empty() { "—" } else { text }
}

fn locked_at(view: &LearningLockView) -> String {
    let lock = &view.lock;
    tl(
        "lockedAt",
        &[
            ("at", &fmt_date_time(&view.locked_at)),
            ("version", &lock.model_version),
            ("niche", &lock.niche),
            ("channel", &lock.channel),
            ("plan", or_dash(&lock.decision_plan)),
        ],
    )
}

fn chain_rows(view: &LearningLockView) -> impl IntoView + use<> {
    let rows = LINKS.into_iter().enumerate().map(|(i, (link, kind, stage))| {
        let mut chain = view.lock.chain.iter();
        let item = chain.find(|item| item.link == Some(link));
        let fact = match &view.facts {
            Some(facts) => fmt(facts.get(i).copied().flatten(), kind),
            None => tl("afterPeriod", &[]),
        };
        view! {
            <tr class="border-t border-line">
                <td class="py-1 pr-3">{tl(&format!("links.{}", link.as_str()), &[])}</td>
                <td class="py-1 pr-3">{stage_text(stage)}</td>
                <td class="py-1 pr-3">{fmt_or(item.and_then(|item| item.hypothesis), kind, "—")}</td>
                <td class="py-1 pr-3">{range_text(item.and_then(|item| item.aladdin.as_ref()), kind)}</td>
                <td class="py-1">{fact}</td>
            </tr>
        }
    });
    rows.collect_view()
}

#[component]
fn JournalForm(scope: Scope, lock: Uuid) -> impl IntoView {
    let empty = || vec![String::new(); JOURNAL.len()];
    let values = RwSignal::new(empty());
    let step = Step::new(scope);
    let send = move |_| {
        let body = values.with_untracked(|values| journal_input(values));
        step.send(
            async move |api| {
                api.add_learning_journal(scope.project, scope.product, lock, &body)
                    .await
            },
            move || values.set(empty()),
        );
    };
    let fields = JOURNAL.into_iter().enumerate().map(|(i, (key, field))| {
        let value = move || values.with(|values| values[i].clone());
        let set = move |next: String| values.update(|values| values[i] = next);
        let control = match field {
            Field::YesNo => {
                let node = NodeRef::<html::Select>::new();
                use_controlled_select(node, value.into());
                view! {
                    <select node_ref=node class=INPUT on:change=move |event| set(event_target_value(&event))>
                        <option value="">{tl("yesno.unchecked", &[])}</option>
                        <option value="yes">{tl("yesno.yes", &[])}</option>
                        <option value="no">{tl("yesno.no", &[])}</option>
                    </select>
                }
                .into_any()
            }
            _ => {
                let kind = if field == Field::Date { "date" } else { "text" };
                view! {
                    <input class=INPUT type=kind inputmode=(field == Field::Number).then_some("decimal")
                        prop:value=value on:input=move |event| set(event_target_value(&event)) />
                }
                .into_any()
            }
        };
        view! {
            <label class="flex flex-col gap-1 text-sm">
                <span class="text-ink-muted">{tl(&format!("journal.{key}"), &[])}</span>
                {control}
            </label>
        }
    });
    let fields = fields.collect_view();
    view! {
        <div class="flex flex-col gap-2">
            <div class="grid gap-2 sm:grid-cols-2">{fields}</div>
            <p>
                <button type="button" class=BUTTON disabled=move || step.save.pending.get() on:click=send>
                    {tl("addEntry", &[])}
                </button>
            </p>
            {step.outcome("entrySaved")}
        </div>
    }
}

fn journal_input(values: &[String]) -> LearningJournalInput {
    let own = |key: &str| {
        let index = JOURNAL.iter().position(|(own, _)| *own == key);
        index.map(|index| values[index].clone()).unwrap_or_default()
    };
    LearningJournalInput {
        bounce: own("bounce"),
        clicks: own("clicks"),
        date: own("date"),
        external: own("external"),
        goal_ok: own("goal_ok"),
        impressions: own("impressions"),
        launch_date: own("launch_date"),
        leads: own("leads"),
        moderation: own("moderation"),
        note: own("note"),
        publications: own("publications"),
        revenue: own("revenue"),
        sales: own("sales"),
        spend: own("spend"),
        test_lead_ok: own("test_lead_ok"),
    }
}

/// «3–5. Разбор, обновление, решение» and «Закрыть цикл».
#[component]
fn Review(scope: Scope, view: Memo<LearningLockView>, closed: Memo<bool>) -> impl IntoView {
    let changed = RwSignal::new(String::new());
    let step = Step::new(scope);
    let lock = view.with_untracked(|view| view.id);
    let review = Memo::new(move |_| view.with(|view| view.review.clone()));
    let send = move |_| {
        let body = LearningCloseInput {
            changed: changed.get_untracked(),
        };
        step.send(
            async move |api| {
                api.close_learning_cycle(scope.project, scope.product, lock, &body)
                    .await
            },
            || (),
        );
    };
    let result = move || {
        view.with(|view| {
            let closed = view.closed.as_ref()?;
            let day = closed.closed_at.format("%d.%m.%Y").to_string();
            let args = [
                ("date", day.as_str()),
                ("changed", or_dash(&closed.changed)),
            ];
            Some(tl("closed", &args))
        })
    };
    view! {
        <div class="flex flex-col gap-2 text-sm">
            {move || review.with(|review| review.as_ref().map(review_text))}
            <Show when=move || !closed.get() fallback=move || view! { <p class=METHOD>{result}</p> }>
                <div class="flex flex-col gap-2">
                    <label class="flex flex-col gap-1">
                        <span class="text-ink-muted">{tl("changed", &[])}</span>
                        <textarea rows="2" class=INPUT prop:value=changed
                            on:input=move |event| changed.set(event_target_value(&event))></textarea>
                    </label>
                    <p>
                        <button type="button" class=BUTTON disabled=move || step.save.pending.get()
                            on:click=send>{tl("close", &[])}</button>
                    </p>
                    {step.outcome("closedSaved")}
                </div>
            </Show>
        </div>
    }
}

/// «6. База знаний».
#[component]
fn Knowledge(rows: Memo<Vec<LearningKnowledgeRow>>) -> impl IntoView {
    const COLUMNS: [&str; 9] = [
        "niche",
        "cycles",
        "hits",
        "calibration",
        "weights",
        "ctr",
        "site",
        "sale",
        "misses",
    ];
    let th = |key: &str| tl(&format!("knowledge.{key}"), &[]);
    let body = move || {
        rows.with(|rows| {
            if rows.is_empty() {
                let class = format!("mt-3 {METHOD}");
                return view! { <p class=class>{th("empty")}</p> }.into_any();
            }
            let heads =
                COLUMNS.map(|name| view! { <th class="py-1 pr-3 font-medium">{th(name)}</th> });
            view! {
                <div class="mt-3 flex flex-col gap-2">
                    <div class="overflow-x-auto">
                        <table class="w-full text-left text-sm">
                            <thead class="text-ink-muted"><tr>{heads.collect_view()}</tr></thead>
                            <tbody>{rows.iter().map(knowledge_row).collect_view()}</tbody>
                        </table>
                    </div>
                    <p class=METHOD>{th("note")}</p>
                </div>
            }
            .into_any()
        })
    };
    view! {
        <Disclosure preference="learning-loop:Knowledge" class_name=PANEL>
            <summary class="cursor-pointer text-sm font-semibold">{th("title")}</summary>
            {body}
        </Disclosure>
    }
}

fn knowledge_row(row: &LearningKnowledgeRow) -> impl IntoView + use<> {
    const CELL: &str = "py-1 pr-3";
    let rate = |value| fmt(value, Kind::Rate);
    let hits = if row.total == 0 {
        none()
    } else {
        let (hits, total) = (row.hits.to_string(), row.total.to_string());
        tl("knowledge.hitsOf", &[("hits", &hits), ("total", &total)])
    };
    let misses = row.misses.iter().map(|miss| {
        let name = tl(&format!("miss.{}", miss.miss.as_str()), &[]);
        format!("{name} — {}", miss.count)
    });
    let misses = misses.collect::<Vec<_>>().join(", ");
    view! {
        <tr class="border-t border-line">
            <td class=CELL>{row.niche.clone()}{" / "}{row.channel.clone()}</td>
            <td class=CELL>{row.cycles.to_string()}</td>
            <td class=CELL>{hits}</td>
            <td class=CELL>{"×"}{fmt(Some(row.calibration), Kind::Count)}</td>
            <td class=CELL>
                {rate(Some(row.weights.hypothesis))}{" /"}{" "}{rate(Some(row.weights.aladdin))}
            </td>
            <td class=CELL>{rate(row.norms.ctr)}</td>
            <td class=CELL>{rate(row.norms.site_conversion)}</td>
            <td class=CELL>{rate(row.norms.sale_conversion)}</td>
            <td class="py-1">{or_dash(&misses).to_owned()}</td>
        </tr>
    }
}
