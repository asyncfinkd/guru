//! «Сверка страницы»: the published page against the confirmed Gate 1 version.
//! Port of `published-content.tsx`.

use guru_contracts::{ContentObservation, FieldResult, GateSlug, Uuid, Verdict};
use guru_ui::{Alert, Button, ButtonVariant};
use leptos::prelude::*;

use super::guide::local_time;
use super::save::Save;
use super::service::latest;
use crate::features::navigator::open_target::{NavTarget, TargetPage, use_open_target};
use crate::features::starting_point::company::{LazyDetails, error_message};
use crate::i18n::{exists, t};
use crate::queries::{PublishedContentKey, use_api_queries};

fn tc(key: &str) -> String {
    t(&format!("traffic.content.{key}"))
}

fn verdict_text(verdict: Verdict) -> String {
    match verdict {
        Verdict::Match => t("implementation.directAdLinks.comparison.status.matches"),
        Verdict::Different => t("implementation.directAdLinks.comparison.status.differs"),
        Verdict::Unverifiable => t("traffic.domain.results.unknown"),
        Verdict::NotConfirmed => tc("not_confirmed"),
        Verdict::NotChecked => t("traffic.domain.notChecked"),
        Verdict::Stale => t("traffic.productYandex.recheck"),
    }
}

/// The catalog page of the company, or the page of a product.
#[component]
pub fn PublishedContent(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let id = if product.is_some() {
        "g2-product-content-comparison"
    } else {
        "g2-company-content-comparison"
    };
    let summary = ViewFn::from(|| {
        view! { <summary class="cursor-pointer font-medium">{tc("title")}</summary> }
    });
    view! {
        <LazyDetails id storage_key=id anchor=id class_name="rounded-lg border border-line p-3 text-sm"
            body_class="" summary>
            <Comparison project product />
        </LazyDetails>
    }
}

#[component]
fn Comparison(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.published_content.observe(move || {
        Some(PublishedContentKey {
            project: cache.project_key(Some(project))?,
            product_id: product,
        })
    });
    let check = Save::new(project);
    let open = use_open_target(project);
    let failure = Memo::new(move |_| query.error().or_else(|| check.error.get()));
    let loaded = Memo::new(move |_| query.data().is_some());
    let loading = move || !loaded.get() && query.error().is_none();
    let content = move || {
        if !loaded.get() {
            return None;
        }
        let data = latest(move || query.data());
        let url = Memo::new(move |_| data.with(|data| data.url.clone()));
        let expected = Memo::new(move |_| {
            data.with(|data| {
                let filled = |f: &FieldResult| f.expected.as_ref().is_some_and(|e| !e.is_empty());
                data.fields.iter().any(filled)
            })
        });
        let observation = Memo::new(move |_| data.with(|data| data.latest.clone()));
        let keys = Memo::new(move |_| {
            data.with(|data| {
                let key = |f: &FieldResult| (f.section.clone(), f.key.clone());
                data.fields.iter().map(key).collect::<Vec<_>>()
            })
        });
        let start = move |_| {
            let page = product.map_or_else(|| "catalog".to_owned(), |id| id.to_string());
            check.send(
                async move |api| api.check_comparison(project, &page).await,
                move |queries, project, next| {
                    let key = PublishedContentKey {
                        project,
                        product_id: product,
                    };
                    queries.published_content.set_saved(key, next);
                },
                || {},
            );
        };
        let reference = move |_| {
            let (selector, parent) = if product.is_some() {
                ("#product-card-block > details", "#product-card-block")
            } else {
                ("#site-audit-catalog-hub > details", "#site-audit")
            };
            open.run(target(selector.to_owned(), parent.to_owned(), product));
        };
        let row = move |(section, key): (String, String)| {
            let field = latest(move || {
                data.with(|data| {
                    let mut fields = data.fields.iter();
                    fields
                        .find(|f| f.section == section && f.key == key)
                        .cloned()
                })
            });
            view! { <FieldRow field open product /> }
        };
        Some(view! {
            <p class="break-all">{move || Some(url.get()).filter(|url| !url.is_empty()).unwrap_or_else(|| "—".into())}</p>
            <div>
                <Button variant=ButtonVariant::Secondary
                    attr:disabled=move || url.with(String::is_empty) || !expected.get() || check.pending.get()
                    on:click=start>
                    {move || t(if check.pending.get() { "traffic.domain.checking" } else { "traffic.domain.check" })}
                </Button>
            </div>
            {move || observation.with(|latest| latest.as_ref().map(last_check))}
            {move || (!expected.get()).then(|| view! {
                <div class="flex flex-wrap items-center gap-2">
                    <p>{tc("not_confirmed")}</p>
                    <button type="button" class="text-accent underline" on:click=reference>
                        {tc("open_reference")}
                    </button>
                </div>
            })}
            <ul class="flex flex-col gap-2">
                <For each=move || keys.get() key=|key| key.clone() children=row />
            </ul>
        })
    };
    view! {
        <div class="mt-3 flex flex-col gap-3">
            {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || loading().then(|| view! { <p>{t("startingPoint.gate.loading")}</p> })}
            {content}
        </div>
    }
    .into_any()
}

/// A block of the Gate 1 page, inside `parent`.
fn target(selector: String, parent: String, product: Option<Uuid>) -> NavTarget {
    NavTarget {
        page: TargetPage::Gate(GateSlug::Analytics),
        selector,
        hash: None,
        parent: Some(parent),
        product,
    }
}

fn last_check(check: &ContentObservation) -> AnyView {
    let status = check
        .http_status
        .map_or_else(|| "—".to_owned(), |status| status.to_string());
    let canonical = check.canonical.join(", ");
    let canonical = if canonical.is_empty() {
        "—".to_owned()
    } else {
        canonical
    };
    let error = check.error.clone().filter(|error| !error.is_empty());
    view! {
        <div class="text-xs break-all text-ink-muted">
            <p>{local_time(&check.checked_at)}" · HTTP "{status}</p>
            <p>{check.final_url.clone()}</p>
            <p>"Canonical: "{canonical}</p>
            {error.map(|error| view! {
                <p class="text-status-problem">{verdict_text(Verdict::Unverifiable)}" ("{error}")"</p>
            })}
        </div>
    }
    .into_any()
}

fn field_label(key: &str, product: bool) -> String {
    if key == "button_primary" {
        return t("analytics.siteAudit.product.primaryButton");
    }
    if key == "button_secondary" {
        return t("analytics.siteAudit.product.secondaryButton");
    }
    if key.starts_with("condition:") {
        return t("analytics.siteAudit.product.sections.delivery");
    }
    let scope = if product { "product" } else { "hub" };
    [scope, "home"]
        .map(|scope| format!("analytics.siteAudit.{scope}.fields.{key}.label"))
        .into_iter()
        .find(|label| exists(label))
        .map_or_else(|| key.to_owned(), |label| t(&label))
}

#[component]
fn FieldRow(
    field: Memo<FieldResult>,
    open: Callback<NavTarget>,
    product: Option<Uuid>,
) -> impl IntoView {
    let label = field.with_untracked(|field| field_label(&field.key, product.is_some()));
    let color = move || {
        field.with(|field| match field.verdict {
            Verdict::Different if field.critical => "text-status-problem",
            Verdict::Match => "text-status-ready",
            _ => "text-ink-muted",
        })
    };
    let value = |value: &Option<String>| value.clone().unwrap_or_else(|| "—".to_owned());
    let reveal = move |_| {
        let (selector, parent) = field.with_untracked(|field| {
            if product.is_none() {
                let selector = format!("#catalog-hub-field-{}", field.key);
                return (selector, "#site-audit-catalog-hub".to_owned());
            }
            let selector = if field.key.starts_with("condition:") {
                "#product-card-conditions".to_owned()
            } else {
                format!("#product-card-field-{}", field.key)
            };
            (selector, format!("#product-card-section-{}", field.section))
        });
        open.run(target(selector, parent, product));
    };
    view! {
        <li class="border-t border-line pt-2 break-words">
            <button type="button" class="text-accent underline" on:click=reveal>{label}</button>
            <p class=color>{move || field.with(|field| verdict_text(field.verdict))}</p>
            <p>"GURU: "{move || field.with(|field| value(&field.expected))}</p>
            <p>{t("startingPoint.passport.website")}": "{move || field.with(|field| value(&field.observed))}</p>
            {move || field.with(|field| field.confirmed_at.as_ref().map(|at| view! {
                <p class="text-xs text-ink-muted">{local_time(at)}</p>
            }))}
        </li>
    }
}
