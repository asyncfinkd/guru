//! The confirmed Wordstat frequency of a phrase and its manual form. Port of
//! `FrequencyReadout` and `WordstatEditor` in `wordstat-frequency.tsx`; the
//! filters follow with the product demand block.

use chrono::NaiveDate;
use guru_api_client::ApiError;
use guru_contracts::{
    FrequencyClassification, FrequencyObservation, FrequencySource, Intent, Relevance,
};
use leptos::{ev::SubmitEvent, html, prelude::*, wasm_bindgen::JsCast};

use super::unit_economics_view::{amount, number};
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::serial_save::js_trim;
use crate::i18n::t;

const K: &str = "analytics.demand.wordstat";

fn tw(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn count(value: u64) -> String {
    amount(Some(value as f64)).unwrap_or_default()
}

#[component]
pub fn FrequencyReadout(
    #[prop(into)] frequency: Signal<Option<FrequencyClassification>>,
    #[prop(into)] intent: Signal<Option<Intent>>,
    #[prop(into)] relevance: Signal<Option<Relevance>>,
) -> impl IntoView {
    let readout = move || match frequency.get() {
        None => tw("unknown"),
        Some(frequency) => {
            let o = frequency.observation;
            ta(
                &format!("{K}.readout"),
                &[
                    ("count", &count(o.count)),
                    ("band", &tw(&format!("bands.{}", frequency.band.as_str()))),
                    ("region", &o.region),
                    ("start", &o.period_start.to_string()),
                    ("end", &o.period_end.to_string()),
                ],
            )
        }
    };
    let details = move || {
        frequency.get().map(|frequency| {
            let thresholds = ta(
                &format!("{K}.thresholds"),
                &[
                    ("low", &frequency.low_threshold.to_string()),
                    ("high", &frequency.high_threshold.to_string()),
                    ("count", &frequency.comparable_phrases.to_string()),
                ],
            );
            let o = frequency.observation;
            view! {
                <p title=thresholds.clone()>
                    {format!("{} · {} · {thresholds}", o.query_type, o.received_on)}
                </p>
            }
        })
    };
    let intent = move || {
        let value = match intent.get() {
            Some(intent) => t(&format!("startingPoint.intent.names.{}", intent.as_str())),
            None => tw("unknown_intent"),
        };
        ta(&format!("{K}.intent"), &[("value", &value)])
    };
    let relevance = move || {
        let value = match relevance.get() {
            Some(relevance) => tw(&format!("ratings.{}", relevance.as_str())),
            None => t("analytics.demand.unrated"),
        };
        ta(&format!("{K}.relevance"), &[("value", &value)])
    };
    view! {
        <div class="space-y-0.5 text-xs text-ink-muted">
            <p>{readout}</p>
            {details}
            <p>{intent}</p>
            <p>{relevance}</p>
        </div>
    }
}

/// A confirmed observation, or `None` to withdraw it, and the callback that ends
/// the save. An error given to the callback is shown inside the form.
/// An observation which cannot be sent is a failed write of the caller, so that
/// its error appears where the caller shows the others.
pub type WordstatSave = (
    Result<Option<FrequencyObservation>, ApiError>,
    Callback<Result<(), ApiError>>,
);

/// A date input takes years which the API refuses with a plain 422 and the
/// typed request cannot hold.
fn date(value: &str) -> Result<NaiveDate, ApiError> {
    value.parse().map_err(|_| ApiError::Http {
        status: 422,
        body: None,
        retry_after: None,
    })
}

fn observation(
    form: &web_sys::HtmlFormElement,
    phrase_key: String,
) -> Result<FrequencyObservation, ApiError> {
    let data = web_sys::FormData::new_with_form(form).ok();
    let value = |name: &str| {
        let value = data.as_ref().and_then(|data| data.get(name).as_string());
        js_trim(&value.unwrap_or_default()).to_owned()
    };
    Ok(FrequencyObservation {
        // The browser accepts whole numbers from 0 to 10¹² only.
        count: number(&value("count")) as u64,
        period_end: date(&value("period_end"))?,
        period_start: date(&value("period_start"))?,
        phrase_key,
        query_type: value("query_type"),
        received_on: date(&value("received_on"))?,
        region: value("region"),
        source: FrequencySource::Wordstat,
    })
}

/// React's uncontrolled `<input defaultValue>`: a later value reaches the input
/// only while it has never held one.
#[component]
fn DefaultInput(
    name: &'static str,
    input_type: &'static str,
    #[prop(into)] value: Signal<String>,
) -> impl IntoView {
    let node = NodeRef::<html::Input>::new();
    node.on_load(move |input| {
        let initial = value.get_untracked();
        if !initial.is_empty() {
            input.set_value(&initial);
        }
    });
    let is_number = input_type == "number";
    view! {
        <input node_ref=node name=name type=input_type required value=move || value.get()
            class="min-w-0 rounded border border-line bg-canvas p-1"
            min=is_number.then_some("0") max=is_number.then_some("1000000000000") step=is_number.then_some("1")
            maxlength=(input_type == "text").then_some("200") />
    }
}

#[component]
pub fn WordstatEditor(
    phrase_key: String,
    #[prop(into)] frequency: Signal<Option<FrequencyClassification>>,
    save: Callback<WordstatSave>,
) -> impl IntoView {
    let phrase_key = StoredValue::new(phrase_key);
    let editing = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let error = RwSignal::new(None::<ApiError>);
    let confirmed = Memo::new(move |_| frequency.with(Option::is_some));
    let finish = Callback::new(move |result: Result<(), ApiError>| {
        error.try_set(result.err());
        saving.try_set(false);
    });
    let run = move |observation: Result<Option<FrequencyObservation>, ApiError>| {
        saving.set(true);
        error.set(None);
        save.run((observation, finish));
    };
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let form = event
            .current_target()
            .and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok());
        if let Some(form) = form {
            run(observation(&form, phrase_key.get_value()).map(Some));
        }
    };
    let field = move |name: &'static str,
                      input_type: &'static str,
                      read: fn(&FrequencyObservation) -> String| {
        let value = Memo::new(move |_| {
            frequency.with(|f| f.as_ref().map(|f| read(&f.observation)).unwrap_or_default())
        });
        view! {
            <label class="flex flex-col gap-1">
                <span>{tw(name)}</span>
                <DefaultInput name input_type value />
            </label>
        }
    };
    let form = move || {
        view! {
            <form class="space-y-1 rounded border border-line bg-surface p-2" on:submit=submit>
                <p>{tw("source")}</p>
                {move || error.get().map(|error| view! {
                    <p class="text-status-problem">{error_message(&error)}</p>
                })}
                {field("count", "number", |o| o.count.to_string())}
                {field("region", "text", |o| o.region.clone())}
                {field("period_start", "date", |o| o.period_start.to_string())}
                {field("period_end", "date", |o| o.period_end.to_string())}
                {field("query_type", "text", |o| o.query_type.clone())}
                {field("received_on", "date", |o| o.received_on.to_string())}
                <div class="flex gap-2">
                    <button type="submit" disabled=move || saving.get() class="rounded border border-line px-2 py-1">
                        {tw("save")}
                    </button>
                    {move || confirmed.get().then(|| view! {
                        <button type="button" disabled=move || saving.get() class="rounded border border-line px-2 py-1"
                            on:click=move |_| run(Ok(None))>
                            {tw("clear")}
                        </button>
                    })}
                </div>
            </form>
        }
    };
    view! {
        <div class="space-y-1 text-xs">
            <button type="button" class="text-brand underline-offset-2 hover:underline"
                on:click=move |_| editing.update(|editing| *editing = !*editing)>
                {move || tw(if editing.get() { "close" } else { "edit" })}
            </button>
            {move || editing.get().then(form)}
        </div>
    }
}
