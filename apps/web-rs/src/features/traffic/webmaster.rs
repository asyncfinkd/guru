//! «Яндекс Вебмастер · Компания»: the connection, three sections of steps, the page report and
//! the recrawl. 1.1 / 1.2 follow the Webmaster API read, else the user's observation; the rest
//! the crawl.

use guru_api_client::ApiError;
use guru_contracts::{
    GateSlug, ServiceStatus, ServiceStepInput, SiteCheckVerdict, StepResult, StepState,
    TrafficReadiness, Uuid, WebmasterPageObservation, WebmasterPageResult, WebmasterPartStatus,
    WebmasterSection, WebmasterService, WebmasterStep, YandexConnectionState, YandexSource,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos_router::components::A;

use super::guide::local_time;
use super::recrawl::CompanyRecrawl;
use super::save::Save;
use super::service::latest;
use super::ui::{LINK, Pill, gate_path};
use super::webmaster_view::{
    Fact, METRIKA_CRAWL_HELP, StepView, WEBMASTER_URL, connection_view, history_json, issue_fact,
    marker, setting_url, state_key, step_view,
};
use crate::features::evaluation::links::webmaster_monitoring_hash;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, exists, t, translate, translate_value};
use crate::queries::use_api_queries;

const BUTTON: &str = "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const SUMMARY: &str = "cursor-pointer text-xs font-medium text-ink-muted";

fn tw(key: &str) -> String {
    t(&format!("traffic.webmaster.{key}"))
}

fn twa(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.webmaster.{key}"), args)
}

/// A text with its Russian count form.
fn counted(key: &str, count: u64) -> String {
    let options = Options {
        count: Some(count as f64),
        ..Default::default()
    };
    translate(&format!("traffic.{key}"), options)
}

fn audit(key: &str) -> String {
    t(&format!("traffic.yandex.audit.{key}"))
}

pub(super) fn fact_text(fact: &Fact) -> String {
    let args: Vec<_> = fact.args.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let options = Options {
        count: fact.count.map(|count| count as f64),
        args: &args,
        ..Default::default()
    };
    translate(&format!("traffic.webmaster.{}", fact.key), options)
}

fn external(href: &'static str, label: String) -> AnyView {
    view! { <a href=href target="_blank" rel="noopener noreferrer" class=LINK>{label}</a> }
        .into_any()
}

/// Opens the block and the section, then scrolls to the step and focuses it.
fn reveal(step: &str) {
    let open = |element: &web_sys::Element| {
        if let Some(details) = element.dyn_ref::<web_sys::HtmlDetailsElement>() {
            details.set_open(true);
        }
    };
    if let Some(block) = document().get_element_by_id("g2-company-webmaster") {
        open(&block);
    }
    let Some(row) = document().get_element_by_id(&format!("g2-company-webmaster-{step}")) else {
        return;
    };
    if let Ok(Some(section)) = row.closest("details") {
        open(&section);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_block(web_sys::ScrollLogicalPosition::Start);
    row.scroll_into_view_with_scroll_into_view_options(&options);
    let _ = row.set_attribute("tabindex", "-1");
    if let Some(row) = row.dyn_ref::<web_sys::HtmlElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = row.focus_with_options(&options);
    }
}

/// What the parts of the block share.
#[derive(Clone, Copy)]
struct Block {
    project: Uuid,
    service: Memo<WebmasterService>,
    mark: Save,
    /// «Проверить Яндекс»: the Webmaster API and the crawl.
    audit: Save,
    /// «Проверить» of the automatic steps: the crawl only.
    pages: Save,
}

impl Block {
    fn running(self) -> bool {
        self.audit.pending.get() || self.pages.pending.get()
    }
    fn mark(self, step: StoredValue<String>, result: Option<StepResult>) {
        let (project, step) = (self.project, step.get_value());
        self.mark.run(
            async move |api| {
                let body = ServiceStepInput { result };
                api.set_webmaster_step(project, &step, &body).await
            },
            || {},
        );
    }
}

#[component]
pub fn WebmasterBlock(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let service = Memo::new(move |_| data.with(|data| data.webmaster.clone()));
    let block = Block {
        project,
        service,
        mark: Save::new(project),
        audit: Save::new(project),
        pages: Save::new(project),
    };
    let not_needed = Memo::new(move |_| service.with(|s| s.status == ServiceStatus::NotNeeded));
    let connection = Memo::new(move |_| service.with(|s| connection_view(&s.connection)));
    let connected = Memo::new(move |_| connection.with(|view| view.connected));
    let status = Signal::derive(move || service.with(|s| s.status));
    let sections = Memo::new(move |_| {
        service.with(|s| {
            let numbers = s.sections.iter().map(|section| section.number.clone());
            numbers.collect::<Vec<_>>()
        })
    });
    let steps = move || {
        service.with(|s| {
            let (done, total) = (s.done.to_string(), s.total.to_string());
            twa("steps", &[("done", &done), ("total", &total)])
        })
    };
    let class = Signal::derive(move || {
        let faded = if not_needed.get() { "opacity-70" } else { "" };
        format!("rounded-xl border border-line bg-surface {faded}")
    });
    let failure = move |save: Save| {
        move || {
            let error = save.error.get()?;
            Some(view! { <Alert>{error_message(&error)}</Alert> })
        }
    };
    let passport = format!("/projects/{project}/passport");
    view! {
        <Disclosure id="g2-company-webmaster" class_name=class>
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
                <span class="flex min-w-0 flex-1 basis-40 flex-col gap-1">
                    <span class="text-sm font-medium">{tw("title")}</span>
                    <small class="text-xs text-ink-muted">{steps}</small>
                    <progress
                        class="h-1 w-48 max-w-full overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink"
                        max=move || service.with(|s| s.total).to_string()
                        value=move || service.with(|s| s.done).to_string()
                        aria-label=t("traffic.progress")></progress>
                </span>
                <span class="ml-auto flex max-w-full flex-wrap items-center justify-end gap-3">
                    <small class="text-xs text-ink-muted" aria-live="polite">
                        {move || connection.with(|view| tw(&format!("connection.{}", view.label)))}
                    </small>
                    {move || (!connected.get()).then(|| view! {
                        <A href=passport.clone() attr:class=BUTTON>{tw("connection.connect")}</A>
                    })}
                    <Pill status />
                </span>
            </summary>
            <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
                <Connection block />
                {failure(block.mark)}
                {failure(block.audit)}
                {failure(block.pages)}
                <For each=move || sections.get() key=|number| number.clone() let:number>
                    <Section block number />
                </For>
                {move || (!not_needed.get()).then(|| view! {
                    <div>
                        <A href=format!("{}#{}", gate_path(project, GateSlug::Evaluation), webmaster_monitoring_hash())
                            attr:class="inline-block rounded-lg border border-line px-3 py-1.5 text-sm">
                            {tw("monitoring")}
                        </A>
                    </div>
                })}
            </div>
        </Disclosure>
    }
}

/// «Подключение Яндекс Вебмастера»: the passport grant, «Проверить Вебмастер»
/// and «Проверить подключение»; connecting itself lives in the passport.
#[component]
fn Connection(block: Block) -> impl IntoView {
    let Block {
        project, service, ..
    } = block;
    let tc = |key: &str| tw(&format!("connection.{key}"));
    let view = Memo::new(move |_| service.with(|s| connection_view(&s.connection)));
    let label = move || view.with(|view| tc(&view.label));
    let site = Memo::new(move |_| {
        service.with(|s| s.connection.resource.as_ref().map(|r| r.site.clone()))
    });
    let next = Memo::new(move |_| {
        service.with(|s| {
            let mut steps = s.sections.iter().flat_map(|section| &section.steps);
            let next =
                steps.find(|s| !matches!(s.state, StepState::Ready | StepState::NotNeeded))?;
            (s.status != ServiceStatus::NotNeeded).then(|| (next.id.clone(), next.number.clone()))
        })
    });
    let checked_at = Memo::new(move |_| service.with(|s| s.connection.checked_at));
    let api_at = Memo::new(move |_| service.with(|s| s.api.as_ref().map(|api| api.checked_at)));
    let api_error = Memo::new(move |_| {
        service.with(|s| {
            let error = s.api.as_ref().map(|api| api.error.clone());
            error.filter(|error| !error.is_empty())
        })
    });
    let blocked = Memo::new(move |_| {
        service.with(|s| !s.site_target || s.status == ServiceStatus::NotNeeded)
    });
    let run = move |_| {
        block.audit.run(
            async move |api| api.run_webmaster_audit(project).await,
            || {},
        );
    };
    // Refresh the page even if the check is refused. The
    // button waits for it.
    let pending = RwSignal::new(false);
    let outcome = RwSignal::new(None::<Result<(), ApiError>>);
    let checkable = Memo::new(move |_| {
        service.with(|s| s.site_target && s.connection.state != YandexConnectionState::NotConnected)
    });
    let check = move |_| {
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let Some(key) = queries.cache.project_key(Some(project)) else {
            return;
        };
        pending.set(true);
        outcome.set(None);
        leptos::task::spawn_local(async move {
            let api = queries.api();
            let answer = api.check_yandex_access(project, YandexSource::Webmaster);
            let answer = answer.await.map(|_| ());
            if answer.is_ok() {
                queries.cache.mutation_succeeded(key.session.epoch, &[]);
            }
            queries.traffic_changed(key);
            queries.yandex_changed(key);
            queries.traffic_readiness.fetch(key).await;
            outcome.try_set(Some(answer));
            pending.try_set(false);
        });
    };
    let passport = format!("/projects/{project}/passport");
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3" aria-labelledby="g2wm-oauth-title">
            <header class="flex flex-wrap items-start justify-between gap-2">
                <div>
                    <h4 id="g2wm-oauth-title" class="text-sm font-semibold">{tc("title")}</h4>
                    <p class="text-xs text-ink-muted" role="status">{label}</p>
                </div>
                <button type="button" on:click=run disabled=move || blocked.get() || block.running()
                    class="rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 border-ink bg-ink text-surface">
                    {move || tc(if block.audit.pending.get() { "auditing" } else { "audit" })}
                </button>
            </header>
            {move || next.get().map(|(id, number)| {
                let title = tw(&format!("step.{id}.title"));
                let label = ta("traffic.yandex.audit.open", &[("number", &number), ("title", &title)]);
                view! {
                    <button type="button" on:click=move |_| reveal(&id)
                        class="rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 self-start">{label}</button>
                }
            })}
            <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1 text-xs">
                <dt class="text-ink-muted">{tc("yandexId")}</dt>
                <dd>{move || view.with(|view| tc(view.auth))}</dd>
                <dt class="text-ink-muted">{tc("siteData")}</dt>
                <dd>{move || view.with(|view| tc(&view.site))}</dd>
                {move || site.get().map(|site| view! {
                    <dt class="text-ink-muted">{tc("siteLabel")}</dt>
                    <dd>{site}</dd>
                })}
            </dl>
            {move || {
                let at = checked_at.get().filter(|_| outcome.with(|o| matches!(o, Some(Ok(())))))?;
                let source = [("source", "Яндекс Вебмастер API"), ("at", &local_time(&at))];
                Some(view! {
                    <p class="text-xs">
                        <strong>{tc("outcome")}</strong>" "{label}<br />{twa("connection.source", &source)}
                    </p>
                })
            }}
            <div class="flex flex-wrap items-center gap-x-2 text-xs">
                {move || api_at.get().map(|at| view! {
                    <span>{ta("traffic.yandex.audit.api", &[("at", &local_time(&at))])}</span>
                })}
                {external(WEBMASTER_URL, audit("openService"))}
            </div>
            {move || api_error.get().map(|error| {
                let known = matches!(error.as_str(), "authorization_required" | "authorization_revoked"
                    | "host_not_found" | "host_not_verified" | "permission_missing" | "rate_limit");
                let key = if known { error.as_str() } else { "fallback" };
                view! { <p class="text-xs text-status-work">{audit(&format!("access.{key}"))}</p> }
            })}
            {move || match outcome.get()? {
                Err(error) => Some(view! { <Alert>{error_message(&error)}</Alert> }),
                Ok(()) => None,
            }}
            <div class="flex flex-wrap gap-2">
                <A href=passport attr:class=BUTTON>{tc("passport")}</A>
                <button type="button" class=BUTTON on:click=check
                    disabled=move || pending.get() || !checkable.get()>{tc("check")}</button>
            </div>
        </section>
    }
}

#[component]
fn Section(block: Block, number: String) -> impl IntoView {
    let id = StoredValue::new(number.clone());
    let section: Memo<WebmasterSection> = latest(move || {
        block
            .service
            .with(|s| id.with_value(|id| s.sections.iter().find(|s| s.number == *id).cloned()))
    });
    let progress = move || {
        section.with(|section| {
            let options = Options {
                count: Some(section.total as f64),
                args: &[("done", &section.done.to_string())],
                ..Default::default()
            };
            translate("traffic.sectionSteps", options)
        })
    };
    let steps = Memo::new(move |_| {
        section.with(|s| {
            s.steps
                .iter()
                .map(|step| step.id.clone())
                .collect::<Vec<_>>()
        })
    });
    let title = tw(&format!("sections.{number}"));
    view! {
        <Disclosure preference=format!("webmaster-section:{number}") open=number == "1"
            class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-4 py-3">
                <h4 class="text-sm font-semibold">{number.clone()}". "{title}</h4>
                <span class="flex items-center gap-2">
                    <small class="text-xs text-ink-muted">{progress}</small>
                    <Pill status=Signal::derive(move || section.with(|s| s.status)) />
                </span>
            </summary>
            <ol class="flex flex-col gap-2 border-t border-line px-4 py-3">
                <For each=move || steps.get() key=|id| id.clone() let:id>
                    <Step block section id />
                </For>
            </ol>
        </Disclosure>
    }
}

/// One step with everything its parts read.
#[derive(Clone, Copy)]
struct Item {
    block: Block,
    id: StoredValue<String>,
    step: Memo<WebmasterStep>,
    view: Memo<StepView>,
    manual: Memo<bool>,
}

impl Item {
    fn is(self, id: &str) -> bool {
        self.id.with_value(|of| of == id)
    }
    /// A text of the step: `title`, `what`, `instruction` or `criterion`.
    fn text(self, key: &str) -> String {
        self.id.with_value(|id| tw(&format!("step.{id}.{key}")))
    }
    /// «Проверить» / «Повторить проверку» of an automatic step.
    fn check_button(self) -> AnyView {
        let Block {
            project, service, ..
        } = self.block;
        let blocked = Memo::new(move |_| {
            service.with(|s| !s.site_target) || self.step.with(|s| s.state == StepState::NotNeeded)
        });
        let known = Memo::new(move |_| service.with(|s| s.pages.is_some()));
        let label = move || {
            tw(match (self.block.running(), known.get()) {
                (true, _) => "checking",
                (false, true) => "recheck",
                (false, false) => "check",
            })
        };
        let run = move |_| {
            self.block.pages.run(
                async move |api| api.run_webmaster_pages(project).await,
                || {},
            );
        };
        view! {
            <button type="button" class=BUTTON on:click=run
                disabled=move || blocked.get() || self.block.running()>{label}</button>
        }
        .into_any()
    }
}

#[component]
fn Step(block: Block, section: Memo<WebmasterSection>, id: String) -> impl IntoView {
    let anchor = format!("g2-company-webmaster-{id}");
    let id = StoredValue::new(id);
    let step = latest(move || {
        section.with(|s| id.with_value(|id| s.steps.iter().find(|step| step.id == *id).cloned()))
    });
    let service = block.service;
    let item = Item {
        block,
        id,
        step,
        view: Memo::new(move |_| step.with(|step| service.with(|s| step_view(step, s)))),
        manual: Memo::new(move |_| step.with(|s| s.manual)),
    };
    let (view, pages) = (item.view, item.is("s21"));
    let state = Memo::new(move |_| step.with(|s| s.state));
    let needed = Memo::new(move |_| state.get() != StepState::NotNeeded);
    let primary = Memo::new(move |_| view.with(|view| view.primary.clone()));
    let result = move || {
        let text = view.with(|view| view.facts.iter().map(fact_text).collect::<String>());
        twa("result", &[("text", &text)])
    };
    let outcome = if pages {
        view! { <PageReport item /> }.into_any()
    } else {
        view! {
            <p class="text-sm">{result}</p>
            {move || primary.get().map(|(url, issue)| view! {
                <p class="text-sm">{url}": "{fact_text(&issue)}</p>
            })}
            {move || needed.get().then(|| view! { <Actions item /> })}
        }
        .into_any()
    };
    // Another account or site starts the selection and its answers anew.
    let account = Memo::new(move |_| {
        service.with(|s| {
            let account = s
                .connection
                .account
                .as_ref()
                .map(|account| account.id.clone());
            let resource = s.connection.resource.as_ref().map(|r| r.id.clone());
            (account, resource)
        })
    });
    let recrawl = item.is("s34").then_some({
        move || {
            // Read, not only tracked: a memo that was never read counts as changed
            // at its first check and would drop the selection.
            account.with(|_| ());
            needed.get().then(|| view! {
                <CompanyRecrawl project=block.project service busy=Signal::derive(move || block.running()) />
            })
        }
    });
    view! {
        <li id=anchor class="rounded-lg border border-line px-4 py-3">
            <div class="flex items-start gap-3">
                <span class="w-8 shrink-0 text-xs font-semibold text-ink-muted">{move || step.with(|s| s.number.clone())}</span>
                <span class="w-3 shrink-0 text-xs font-semibold" aria-hidden="true">{move || marker(state.get())}</span>
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span class="text-sm font-medium">{item.text("title")}</span>
                        <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium">
                            {move || t(state_key(state.get()))}
                        </span>
                    </div>
                    <p class="text-sm text-ink-muted">{item.text("what")}</p>
                    <Instructions item />
                    <p class="text-sm">
                        <strong>{move || twa("current", &[("label", &t(view.with(|view| view.label)))])}</strong>
                    </p>
                    {outcome}
                    {pages.then(|| view! { <SuccessList service /> })}
                    {recrawl}
                    <Details item />
                </div>
            </div>
        </li>
    }
}

/// «Следующее действие», the links and the user's own confirmation.
#[component]
fn Actions(item: Item) -> impl IntoView {
    let Item {
        block,
        id,
        step,
        view,
        manual,
    } = item;
    let next = Memo::new(move |_| view.with(|view| view.action.then_some(view.next)));
    let confirm = Memo::new(move |_| view.with(|view| view.confirm));
    let reset = Memo::new(move |_| view.with(|view| view.reset));
    let result = Memo::new(move |_| step.with(|s| s.result));
    let ready = Memo::new(move |_| step.with(|s| s.state == StepState::Ready));
    let busy = move || block.mark.pending.get();
    let observation = move |of: StepResult, key: &str| {
        view! {
            <button type="button" class=BUTTON disabled=busy
                aria-pressed=move || (result.get() == Some(of)).to_string()
                on:click=move |_| block.mark(id, Some(of))>{tw(&format!("observation.{key}"))}</button>
        }
    };
    view! {
        {move || next.get().map(|next| view! { <p class="text-sm">{tw(next)}</p> })}
        <div class="flex flex-wrap items-center gap-2">
            {move || if manual.get() {
                external(WEBMASTER_URL, tw("openWebmaster"))
            } else {
                item.check_button()
            }}
        </div>
        {move || confirm.get().then(|| view! {
            <div class="flex flex-col items-start gap-2">
                <p class="text-xs text-ink-muted">{twa("criterion", &[("text", &item.text("criterion"))])}</p>
                <button type="button" class=BUTTON disabled=busy
                    on:click=move |_| block.mark(id, Some(StepResult::Done))>{tw("confirm")}</button>
            </div>
        })}
        {move || reset.get().then(|| view! {
            <div>
                <button type="button" class=BUTTON disabled=move || busy() || !ready.get()
                    on:click=move |_| block.mark(id, None)>{tw("reset")}</button>
            </div>
        })}
        {move || manual.get().then(|| view! {
            <Disclosure preference=format!("webmaster-action:{}", id.get_value()) class_name="text-sm">
                <summary class=SUMMARY>{tw("observation.title")}</summary>
                <p class="mt-2 text-xs text-ink-muted">{tw("observation.lead")}</p>
                <div class="mt-2 flex flex-wrap gap-2">
                    {observation(StepResult::Failed, "failed")}
                    {observation(StepResult::Review, "pending")}
                </div>
            </Disclosure>
        })}
    }
}

/// «Как сделать».
#[component]
fn Instructions(item: Item) -> impl IntoView {
    let full = Memo::new(move |_| item.view.with(|view| view.action) || !item.manual.get());
    let heading = |key: &str| view! { <h5 class="text-xs font-medium text-ink-muted">{tw(&format!("how.{key}"))}</h5> };
    let body = move || {
        let manual = item.manual.get();
        if item.is("s21") {
            let lines = translate_value("traffic.webmaster.how.pages", Options::default());
            let lines: Vec<String> = serde_json::from_value(lines).unwrap_or_default();
            return view! {
                <ol class="list-decimal pl-5">
                    {lines.into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
                </ol>
            }
            .into_any();
        }
        if !full.get() {
            return view! { <p>{item.text("instruction")}</p> }.into_any();
        }
        let (setting, instruction, check) = if manual {
            (
                WEBMASTER_URL,
                item.text("instruction"),
                "how.manualReconciliation",
            )
        } else {
            let url = item.id.with_value(|id| setting_url(id));
            (url, tw("how.autoInstruction"), "how.autoReconciliation")
        };
        view! {
            <p>{tw("how.lead")}</p>
            {heading("where")}
            <p>{instruction}</p>
            {external(setting, tw("how.openSetting"))}
            {item.is("s34").then(|| view! {
                <p>{tw("how.metrikaCrawl")}</p>
                {external(METRIKA_CRAWL_HELP, tw("how.metrikaCrawlHelp"))}
            })}
            {heading("reconciliation")}
            <p>{tw(check)}</p>
        }
        .into_any()
    };
    view! {
        <Disclosure preference=format!("webmaster-instructions:{}", item.id.get_value()) class_name="text-sm">
            <summary class=SUMMARY>{t("traffic.how")}</summary>
            <div class="mt-2 flex flex-col gap-2">{body}</div>
        </Disclosure>
    }
}

/// «Детали проверки, источники и история».
#[component]
fn Details(item: Item) -> impl IntoView {
    let td = |key: &str| tw(&format!("details.{key}"));
    let history = move || {
        view! {
            <pre class="text-xs break-all whitespace-pre-wrap">{move || item.step.with(history_json)}</pre>
        }
    };
    let body = if item.is("s21") {
        view! {
            <div class="mt-2 flex flex-col gap-2">
                <PagesDetails service=item.block.service />
                <ApiDiagnostics service=item.block.service />
                {history()}
                {external("https://yandex.ru/support/webmaster/ru/indexing-options/sitemap", td("sitemap"))}
            </div>
        }
        .into_any()
    } else {
        let service = item.block.service;
        view! {
            <div class="mt-2 flex flex-col gap-2">
                <p>{td("sources")}</p>
                <p>{td("http")}</p>
                {item.is("s22").then(|| view! { <ApiSitemaps service /> })}
                {move || (!item.manual.get()).then(|| view! { <CrawlFacts service /> })}
                <Unpublished block=item.block />
                <p>
                    {external("https://yandex.ru/dev/webmaster/doc/ru/", td("api"))}" · "
                    {external("https://help-ru.tilda.cc/search-engine", td("tilda"))}
                </p>
                <p>{td("history")}</p>
                {history()}
            </div>
        }
        .into_any()
    };
    view! {
        <Disclosure preference="webmaster-block:Details" class_name="text-sm">
            <summary class=SUMMARY>{td("title")}</summary>
            {body}
        </Disclosure>
    }
}

/// Pages of the company without a published address.
#[component]
fn Unpublished(block: Block) -> impl IntoView {
    let pages = Memo::new(move |_| block.service.with(|s| s.unpublished.clone()));
    let any = Memo::new(move |_| !pages.with(Vec::is_empty));
    let platform = gate_path(block.project, GateSlug::StartingPoint);
    let rows = move || {
        let row = |name: String| {
            view! {
                <p>{name}" "<A href=platform.clone() attr:class=LINK>{tw("details.openPlatform")}</A></p>
            }
        };
        pages
            .get()
            .into_iter()
            .map(|page| row(page.name))
            .collect_view()
    };
    let rows = StoredValue::new(rows);
    move || {
        any.get().then(|| view! {
            <Disclosure preference="webmaster-block:Details:2">
                <summary class=SUMMARY>
                    {move || counted("webmaster.details.unpublished", pages.with(Vec::len) as u64)}
                </summary>
                <div class="mt-2 flex flex-col gap-1">
                    {move || rows.with_value(|rows| rows())}
                    <p>{tw("details.unpublishedNote")}</p>
                </div>
            </Disclosure>
        })
    }
}

/// The last crawl of 2.1 and what it could not check.
#[component]
fn PagesDetails(service: Memo<WebmasterService>) -> impl IntoView {
    let crawl = Memo::new(move |_| service.with(|s| s.pages.clone()));
    let current = Memo::new(move |_| service.with(|s| s.pages_current));
    move || {
        crawl.with(|crawl| {
            let Some(crawl) = crawl else {
                return view! { <p>{tw("details.pagesEmpty")}</p> }.into_any();
            };
            let coverage = &crawl.coverage;
            let checked = twa(
                "pages.checked",
                &[
                    ("checked", &coverage.checked.to_string()),
                    ("total", &coverage.total.to_string()),
                    ("at", &local_time(&crawl.checked_at)),
                ],
            );
            let complete = tw(if coverage.complete {
                "pages.complete"
            } else {
                "pages.partial"
            });
            view! {
                {move || (!current.get()).then(|| view! { <p>{tw("details.previousCheck")}</p> })}
                <p>{checked}" "{complete}</p>
                {unchecked_pages(crawl)}
            }
            .into_any()
        })
    }
}

fn unchecked_pages(crawl: &WebmasterPageObservation) -> AnyView {
    let tc = |key: &str| tw(&format!("pages.coverage.{key}"));
    let urls = |urls: &[String]| {
        let row = |url: &String| view! { <li>{url.clone()}</li> };
        urls.iter().map(row).collect_view()
    };
    let inconclusive = crawl.pages.iter().filter_map(|page| {
        if page.result != SiteCheckVerdict::Unknown || page.not_started.is_some() {
            return None;
        }
        let reason = |code: &String| {
            let fact = issue_fact(page, code);
            if exists(&format!("traffic.webmaster.{}", fact.key)) {
                fact_text(&fact)
            } else {
                tc("unknownReason")
            }
        };
        let reasons = page.issues.iter().map(reason).collect::<Vec<_>>().join(" ");
        let reasons = if reasons.is_empty() {
            tc("unknownReason")
        } else {
            reasons
        };
        Some(view! { <li><strong>{page.input.clone()}</strong>" "{reasons}</li> })
    });
    let inconclusive: Vec<_> = inconclusive.collect();
    let deferred = crawl.pages.iter().filter_map(|page| {
        let key = format!("budget.{}", page.not_started?.as_str());
        let reason = if exists(&format!("traffic.webmaster.pages.coverage.{key}")) {
            tc(&key)
        } else {
            tc("unknownReason")
        };
        Some(view! { <li><strong>{page.input.clone()}</strong>" "{reason}</li> })
    });
    let deferred: Vec<_> = deferred.collect();
    let pending = crawl.pending.as_ref();
    let waiting = |known: bool| {
        let pending = pending.filter(|pending| pending.known_not_started == known);
        pending.map_or(&[][..], |pending| &pending.urls[..])
    };
    let (queued, historic) = (waiting(true), waiting(false));
    let listed = crawl.pages.len() + pending.map_or(0, |pending| pending.urls.len());
    let missing = crawl.coverage.total.saturating_sub(listed as u64);
    let list = "list-disc wrap-anywhere pl-5";
    view! {
        {(!inconclusive.is_empty()).then(|| view! {
            <section>
                <h5 class="font-medium">{tc("inconclusive")}</h5>
                <ul class=list>{inconclusive}</ul>
                <p>{tc("retry")}</p>
            </section>
        })}
        {(!queued.is_empty() || !deferred.is_empty()).then(|| view! {
            <section>
                <h5 class="font-medium">{tc("notStarted")}</h5>
                {(!queued.is_empty()).then(|| view! { <p>{tc("queued")}</p> })}
                <ul class=list>{urls(queued)}{deferred}</ul>
                <p>{tc("retry")}</p>
            </section>
        })}
        {(!historic.is_empty() || missing > 0).then(|| view! {
            <section>
                <h5 class="font-medium">{tc("historic")}</h5>
                {(!historic.is_empty()).then(|| view! { <ul class=list>{urls(historic)}</ul> })}
                {(missing > 0).then(|| view! {
                    <p>{counted("webmaster.pages.coverage.missing", missing)}</p>
                })}
                <p>{tc("retry")}</p>
            </section>
        })}
    }
    .into_any()
}

/// The Webmaster API diagnostics of 2.1.
#[component]
fn ApiDiagnostics(service: Memo<WebmasterService>) -> impl IntoView {
    let found = Memo::new(move |_| {
        service.with(|s| Some(s.api.as_ref()?.reports.as_ref()?.diagnostics.clone()))
    });
    let present = Memo::new(move |_| found.with(Option::is_some));
    let body = move || {
        let found = found.get()?;
        if found.status != WebmasterPartStatus::Data {
            return Some(view! { <p>{audit("diagnosticsUnavailable")}</p> }.into_any());
        }
        let issues = found.issues.into_iter().map(|issue| {
            let key = format!("traffic.yandex.audit.diagnostic.{}", issue.code);
            let text = if exists(&key) { t(&key) } else { issue.code };
            let severity = Some(issue.severity).filter(|s| !s.is_empty());
            view! { <li>{text}{severity.map(|severity| format!(" · {severity}"))}</li> }
        });
        let issues: Vec<_> = issues.collect();
        Some(
            view! {
                {if issues.is_empty() {
                    view! { <p>{audit("diagnosticsClean")}</p> }.into_any()
                } else {
                    view! { <ul class="list-disc pl-5">{issues}</ul> }.into_any()
                }}
                {found.incomplete.then(|| view! { <p>{audit("diagnosticsIncomplete")}</p> })}
            }
            .into_any(),
        )
    };
    move || {
        present.get().then(|| {
            view! {
                <Disclosure preference="webmaster-block:ApiDiagnostics">
                    <summary class=SUMMARY>{audit("diagnosticsTitle")}</summary>
                    <div class="mt-2 text-sm">{body}</div>
                </Disclosure>
            }
        })
    }
}

/// The Sitemap files Webmaster knows, in 2.2.
#[component]
fn ApiSitemaps(service: Memo<WebmasterService>) -> impl IntoView {
    let found = Memo::new(move |_| {
        service.with(|s| Some(s.api.as_ref()?.reports.as_ref()?.sitemaps.clone()))
    });
    let present = Memo::new(move |_| found.with(Option::is_some));
    let body = move || {
        let found = found.get()?;
        if found.status != WebmasterPartStatus::Data {
            return Some(view! { <p>{audit("sitemapsUnavailable")}</p> }.into_any());
        }
        let total = counted("yandex.audit.sitemaps", found.files.len() as u64);
        let files = found.files.into_iter().map(|file| {
            let read = file.checked_at.map_or_else(
                || audit("sitemapUnread"),
                |at| {
                    ta(
                        "traffic.yandex.audit.sitemapRead",
                        &[("at", &local_time(&at))],
                    )
                },
            );
            let errors = file
                .errors
                .map(|errors| counted("yandex.audit.sitemapErrors", errors));
            view! { <li>{file.url}" ·"{" "}{read}{errors}</li> }
        });
        let files: Vec<_> = files.collect();
        Some(
            view! {
                <p>{total}{found.incomplete.then(|| audit("sitemapsIncomplete"))}"."</p>
                {(!files.is_empty()).then(|| view! { <ul class="list-disc pl-5">{files}</ul> })}
            }
            .into_any(),
        )
    };
    move || {
        present.get().then(|| {
            view! {
                <Disclosure preference="webmaster-block:ApiSitemaps">
                    <summary class=SUMMARY>{audit("sitemapsTitle")}</summary>
                    <div class="mt-2 text-sm">{body}</div>
                </Disclosure>
            }
        })
    }
}

/// 2.1 «Проверка доступности страниц»: «Доступно N из M» and the failed pages.
#[component]
fn PageReport(item: Item) -> impl IntoView {
    let service = item.block.service;
    let coverage = Memo::new(move |_| {
        service.with(|s| {
            let crawl = s.pages.as_ref().filter(|_| s.pages_current);
            crawl.map(|crawl| crawl.coverage.clone())
        })
    });
    let known = Memo::new(move |_| service.with(|s| s.pages.is_some()));
    let failed = Memo::new(move |_| current_pages(service, SiteCheckVerdict::Failed));
    let report = move || {
        let Some(coverage) = coverage.get() else {
            let text = tw(if known.get() {
                "fact.stale"
            } else {
                "pagesLead"
            });
            return view! { <p class="text-sm">{text}</p> }.into_any();
        };
        let (available, total) = (coverage.available.to_string(), coverage.total.to_string());
        let summary = twa(
            "pages.summary",
            &[("available", &available), ("total", &total)],
        );
        let unknown = coverage.unknown;
        view! {
            <div aria-live="polite" class="text-sm">
                <p>
                    {summary}" "<strong>{counted("webmaster.pages.problems", coverage.problems)}</strong>
                    {(unknown > 0).then(|| view! { " "{counted("webmaster.pages.unknown", unknown)} })}
                </p>
            </div>
        }
        .into_any()
    };
    view! {
        {report}
        <div>{item.check_button()}</div>
        {move || (!failed.with(Vec::is_empty)).then(|| view! {
            <section class="text-sm">
                <p>{tw("pages.fix")}</p>
                <h5 class="font-medium">{tw("pages.coverage.confirmed")}</h5>
                {move || failed.get().iter().map(page_problem).collect_view()}
            </section>
        })}
    }
}

/// The pages of a current crawl with this result.
fn current_pages(
    service: Memo<WebmasterService>,
    result: SiteCheckVerdict,
) -> Vec<WebmasterPageResult> {
    service.with(|s| {
        let crawl = s.pages.as_ref().filter(|_| s.pages_current);
        let pages = crawl.into_iter().flat_map(|crawl| &crawl.pages);
        pages
            .filter(|page| page.result == result)
            .cloned()
            .collect()
    })
}

fn http_code(page: &WebmasterPageResult) -> String {
    page.code
        .map_or_else(|| tw("pages.noCode"), |code| code.to_string())
}

fn page_problem(page: &WebmasterPageResult) -> AnyView {
    let issue = |code: &String| view! { <li>{fact_text(&issue_fact(page, code))}</li> };
    let issues = page.issues.iter().map(issue).collect_view();
    let (input, code) = (page.input.clone(), http_code(page));
    view! {
        <Disclosure preference=format!("page-problem:{}", page.input) class_name="text-sm">
            <summary class="cursor-pointer"><strong>{input}</strong>" — HTTP"{" "}{code}</summary>
            <ul class="mt-1 list-disc pl-5">{issues}</ul>
        </Disclosure>
    }
    .into_any()
}

/// «Успешные результаты · N».
#[component]
fn SuccessList(service: Memo<WebmasterService>) -> impl IntoView {
    let pages = Memo::new(move |_| current_pages(service, SiteCheckVerdict::Passed));
    let row = |page: WebmasterPageResult| {
        let code = page.code.map(|code| code.to_string()).unwrap_or_default();
        view! { <p>{twa("pages.row", &[("url", &page.input), ("code", &code)])}</p> }
    };
    view! {
        <Disclosure preference="webmaster-block:SuccessList" class_name="text-sm">
            <summary class=SUMMARY>
                {move || counted("webmaster.success", pages.with(Vec::len) as u64)}
            </summary>
            {move || pages.get().into_iter().map(row).collect_view()}
        </Disclosure>
    }
}

/// The Sitemap files and pages of the latest crawl.
#[component]
fn CrawlFacts(service: Memo<WebmasterService>) -> impl IntoView {
    let crawl = Memo::new(move |_| service.with(|s| s.pages.clone()));
    move || crawl.with(|crawl| crawl.as_ref().map(crawl_facts))
}

fn crawl_facts(crawl: &WebmasterPageObservation) -> AnyView {
    let map_text = |code: &str| {
        let key = format!("mapIssue.{code}");
        if exists(&format!("traffic.webmaster.{key}")) {
            tw(&key)
        } else {
            tw("mapIssue.fallback")
        }
    };
    let map = &crawl.sitemap;
    let files = map.files.iter().map(|file| {
        let text = if file.error.is_empty() {
            let entries = file.entries.to_string();
            twa("pages.file", &[("url", &file.url), ("entries", &entries)])
        } else {
            let error = map_text(&file.error);
            twa(
                "pages.fileError",
                &[("url", &file.input), ("error", &error)],
            )
        };
        view! { <li>{text}</li> }
    });
    let issues = map.issues.iter().filter_map(|issue| {
        let mut files = map.files.iter();
        if files.any(|file| file.input == issue.url && file.error == issue.code) {
            return None;
        }
        let text = map_text(&issue.code);
        let text = if issue.url.is_empty() {
            text
        } else {
            twa("pages.mapIssue", &[("url", &issue.url), ("text", &text)])
        };
        Some(view! { <li>{text}</li> })
    });
    let pages = crawl.pages.iter().map(|page| {
        let issue = |code: &String| view! { <span><br />{fact_text(&issue_fact(page, code))}</span> };
        let issues = page.issues.iter().map(issue).collect_view();
        view! {
            <li>
                <strong>{page.input.clone()}</strong>" → HTTP "{http_code(page)}", "{page.result.as_str()}{issues}
            </li>
        }
    });
    view! {
        <div class="flex flex-col gap-1">
            <p>{counted("webmaster.pages.files", map.files.len() as u64)}</p>
            <ul class="list-disc pl-5">{files.collect_view()}{issues.collect_view()}</ul>
            <ul class="list-disc pl-5">{pages.collect_view()}</ul>
        </div>
    }
    .into_any()
}
