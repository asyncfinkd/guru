//! «Проверка рекламной страницы · Компания»: the URL with UTM marks, the counter
//! and the goal on it, and its Direct campaigns. Port of `company-page-traffic.tsx`.

use guru_contracts::{
    CompanyPageEvidence, CompanyPageEvidenceSource, CompanyPageTrafficCheck,
    CompanyPageTrafficInput, CompanyPageTrafficInputCheck, CompanyRsyaPage, GateSlug,
    ServiceStatus, Uuid,
};
use guru_ui::{Alert, Skeleton};
use leptos::prelude::*;
use leptos_router::hooks::use_location;

use super::direct_tracking::{DirectTracking, TrackingEvidence};
use super::guide::local_time;
use super::save::Save;
use super::service::latest;
use super::ui::{Pill, gate_path};
use super::utm::{UtmControl, utm_evidence};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::{
    CompanyProductKey, DirectTrackingKey, DirectTrackingParams, ProjectKey, use_api_queries,
};

pub const ANCHOR: &str = "g2-company-page-traffic";

fn tc(key: &str) -> String {
    t(&format!("traffic.companyPageTraffic.{key}"))
}

fn tca(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.companyPageTraffic.{key}"), args)
}

/// The page that `#g2-company-page-traffic/<key>` names.
fn page_from_hash(hash: &str) -> String {
    let hash = hash.strip_prefix('#').unwrap_or(hash);
    let key = hash
        .strip_prefix(ANCHOR)
        .and_then(|rest| rest.strip_prefix('/'));
    key.and_then(|key| js_sys::decode_uri_component(key).ok())
        .map(String::from)
        .unwrap_or_default()
}

#[component]
pub fn CompanyPageTraffic(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.project_key(Some(project));
    let query = queries.company_page_traffic.observe(key);
    let queries = StoredValue::new_local(queries);
    let hash = use_location().hash;
    // A choice holds until the address names another page.
    let picked = RwSignal::new(None::<(String, String)>);
    let selected = Memo::new(move |_| {
        let pages = query.data()?;
        let hash = hash.get();
        let wanted = match picked.get() {
            Some((at, page)) if at == hash => page,
            _ => page_from_hash(&hash),
        };
        let found = pages.iter().find(|item| item.page.key == wanted);
        found.or_else(|| pages.first()).cloned()
    });
    let pages = Memo::new(move |_| {
        let pages = query.data().unwrap_or_default();
        let option = |item: CompanyPageTrafficCheck| (item.page.key, item.page.name);
        pages.into_iter().map(option).collect::<Vec<_>>()
    });
    let pending = Memo::new(move |_| query.is_pending());
    let failure = Memo::new(move |_| query.failure());
    let any = Memo::new(move |_| selected.with(Option::is_some));
    let save = Save::new(project);
    let checking = RwSignal::new(false);
    let content = move || {
        if pending.get() {
            return view! { <Skeleton class_name="h-14" /> }.into_any();
        }
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !any.get() {
            return view! { <p class="text-xs text-ink-muted">{tc("empty")}</p> }.into_any();
        }
        let page = latest(move || selected.get());
        let send = Callback::new(move |check: CompanyPageTrafficInputCheck| {
            checking.set(matches!(check, CompanyPageTrafficInputCheck::Url));
            let body = page.with_untracked(|item| CompanyPageTrafficInput {
                check,
                page_key: item.page.key.clone(),
                page_url: item.page.url.clone(),
            });
            save.send(
                async move |api| {
                    let answer = api.check_company_page_traffic(project, &body).await;
                    if answer.is_err() {
                        queries.try_with_value(|queries| {
                            let key = queries.cache.project_key(Some(project))?;
                            Some(queries.company_page_traffic.invalidate_exact(&key))
                        });
                    }
                    answer
                },
                |queries, key, pages| queries.company_page_traffic.set_saved(key, pages),
                || {},
            );
        });
        let url = Memo::new(move |_| page.with(|item| item.page.url.clone()));
        let current = Memo::new(move |_| page.with(|item| item.page.key.clone()));
        let check = Memo::new(move |_| page.with(|item| item.url_check.clone()));
        let tracking = Memo::new(move |_| {
            let project = key()?;
            Some(page.with(|item| tracking_key(project, item)))
        });
        let option = move |(value, name): (String, String)| {
            let own = value.clone();
            view! {
                <option value=value prop:selected=move || current.with(|key| *key == own)>{name}</option>
            }
        };
        view! {
            <div class="flex flex-col gap-3 text-xs">
                <label class="flex flex-col gap-1 font-medium">
                    {tc("page")}
                    <select class="rounded-lg border border-line bg-surface px-2 py-1" disabled=save.pending
                        on:change=move |event| {
                            picked.set(Some((hash.get_untracked(), event_target_value(&event))));
                        }>
                        {move || pages.get().into_iter().map(option).collect_view()}
                    </select>
                </label>
                <a href=move || url.get() class="wrap-anywhere underline" target="_blank" rel="noreferrer">
                    {move || url.get()}
                </a>
                {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <UtmControl company=true url check pending=Signal::derive(move || save.pending.get() && checking.get())
                    disabled=save.pending
                    on_check=Callback::new(move |()| send.run(CompanyPageTrafficInputCheck::Url)) />
                <Measurement page send busy=save.pending />
                <DirectTracking project key=tracking disabled=save.pending />
            </div>
        }
        .into_any()
    };
    view! { {content} }.into_any()
}

/// Where Gate 2 checks this page.
pub fn page_href(project: Uuid, key: &str) -> String {
    let key = String::from(js_sys::encode_uri_component(key));
    let gate = gate_path(project, GateSlug::TrafficReadiness);
    format!("{gate}#{ANCHOR}/{key}")
}

/// What Gate 2 knows of the page that Gate 3 launches; it is only read here.
#[component]
pub fn LaunchPageTraffic(project: Uuid, page: Memo<CompanyRsyaPage>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .company_page_traffic
        .observe(move || cache.project_key(Some(project)));
    let pending = Memo::new(move |_| query.is_pending());
    let failure = Memo::new(move |_| query.failure());
    let found = Memo::new(move |_| {
        let mut pages = query.data()?.into_iter();
        page.with(|page| pages.find(|of| of.page.key == page.key && of.page.url == page.url))
    });
    let any = Memo::new(move |_| found.with(Option::is_some));
    let known = move || {
        any.get().then(|| {
            let page = latest(move || found.get());
            let check = Memo::new(move |_| page.with(|item| item.url_check.clone()));
            let check = move || match check.get() {
                Some(check) => utm_evidence(check, true),
                None => view! { <p>{tc("urlMissing")}</p> }.into_any(),
            };
            let tracking = Memo::new(move |_| {
                let project = cache.project_key(Some(project))?;
                Some(page.with(|item| tracking_key(project, item)))
            });
            view! {
                {check}
                <Measurement page busy=RwSignal::new(false) />
                <TrackingEvidence project key=tracking />
            }
        })
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            <a class="self-start font-medium text-accent underline"
                href=move || page.with(|page| page_href(project, &page.key))>{tc("open")}</a>
            {move || pending.get().then(|| view! { <Skeleton class_name="h-10" /> })}
            {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {known}
        </div>
    }
    .into_any()
}

/// An answer of Direct belongs to this page with this counter and goal.
fn tracking_key(project: ProjectKey, item: &CompanyPageTrafficCheck) -> DirectTrackingKey {
    let goal = item.goal.as_ref().map(|goal| goal.id.as_str());
    let context = (&item.page.url, &item.counter_id, goal);
    DirectTrackingKey {
        scope: CompanyProductKey {
            project,
            product_id: None,
        },
        params: DirectTrackingParams {
            company_page: Some(item.page.key.clone()),
            context: serde_json::to_string(&context).unwrap_or_default(),
        },
    }
}

/// The counter and the goal on the page, each confirmed by hand or by a
/// control view; without `send` they are only shown.
#[component]
fn Measurement(
    page: Memo<CompanyPageTrafficCheck>,
    #[prop(optional)] send: Option<Callback<CompanyPageTrafficInputCheck>>,
    busy: RwSignal<bool>,
) -> impl IntoView {
    let counter = Memo::new(move |_| {
        page.with(|page| page.counter_id.clone())
            .filter(|id| !id.is_empty())
    });
    let goal = Memo::new(move |_| page.with(|page| page.goal.clone()));
    let seen = Memo::new(move |_| page.with(|page| page.counter_evidence.clone()));
    let reached = Memo::new(move |_| page.with(|page| page.action_evidence.clone()));
    let counter_label = Signal::derive(move || {
        counter
            .get()
            .map_or_else(|| tc("counterMissing"), |id| tca("counter", &[("id", &id)]))
    });
    let goal_label = Signal::derive(move || {
        goal.get().map_or_else(
            || tc("goalMissing"),
            |goal| tca("action", &[("name", &goal.name), ("id", &goal.id)]),
        )
    });
    let counter_check = Signal::derive(move || {
        let counter_id = counter.get().filter(|_| {
            seen.with(|seen| {
                !matches!(seen, Some(seen) if seen.source == CompanyPageEvidenceSource::ControlView)
            })
        })?;
        Some(CompanyPageTrafficInputCheck::Counter {
            confirmed: seen.with(Option::is_none),
            counter_id,
        })
    });
    let goal_check = Signal::derive(move || {
        Some(CompanyPageTrafficInputCheck::Action {
            confirmed: reached.with(Option::is_none),
            counter_id: counter.get()?,
            goal_id: goal.get()?.id,
        })
    });
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line p-2">
            <Evidence label=counter_label evidence=seen check=counter_check send busy hint="counterHint" />
            <Evidence label=goal_label evidence=reached check=goal_check send busy hint="actionHint" />
        </div>
    }
}

/// `check` is what the button sends, if the confirmation is the user's.
#[component]
fn Evidence(
    label: Signal<String>,
    evidence: Memo<Option<CompanyPageEvidence>>,
    check: Signal<Option<CompanyPageTrafficInputCheck>>,
    send: Option<Callback<CompanyPageTrafficInputCheck>>,
    busy: RwSignal<bool>,
    hint: &'static str,
) -> impl IntoView {
    let known = Memo::new(move |_| evidence.with(Option::is_some));
    let status = Signal::derive(move || {
        if known.get() {
            ServiceStatus::Ready
        } else {
            ServiceStatus::NotStarted
        }
    });
    let text = move || {
        evidence.get().map_or_else(
            || tc(hint),
            |evidence| {
                let source = format!("source.{}", evidence.source.as_str());
                tca(&source, &[("date", &local_time(&evidence.checked_at))])
            },
        )
    };
    let manual = Memo::new(move |_| send.is_some() && check.with(Option::is_some));
    view! {
        <div class="flex flex-col gap-1">
            <div class="flex flex-wrap items-center gap-2 font-medium">{label}" "<Pill status /></div>
            <p class="text-ink-muted">{text}</p>
            {move || manual.get().then(|| view! {
                <button type="button" disabled=busy
                    class="self-start rounded-lg border border-line px-2 py-1 disabled:opacity-50"
                    on:click=move |_| if let (Some(send), Some(check)) = (send, check.get_untracked()) {
                        send.run(check);
                    }>{move || tc(if known.get() { "clear" } else { "confirm" })}</button>
            })}
        </div>
    }
}
