//! Gate 2 · Продукт/Услуга of the chosen product: «Посадочная товара»,
//! «Сквозная проверка заявки» and «События VK Рекламы». Port of
//! `product-services.tsx`.

use std::time::Duration;

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    Extra, GateSlug, ProductEventInput, ProductLeadMetrikaProof, ProductLink, ProductOutcomeInput,
    ProductRouteInput, ProductService, ProductStep, ProductStepInput, ProductTechnical,
    ProductTrafficReadiness, ProductWebmasterIndexState, ProductYandexStatus, Route, ServiceStatus,
    Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::guide::local_time;
use super::product_outcome::OutcomeBlock;
use super::product_yandex::ProductYandex;
use super::published_content::PublishedContent;
use super::save::Save;
use super::service::latest;
use super::ui::{Pill, ReadinessGroupSummary, gate_path};
use super::view::{product_hint, product_number};
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::{blur::on_leave, serial_save::js_trim};
use crate::i18n::t;
use crate::queries::{ProductKey, use_api_queries};
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

pub(super) const LEAD: &str = "product-lead";
const LANDING: &str = "product-landing";
const VK: &str = "product-vk";
const LANDING_GROUP: [&str; 2] = [LANDING, LEAD];
const MUTED: &str = "text-xs text-ink-muted";

pub(super) fn tp(key: &str) -> String {
    t(&format!("traffic.product.{key}"))
}

pub(super) fn tpa(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.product.{key}"), args)
}

/// `value`, else the text of `key`.
pub(super) fn or_text(value: &str, key: &str) -> String {
    if value.is_empty() {
        tp(key)
    } else {
        value.to_owned()
    }
}

pub(super) fn open_anchor(anchor: StepAnchor) {
    reveal(anchor, Duration::from_secs(5));
}

#[component]
pub fn ProductServices(
    project: Uuid,
    product: Uuid,
    #[prop(into)] name: Signal<String>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.product_traffic.observe(move || {
        Some(ProductKey {
            project: cache.project_key(Some(project))?,
            product_id: product,
        })
    });
    if let Some(project) = cache.project_key(Some(project)) {
        let key = ProductKey {
            project,
            product_id: product,
        };
        let every = Duration::from_millis(2500);
        queries.product_traffic.poll(query, key, every, |data| {
            let index = data.yandex.webmaster_index.as_ref();
            index.is_some_and(|index| index.state == ProductWebmasterIndexState::Checking)
        });
    }
    let pending = Memo::new(move |_| query.is_pending());
    let failure = Memo::new(move |_| query.failure());
    let content = move || {
        if pending.get() {
            return view! { <Skeleton class_name="h-32" /> }.into_any();
        }
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        let data = latest(move || query.data());
        view! { <Services project product name data /> }.into_any()
    };
    view! { {content} }.into_any()
}

#[component]
fn Services(
    project: Uuid,
    product: Uuid,
    name: Signal<String>,
    data: Memo<ProductTrafficReadiness>,
) -> impl IntoView {
    let landing = Memo::new(move |_| {
        data.with(|data| {
            let services = data.services.iter();
            let landing = services.filter(|service| LANDING_GROUP.contains(&service.id.as_str()));
            landing
                .map(|service| (service.id.clone(), service.status))
                .collect::<Vec<_>>()
        })
    });
    let ids = Memo::new(move |_| {
        landing.with(|landing| landing.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>())
    });
    let statuses =
        Signal::derive(move || landing.with(|landing| landing.iter().map(|(_, s)| *s).collect()));
    let vk = Memo::new(move |_| {
        data.with(|data| {
            let mut services = data.services.iter();
            services.any(|s| s.id == VK && s.status != ServiceStatus::NotNeeded)
        })
    });
    let yandex = Memo::new(move |_| {
        data.with(|data| {
            let mut services = data.yandex.services.iter();
            services.any(|s| s.status != ProductYandexStatus::NotNeeded)
        })
    });
    let ready = move || {
        data.with(|data| {
            let args = [
                ("done", &*data.ready.to_string()),
                ("total", &*data.total.to_string()),
            ];
            tpa("readyOf", &args)
        })
    };
    let block = move |id: String| view! { <ServiceBlock project product name data id /> };
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex flex-wrap items-baseline gap-2 px-1">
                <span class="text-sm font-medium">{tp("readiness")}</span>
                <small class=MUTED>{ready}</small>
            </div>
            <Disclosure id="g2-group-product-site" scope_children=false open=true
                class_name="rounded-xl border border-line bg-surface">
                <ReadinessGroupSummary title=tp("landingGroup") services=statuses />
                <div class="flex flex-col gap-2 border-t border-line px-3 py-3">
                    <For each=move || ids.get() key=|id| id.clone() children=block />
                    <PublishedContent project product=Some(product) />
                </div>
            </Disclosure>
            {move || yandex.get().then(|| view! { <ProductYandex project product name data /> })}
            {move || vk.get().then(|| block(VK.to_owned()))}
        </div>
    }
}

/// What the parts of one service share. The four mutations keep their errors
/// apart, any of them blocks all.
#[derive(Clone, Copy)]
pub(super) struct Service {
    pub project: Uuid,
    pub product: Uuid,
    pub name: Signal<String>,
    pub data: Memo<ProductTrafficReadiness>,
    pub service: Memo<ProductService>,
    id: StoredValue<String>,
    mark: Save,
    route: Save,
    outcome: Save,
    event: Save,
}

impl Service {
    pub fn lead(self) -> bool {
        self.id.with_value(|id| id == LEAD)
    }
    fn saves(self) -> [Save; 4] {
        [self.mark, self.route, self.outcome, self.event]
    }
    pub fn disabled(self) -> bool {
        self.saves().iter().any(|save| save.pending.get())
            || self.service.with(|s| s.status == ServiceStatus::NotNeeded)
    }
    /// The answer replaces the services of the product.
    fn send(
        self,
        save: Save,
        request: impl AsyncFnOnce(ApiClient, &str) -> Result<ProductTrafficReadiness, ApiError>
        + 'static,
    ) {
        let (id, product_id) = (self.id.get_value(), self.product);
        save.send(
            async move |api| request(api, &id).await,
            move |queries, project, next| {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.product_traffic.set_saved(key, next);
            },
            || {},
        );
    }
    fn send_mark(self, step: String, done: bool) {
        let (project, product) = (self.project, self.product);
        self.send(self.mark, async move |api, id| {
            let body = ProductStepInput { done };
            api.set_product_step(project, product, id, &step, &body)
                .await
        });
    }
    fn send_route(self, route: Route) {
        let (project, product) = (self.project, self.product);
        self.send(self.route, async move |api, id| {
            let body = ProductRouteInput { route };
            api.set_product_route(project, product, id, &body).await
        });
    }
    fn send_event(self, event: String) {
        let (project, product) = (self.project, self.product);
        self.send(self.event, async move |api, id| {
            let body = ProductEventInput { event };
            api.set_product_event(project, product, id, &body).await
        });
    }
    pub fn send_outcome(self, body: ProductOutcomeInput) {
        let (project, product) = (self.project, self.product);
        self.send(self.outcome, async move |api, id| {
            api.set_product_outcome(project, product, id, &body).await
        });
    }
}

#[component]
fn ServiceBlock(
    project: Uuid,
    product: Uuid,
    name: Signal<String>,
    data: Memo<ProductTrafficReadiness>,
    id: String,
) -> impl IntoView {
    let anchor = format!("g2-{id}");
    let id = StoredValue::new(id);
    let service = latest(move || {
        data.with(|data| {
            let mut services = data.services.iter();
            services.find(|s| id.with_value(|id| s.id == *id)).cloned()
        })
    });
    let [mark, route, outcome, event] = [(); 4].map(|()| Save::new(project));
    let block = Service {
        project,
        product,
        name,
        data,
        service,
        id,
        mark,
        route,
        outcome,
        event,
    };
    let error = move || block.saves().iter().find_map(|save| save.error.get());
    let not_needed = Memo::new(move |_| service.with(|s| s.status == ServiceStatus::NotNeeded));
    let sections = Memo::new(move |_| {
        service.with(|s| {
            s.sections
                .iter()
                .map(|s| s.title.clone())
                .collect::<Vec<_>>()
        })
    });
    let has_outcome = Memo::new(move |_| service.with(|s| s.has_outcome));
    let hint = Memo::new(move |_| {
        service
            .with(|s| {
                product_hint(s).map(|(id, number, what)| (id.to_owned(), number, what.to_owned()))
            })
            .filter(|_| block.lead())
    });
    let class_name = Signal::derive(move || {
        let dim = if not_needed.get() { "opacity-70" } else { "" };
        format!("rounded-xl border border-line bg-surface {dim}")
    });
    view! {
        <Disclosure id=anchor class_name=move || class_name.get()>
            <Summary block not_needed />
            <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
                {move || error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <For each=move || sections.get() key=|title| title.clone() let:title>
                    <Section block title />
                </For>
                {move || has_outcome.get().then(|| view! { <OutcomeBlock block /> })}
                {move || hint.get().map(|(id, number, what)| view! {
                    <p class=MUTED>
                        {tpa("hint", &[("number", &number), ("what", &what)])}" "
                        <a href=format!("#product-step-{LEAD}-{id}") class="underline underline-offset-2">
                            {tpa("openStep", &[("number", &number)])}
                        </a>
                    </p>
                })}
                {block.lead().then(|| view! { <p class=MUTED>{tp("statusNote")}</p> })}
            </div>
        </Disclosure>
    }
}

#[component]
fn Summary(block: Service, not_needed: Memo<bool>) -> impl IntoView {
    let service = block.service;
    let url = Memo::new(move |_| block.data.with(|data| data.url.clone()));
    let title = move || service.with(|s| tpa("title", &[("title", &s.title)]));
    let steps = move || {
        service.with(|s| {
            let (done, total) = (s.done.to_string(), s.total.to_string());
            tpa("steps", &[("done", &done), ("total", &total)])
        })
    };
    let label = Signal::derive(move || not_needed.get().then(|| tp("notNeeded")));
    let route = move || {
        let url = url.get();
        if url.is_empty() {
            return view! { <small class=MUTED>{tp("noUrl")}</small> }.into_any();
        }
        view! {
            <a href=url target="_blank" rel="noopener noreferrer"
                class="text-xs font-medium text-ink underline-offset-2 hover:underline">{tp("openRoute")}</a>
        }
        .into_any()
    };
    view! {
        <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
            <span class="flex min-w-0 flex-1 flex-col gap-1">
                <span class="flex flex-wrap items-center gap-2">
                    <span class="text-sm font-medium">{title}</span>
                    <Pill status=Signal::derive(move || service.with(|s| s.status)) label />
                </span>
                <small class=MUTED>{steps}</small>
            </span>
            {route}
        </summary>
    }
}

#[component]
fn Section(block: Service, title: String) -> impl IntoView {
    let service = block.service;
    let heading = title.clone();
    let steps = Memo::new(move |_| {
        service.with(|s| {
            let section = s.sections.iter().find(|section| section.title == title);
            let steps = section.map(|section| section.steps.iter());
            steps
                .into_iter()
                .flatten()
                .map(|step| step.id.clone())
                .collect::<Vec<_>>()
        })
    });
    view! {
        <section class="flex flex-col gap-2">
            <h4 class="text-sm font-semibold">{heading}</h4>
            <ol class="flex flex-col gap-2">
                <For each=move || steps.get() key=|id| id.clone() let:id><Step block id /></For>
            </ol>
        </section>
    }
}

/// The block that proves a landing step which has no own mark.
fn evidence_source(block: Service, step: Memo<ProductStep>) -> Option<&'static str> {
    let own = block.id.with_value(|id| id == LANDING)
        && block.service.with(|s| s.route == Route::Website)
        && !step.with(|s| s.can_mark);
    if !own {
        return None;
    }
    let webmaster = || {
        block.data.with(|data| {
            let mut services = data.yandex.services.iter();
            services.any(|s| {
                s.id == "product-yandex-webmaster" && s.status != ProductYandexStatus::NotNeeded
            })
        })
    };
    step.with(|step| match step.id.as_str() {
        "action" => Some("g2-product-lead"),
        "meta" if webmaster() => Some("g2-product-yandex-webmaster"),
        _ => None,
    })
}

#[component]
fn Step(block: Service, id: String) -> impl IntoView {
    let anchor = block
        .id
        .with_value(|service| format!("product-step-{service}-{id}"));
    let guide = format!("instructions:{id}");
    let service = block.service;
    let id = StoredValue::new(id);
    let step = latest(move || {
        service.with(|s| {
            let mut steps = s.sections.iter().flat_map(|section| &section.steps);
            steps
                .find(|step| id.with_value(|id| step.id == *id))
                .cloned()
        })
    });
    let number = Memo::new(move |_| service.with(|s| id.with_value(|id| product_number(s, id))));
    let technical = Memo::new(move |_| step.with(|s| s.technical.clone()));
    let what = Memo::new(move |_| step.with(|s| s.what.clone()));
    let title = Memo::new(move |_| step.with(|s| s.title.clone()));
    let marked = Memo::new(move |_| step.with(|s| s.marked));
    let source = Memo::new(move |_| evidence_source(block, step));
    let stale = Memo::new(move |_| step.with(|s| s.stale));
    let invalid = Memo::new(move |_| step.with(|s| s.marked && !s.ready));
    let label = move || {
        let key = if technical.with(Option::is_some) {
            "manualLabel"
        } else {
            "stepLabel"
        };
        tpa(
            key,
            &[("n", &number.get().to_string()), ("what", &what.get())],
        )
    };
    let mark = move || {
        source.get().is_none().then(|| view! {
            <input type="checkbox" class="mt-1" prop:checked=move || marked.get()
                disabled=move || block.disabled() || !step.with(|s| s.can_mark) aria-label=label
                on:change=move |event| {
                    let done = event_target_checked(&event);
                    // Controlled: the mark changes with the server's answer.
                    event_target::<web_sys::HtmlInputElement>(&event).set_checked(marked.get_untracked());
                    block.send_mark(id.get_value(), done);
                } />
        })
    };
    let heading = move || {
        let title = title.get();
        if !title.is_empty() {
            return view! {
                <p class="text-sm font-medium">{title}</p>
                <p class="text-sm text-ink-muted">{what}</p>
            }
            .into_any();
        }
        let caption = technical
            .with(Option::is_none)
            .then(|| view! { <p class="text-xs font-medium text-ink-muted">{tp("what")}</p> });
        view! { {caption}<p class="text-sm font-medium">{what}</p> }.into_any()
    };
    view! {
        <li id=anchor class="rounded-lg border border-line px-4 py-3">
            <div class="flex items-start gap-3">
                {mark}
                <span class="w-8 shrink-0 text-xs font-semibold text-ink-muted">
                    {move || format!("{:02}", number.get())}
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    {heading}
                    {move || source.get().map(|source| view! { <LandingEvidence step source /> })}
                    {move || stale.get().then(|| view! { <p class="text-xs text-status-work">{tp("stale")}</p> })}
                    {move || invalid.get().then(|| view! { <p class="text-xs text-status-work">{tp("invalid")}</p> })}
                    <StepInputs block step />
                    <Disclosure preference=guide class_name="text-sm">
                        <summary class="cursor-pointer text-xs font-medium text-ink-muted">{t("traffic.how")}</summary>
                        <div class="mt-2 flex flex-col gap-2">
                            {move || step.with(|step| match &step.technical {
                                Some(technical) => technical_guide(step, technical),
                                None => plain_guide(step),
                            })}
                        </div>
                    </Disclosure>
                </div>
            </div>
        </li>
    }
}

fn part(title: &str, text: &str) -> AnyView {
    view! {
        <div>
            <p class="text-xs font-medium text-ink-muted">{tp(title)}</p>
            <p class="text-sm">{text.to_owned()}</p>
        </div>
    }
    .into_any()
}

pub(super) fn external(href: &str, label: String) -> AnyView {
    view! {
        <a href=href.to_owned() target="_blank" rel="noopener noreferrer"
            class="text-xs underline underline-offset-2">{label}" ↗"</a>
    }
    .into_any()
}

fn technical_guide(step: &ProductStep, technical: &ProductTechnical) -> AnyView {
    let link = |link: &ProductLink| external(&link.href, link.label.clone());
    view! {
        {part("guide.what", &technical.purpose)}
        {part("guide.whereCheck", &technical.where_text)}
        {technical.action.as_ref().map(link)}
        {part("guide.check", &step.how)}
        <p class="text-sm">{technical.reconciliation.clone()}</p>
        {link(&technical.reference)}
    }
    .into_any()
}

fn plain_guide(step: &ProductStep) -> AnyView {
    view! {
        {part("guide.where", &step.where_)}
        {part("guide.how", &step.how)}
        {(!step.source_url.is_empty()).then(|| external(&step.source_url, tp("help")))}
    }
    .into_any()
}

#[component]
fn LandingEvidence(step: Memo<ProductStep>, source: &'static str) -> impl IntoView {
    let ready = Memo::new(move |_| step.with(|s| s.ready));
    let text = move |key: &str| step.with(|s| tp(&format!("landingEvidence.{}.{key}", s.id)));
    let status = Signal::derive(move || {
        if ready.get() {
            ServiceStatus::Ready
        } else {
            ServiceStatus::Recheck
        }
    });
    view! {
        <div class="flex flex-wrap items-center gap-2 text-xs text-ink-muted">
            <Pill status />
            <span>{move || text(if ready.get() { "ready" } else { "missing" })}</span>
            <button type="button" class="font-medium underline underline-offset-2"
                on:click=move |_| open_anchor(StepAnchor::new(source))>{text("open")}</button>
        </div>
    }
}

/// The value or context that a step carries.
#[component]
fn StepInputs(block: Service, step: Memo<ProductStep>) -> impl IntoView {
    let data = block.data;
    let technical = Memo::new(move |_| step.with(|s| s.technical.is_some()));
    let extra = Memo::new(move |_| step.with(|s| s.extra));
    let url = Memo::new(move |_| data.with(|data| data.url.clone()));
    let notes = move || {
        technical.get().then(|| view! {
            <p class=MUTED>{tp("notChecked")}</p>
            <p class=MUTED>{tp("techData")}</p>
            {move || url.with(String::is_empty).then(|| view! { <p class=MUTED>{tp("noPages")}</p> })}
        })
    };
    let input = move || match extra.get() {
        Extra::None => ().into_any(),
        Extra::Route => route_select(block),
        Extra::Url => url_context(block.project, url),
        Extra::Pixel => {
            let pixel = move || data.with(|data| or_text(&data.pixel_id, "pixelNone"));
            let open = |_| open_anchor(StepAnchor::nested("g2-company-vk-ads", "g2-group-vk"));
            view! {
                <p class=MUTED>
                    {tp("pixelContext")}" "
                    <button type="button" class="text-ink underline underline-offset-2" on:click=open>
                        {pixel}" ↗"
                    </button>
                </p>
            }
            .into_any()
        }
        Extra::Event => event_input(block),
        Extra::Crm => {
            let crm = move || data.with(|data| or_text(&data.crm, "crmNone"));
            view! { <p class=MUTED>{tp("crmContext")}" "<strong class="text-ink">{crm}</strong></p> }
                .into_any()
        }
    };
    view! { {notes}{input} }
}

fn route_select(block: Service) -> AnyView {
    let chosen = Memo::new(move |_| block.service.with(|s| s.route));
    let routes = [Route::Website, Route::Messenger, Route::LeadForm];
    let option = |route: Route| {
        let label = tp(&format!("routes.{}", route.as_str()));
        view! { <option value=route.as_str() prop:selected=move || chosen.get() == route>{label}</option> }
    };
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{tp("route")}</span>
            <select class="w-56 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                disabled=move || block.disabled()
                on:change=move |event| {
                    let next = event_target_value(&event);
                    event_target::<web_sys::HtmlSelectElement>(&event)
                        .set_value(chosen.get_untracked().as_str());
                    if let Some(route) = routes.into_iter().find(|route| route.as_str() == next) {
                        block.send_route(route);
                    }
                }>{routes.map(option).collect_view()}</select>
        </label>
    }
    .into_any()
}

fn url_context(project: Uuid, url: Memo<String>) -> AnyView {
    let link = move || {
        let url = url.get();
        if url.is_empty() {
            return view! {
                <strong class="text-ink">{tp("noUrl")}</strong>" "
                <A href=gate_path(project, GateSlug::StartingPoint)
                    attr:class="text-xs underline underline-offset-2">{tp("openPlatform")}</A>
            }
            .into_any();
        }
        view! {
            <a href=url.clone() target="_blank" rel="noopener noreferrer" class="text-ink underline">{url.clone()}</a>
        }
        .into_any()
    };
    view! { <p class=MUTED>{tp("urlContext")}" "{link}</p> }.into_any()
}

/// «Событие VK», saved on blur.
fn event_input(block: Service) -> AnyView {
    let saved = Memo::new(move |_| block.data.with(|data| data.vk_event.clone()));
    let draft = RwSignal::new(None::<String>);
    let leave = move |next: String| {
        if js_trim(&next) != saved.get_untracked() {
            block.send_event(next);
        }
        draft.set(None);
    };
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{tp("event")}</span>
            <input type="text" class="w-72 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                prop:value=move || draft.get().unwrap_or_else(|| saved.get())
                disabled=move || block.disabled()
                on:input=move |event| draft.set(Some(event_target_value(&event)))
                on:blur=move |event| on_leave(&event, leave) />
        </label>
    }
    .into_any()
}

/// The proof of the saved lead test, if it is asked for.
pub(super) fn proof(block: Service) -> Memo<Option<ProductLeadMetrikaProof>> {
    Memo::new(move |_| {
        let proof = block.data.with(|data| data.yandex.lead_metrika.clone());
        proof.filter(|_| block.lead())
    })
}

/// When the result was saved, as `toLocaleString`.
pub(super) fn saved_at(service: &ProductService) -> String {
    let at = service.outcome.as_ref().and_then(|outcome| outcome.at);
    at.map(|at| local_time(&at)).unwrap_or_default()
}
