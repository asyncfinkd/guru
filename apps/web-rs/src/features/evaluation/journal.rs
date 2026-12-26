//! The Gate 4 change journal, with imported events and editable iterations.

use guru_contracts::{
    EvalIterationInput, EvalIterationLevel as Level, EvalIterationMetric as Metric,
    EvalIterationStatus as Status, EvalRegistryRow, NaiveDate, Uuid,
};
use guru_ui::use_controlled_select;
use leptos::html;
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;

use super::analysis_blocks::Data;
use super::analysis_table::NOTE;
use super::format::{fmt_date, fmt_date_time};
use crate::features::starting_point::company::error_message;
use crate::i18n::{Options, t, ta, translate_value};
use crate::queries::use_api_queries;

const PATH: &str = "evaluation.blocks.journal";
const FORM: &str = "evaluation.blocks.journal.form";
const CELL: &str = "px-2 py-1.5 align-top";
const INPUT: &str = "rounded-md border border-line bg-surface px-2 py-1.5 text-sm";
const BUTTON: &str =
    "self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const LEVELS: [Level; 10] = [
    Level::Campaign,
    Level::Group,
    Level::Ad,
    Level::Keyword,
    Level::Placement,
    Level::Bid,
    Level::Budget,
    Level::Strategy,
    Level::Landing,
    Level::Offer,
];
const STATUSES: [Status; 7] = [
    Status::Planned,
    Status::Applied,
    Status::Checking,
    Status::Worked,
    Status::NotWorked,
    Status::Rollback,
    Status::Fixed,
];
const METRICS: [Metric; 7] = [
    Metric::Cpa,
    Metric::Cpl,
    Metric::Ctr,
    Metric::Cr,
    Metric::Leads,
    Metric::Spend,
    Metric::Roas,
];

fn tr(key: &str) -> String {
    t(&format!("{PATH}.{key}"))
}
fn form(key: &str) -> String {
    t(&format!("{FORM}.{key}"))
}
fn dash(value: String) -> String {
    if value.is_empty() {
        "—".to_owned()
    } else {
        value
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Editing {
    None,
    New,
    Row(Uuid),
}

fn blank(product: Option<Uuid>) -> EvalIterationInput {
    let now = js_sys::Date::new_0();
    let date = NaiveDate::from_ymd_opt(
        now.get_full_year() as i32,
        now.get_month() + 1,
        now.get_date(),
    )
    .expect("a browser date is in the calendar");
    EvalIterationInput {
        after: String::new(),
        before: String::new(),
        campaign_id: None,
        change_date: date,
        check_date: None,
        hypothesis: String::new(),
        level: Level::Campaign,
        outcome: String::new(),
        product_id: product,
        reason: String::new(),
        status: Status::Planned,
        target_metric: None,
    }
}

#[component]
pub fn JournalBody(project: Uuid, product: Option<Uuid>, data: Data) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let queries = StoredValue::new_local(queries);
    let campaigns = Memo::new(move |_| {
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.registry)
                .filter(|row| row.id.is_some())
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let rows = Memo::new(move |_| {
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.journal)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let editing = RwSignal::new(Editing::None);
    let done = move |current| {
        Callback::new(move |()| {
            if editing.try_get_untracked() == Some(current) {
                editing.try_set(Editing::None);
            }
        })
    };
    let removing = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let remove = Callback::new(move |(id, after): (Uuid, String)| {
        if removing.get_untracked()
            || !window()
                .confirm_with_message(&ta(&format!("{FORM}.deleteConfirm"), &[("after", &after)]))
                .unwrap_or_default()
        {
            return;
        }
        removing.set(true);
        error.set(None);
        let queries = queries.get_value();
        leptos::task::spawn_local(async move {
            match queries.api().delete_evaluation_iteration(project, id).await {
                Ok(()) => {
                    if let Some(key) = queries.cache.project_key(Some(project)) {
                        queries.evaluation_changed(key);
                    }
                    if let Some(key) = queries.cache.company_product_key(Some(project), product) {
                        queries.evaluation_data.fetch(key).await;
                    }
                }
                Err(failure) => {
                    error.try_set(Some(error_message(&failure)));
                }
            }
            removing.try_set(false);
        });
    });
    let columns = translate_value(&format!("{PATH}.columns"), Options::default());
    let columns = columns.as_array().cloned().unwrap_or_default();
    let size = columns.len() + 1;
    view! {
        <p class=NOTE>{tr("note")}</p>
        <p class=NOTE>{tr("manual")}</p>
        <Show when=move || editing.get() == Editing::New fallback=move || view! {
            <button type="button" class=BUTTON on:click=move |_| editing.set(Editing::New)
                data-evaluation-iteration-add="true">{tr("add")}</button>
        }>
            <IterationForm project shown_product=product campaigns draft=blank(product) done=done(Editing::New) />
        </Show>
        {move || error.get().map(|message| view! { <p role="alert" class="text-xs text-danger">{message}</p> })}
        <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
                <thead><tr class="border-b border-line text-ink-muted uppercase">
                    {columns.into_iter().map(|head| view! {
                        <th scope="col" class="px-2 py-1.5 align-top font-medium">{head.as_str().unwrap_or_default().to_owned()}</th>
                    }).collect_view()}
                    <th scope="col" class="px-2 py-1.5 align-top font-medium">{tr("action")}</th>
                </tr></thead>
                <tbody>
                    <Show when=move || rows.with(Vec::is_empty)>
                        <tr><td colspan=size.to_string() class="px-2 py-1.5 align-top text-ink-muted">{tr("empty")}</td></tr>
                    </Show>
                    {move || rows.get().into_iter().map(|row| {
                        if let Some(i) = row.iteration.clone() {
                            let id = i.id;
                            (move || {
                                if editing.get() == Editing::Row(id) {
                                    let draft = EvalIterationInput {
                                        after: row.after.clone(), before: row.before.clone(), campaign_id: i.campaign_id,
                                        change_date: i.change_date, check_date: i.check_date, hypothesis: i.hypothesis.clone(),
                                        level: i.level, outcome: i.outcome.clone(), product_id: i.product_id,
                                        reason: i.reason.clone(), status: i.status, target_metric: i.target_metric,
                                    };
                                    return view! { <tr><td colspan=size.to_string() class=CELL>
                                        <IterationForm project shown_product=product campaigns draft id done=done(Editing::Row(id)) />
                                    </td></tr> }.into_any();
                                }
                                let after = row.after.clone();
                                let action = view! { <span class="flex flex-col gap-1">
                                    <button type="button" class="text-left underline" on:click=move |_| editing.set(Editing::Row(id))>{form("edit")}</button>
                                    <button type="button" class="text-left underline" on:click=move |_| remove.run((id, after.clone()))>{form("delete")}</button>
                                </span> }.into_any();
                                let cells = [
                                    fmt_date(Some(i.change_date)), if row.campaign.is_empty() { form("noCampaign") } else { row.campaign.clone() },
                                    dash(row.campaign_type.clone()), tr(&format!("iterationLevels.{}", i.level.as_str())),
                                    dash(row.before.clone()), dash(row.after.clone()), dash(i.reason.clone()), dash(i.hypothesis.clone()),
                                    i.target_metric.map_or_else(|| "—".to_owned(), |metric| tr(&format!("targetMetrics.{}", metric.as_str()))),
                                    fmt_date(i.check_date), tr(&format!("iterationStatuses.{}", i.status.as_str())), dash(i.outcome.clone()),
                                ];
                                journal_row(Some(id), cells, action).into_any()
                            }).into_any()
                        } else {
                            let cells = [fmt_date_time(&row.created_at), row.campaign, dash(row.campaign_type),
                                row.level.map_or_else(|| "—".to_owned(), |level| tr(&format!("levels.{}", level.as_str()))),
                                dash(row.before), dash(row.after),
                                row.change.map_or_else(|| "—".to_owned(), |change| tr(&format!("changes.{}", change.as_str()))),
                                dash(row.source), "—".to_owned(), "—".to_owned(), tr("fixed"), tr("importOutcome")];
                            journal_row(None, cells, ().into_any()).into_any()
                        }
                    }).collect_view()}
                </tbody>
            </table>
        </div>
    }.into_any()
}

fn journal_row(id: Option<Uuid>, cells: [String; 12], actions: AnyView) -> impl IntoView {
    view! {
        <tr id=id.map(|id| format!("evaluation-iteration-{id}"))
            data-evaluation-journal=if id.is_some() { "iteration" } else { "event" }
            class="border-b border-line last:border-0">
            {cells.into_iter().map(|cell| view! { <td class=CELL>{cell}</td> }).collect_view()}
            <td class=CELL>{actions}</td>
        </tr>
    }
}

#[component]
fn IterationForm(
    project: Uuid,
    shown_product: Option<Uuid>,
    campaigns: Memo<Vec<EvalRegistryRow>>,
    draft: EvalIterationInput,
    #[prop(optional)] id: Option<Uuid>,
    done: Callback<()>,
) -> impl IntoView {
    let draft = RwSignal::new(draft);
    let changed = RwSignal::new(draft.with_untracked(|draft| draft.change_date.to_string()));
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let ready = move || {
        changed.with(|date| !date.is_empty()) && draft.with(|draft| !draft.after.trim().is_empty())
    };
    let queries = use_api_queries().ok().map(StoredValue::new_local);
    let save = move |_| {
        if busy.get_untracked() || !ready() {
            return;
        }
        let (Some(queries), Ok(change_date)) = (queries, changed.get_untracked().parse()) else {
            return;
        };
        let queries = queries.get_value();
        let mut input = draft.get_untracked();
        input.change_date = change_date;
        busy.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            let api = queries.api();
            let result = if let Some(id) = id {
                api.update_evaluation_iteration(project, id, &input).await
            } else {
                api.add_evaluation_iteration(project, &input).await
            };
            match result {
                Ok(_) => {
                    if let Some(key) = queries.cache.project_key(Some(project)) {
                        queries.evaluation_changed(key);
                    }
                    if let Some(key) = queries
                        .cache
                        .company_product_key(Some(project), shown_product)
                    {
                        queries.evaluation_data.fetch(key).await;
                    }
                    done.run(());
                }
                Err(failure) => {
                    error.try_set(Some(error_message(&failure)));
                }
            }
            busy.try_set(false);
        });
    };
    let campaign_select = NodeRef::<html::Select>::new();
    use_controlled_select(
        campaign_select,
        Signal::derive(move || {
            draft.with(|draft| {
                draft
                    .campaign_id
                    .map(|id| id.to_string())
                    .unwrap_or_default()
            })
        })
        .into(),
    );
    view! {
        <section class="flex flex-col gap-2 rounded-md border border-line px-3 py-2"
            aria-label=form("title") data-evaluation-iteration-form="true">
            <div class="grid gap-2 sm:grid-cols-3">
                <Field name="campaign">
                    <select aria-label=form("campaign") class=INPUT node_ref=campaign_select on:change=move |event| {
                        draft.update(|draft| draft.campaign_id = event_target_value(&event).parse().ok());
                    }>
                        <option value="">{form("noCampaign")}</option>
                        {move || campaigns.with(|rows| rows.iter().filter_map(|row| {
                            Some(view! { <option value=row.id?.to_string()>{format!("{} · {}", if row.name.is_empty() { "—" } else { &row.name }, row.external_id)}</option> })
                        }).collect_view())}
                    </select>
                </Field>
                <Field name="changeDate">
                    <input type="date" aria-label=form("changeDate") class=INPUT prop:value=move || changed.get()
                        on:input=move |event| changed.set(event_target_value(&event)) />
                </Field>
                <Choice name="level" labels="iterationLevels" options=LEVELS.map(Level::as_str).to_vec()
                    current=Signal::derive(move || draft.with(|draft| draft.level.as_str().to_owned()))
                    change=Callback::new(move |value: String| if let Some(level) = LEVELS.into_iter().find(|field| field.as_str() == value) {
                        draft.update(|draft| draft.level = level);
                    }) />
            </div>
            <div class="grid gap-2 sm:grid-cols-2">
                <TextField name="before" draft field=|draft| &mut draft.before />
                <TextField name="after" draft field=|draft| &mut draft.after />
                <TextField name="reason" draft field=|draft| &mut draft.reason />
                <TextField name="hypothesis" draft field=|draft| &mut draft.hypothesis />
            </div>
            <div class="grid gap-2 sm:grid-cols-3">
                <Choice name="metric" labels="targetMetrics" options=METRICS.map(Metric::as_str).to_vec() blank="noMetric"
                    current=Signal::derive(move || draft.with(|draft| draft.target_metric.map_or(String::new(), |metric| metric.as_str().to_owned())))
                    change=Callback::new(move |value: String| draft.update(|draft| {
                        draft.target_metric = METRICS.into_iter().find(|field| field.as_str() == value);
                    })) />
                <Field name="checkDate">
                    <input type="date" aria-label=form("checkDate") class=INPUT
                        prop:value=move || draft.with(|draft| draft.check_date.map(|date| date.to_string()).unwrap_or_default())
                        on:input=move |event| draft.update(|draft| draft.check_date = event_target_value(&event).parse().ok()) />
                </Field>
                <Choice name="status" labels="iterationStatuses" options=STATUSES.map(Status::as_str).to_vec()
                    current=Signal::derive(move || draft.with(|draft| draft.status.as_str().to_owned()))
                    change=Callback::new(move |value: String| if let Some(status) = STATUSES.into_iter().find(|field| field.as_str() == value) {
                        draft.update(|draft| draft.status = status);
                    }) />
            </div>
            <TextField name="outcome" draft field=|draft| &mut draft.outcome />
            {move || error.get().map(|message| view! { <p role="alert" class="text-xs text-danger">{message}</p> })}
            <span class="flex gap-2">
                <button type="button" class="rounded-lg bg-ink px-3 py-1.5 text-xs text-surface disabled:opacity-50"
                    disabled=move || busy.get() || !ready() on:click=save>
                    {move || form(if busy.get() { "saving" } else { "save" })}
                </button>
                <button type="button" class=BUTTON on:click=move |_| done.run(())>{form("cancel")}</button>
            </span>
        </section>
    }
}

#[component]
fn Field(name: &'static str, children: Children) -> impl IntoView {
    view! { <label class="flex flex-col gap-1 text-xs font-medium">{form(name)}{children()}</label> }
}

#[component]
fn TextField(
    name: &'static str,
    draft: RwSignal<EvalIterationInput>,
    field: fn(&mut EvalIterationInput) -> &mut String,
) -> impl IntoView {
    let value = draft.with_untracked(|draft| field(&mut draft.clone()).clone());
    view! {
        <Field name>
            <textarea aria-label=form(name) class=INPUT rows="2" prop:value=value
                on:input=move |event| draft.update(|draft| *field(draft) = event_target_value(&event)) />
        </Field>
    }
}

#[component]
fn Choice(
    name: &'static str,
    labels: &'static str,
    options: Vec<&'static str>,
    current: Signal<String>,
    change: Callback<String>,
    #[prop(optional)] blank: Option<&'static str>,
) -> impl IntoView {
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(select, current.into());
    view! {
        <Field name>
            <select aria-label=form(name) class=INPUT node_ref=select on:change=move |event| change.run(event_target_value(&event))>
                {blank.map(|blank| view! { <option value="">{form(blank)}</option> })}
                {options.into_iter().map(|option| view! {
                    <option value=option>{tr(&format!("{labels}.{option}"))}</option>
                }).collect_view()}
            </select>
        </Field>
    }
}
