//! Versioned saves of the business ledger and its unsaved-period guard.

use guru_contracts::{
    BusinessCloseInput, BusinessInput, BusinessPeriod, BusinessRevision, Product, Uuid,
};
use guru_ui::Alert;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, EventTarget, HtmlFormElement};

use super::business_forms::{
    BusinessSubmission, FIELD, Label, NewLeadForm, RecordForm, form, text,
};
use super::business_history::{RecordHistory, record_key, record_title};
use super::business_outcomes::business_text;
use super::customer_link::CustomerLinkEditor;
use crate::features::starting_point::company::error_message;
use crate::queries::{CompanyProductKey, FeatureKey, use_api_queries};

/// Both the ledger and the period-close form register their own drafts and
/// pending saves with the surrounding shared period selection.
#[derive(Clone, Copy)]
pub struct BusinessDraft {
    dirty_forms: StoredValue<Vec<Element>, LocalStorage>,
    saving: RwSignal<u32>,
}

impl Default for BusinessDraft {
    fn default() -> Self {
        Self {
            dirty_forms: StoredValue::new_local(Vec::new()),
            saving: RwSignal::new(0),
        }
    }
}

impl BusinessDraft {
    pub fn remember_form(self, target: Option<EventTarget>) {
        let form = target
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest("form").ok().flatten());
        if let Some(form) = form {
            self.dirty_forms.update_value(|forms| {
                if !forms.contains(&form) {
                    forms.push(form);
                }
            });
        }
    }

    pub fn begin_save(self) {
        self.saving.update(|saving| *saving += 1);
    }

    pub fn finish_save(self) {
        self.saving
            .try_update(|saving| *saving = saving.saturating_sub(1));
    }

    fn clear_form(self, form: &HtmlFormElement) {
        let form: &Element = form.as_ref();
        self.dirty_forms
            .try_update_value(|forms| forms.retain(|dirty| dirty != form));
    }

    /// Confirm only drafts whose form still exists. Stale detached forms are
    /// discarded automatically after changing the selected record.
    pub fn confirm_change(self) -> bool {
        if self.saving.get_untracked() != 0 {
            let _ = window().alert_with_message(&business_text("savePending"));
            return false;
        }
        let dirty = self
            .dirty_forms
            .with_value(|forms| forms.iter().any(|form| form.is_connected()));
        if dirty
            && !window()
                .confirm_with_message(&business_text("discardPeriodChanges"))
                .unwrap_or_default()
        {
            return false;
        }
        self.dirty_forms.set_value(Vec::new());
        true
    }
}

#[component]
pub fn BusinessLedgerEditor(
    project: Uuid,
    product: Option<Uuid>,
    period: Memo<Option<BusinessPeriod>>,
    products: Memo<Vec<Product>>,
    draft: BusinessDraft,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => StoredValue::new_local(queries),
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let selected = RwSignal::new(String::new());
    let error = RwSignal::new(None);
    let saved = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let current = Memo::new(move |_| {
        let selected = selected.get();
        period.with(|period| {
            period.as_ref().and_then(|period| {
                period
                    .records
                    .iter()
                    .find(|row| record_key(row) == selected)
                    .cloned()
            })
        })
    });
    let save = Callback::new(move |submission: BusinessSubmission| {
        if pending.get_untracked() {
            return;
        }
        let queries = queries.get_value();
        let Some(key) = queries.cache.project_key(Some(project)) else {
            return;
        };
        let Some(period) = period.get_untracked() else {
            return;
        };
        let (version, target) = current
            .get_untracked()
            .map_or((0, period.context.target), |record| {
                (record.version, record.target)
            });
        pending.set(true);
        saved.set(false);
        error.set(None);
        draft.begin_save();
        leptos::task::spawn_local(async move {
            let BusinessSubmission { lead, form } = submission;
            let result = queries
                .api()
                .save_business(project, version, product, &BusinessInput { lead, target })
                .await;
            if queries.cache.is_current(key.session.epoch) {
                match &result {
                    Ok(record) => {
                        draft.clear_form(&form);
                        selected.try_set(record_key(record));
                        queries.business_saved(key);
                    }
                    Err(_) => queries.business_refused(key),
                }
                // Wait for the invalidated cohort before permitting another write
                // with its version or changing the selection.
                queries
                    .business
                    .fetch(FeatureKey {
                        scope: CompanyProductKey {
                            project: key,
                            product_id: product,
                        },
                        params: true,
                    })
                    .await;
                if queries.cache.is_current(key.session.epoch) {
                    match result {
                        Ok(_) => {
                            saved.try_set(true);
                        }
                        Err(failure) => {
                            error.try_set(Some(failure));
                        }
                    }
                }
            }
            draft.finish_save();
            pending.try_set(false);
        });
    });
    let records = Memo::new(move |_| {
        period.with(|data| {
            data.as_ref()
                .map(|period| period.records.clone())
                .unwrap_or_default()
        })
    });
    let accepts_new = Memo::new(move |_| {
        period.with(|data| data.as_ref().is_some_and(|period| period.accepts_new))
    });
    let change_record = move |event| {
        selected.set(event_target_value(&event));
        error.set(None);
        saved.set(false);
    };
    let pending = Signal::from(pending);
    view! {
        <details class="border-t border-line pt-3" on:input=move |event| draft.remember_form(event.target()) on:change=move |event| draft.remember_form(event.target())>
            <summary class="cursor-pointer font-medium">{business_text("manual")}</summary>
            <div class="mt-3 flex flex-col gap-3">
                <p class="text-xs text-ink-muted">{business_text("instructions")}</p>
                <Label name="record">
                    <select class=FIELD prop:value=move || current.with(|current| current.as_ref().map(record_key).unwrap_or_default()) on:change=change_record>
                        <option value="">{move || business_text(if accepts_new.get() { "newLead" } else { "selectLead" })}</option>
                        <For each=move || records.get() key=|record| (record_key(record), record.version) children=|record: BusinessRevision| {
                            view! { <option value=record_key(&record)>{record_title(&record)}</option> }
                        } />
                    </select>
                </Label>
                {move || if let Some(record) = current.get() {
                    let currency = period.with(|period| period.as_ref().map(|period| period.context.currency.clone()).unwrap_or_default());
                    let products = products.get();
                    view! {
                        <RecordHistory lead=record.lead.clone() currency products=products.clone() />
                        <CustomerLinkEditor project product lead=record.lead.clone() pending save />
                        <RecordForm lead=record.lead products pending save />
                    }.into_any()
                } else {
                    period.get().filter(|period| period.accepts_new).map(|period| view! { <NewLeadForm period pending save /> }).into_any()
                }}
                {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <Show when=move || saved.get()><p role="status" class="text-xs">{business_text("saved")}</p></Show>
            </div>
        </details>
    }.into_any()
}

#[component]
pub fn ProfitConfirmation(
    project: Uuid,
    product: Option<Uuid>,
    period: BusinessPeriod,
    draft: BusinessDraft,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => StoredValue::new_local(queries),
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None);
    let previous = period.period_costs;
    let default_costs = previous.clone().unwrap_or_default();
    let submit = move |event| {
        let Some((form, node)) = form(event) else {
            return;
        };
        if pending.get_untracked() {
            return;
        }
        let queries = queries.get_value();
        let Some(key) = queries.cache.project_key(Some(project)) else {
            return;
        };
        let input = BusinessCloseInput {
            basis: period.profit_basis.clone().unwrap_or_default(),
            target: period.context.target.clone(),
            period_costs: text(&form, "period_costs"),
            previous_period_costs: previous.clone(),
        };
        pending.set(true);
        error.set(None);
        draft.begin_save();
        leptos::task::spawn_local(async move {
            let result = queries.api().close_business(project, product, &input).await;
            draft.finish_save();
            pending.try_set(false);
            if !queries.cache.is_current(key.session.epoch) {
                return;
            }
            match result {
                Ok(()) => {
                    draft.clear_form(&node);
                    queries.business_closed(key);
                }
                Err(failure) => {
                    queries.business_refused(key);
                    error.try_set(Some(failure));
                }
            }
        });
    };
    view! {
        <details class="border-t border-line pt-3" on:input=move |event| draft.remember_form(event.target()) on:change=move |event| draft.remember_form(event.target())>
            <summary class="cursor-pointer font-medium">{business_text("confirmProfit")}</summary>
            <form class="mt-3 flex flex-col gap-3" on:submit=submit>
                <Label name="period_costs"><input class=FIELD name="period_costs" aria-label=business_text("period_costs")
                    type="number" min="0" step="0.01" required value=default_costs /></Label>
                <label class="flex items-start gap-2 text-xs"><input class="mt-0.5" type="checkbox" required />{business_text("complete")}</label>
                <button class="rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 self-start" type="submit" disabled=move || pending.get()>{business_text("save")}</button>
                {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            </form>
        </details>
    }.into_any()
}
