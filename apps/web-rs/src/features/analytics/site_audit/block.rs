use guru_contracts::{AuditCard, BlockStatus, SiteAudit, SiteAuditCard, Uuid};
use guru_ui::{Alert, Skeleton};
use leptos::context::Provider;
use leptos::prelude::*;

use super::home::HomeCard;
use super::parts::AuditPill;
use super::state::{Audit, Saver, ts, ts_args};
use crate::features::gates::WorkflowGroup;
use crate::features::starting_point::company::{LazyDetails, error_message};
use crate::i18n::t;
use crate::queries::use_api_queries;

/// Gate 1 «Компания», the group «Аудит сайта».
#[component]
pub fn CompanyAuditGroup(project: Uuid) -> impl IntoView {
    view! {
        <WorkflowGroup title=t("gates.workflow.audit") scope="company" label_id="gate1-workflow-company-audit">
            <AuditBlock project />
        </WorkflowGroup>
    }
}

#[component]
fn AuditBlock(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .site_audit
        .observe(move || cache.project_key(Some(project)));
    let progress = Memo::new(move |_| {
        query.data().map(|data| {
            let args = [data.ready, data.included, data.excluded].map(|count| count.to_string());
            let progress = ts_args("progress", &[("ready", &args[0]), ("included", &args[1])]);
            let excluded = ts_args("excluded", &[("excluded", &args[2])]);
            // Two texts: joined, the letters would stand elsewhere by a part of a pixel.
            (progress, (data.excluded > 0).then_some(excluded))
        })
    });
    let status = Memo::new(move |_| query.data().map(|data| data.status));
    let has_status = Memo::new(move |_| status.get().is_some());
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium">{t("analytics.blocks.site-audit")}</span>
                    {move || progress.get().map(|(progress, excluded)| view! { <small class="text-xs text-ink-muted">{progress}{excluded}</small> })}
                </span>
                {move || has_status.get().then(|| view! {
                    <AuditPill status=Signal::derive(move || status.get().unwrap_or(BlockStatus::NotStarted)) />
                })}
            </summary>
        }
    });
    view! {
        <LazyDetails id="site-audit" storage_key=format!("{project}:analytics:site-audit") anchor="site-audit"
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4" summary>
            <SiteAuditBlock project />
        </LazyDetails>
    }
    .into_any()
}

#[component]
fn SiteAuditBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let Some(key) = untrack(|| cache.project_key(Some(project))) else {
        return ().into_any();
    };
    let query = queries.site_audit.observe(move || Some(key));
    let error = RwSignal::new(None);
    let saver = StoredValue::new_local(Saver::new(queries, key, error));
    let failure = Memo::new(move |_| query.error().map(|error| error_message(&error)));
    let failed = Memo::new(move |_| failure.with(Option::is_some));
    let loaded = Memo::new(move |_| query.data().is_some());
    (move || {
        if failed.get() {
            return view! { <Alert>{move || failure.get()}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-40 w-full" /> }.into_any();
        }
        let data = Memo::new(move |previous: Option<&SiteAudit>| {
            query
                .data()
                .or_else(|| previous.cloned())
                .expect("mounted with data")
        });
        let audit = Audit::new(data, saver.get_value());
        view! {
            <Provider value=audit>
                <div class="flex flex-col gap-4 text-sm">
                    <p class="text-ink-muted">{ts("intro")}</p>
                    <button type="button" class="self-start text-xs text-ink-muted hover:underline" on:click=move |_| to_top()>
                        {ts("back")}
                    </button>
                    {move || error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    <Cards audit />
                </div>
            </Provider>
        }
        .into_any()
    })
    .into_any()
}

fn to_top() {
    let options = web_sys::ScrollToOptions::new();
    options.set_top(0.0);
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    window().scroll_to_with_scroll_to_options(&options);
}

/// The page cards in live order.
#[component]
fn Cards(audit: Audit) -> impl IntoView {
    let card = move |of: AuditCard| {
        audit.pick(move |data| data.cards.iter().find(|card| card.card == of).cloned())
    };
    let home = card(AuditCard::Home);
    let status = move |card: Memo<Option<SiteAuditCard>>| {
        Signal::derive(move || {
            card.with(|card| {
                card.as_ref()
                    .map_or(BlockStatus::NotStarted, |card| card.status)
            })
        })
    };
    let decision = move |card: Memo<Option<SiteAuditCard>>| {
        Signal::derive(move || card.with(|card| card.as_ref()?.decision))
    };
    let has_home = Memo::new(move |_| home.with(Option::is_some));
    // G01Bc hub, categories and blog; G01Bd pages, delivery, header and landing;
    // G01Be cookie and footer.
    move || {
        has_home
            .get()
            .then(|| view! { <HomeCard status=status(home) decision=decision(home) /> })
    }
}
