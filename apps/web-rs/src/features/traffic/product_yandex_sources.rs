//! The source lines and fields of a step of «Яндекс · Продукт/Услуга».

use guru_api_client::ApiError;
use guru_contracts::{
    GateSlug, ProductIndexed, ProductReviewResult, ProductWebmasterIndex,
    ProductWebmasterIndexState, ProductWebmasterRecrawlAction, ProductWebmasterRecrawlStatus,
    ProductYandexGoal, ProductYandexGroup, ProductYandexStatus, SiteCheckVerdict,
    WebmasterPageResult,
};
use guru_ui::Alert;
use leptos::prelude::*;
use leptos_router::components::A;

use super::direct_tracking::DirectTracking;
use super::ecommerce::EcommerceItems;
use super::guide::local_time;
use super::product_goal::{ProductGoal, name_or_dash};
use super::product_yandex::{DIRECT, Group, METRIKA, WEBMASTER, ty, tya};
use super::ui::gate_path;
use super::utm::UtmControl;
use super::webmaster::fact_text;
use super::webmaster_view::issue_fact;
use crate::forms::{blur::on_leave, serial_save::js_trim};
use crate::i18n::{exists, t};
use crate::queries::{CompanyProductKey, DirectTrackingKey, DirectTrackingParams, use_api_queries};

const INPUT: &str = "w-72 max-w-full rounded-lg border border-line bg-surface px-2 py-1 text-sm";
const COUNTER: &str = "#g2-company-yandex-metrika";
const GOAL: &str = "#g2-product-yandex-metrika-goal";
const LEAD: &str = "#g2-product-lead";

/// The label, then the value, as a link when it has one.
fn source(
    label: &str,
    of: impl Fn() -> (String, Option<String>) + Send + Sync + 'static,
) -> AnyView {
    let of = Memo::new(move |_| of());
    let value = move || {
        let (value, href) = of.get();
        let text = if value.is_empty() { ty("unset") } else { value };
        match href {
            Some(href) => {
                view! { <a href=href class="break-all underline underline-offset-2">{text}" ↗"</a> }
                    .into_any()
            }
            None => view! { <strong>{text}</strong> }.into_any(),
        }
    };
    view! {
        <p class="flex flex-wrap gap-x-2 text-xs"><span class="text-ink-muted">{ty(label)}</span>{value}</p>
    }
    .into_any()
}

fn counter(group: Group) -> AnyView {
    source("counter", move || {
        let id = group.data.with(|data| data.yandex.counter_id.clone());
        (id, Some(COUNTER.to_owned()))
    })
}

fn goal_text(goal: Option<&ProductYandexGoal>) -> String {
    goal.map_or_else(
        || ty("noGoal"),
        |goal| {
            let args = [("name", name_or_dash(&goal.name)), ("id", goal.id.as_str())];
            tya("goalOption", &args)
        },
    )
}

fn goal(group: Group, label: &str) -> AnyView {
    source(label, move || {
        let text = group.data.with(|data| goal_text(data.yandex.goal.as_ref()));
        (text, Some(GOAL.to_owned()))
    })
}

/// «URL продукта», else where to fill it in.
fn product_url(group: Group) -> AnyView {
    let url = group.url();
    let filled = Memo::new(move |_| !url.with(String::is_empty));
    (move || {
        if filled.get() {
            return source("url", move || (url.get(), Some(url.get())));
        }
        view! {
            <p class="flex flex-wrap gap-x-2 text-xs">
                <span class="text-ink-muted">{ty("url")}</span>
                <A href=gate_path(group.project, GateSlug::StartingPoint)
                    attr:class="underline underline-offset-2">{ty("openPlatform")}</A>
            </p>
        }
        .into_any()
    })
    .into_any()
}

#[component]
pub fn Sources(group: Group, service: String, step: String) -> impl IntoView {
    let needed = {
        let service = service.clone();
        group.pick(move |yandex| {
            let mut services = yandex.services.iter();
            services.any(|s| s.id == service && s.status != ProductYandexStatus::NotNeeded)
        })
    };
    let disabled = Signal::derive(move || group.fields_busy() || !needed.get());
    match (service.as_str(), step.as_str()) {
        (WEBMASTER, _) => view! { <WebmasterSources group disabled needed /> }.into_any(),
        (DIRECT, _) => view! { <DirectSources group disabled needed /> }.into_any(),
        (_, "counter") => {
            view! { <div class="flex flex-col gap-1">{product_url(group)}{counter(group)}</div> }
                .into_any()
        }
        (_, "goal") => {
            let saved = group.pick(|yandex| yandex.main_action.clone());
            view! {
                <div class="flex flex-col gap-1">
                    <label class="flex flex-col gap-1 text-xs">
                        <span class="text-ink-muted">{ty("mainAction")}</span>
                        {text_field(saved, disabled, move |text| group.send_action(text), true)}
                    </label>
                    <ProductGoal group class_name=INPUT />
                </div>
            }
            .into_any()
        }
        _ => view! { <ConversionSources group disabled /> }.into_any(),
    }
}

/// Saved on blur when changed. Until the answer it shows the saved value.
fn text_field(
    saved: Memo<String>,
    disabled: Signal<bool>,
    store: impl Fn(String) + Copy + 'static,
    main_action: bool,
) -> AnyView {
    let draft = RwSignal::new(None::<String>);
    let leave = move |next: String| {
        if js_trim(&next) != saved.get_untracked() {
            store(next);
        }
        draft.set(None);
    };
    view! {
        <input id=main_action.then_some("g2-product-yandex-main-action") class=INPUT
            placeholder=main_action.then(|| ty("mainActionPlaceholder"))
            prop:value=move || draft.get().unwrap_or_else(|| saved.get()) disabled=disabled
            on:input=move |event| draft.set(Some(event_target_value(&event)))
            on:blur=move |event| on_leave(&event, leave) />
    }
    .into_any()
}

#[component]
fn DirectSources(group: Group, disabled: Signal<bool>, needed: Memo<bool>) -> impl IntoView {
    let check = group.pick(|yandex| yandex.direct_utm_check.clone());
    let url = group.url();
    let account = move || {
        let status = group.data.with(|data| data.yandex.direct_account.clone());
        let known = ["ready", "problem", "in_progress", "recheck", "not_needed"];
        let key = if known.contains(&status.as_str()) {
            &status
        } else {
            "not_started"
        };
        (
            ty(&format!("status.{key}")),
            Some("#g2-company-yandex-direct".to_owned()),
        )
    };
    let cache = use_api_queries().ok().map(|queries| queries.cache);
    // An answer belongs to these values and to this visit of the page.
    let key = Memo::new(move |_| {
        let project = cache?.project_key(Some(group.project))?;
        let context = group.data.with(|data| {
            let (yandex, goal) = (&data.yandex, data.yandex.goal.as_ref());
            let context = (
                &data.url,
                &yandex.counter_id,
                goal.map(|goal| (&goal.id, &goal.counter)),
                &yandex.direct_account,
            );
            serde_json::to_string(&context).unwrap_or_default()
        });
        Some((project, context))
    });
    let key = Memo::new(move |_| {
        let (project, context) = key.get()?;
        Some(DirectTrackingKey {
            scope: CompanyProductKey {
                project,
                product_id: Some(group.product),
            },
            params: DirectTrackingParams {
                company_page: None,
                context: format!("{}:{context}", next_visit()),
            },
        })
    });
    view! {
        <div class="flex flex-col gap-1">
            {product_url(group)}
            {move || needed.get().then(|| view! {
                <UtmControl url check pending=group.utm.pending disabled=Signal::derive(move || group.busy())
                    on_check=Callback::new(move |()| group.check_utm()) />
            })}
            {source("directAccount", account)}
            {counter(group)}
            {goal(group, "productGoal")}
            {move || needed.get().then(|| view! { <DirectTracking project=group.project key disabled /> })}
        </div>
    }
}

/// Revisiting a source starts a fresh read.
fn next_visit() -> u32 {
    use std::cell::Cell;
    thread_local!(static VISIT: Cell<u32> = const { Cell::new(0) });
    VISIT.with(|visit| {
        visit.set(visit.get() + 1);
        visit.get()
    })
}

/// What proves that the goal is reached.
fn conversion_proof(yandex: &ProductYandexGroup) -> (String, Option<String>) {
    let service = yandex.services.iter().find(|s| s.id == METRIKA);
    let step = service.and_then(|s| s.steps.iter().find(|step| step.id == "conversion"));
    let review = step
        .filter(|step| step.status == ProductYandexStatus::Ready)
        .and_then(|step| step.review.as_ref())
        .filter(|review| review.current && review.result == ProductReviewResult::Passed);
    if let Some(review) = review {
        let lead = review.from_lead_test == Some(true);
        let key = if lead {
            "conversionLeadProof"
        } else {
            "conversionManualProof"
        };
        let text = tya(key, &[("date", &local_time(&review.checked_at))]);
        return (text, lead.then(|| LEAD.to_owned()));
    }
    let problem = step.is_some_and(|step| step.status == ProductYandexStatus::Problem);
    let key = if problem {
        "conversionFailed"
    } else {
        "conversionUnverified"
    };
    (ty(key), None)
}

fn lead_proof(yandex: &ProductYandexGroup) -> String {
    let reached = yandex.lead_metrika.as_ref().is_some_and(|m| m.goal_reached);
    ty(match (yandex.lead_passed, reached) {
        (false, _) => "leadNone",
        (true, true) => "leadGoalProved",
        (true, false) => "leadGoalUnverified",
    })
}

#[component]
fn ConversionSources(group: Group, disabled: Signal<bool>) -> impl IntoView {
    let url = group.url();
    view! {
        <div class="flex flex-col gap-1">
            {source("conversionProduct", move || (group.name.get(), None))}
            {source("url", move || (url.get(), Some(url.get()).filter(|url| !url.is_empty())))}
            {counter(group)}
            {goal(group, "chosenGoal")}
            {source("conversionEvidence", move || group.data.with(|data| conversion_proof(&data.yandex)))}
            {source("leadTest", move || {
                (group.data.with(|data| lead_proof(&data.yandex)), Some(LEAD.to_owned()))
            })}
            <EcommerceItems project=group.project product=group.product disabled />
        </div>
    }
}

fn webmaster_issue(page: &WebmasterPageResult, code: &str) -> String {
    let own = format!("traffic.productYandex.technical.issues.{code}");
    if exists(&own) {
        t(&own)
    } else if exists(&format!("traffic.webmaster.issue.{code}")) {
        fact_text(&issue_fact(page, code))
    } else {
        ty("technical.unknown")
    }
}

fn webmaster_issues(page: &WebmasterPageResult, skip: usize) -> Option<AnyView> {
    (page.issues.len() > skip).then(|| {
        let rows = page
            .issues
            .iter()
            .skip(skip)
            .map(|code| view! { <li>{webmaster_issue(page, code)}</li> });
        view! { <ul class="list-disc pl-4 text-xs">{rows.collect_view()}</ul> }.into_any()
    })
}

#[component]
pub(super) fn WebmasterDetails(group: Group) -> impl IntoView {
    let technical = group.pick(|yandex| yandex.webmaster_technical.clone());
    move || technical.with(|page| webmaster_issues(page.as_ref()?, 1))
}

fn can_check_technical(verdict: Option<SiteCheckVerdict>) -> bool {
    matches!(verdict, None | Some(SiteCheckVerdict::Unknown))
}

#[component]
fn WebmasterSources(group: Group, disabled: Signal<bool>, needed: Memo<bool>) -> impl IntoView {
    use SiteCheckVerdict::Passed;

    let technical = group.pick(|yandex| yandex.webmaster_technical.clone());
    let verdict = Memo::new(move |_| technical.with(|page| page.as_ref().map(|page| page.result)));
    let url = group.url();
    let result = move || {
        technical.with(|page| {
            if let Some(page) = page
                && let Some(code) = page.issues.first()
            {
                return webmaster_issue(page, code);
            }
            ty(&format!(
                "technical.{}",
                verdict
                    .get()
                    .map_or("not_checked", |result| result.as_str())
            ))
        })
    };
    let checkable = Memo::new(move |_| {
        can_check_technical(verdict.get()) && !url.with(String::is_empty) && needed.get()
    });
    let pending = group.webmaster.pending;
    let index = group.pick(|yandex| yandex.webmaster_index.clone());
    let indexed = move || {
        if let Some(evidence) = index.with(|index| index.as_ref().map(index_status)) {
            return evidence;
        }
        index_field(group, disabled)
    };
    let recrawl_action =
        Signal::derive(move || verdict.get() == Some(Passed) && !url.with(String::is_empty));
    let note = group.pick(|yandex| yandex.checked_note.clone());
    view! {
        <div class="flex flex-col gap-1">
            {product_url(group)}
            {indexed}
            <p class="text-xs" role="status"><span class="text-ink-muted">{ty("technical.label")}</span>" "{result}</p>
            {move || checkable.get().then(|| view! {
                <button type="button" class="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50"
                    disabled=move || group.busy() || disabled.get()
                    on:click=move |_| group.check_webmaster()>
                    {move || ty(match (pending.get(), verdict.get()) {
                        (true, _) => "technical.checking",
                        (false, Some(_)) => "technical.retry",
                        (false, None) => "technical.check",
                    })}
                </button>
            })}
            {move || needed.get().then(|| view! { <Recrawl group show_action=recrawl_action /> })}
            <label class="flex flex-col gap-1 text-xs">
                <span class="text-ink-muted">{ty("checkedNote")}</span>
                {text_field(note, disabled, move |text| group.send_note(text), false)}
            </label>
        </div>
    }
}

/// «Страница в индексе» chosen by hand while Webmaster has no answer of its own.
fn index_field(group: Group, disabled: Signal<bool>) -> AnyView {
    let chosen = group.pick(|yandex| yandex.indexed.map_or("", ProductIndexed::as_str));
    let option = move |value: &'static str, label: &str| {
        view! { <option value=value prop:selected=move || chosen.get() == value>{ty(label)}</option> }
    };
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{ty("indexed")}</span>
            <select class=INPUT disabled=disabled on:change=move |event| {
                let next = event_target_value(&event);
                // Controlled: the choice changes with the server's answer.
                event_target::<web_sys::HtmlSelectElement>(&event).set_value(chosen.get_untracked());
                group.send_indexed(match next.as_str() {
                    "yes" => Some(ProductIndexed::Yes),
                    "no" => Some(ProductIndexed::No),
                    _ => None,
                });
            }>
                {option("", "notChecked")}
                {option("yes", "yes")}
                {option("no", "no")}
            </select>
        </label>
    }
    .into_any()
}

/// What Webmaster knows about the page in the search.
fn index_status(index: &ProductWebmasterIndex) -> AnyView {
    let evidence = index.evidence.as_ref();
    let verdict = evidence.map_or("notChecked", |evidence| evidence.indexed.as_str());
    let checked = evidence.map(|evidence| {
        let source = ty(&format!(
            "indexEvidence.source.{}",
            evidence.source.as_str()
        ));
        let date = local_time(&evidence.checked_at);
        let text = tya(
            "indexEvidence.checked",
            &[("source", &source), ("date", &date)],
        );
        view! { <span class="text-ink-muted">{text}</span> }
    });
    let reason = evidence
        .and_then(|evidence| evidence.exclusion_reason.as_deref())
        .filter(|code| !code.is_empty())
        .map(|code| {
            let key = format!("indexEvidence.reason.{code}");
            let text = if exists(&format!("traffic.productYandex.{key}")) {
                ty(&key)
            } else {
                tya("indexEvidence.reasonUnknown", &[("code", code)])
            };
            view! { <span>{text}</span> }
        });
    let state = match index.state {
        ProductWebmasterIndexState::Checking => Some("indexEvidence.checking"),
        ProductWebmasterIndexState::Unconfirmed => Some("indexEvidence.unconfirmed"),
        ProductWebmasterIndexState::NotChecked | ProductWebmasterIndexState::Confirmed => None,
    };
    view! {
        <div class="flex flex-col gap-1 text-xs">
            <p class="flex flex-wrap gap-x-2">
                <span class="text-ink-muted">{ty("indexed")}</span>
                <strong>{ty(verdict)}</strong>
                {checked}
            </p>
            {reason}
            {state.map(|key| view! { <span>{ty(key)}</span> })}
        </div>
    }
    .into_any()
}

/// The text of a refused request and the page problem that blocks it.
fn recrawl_error(error: &ApiError) -> AnyView {
    let body = error.body().map(|body| &body.error);
    let validation = body.is_some_and(|body| body.code == "validation_failed");
    let code = body.map(|body| {
        if validation {
            &body.message
        } else {
            &body.code
        }
    });
    let key = |code: &str| format!("traffic.productYandex.recrawl.error.{code}");
    let text = match (code.map(|code| key(code)).filter(|key| exists(key)), body) {
        (Some(key), _) => t(&key),
        (None, Some(body)) if validation || body.code == "busy" => body.message.clone(),
        _ => t(&key("fallback")),
    };
    let blocked = body
        .filter(|body| body.code == "recrawl_page_blocked")
        .and_then(|body| body.details.as_ref()?.get("page"))
        .and_then(|page| serde_json::from_value::<WebmasterPageResult>(page.clone()).ok());
    view! { <Alert>{text}{blocked.as_ref().and_then(|page| webmaster_issues(page, 0))}</Alert> }
        .into_any()
}

#[component]
fn Recrawl(group: Group, show_action: Signal<bool>) -> impl IntoView {
    let url = group.url();
    let status = group.pick(|yandex| yandex.webmaster_recrawl.as_ref().map(|task| task.status));
    let queued = move || status.get() == Some(ProductWebmasterRecrawlStatus::Queued);
    let pending = group.recrawl.pending;
    let label = move || {
        ty(match (pending.get(), queued()) {
            (true, _) => "recrawl.pending",
            (false, true) => "recrawl.refresh",
            (false, false) => "recrawl.send",
        })
    };
    let act = move |_| {
        group.send_recrawl(if untrack(queued) {
            ProductWebmasterRecrawlAction::Refresh
        } else {
            ProductWebmasterRecrawlAction::Send
        });
    };
    // An error of another product URL is not shown.
    let error = move || {
        let own = group
            .recrawl_url
            .get()
            .is_some_and(|sent| sent == url.get());
        group.recrawl.error.get().filter(|_| own)
    };
    move || {
        let status = status.get();
        let show_action = show_action.get();
        let failure = error();
        (status.is_some() || show_action || failure.is_some()).then(|| view! {
            <div class="flex flex-col gap-1 py-1">
                {status.map(|status| view! {
                    <p role="status" class="text-xs">{ty(&format!("recrawl.status.{}", status.as_str()))}</p>
                })}
                {show_action.then(|| view! {
                    <button type="button"
                        class="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50"
                        disabled=move || group.busy() on:click=act>{label}</button>
                })}
                {failure.map(|error| recrawl_error(&error))}
            </div>
        })
    }
}
