//! «Недельный календарь идей»: the bank and the seven days. Port of
//! `content-plan-calendar.tsx`.

use guru_contracts::{
    NaiveDate, PlanActivityDateInput, PlanActivityKind, PlanArticleDateInput, PlanCalendarItem,
    PlanCalendarPublication, PlanCalendarSource, PlanPriority, PlanVisualization, Uuid,
};
use leptos::prelude::*;

use super::message::{Scope, kept};
use super::plan::{FIELD, SMALL, plan_anchor, tp, tpa};
use super::plan_direction::PRESSED;
use super::plan_model::{
    Column, Shown, column, day_label, moves_to, week_parts, weekly_publications,
};
use super::reveal::{reveal_activity_in_plan, reveal_article, reveal_material};
use super::visualization::{covered, tv, tv_count, tva};
use crate::features::traffic::save::Save;
use crate::i18n::t;

const KINDS: [PlanActivityKind; 3] = [
    PlanActivityKind::Owned,
    PlanActivityKind::Paid,
    PlanActivityKind::External,
];

fn week_label(start: NaiveDate, end: NaiveDate) -> String {
    let (key, parts) = week_parts(start, end);
    let parts: Vec<_> = parts
        .iter()
        .map(|(name, part)| (*name, part.as_str()))
        .collect();
    tva(key, &parts)
}

/// Dates the cards of one plan. As in React, a refused date is not reported.
#[derive(Clone, Copy)]
struct Moves {
    scope: Scope,
    activity: Save,
    article: Save,
    priority: RwSignal<PlanPriority>,
}

impl Moves {
    fn to(self, source: PlanCalendarSource, id: Uuid, scheduled_date: Option<NaiveDate>) {
        let scope = self.scope;
        match source {
            PlanCalendarSource::Activity => {
                let body = PlanActivityDateInput { scheduled_date };
                self.activity.send(
                    async move |api| match scope.product {
                        Some(product) => {
                            api.set_product_plan_activity_date(scope.project, product, id, &body)
                                .await
                        }
                        None => api.set_plan_activity_date(scope.project, id, &body).await,
                    },
                    move |queries, key, ()| queries.plan_changed(scope.of(key)),
                    || {},
                );
            }
            PlanCalendarSource::Article => {
                let body = PlanArticleDateInput { scheduled_date };
                self.article.send(
                    async move |api| api.set_plan_article_date(scope.project, id, &body).await,
                    |queries, key, ()| queries.article_dated(key),
                    || {},
                );
            }
            PlanCalendarSource::CalendarEvent => {}
        }
    }

    /// Activities are dragged only within the calendar of their own plan.
    fn drag_type(self) -> String {
        format!("application/x-guru-activity-{}", plan_anchor(self.scope))
    }
}

#[component]
pub fn WeekCalendar(
    scope: Scope,
    viz: Memo<PlanVisualization>,
    week: RwSignal<Option<NaiveDate>>,
    priority: RwSignal<PlanPriority>,
) -> impl IntoView {
    let filter = RwSignal::new(None::<PlanActivityKind>);
    let moves = Moves {
        scope,
        activity: Save::new(scope.project),
        article: Save::new(scope.project),
        priority,
    };
    let shown = Memo::new(move |_| viz.with(|viz| viz.week.clone()));
    let meta = move || {
        let label = shown.with(|week| week_label(week.start, week.end));
        tva("weekMeta", &[("week", &label)])
    };
    let coverage = move || {
        let coverage = shown.with(|week| week.coverage.clone());
        coverage.map(|of| view! { <p class="text-ink-muted">{covered(of.covered, of.total)}</p> })
    };
    let columns = Memo::new(move |_| {
        viz.with(|viz| {
            let days = viz.days.iter().enumerate();
            let days = days.map(|(at, day)| Some((at, day.date)));
            std::iter::once(None).chain(days).collect::<Vec<_>>()
        })
    });
    let day = move |of: Option<(usize, NaiveDate)>| {
        let data = kept(move || viz.with(|viz| column(viz, of.map(|(_, date)| date))));
        view! { <Day index=of.map(|(at, _)| at) data filter moves /> }
    };
    let kinds = std::iter::once(None)
        .chain(KINDS.map(Some))
        .map(|kind| {
            let label = match kind {
                Some(kind) => tp(&format!("kinds.{}", kind.as_str())),
                None => tv("filterAll"),
            };
            view! {
                <button type="button" class=PRESSED aria-pressed=move || (filter.get() == kind).to_string()
                    on:click=move |_| filter.set(kind)>{label}</button>
            }
        })
        .collect_view();
    view! {
        <section class="flex flex-col gap-3">
            <div class="flex flex-wrap items-end justify-between gap-3">
                <div class="flex flex-col">
                    <h5 class="font-semibold">{tv("calendar")}</h5>
                    <p class="text-ink-muted">{meta}</p>
                    <p class="text-ink-muted">
                        {move || tv_count("weeklyPublications", viz.with(weekly_publications))}
                    </p>
                    {coverage}
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <label class="flex items-center gap-2">{tv("week")}<WeekField shown week viz /></label>
                    <button type="button" class=SMALL aria-label=tv("prevWeek")
                        on:click=move |_| week.set(Some(shown.with_untracked(|week| week.previous)))>"←"</button>
                    <button type="button" class=SMALL on:click=move |_| week.set(None)>{tv("today")}</button>
                    <button type="button" class=SMALL aria-label=tv("nextWeek")
                        on:click=move |_| week.set(Some(shown.with_untracked(|week| week.next)))>"→"</button>
                </div>
            </div>
            <div class="flex flex-wrap gap-2" role="group" aria-label=tv("filterGroup")>{kinds}</div>
            <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-4">
                <For each=move || columns.get() key=|column| *column children=day />
            </div>
        </section>
    }
}

/// The weeks of the plan's period, or any date. The field shows the old week
/// until the chosen one has been read.
#[component]
fn WeekField(
    shown: Memo<guru_contracts::PlanWeekView>,
    week: RwSignal<Option<NaiveDate>>,
    viz: Memo<PlanVisualization>,
) -> impl IntoView {
    let start = Memo::new(move |_| shown.with(|week| week.start));
    let options = Memo::new(move |_| viz.with(|viz| viz.week.options.clone()));
    let listed = Memo::new(move |_| options.with(Option::is_some));
    let select = NodeRef::<leptos::html::Select>::new();
    let input = NodeRef::<leptos::html::Input>::new();
    let choose = move |value: String| {
        if let Ok(date) = value.parse() {
            week.set(Some(date));
        }
    };
    move || {
        if !listed.get() {
            let change = move |_| {
                let Some(input) = input.get_untracked() else {
                    return;
                };
                let value = input.value();
                input.set_value(&start.get_untracked().to_string());
                choose(value);
            };
            return view! {
                <input node_ref=input type="date" class=FIELD prop:value=move || start.get().to_string()
                    on:input=change />
            }
            .into_any();
        }
        let change = move |_| {
            let Some(select) = select.get_untracked() else {
                return;
            };
            let value = select.value();
            select.set_value(&start.get_untracked().to_string());
            choose(value);
        };
        view! {
            <select node_ref=select class=FIELD on:change=change>
                <For each=move || options.get().unwrap_or_default() key=|of| (of.start, of.end) let:of>
                    <option value=of.start.to_string() prop:selected=move || start.get() == of.start>
                        {week_label(of.start, of.end)}
                    </option>
                </For>
            </select>
        }
        .into_any()
    }
}

/// «Банк идей» (no `index`) or a day, where activities can be dropped.
#[component]
fn Day(
    index: Option<usize>,
    data: Memo<Column>,
    filter: RwSignal<Option<PlanActivityKind>>,
    moves: Moves,
) -> impl IntoView {
    let target = data.with_untracked(|data| data.date);
    let bank = target.is_none();
    let over = RwSignal::new(false);
    let title = match index {
        Some(at) => tv(&format!("weekdays.{at}")),
        None => tv("bank"),
    };
    let sub = target.map_or_else(|| tv("bankSub"), day_label);
    let label = format!("{title} · {sub}");
    let shown = move || data.with(|data| Shown::new(data, filter.get()));
    let total = Memo::new(move |_| shown().total());
    let count = move || match total.get() {
        0 => tv(if bank { "bankEmpty" } else { "noActivities" }),
        total => tv_count("ideasCount", total),
    };
    let items = Memo::new(move |_| shown().items);
    let publications = Memo::new(move |_| shown().publications);
    let drag_over = move |event: web_sys::DragEvent| {
        let Some(transfer) = event.data_transfer() else {
            return;
        };
        if !transfer.types().includes(&moves.drag_type().into(), 0) {
            return;
        }
        event.prevent_default();
        transfer.set_drop_effect("move");
        over.set(true);
    };
    let drop = move |event: web_sys::DragEvent| {
        over.set(false);
        let id = event
            .data_transfer()
            .and_then(|transfer| transfer.get_data(&moves.drag_type()).ok())
            .and_then(|id| id.parse::<Uuid>().ok());
        if let Some(id) = id
            && data.with_untracked(|data| moves_to(data, id))
        {
            event.prevent_default();
            moves.to(PlanCalendarSource::Activity, id, target);
        }
    };
    view! {
        <section aria-label=label
            class=move || format!(
                "flex min-h-32 flex-col gap-2 rounded-lg border p-3 {}",
                if over.get() { "border-brand bg-brand-soft" } else { "border-line" }
            )
            on:dragover=drag_over on:dragleave=move |_| over.set(false) on:drop=drop>
            <header class="flex items-start justify-between gap-2">
                <div class="flex flex-col">
                    <strong>{title}</strong>
                    <span class="text-xs text-ink-muted">{sub}</span>
                </div>
                <small class="text-ink-muted">{count}</small>
            </header>
            <For each=move || items.get() key=|id| *id let:id>
                <Card bank moves item=kept(move || {
                    data.with(|data| data.items.iter().find(|item| item.id == id).cloned())
                }) />
            </For>
            <For each=move || publications.get() key=|id| *id let:id>
                <PublicationCard publication=kept(move || data.with(|data| {
                    let mut all = data.publications.iter().chain(&data.prepared_ads);
                    all.find(|publication| publication.id == id).cloned()
                })) />
            </For>
            {move || (total.get() == 0).then(|| view! { <p class="text-xs text-ink-muted">{tv("empty")}</p> })}
        </section>
    }
}

/// An event of the marketing calendar or a prepared version of the creative.
#[component]
fn PublicationCard(publication: Memo<PlanCalendarPublication>) -> impl IntoView {
    let id = publication.with_untracked(|of| of.id);
    let format = move || {
        publication.with(|of| match of.format.is_empty() {
            true => tv("publicationFormatUnknown"),
            false => of.format.clone(),
        })
    };
    let status =
        move || publication.with(|of| t(&format!("calendar.status.{}", of.status.as_str())));
    let material = Memo::new(move |_| publication.with(|of| of.creative_material));
    let unmapped =
        Memo::new(move |_| publication.with(|of| of.row.is_none() && !of.creative_material));
    let source = move || {
        if material.get() {
            return view! {
                <button type="button" class="text-brand underline text-left"
                    on:click=move |_| reveal_material(&id.to_string())>
                    {t("implementation.message.creative.openMaterial")}
                </button>
            }
            .into_any();
        }
        view! { <a class="text-brand underline" href="#marketing-calendar">{tv("publicationSource")}</a> }
            .into_any()
    };
    view! {
        <article class="flex flex-col gap-1 rounded-lg border border-line bg-surface p-2 text-xs">
            <strong class="text-sm">{move || publication.with(|of| of.title.clone())}</strong>
            <span class="text-ink-muted">{format}</span>
            <span>{status}</span>
            {move || unmapped.get().then(|| view! {
                <small class="text-ink-muted">{tv("publicationUnmapped")}</small>
            })}
            {source}
        </article>
    }
}

/// An activity of the plan or an article of the blog.
#[component]
fn Card(bank: bool, moves: Moves, item: Memo<PlanCalendarItem>) -> impl IntoView {
    let (id, source) = item.with_untracked(|item| (item.id, item.source));
    let activity = source == PlanCalendarSource::Activity;
    let title = move || {
        item.with(|item| {
            if activity {
                let number = item.number.map(|n| n.to_string()).unwrap_or_default();
                tpa("ideaTitle", &[("n", &number)])
            } else if item.title.is_empty() {
                tv("untitled")
            } else {
                item.title.clone()
            }
        })
    };
    let meta = move || {
        item.with(|item| {
            let mut parts = vec![
                tp(&format!("kinds.{}", item.kind.as_str())),
                tp(&format!("rows.{}.label", item.row.as_str())),
            ];
            parts.extend(item.date.filter(|_| bank).map(|date| date.to_string()));
            parts.join(" · ")
        })
    };
    let drag_start = move |event: web_sys::DragEvent| {
        if let Some(transfer) = event.data_transfer() {
            let _ = transfer.set_data(&moves.drag_type(), &id.to_string());
            transfer.set_effect_allowed("move");
        }
    };
    let open = move |_| {
        if activity {
            reveal_activity_in_plan(id.to_string(), move || {
                moves.priority.set(PlanPriority::All)
            });
        } else {
            reveal_article(&id.to_string());
        }
    };
    let date = Memo::new(move |_| item.with(|item| item.date));
    let options = Memo::new(move |_| item.with(|item| item.options.clone()));
    let select = NodeRef::<leptos::html::Select>::new();
    // The saved day stays shown until the calendar has been read again.
    let choose = move |_| {
        let Some(select) = select.get_untracked() else {
            return;
        };
        let value = select.value();
        select.set_value(
            &date
                .get_untracked()
                .map(|date| date.to_string())
                .unwrap_or_default(),
        );
        moves.to(source, id, value.parse().ok());
    };
    view! {
        <article class="flex flex-col gap-2 rounded-lg border border-line bg-surface p-2 text-xs"
            draggable=if activity { "true" } else { "false" } on:dragstart=drag_start>
            <div class="flex flex-col">
                <strong class="text-sm">{title}</strong>
                <small class="text-ink-muted">{meta}</small>
            </div>
            <div class="flex flex-wrap items-center gap-1">
                <button type="button" class=SMALL on:click=open>{tv("open")}</button>
                <select node_ref=select class=FIELD aria-label=tv("dayLabel") on:change=choose>
                    <option value="" prop:selected=move || date.get().is_none()>{tv("bank")}</option>
                    <For each=move || options.get() key=|of| (of.date, of.outside) let:of>
                        <option value=of.date.to_string() prop:selected=move || date.get() == Some(of.date)>
                            {if of.outside {
                                tva("outside", &[("date", &of.date.to_string())])
                            } else {
                                of.date.to_string()
                            }}
                        </option>
                    </For>
                </select>
                {move || (activity && date.get().is_some()).then(|| view! {
                    <button type="button" class=SMALL on:click=move |_| moves.to(source, id, None)>{tv("toBank")}</button>
                })}
            </div>
        </article>
    }
}
