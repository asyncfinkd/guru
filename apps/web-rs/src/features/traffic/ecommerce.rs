//! «ID товара в Ecommerce»: the item IDs of Metrika's Ecommerce events that
//! belong to the product. Port of `EcommerceItemConfirmation` in
//! `ecommerce-evidence.tsx`; its report belongs to Gates 4 and 5.

use chrono::{Days, NaiveDate, Utc};
use guru_api_client::ApiError;
use guru_contracts::{
    EcommerceItemCandidate, EcommerceItemInput, EcommerceItemSelection, EcommerceItemVerification,
    EcommerceItemVerifyInput, EcommerceItemView, Uuid,
};
use guru_ui::Alert;
use leptos::prelude::*;

use super::save::Save;
use super::service::latest;
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::serial_save::js_trim;
use crate::i18n::t;
use crate::queries::{ProductKey, use_api_queries};

const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1 text-sm";

fn te(key: &str) -> String {
    t(&format!("traffic.ecommerceEvidence.{key}"))
}

fn tea(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.ecommerceEvidence.{key}"), args)
}

fn source_period(host: &str, start: NaiveDate, end: NaiveDate) -> String {
    let (start, end) = (start.to_string(), end.to_string());
    tea(
        "sourcePeriod",
        &[("host", host), ("start", &start), ("end", &end)],
    )
}

fn alert(error: &ApiError) -> AnyView {
    view! { <p role="alert">{error_message(error)}</p> }.into_any()
}

#[derive(Clone, PartialEq)]
enum Shown {
    Pending,
    Failed(ApiError),
    NoCounter,
    Form,
}

/// What the form keeps, also while its query is read anew.
#[derive(Clone, Copy)]
struct Form {
    project: Uuid,
    product: Uuid,
    disabled: Signal<bool>,
    counter: Memo<String>,
    draft: RwSignal<String>,
    start: RwSignal<String>,
    end: RwSignal<String>,
    selected: RwSignal<Vec<String>>,
    found: RwSignal<Option<EcommerceItemVerification>>,
    verify: Save,
    confirm: Save,
}

impl Form {
    fn busy(self) -> bool {
        self.disabled.get() || self.verify.pending.get() || self.confirm.pending.get()
    }
    /// The found IDs belong to the typed ones and their period.
    fn reset(self) {
        self.found.set(None);
        self.verify.error.set(None);
        self.selected.set(Vec::new());
    }
    fn ids(self) -> Vec<String> {
        self.draft.with(|draft| {
            let ids = draft.split('\n').map(js_trim).filter(|id| !id.is_empty());
            ids.map(str::to_owned).collect()
        })
    }
    fn send_verify(self) {
        let period = (self.start.get_untracked(), self.end.get_untracked());
        // The browser has checked the required dates.
        let (Ok(start), Ok(end)) = (period.0.parse(), period.1.parse()) else {
            return;
        };
        let body = EcommerceItemVerifyInput {
            counter_id: self.counter.get_untracked(),
            selection: EcommerceItemSelection {
                end,
                item_ids: untrack(|| self.ids()),
                start,
            },
        };
        let (project, product) = (self.project, self.product);
        self.found.set(None);
        self.verify.send(
            async move |api| api.verify_items(project, product, &body).await,
            move |_, _, found| {
                self.found.try_set(Some(found));
            },
            move || self.selected.set(Vec::new()),
        );
    }
    fn send_confirm(self, body: EcommerceItemInput) {
        let (project, product_id) = (self.project, self.product);
        self.confirm.send(
            async move |api| api.confirm_item(project, product_id, &body).await,
            move |queries, project, next| {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.ecommerce_item.set_saved(key, next);
            },
            move || self.reset(),
        );
    }
    fn change(
        self,
        confirm: Option<EcommerceItemSelection>,
        host: Option<String>,
        remove: Option<String>,
    ) {
        self.send_confirm(EcommerceItemInput {
            confirm_items: confirm,
            counter_id: self.counter.get_untracked(),
            expected_host: host,
            item_id: None,
            remove_item_id: remove,
        });
    }
}

#[component]
pub fn EcommerceItems(project: Uuid, product: Uuid, disabled: Signal<bool>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.ecommerce_item.observe(move || {
        Some(ProductKey {
            project: cache.project_key(Some(project))?,
            product_id: product,
        })
    });
    let data = Memo::new(move |_| query.data());
    let bound = Memo::new(move |_| {
        data.with(|data| data.as_ref().and_then(|data| data.counter_id.clone()))
            .filter(|counter| !counter.is_empty())
    });
    let items = Memo::new(move |_| {
        data.with(|data| data.as_ref().map(|data| data.items.clone()))
            .unwrap_or_default()
    });
    let shown = Memo::new(move |_| {
        if query.is_pending() {
            return Shown::Pending;
        }
        match (query.failure(), bound.with(Option::is_some)) {
            (Some(error), _) => Shown::Failed(error),
            (None, false) => Shown::NoCounter,
            (None, true) => Shown::Form,
        }
    });
    let today = Utc::now().date_naive();
    let quarter = today.checked_sub_days(Days::new(90)).unwrap_or(today);
    let form = Form {
        project,
        product,
        disabled,
        counter: Memo::new(move |previous: Option<&String>| {
            bound
                .get()
                .or_else(|| previous.cloned())
                .unwrap_or_default()
        }),
        draft: RwSignal::new(String::new()),
        start: RwSignal::new(quarter.to_string()),
        end: RwSignal::new(today.to_string()),
        selected: RwSignal::new(Vec::new()),
        found: RwSignal::new(None),
        verify: Save::new(project),
        confirm: Save::new(project),
    };
    (move || match shown.get() {
        Shown::Pending => ().into_any(),
        Shown::Failed(error) => alert(&error),
        Shown::NoCounter => {
            view! { <p class="text-ink-muted">{te("counterRequired")}</p> }.into_any()
        }
        Shown::Form => view! { <Confirmation form items /> }.into_any(),
    })
    .into_any()
}

#[component]
fn Confirmation(form: Form, items: Memo<Vec<EcommerceItemView>>) -> impl IntoView {
    let count = Memo::new(move |_| form.ids().len());
    let verified = Memo::new(move |_| {
        form.found
            .get()
            .filter(|found| form.counter.with(|counter| found.counter_id == *counter))
    });
    let has_candidates = Memo::new(move |_| verified.with(Option::is_some));
    // The field shows what the user types; only its limits follow the other one.
    let date = move |label: &str,
                     own: RwSignal<String>,
                     max: Option<RwSignal<String>>,
                     min: Option<RwSignal<String>>| {
        view! {
            <label class="flex flex-col gap-1">
                {te(label)}
                <input class=FIELD type="date" required=true value=own.get_untracked()
                    max=move || max.map(|max| max.get()) min=move || min.map(|min| min.get())
                    disabled=move || form.busy()
                    on:input=move |event| {
                        form.reset();
                        own.set(event_target_value(&event));
                    } />
            </label>
        }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line p-2 text-xs">
            <p class="font-medium">{move || tea("itemLabel", &[("counter", &form.counter.get())])}</p>
            <p class="text-ink-muted">{te("itemHelp")}</p>
            <SavedItems form items />
            <form class="flex flex-col gap-2" on:submit=move |event| {
                event.prevent_default();
                form.send_verify();
            }>
                <label class="flex flex-col gap-1">
                    {te("ids")}
                    <textarea class=FIELD rows="4" required=true prop:value=form.draft
                        disabled=move || form.busy()
                        on:input=move |event| {
                            form.reset();
                            form.draft.set(event_target_value(&event));
                        }></textarea>
                </label>
                <div class="flex flex-wrap gap-2">
                    {date("sourceStart", form.start, Some(form.end), None)}
                    {date("sourceEnd", form.end, None, Some(form.start))}
                </div>
                <button type="submit" class="self-start underline"
                    disabled=move || form.busy() || !(1..=100).contains(&count.get())>{te("verify")}</button>
            </form>
            {move || has_candidates.get().then(|| {
                let found = latest(move || verified.get());
                view! { <Candidates form found /> }
            })}
            {move || form.verify.error.get().map(|error| alert(&error))}
            {move || form.confirm.error.get().map(|error| alert(&error))}
        </div>
    }
}

#[component]
fn SavedItems(form: Form, items: Memo<Vec<EcommerceItemView>>) -> impl IntoView {
    let row = move |id: String| {
        let own = id.clone();
        let item = latest(move || {
            items.with(|items| items.iter().find(|item| item.item_id == own).cloned())
        });
        let remove = {
            let id = id.clone();
            move |_| form.change(None, None, Some(id.clone()))
        };
        view! {
            <li class="rounded-md border border-line p-2">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <strong class="break-all">{id}</strong>
                    <button type="button" class="underline" disabled=move || form.busy() on:click=remove>
                        {te("clear")}
                    </button>
                </div>
                {move || item.with(item_evidence)}
            </li>
        }
    };
    let ids = move || {
        items.with(|items| {
            items
                .iter()
                .map(|item| item.item_id.clone())
                .collect::<Vec<_>>()
        })
    };
    view! {
        <ul class="space-y-2"><For each=ids key=|id| id.clone() children=row /></ul>
    }
}

/// Where and when Metrika saw the ID, and whether it is still confirmed.
fn item_evidence(item: &EcommerceItemView) -> AnyView {
    let source = match (item.source_start, item.source_end) {
        (Some(start), Some(end)) => {
            let names = item.observed_names.join(", ");
            let names = if names.is_empty() {
                "—".to_owned()
            } else {
                names
            };
            let period = source_period(item.source_host.as_deref().unwrap_or_default(), start, end);
            view! {
                <p>{te("observedNames")}" "{names}</p>
                <p class="text-ink-muted">{period}</p>
            }
            .into_any()
        }
        _ => view! { <p class="text-ink-muted">{te("legacySource")}</p> }.into_any(),
    };
    let state = if item.current {
        // React shows the timestamp as the API sends it.
        let time = serde_json::to_value(item.confirmed_at).unwrap_or_default();
        tea(
            "confirmedAt",
            &[("date", time.as_str().unwrap_or_default())],
        )
    } else {
        te("recheckSource")
    };
    view! { {source}<p class="text-ink-muted">{state}</p> }.into_any()
}

#[component]
fn Candidates(form: Form, found: Memo<EcommerceItemVerification>) -> impl IntoView {
    let selected = form.selected;
    let observed = move || {
        found.with(|found| {
            let rows = found.candidates.iter().filter(|row| row.observed);
            rows.map(|row| row.item_id.clone()).collect::<Vec<_>>()
        })
    };
    let nothing = Memo::new(move |_| observed().is_empty());
    let row = move |candidate: EcommerceItemCandidate| {
        let EcommerceItemCandidate {
            item_id,
            names,
            observed,
        } = candidate;
        let names = names.join(", ");
        let note = match (observed, names.is_empty()) {
            (false, _) => te("notObserved"),
            (true, true) => te("observed"),
            (true, false) => names,
        };
        let id = item_id.clone();
        let checked = Memo::new(move |_| selected.with(|selected| selected.contains(&id)));
        let id = item_id.clone();
        view! {
            <label class="flex items-start gap-2">
                <input type="checkbox" prop:checked=checked disabled=move || form.busy() || !observed
                    on:change=move |event| {
                        let add = event_target_checked(&event);
                        selected.update(|selected| {
                            if add {
                                selected.push(id.clone());
                            } else {
                                selected.retain(|other| *other != id);
                            }
                        });
                    } />
                <span class="break-all">
                    <strong>{item_id}</strong>
                    <span class="block text-ink-muted">{note}</span>
                </span>
            </label>
        }
    };
    let confirm = move |_| {
        let (host, start, end) =
            found.with_untracked(|found| (found.host.clone(), found.start, found.end));
        let item_ids = selected.get_untracked();
        let chosen = EcommerceItemSelection {
            end,
            item_ids,
            start,
        };
        form.change(Some(chosen), Some(host), None);
    };
    view! {
        <div class="flex flex-col gap-2 rounded-md border border-line p-2">
            <p>{move || found.with(|found| source_period(&found.host, found.start, found.end))}</p>
            <p class="text-ink-muted">{te("verifyHelp")}</p>
            <For each=move || found.with(|found| found.candidates.clone())
                key=|row| (row.item_id.clone(), row.names.clone(), row.observed) children=row />
            <div class="flex flex-wrap gap-2">
                <button type="button" class="underline" disabled=move || form.busy() || nothing.get()
                    on:click=move |_| selected.set(untrack(observed))>{te("selectObserved")}</button>
                <button type="button" class="underline"
                    disabled=move || form.busy() || selected.with(Vec::is_empty) on:click=confirm>{te("confirm")}</button>
            </div>
        </div>
    }
}
