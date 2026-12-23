//! «Жизненный цикл» research of the company or a product: sourced research per
//! segment and job with its follow-ups and forecast. Port of
//! `LifecycleResearchBlock` in `customer-lifecycle.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{
    DayRange, FollowUp, LifecycleChoice, LifecycleEntry, LifecycleForecastAssumptions,
    LifecycleResearch, LifecycleView, Uuid,
};
use guru_ui::{Alert, Button, Card, Skeleton};
use leptos::{ev::SubmitEvent, prelude::*};

use super::customer_lifecycle::{measurements, tk};
use super::unit_economics_view::number;
use crate::features::starting_point::company::error_message;
use crate::forms::uncontrolled::{DefaultInput, DefaultSelect, FormValues, refused};
use crate::queries::use_api_queries;

const FIELD: &str = "rounded border border-line bg-surface px-2 py-1 text-sm";
const LABEL: &str = "flex flex-col gap-1 text-sm";
const KINDS: &[&str] = &["study", "interview", "order_history", "hypothesis"];
const CONFIDENCE: &[&str] = &["low", "medium", "high"];
const RELATIONSHIPS: &[&str] = &[
    "one_time",
    "periodic",
    "seasonal",
    "additional_offer",
    "maintenance",
    "subscription",
    "referral",
];
const MAX_ACTIONS: usize = 20;

/// The label of a field is the last part of its name.
fn label(name: &str) -> String {
    tk(name.rsplit('.').next().unwrap_or(name))
}

fn field(
    name: impl Into<String>,
    input_type: &'static str,
    value: Option<String>,
    required: bool,
) -> impl IntoView {
    let name = name.into();
    let is_number = input_type == "number";
    let min = is_number && name != "forecast.expected_contribution_per_order";
    view! {
        <label class=LABEL>
            {label(&name)}
            <DefaultInput name input_type required class=FIELD value=Signal::stored(value.unwrap_or_default())
                min=min.then_some("0") step=is_number.then_some("any") />
        </label>
    }
}

fn choice(
    name: impl Into<String>,
    values: &'static [&'static str],
    value: Option<&'static str>,
) -> impl IntoView {
    let name = name.into();
    view! {
        <label class=LABEL>
            {label(&name)}
            <DefaultSelect name value=value.unwrap_or(values[0]) class=FIELD>
                {values.iter().map(|value| view! { <option value=*value>{tk(value)}</option> }).collect_view()}
            </DefaultSelect>
        </label>
    }
}

/// A whole number of days as the API takes it.
fn days(value: &str) -> Result<u32, ApiError> {
    let value = number(value);
    if value.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&value) {
        Ok(value as u32)
    } else {
        Err(refused())
    }
}

/// React refuses a half-filled pair itself, with the generic error as well.
fn range(form: &FormValues, name: &str) -> Result<Option<DayRange>, ApiError> {
    match (
        form.optional(&format!("{name}.min")),
        form.optional(&format!("{name}.max")),
    ) {
        (Some(min), Some(max)) => Ok(Some(DayRange {
            min: days(&min)?,
            max: days(&max)?,
        })),
        (None, None) => Ok(None),
        _ => Err(refused()),
    }
}

fn read(form: &FormValues, actions: usize) -> Result<LifecycleResearch, ApiError> {
    let forecast = match (
        form.optional("forecast.expected_orders"),
        form.optional("forecast.expected_net_revenue_per_order"),
    ) {
        (Some(expected_orders), Some(expected_net_revenue_per_order)) => {
            Some(LifecycleForecastAssumptions {
                expected_orders,
                expected_net_revenue_per_order,
                expected_contribution_per_order: form
                    .optional("forecast.expected_contribution_per_order"),
                acquisition_cost: form.optional("forecast.acquisition_cost"),
                followup_cost: form.optional("forecast.followup_cost"),
                source: form.get("forecast.source"),
                source_date: form.date("forecast.source_date")?,
                confidence: form.choice("forecast.confidence")?,
            })
        }
        (None, None) => None,
        _ => return Err(refused()),
    };
    let actions = (0..actions)
        .map(|i| {
            let name = |field: &str| format!("action{i}.{field}");
            let date = form.optional(&name("date"));
            Ok(FollowUp {
                relationship: form.choice(&name("relationship"))?,
                trigger: form.get(&name("trigger")),
                period: range(form, &format!("action{i}"))?,
                date: date.map(|_| form.date(&name("date"))).transpose()?,
                offer: form.get(&name("offer")),
                channel: form.get(&name("channel")),
                economic_goal: form.get(&name("economic_goal")),
                restriction: form.get(&name("restriction")),
            })
        })
        .collect::<Result<_, ApiError>>()?;
    let job = form.optional("jtbd");
    Ok(LifecycleResearch {
        segment_id: form.choice("segment")?,
        jtbd_id: job.map(|_| form.choice("jtbd")).transpose()?,
        trigger: form.get("trigger"),
        source: form.get("source"),
        source_date: form.date("source_date")?,
        kind: form.choice("kind")?,
        confidence: form.choice("confidence")?,
        need_to_purchase: range(form, "need")?,
        contact_to_purchase: range(form, "contact")?,
        accelerators: form.get("accelerators"),
        barriers: form.get("barriers"),
        season_or_deadline: form.get("season_or_deadline"),
        cohort_start: form.date("cohort_start")?,
        cohort_end: form.date("cohort_end")?,
        horizon_days: days(&form.get("horizon_days"))?,
        actions,
        forecast,
    })
}

/// The options stay the same elements when the list is read again, so the
/// browser keeps the selected one.
fn choices(
    data: Memo<LifecycleView>,
    list: fn(&LifecycleView) -> &Vec<LifecycleChoice>,
) -> impl IntoView {
    view! {
        <For each=move || data.with(|d| list(d).iter().map(|choice| choice.id).collect::<Vec<_>>())
            key=|id| *id let:id>
            {
                let text = Memo::new(move |previous: Option<&String>| {
                    data.with(|d| list(d).iter().find(|choice| choice.id == id).map(|choice| {
                        match choice.behavior.as_deref().filter(|text| !text.is_empty()) {
                            Some(behavior) => format!("{} · {behavior}", choice.name),
                            None => choice.name.clone(),
                        }
                    }))
                    .or_else(|| previous.cloned())
                    .unwrap_or_default()
                });
                view! { <option value=id.to_string()>{move || text.get()}</option> }
            }
        </For>
    }
}

fn follow_up(i: usize, action: Option<FollowUp>) -> impl IntoView {
    let name = |field: &str| format!("action{i}.{field}");
    let of = |read: fn(&FollowUp) -> String| action.as_ref().map(read);
    let period = action.as_ref().and_then(|action| action.period.clone());
    view! {
        <fieldset class="grid gap-2 rounded border border-line p-3 sm:col-span-2 sm:grid-cols-2">
            <legend>{tk("followup")}{" "}{i + 1}</legend>
            {choice(name("relationship"), RELATIONSHIPS, action.as_ref().map(|a| a.relationship.as_str()))}
            {field(name("trigger"), "text", of(|a| a.trigger.clone()), true)}
            {field(name("min"), "number", period.as_ref().map(|p| p.min.to_string()), false)}
            {field(name("max"), "number", period.as_ref().map(|p| p.max.to_string()), false)}
            {field(name("date"), "date", action.as_ref().and_then(|a| a.date).map(|date| date.to_string()), false)}
            {field(name("offer"), "text", of(|a| a.offer.clone()), true)}
            {field(name("channel"), "text", of(|a| a.channel.clone()), true)}
            {field(name("economic_goal"), "text", of(|a| a.economic_goal.clone()), true)}
            {field(name("restriction"), "text", of(|a| a.restriction.clone()), true)}
        </fieldset>
    }
}

/// The form of one version of an entry, or of a new one.
#[component]
fn ResearchForm(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<LifecycleView>,
    entry: Option<LifecycleEntry>,
) -> impl IntoView {
    let queries = StoredValue::new_local(use_api_queries().ok());
    let version = entry.as_ref().map_or(0, |entry| entry.version);
    let existing = entry.is_some();
    let research = entry.map(|entry| entry.research);
    let r = research.as_ref();
    let actions = RwSignal::new(r.map_or(0, |r| r.actions.len()));
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let submit = move |event: SubmitEvent| {
        let Some((form, queries)) = FormValues::submitted(&event).zip(queries.get_value()) else {
            return;
        };
        error.set(None);
        let body = match read(&form, actions.get_untracked()) {
            Ok(body) => body,
            Err(failure) => return error.set(Some(failure)),
        };
        pending.set(true);
        let key = queries.cache.company_product_key(Some(project), product);
        // The save outlives the form: leaving the gate does not cancel it.
        leptos::task::spawn_local(async move {
            let api = queries.api();
            match api.save_lifecycle(project, product, version, &body).await {
                Ok(next) => {
                    if let Some(key) = key {
                        queries.lifecycle_saved(key, next);
                    }
                }
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
            pending.try_set(false);
        });
    };
    let text = |read: fn(&LifecycleResearch) -> String| r.map(read);
    let days_range = |name: &'static str, range: Option<DayRange>| {
        view! {
            <fieldset class="grid grid-cols-2 gap-2 rounded border border-line p-2">
                <legend>{tk(name)}</legend>
                {field(format!("{name}.min"), "number", range.as_ref().map(|r| r.min.to_string()), false)}
                {field(format!("{name}.max"), "number", range.as_ref().map(|r| r.max.to_string()), false)}
            </fieldset>
        }
    };
    let forecast = r.and_then(|r| r.forecast.clone());
    let f = forecast.as_ref();
    let segment = r.map(|r| r.segment_id.to_string()).unwrap_or_default();
    let job = r
        .and_then(|r| r.jtbd_id)
        .map(|id| id.to_string())
        .unwrap_or_default();
    // A disabled select is not submitted.
    let hidden = |name: &'static str, value: &str| {
        existing.then(|| view! { <input type="hidden" name=name value=value.to_owned() /> })
    };
    let follow_ups = StoredValue::new(r.map(|r| r.actions.clone()).unwrap_or_default());
    let full = Memo::new(move |_| actions.get() >= MAX_ACTIONS);
    let no_segments = Memo::new(move |_| data.with(|d| d.segments.is_empty()));
    view! {
        <form class="grid gap-3 rounded border border-line p-3 sm:grid-cols-2" on:submit=submit>
            <label class=LABEL>
                {tk("segment")}
                <DefaultSelect name="segment".to_owned() class=FIELD value=segment.clone() required=true disabled=existing>
                    {choices(data, |d| &d.segments)}
                </DefaultSelect>
                {hidden("segment", &segment)}
            </label>
            {product.is_some().then(|| view! {
                <label class=LABEL>
                    {tk("jtbd")}
                    <DefaultSelect name="jtbd".to_owned() class=FIELD value=job.clone() disabled=existing>
                        <option value="">{tk("any_job")}</option>
                        {choices(data, |d| &d.jobs)}
                    </DefaultSelect>
                    {hidden("jtbd", &job)}
                </label>
            })}
            {field("trigger", "text", text(|r| r.trigger.clone()), true)}
            {field("source", "text", text(|r| r.source.clone()), true)}
            {field("source_date", "date", text(|r| r.source_date.to_string()), true)}
            {choice("kind", KINDS, Some(r.map_or("hypothesis", |r| r.kind.as_str())))}
            {choice("confidence", CONFIDENCE, r.map(|r| r.confidence.as_str()))}
            {field("accelerators", "text", text(|r| r.accelerators.clone()), false)}
            {field("barriers", "text", text(|r| r.barriers.clone()), false)}
            {field("season_or_deadline", "text", text(|r| r.season_or_deadline.clone()), false)}
            {days_range("need", r.and_then(|r| r.need_to_purchase.clone()))}
            {days_range("contact", r.and_then(|r| r.contact_to_purchase.clone()))}
            {field("cohort_start", "date", text(|r| r.cohort_start.to_string()), true)}
            {field("cohort_end", "date", text(|r| r.cohort_end.to_string()), true)}
            {field("horizon_days", "number", text(|r| r.horizon_days.to_string()), true)}
            <fieldset class="grid gap-3 rounded border border-line p-3 sm:col-span-2 sm:grid-cols-2">
                <legend>{tk("forecast")}</legend>
                {field("forecast.expected_orders", "number", f.map(|f| f.expected_orders.clone()), false)}
                {field("forecast.expected_net_revenue_per_order", "number", f.map(|f| f.expected_net_revenue_per_order.clone()), false)}
                {field("forecast.expected_contribution_per_order", "number", f.and_then(|f| f.expected_contribution_per_order.clone()), false)}
                {field("forecast.acquisition_cost", "number", f.and_then(|f| f.acquisition_cost.clone()), false)}
                {field("forecast.followup_cost", "number", f.and_then(|f| f.followup_cost.clone()), false)}
                {field("forecast.source", "text", f.map(|f| f.source.clone()), false)}
                {field("forecast.source_date", "date", f.map(|f| f.source_date.to_string()), false)}
                {choice("forecast.confidence", CONFIDENCE, f.map(|f| f.confidence.as_str()))}
            </fieldset>
            <For each=move || 0..actions.get() key=|i| *i let:i>
                {follow_up(i, follow_ups.with_value(|list| list.get(i).cloned()))}
            </For>
            <div class="flex flex-wrap gap-2 sm:col-span-2">
                <Button attr:disabled=move || full.get()
                    on:click=move |_| actions.update(|n| *n += 1)>{tk("add_action")}</Button>
                {
                    let any = Memo::new(move |_| actions.get() > 0);
                    move || any.get().then(|| view! {
                        <Button on:click=move |_| actions.update(|n| *n -= 1)>{tk("remove_action")}</Button>
                    })
                }
                <Button button_type="submit" attr:disabled=move || pending.get() || no_segments.get()>{tk("save")}</Button>
            </div>
            {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        </form>
    }
}

type EntryKey = (Uuid, Option<Uuid>);

fn key_of(entry: &LifecycleEntry) -> EntryKey {
    (entry.research.segment_id, entry.research.jtbd_id)
}

#[component]
fn Entry(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<LifecycleView>,
    id: EntryKey,
) -> impl IntoView {
    let entry = Memo::new(move |previous: Option<&Option<LifecycleEntry>>| {
        data.with(|d| d.entries.iter().find(|entry| key_of(entry) == id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let version = Memo::new(move |_| entry.with(|entry| entry.as_ref().map(|e| e.version)));
    let segment = Memo::new(move |_| {
        data.with(|d| {
            d.segments
                .iter()
                .find(|segment| segment.id == id.0)
                .map(|segment| segment.name.clone())
        })
        .unwrap_or_else(|| id.0.to_string())
    });
    let trigger = Memo::new(move |_| {
        entry
            .with(|e| e.as_ref().map(|e| e.research.trigger.clone()))
            .unwrap_or_default()
    });
    view! {
        <details class="space-y-3">
            // Separate text nodes as in React: the browser shapes each on its own.
            <summary>{move || segment.get()}{" "}{"· "}{move || trigger.get()}</summary>
            // A saved version starts a new form, as React's `key`. A closure
            // would rebuild the same elements with the old texts.
            <For each=move || [version.get()] key=|version| *version let:_version>
                <ResearchForm project product data entry=entry.get_untracked() />
            </For>
            {move || entry.get().map(|entry| data.with(|d| measurements(entry, d, None).into_any()))}
        </details>
    }
}

#[component]
fn Research(project: Uuid, product: Option<Uuid>, data: Memo<LifecycleView>) -> impl IntoView {
    let count = Memo::new(move |_| data.with(|d| d.entries.len()));
    view! {
        <For each=move || data.with(|d| d.entries.iter().map(key_of).collect::<Vec<_>>())
            key=|id| *id let:id>
            <Entry project product data id />
        </For>
        <details>
            <summary>{tk("new_research")}</summary>
            <For each=move || [count.get()] key=|count| *count let:_count>
                <ResearchForm project product data entry=None />
            </For>
        </details>
    }
}

#[component]
pub fn LifecycleResearchBlock(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .lifecycle
        .observe(move || cache.company_product_key(Some(project), product));
    let failed = Memo::new(move |_| query.error().is_some());
    let loaded = Memo::new(move |_| query.data().is_some());
    let body = move || {
        if failed.get() {
            return view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
                .into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-24" /> }.into_any();
        }
        let data = Memo::new(move |previous: Option<&LifecycleView>| {
            query
                .data()
                .or_else(|| previous.cloned())
                .expect("mounted with data")
        });
        view! { <Research project product data /> }.into_any()
    };
    let id = if product.is_some() {
        "product-customer-lifecycle"
    } else {
        "company-customer-lifecycle"
    };
    view! {
        <Card id=id class_name="flex flex-col gap-3 p-4">
            <h3 class="font-semibold">{tk("title")}</h3>
            <p class="text-sm text-ink-muted">{tk("explanation")}</p>
            {body}
        </Card>
    }
    .into_any()
}
