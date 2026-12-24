//! One editable phrase of Gate 0 and of «Кандидаты из карточки». Port of
//! `use-keyword-draft.ts` and `KeywordStatus`.

use guru_api_client::ApiError;
use guru_contracts::{Keyword, KeywordRequest, Uuid};
use leptos::{ev::FocusEvent, prelude::*};

use super::company::ta;
use super::goals::invalidate;
use crate::forms::blur::on_leave;
use crate::forms::serial_save::{Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::ApiQueries;

#[derive(Clone, Copy)]
pub struct KeywordDraft {
    pub value: RwSignal<String>,
    pub save: Callback<FocusEvent>,
    error: RwSignal<Option<ApiError>>,
}

/// Saves on blur against the newest version and restores the server value on a
/// conflict.
pub fn use_keyword_draft(
    project: Uuid,
    keyword: Memo<Option<Keyword>>,
    queries: StoredValue<ApiQueries, LocalStorage>,
) -> KeywordDraft {
    let initial = keyword.get_untracked();
    let value = RwSignal::new(
        initial
            .as_ref()
            .map(|k| k.value.clone())
            .unwrap_or_default(),
    );
    let saved = RwSignal::new(value.get_untracked());
    let latest = RwSignal::new(initial);
    let error = RwSignal::new(None::<ApiError>);
    let serial = Serial::new();
    Effect::new(move |_| {
        if let Some(keyword) = keyword.get() {
            let newer =
                latest.with_untracked(|l| l.as_ref().is_none_or(|l| keyword.version > l.version));
            if newer {
                latest.set(Some(keyword));
            }
        }
    });
    let store = move |next: String| {
        if saved.with_untracked(|saved| *saved == next) {
            return;
        }
        let queries = queries.get_value();
        let (saved, latest) = (ArcRwSignal::from(saved), ArcRwSignal::from(latest));
        serial.run(async move {
            error.try_set(None);
            let Some(current) = latest.get_untracked() else {
                return;
            };
            let body = KeywordRequest {
                value: next.clone(),
            };
            match queries
                .api()
                .update_keyword(project, current.id, current.version, &body)
                .await
            {
                Ok(keyword) => {
                    latest.set(Some(keyword));
                    saved.set(next);
                }
                Err(failure) => {
                    if let Some(current) = conflict_current::<Keyword>(&failure) {
                        saved.set(current.value.clone());
                        value.try_set(current.value.clone());
                        latest.set(Some(current));
                    }
                    error.try_set(Some(failure));
                }
            }
            invalidate(&queries, project);
        });
    };
    KeywordDraft {
        value,
        save: Callback::new(move |event| on_leave(&event, store)),
        error,
    }
}

/// The refused value and the conflict of the last save.
#[component]
pub fn KeywordErrors(draft: KeywordDraft) -> impl IntoView {
    let error = draft.error;
    let refused = move || error.with(|e| field_error(e.as_ref(), "value"));
    let conflict = move || error.with(|e| e.as_ref().is_some_and(is_conflict));
    view! {
        {move || refused().filter(|e| !e.is_empty()).map(|e| view! { <small class="text-xs text-status-problem">{e}</small> })}
        {move || conflict().then(|| view! {
            <small class="text-xs text-status-problem">{t("startingPoint.keywords.conflict")}</small>
        })}
    }
}

/// «черновик», «подтверждено» or, in the list of `product`, «За другим продуктом».
#[component]
pub fn KeywordStatus(
    keyword: Memo<Option<Keyword>>,
    product: Option<Uuid>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    // The other product this phrase is pinned to.
    let elsewhere = Memo::new(move |_| {
        let product = product?;
        keyword.with(|k| {
            let k = k.as_ref()?;
            let owner = k.owner_product_id.filter(|owner| *owner != product)?;
            let name = k.overlaps.iter().find(|o| o.product_id == owner);
            Some(name.map_or_else(|| owner.to_string(), |o| o.product_name.clone()))
        })
    });
    let draft = Memo::new(move |_| is_draft(keyword));
    let tpk = |key: &str| format!("startingPoint.product.keywords.{key}");
    move || {
        match elsewhere.get() {
        Some(name) => view! {
            <span class=format!("{class} text-ink-muted") title=ta(&tpk("ownedElsewhereTitle"), &[("name", &name)])>
                {t(&tpk("ownedElsewhere"))}
            </span>
        }
        .into_any(),
        None => view! {
            <span class=move || format!("{class} {}", if draft.get() { "text-status-work" } else { "text-status-ready" })>
                {move || t(if draft.get() { "startingPoint.keywords.draft" } else { "startingPoint.keywords.confirmedStatus" })}
            </span>
        }
        .into_any(),
    }
    }
}

/// Not confirmed yet (tracks the phrase).
pub fn is_draft(keyword: Memo<Option<Keyword>>) -> bool {
    keyword.with(|k| k.as_ref().is_none_or(|k| k.status != "confirmed"))
}
