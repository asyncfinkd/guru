//! «Юридическая защита · Компания». Port of `legal-block.tsx`.

use guru_contracts::{
    AuditCard, GateSlug, Jurisdiction, LegalPageView, LegalSection, LegalStep, LegalStepKind,
    Marker, ServiceStatus, StepResult, StepState, TrafficReadiness, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;
use leptos_router::components::A;

use super::guide::local_time;
use super::legal_view::{
    JURISDICTIONS, PageAction, TestBlocker, card_title, check_answer, page_action, page_result_key,
    pending_label, test_blocker, toggle_jurisdiction,
};
use super::save::Save;
use super::service::latest;
use super::ui::{GuideLink, LINK, Pill, RelatedSettings, gate_path};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate};

const BUTTON: &str = "rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 border-line";
const READY: &str = "rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 border-status-ready/40 text-status-ready";
const PROBLEM: &str = "rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 border-status-problem/40 text-status-problem";
const HOW: &str = "cursor-pointer text-xs font-medium text-ink-muted";

fn tl(key: &str) -> String {
    t(&format!("traffic.legal.{key}"))
}

fn tla(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.legal.{key}"), args)
}

fn laws(jurisdictions: &[Jurisdiction]) -> String {
    let laws = jurisdictions
        .iter()
        .map(|j| tl(&format!("laws.{}", j.as_str())));
    laws.collect::<Vec<_>>().join("; ")
}

/// What the parts of the block share.
#[derive(Clone, Copy)]
struct Legal {
    project: Uuid,
    data: Memo<TrafficReadiness>,
    scope: Save,
    mark: Save,
    check: Save,
}

impl Legal {
    fn busy(self) -> bool {
        [self.scope, self.mark, self.check]
            .iter()
            .any(|save| save.pending.get())
    }
    fn save_scope(self, jurisdictions: Vec<Jurisdiction>) {
        let project = self.project;
        self.scope.run(
            async move |api| {
                let body = guru_contracts::LegalScopeInput { jurisdictions };
                api.set_legal_scope(project, &body).await
            },
            || {},
        );
    }
    fn mark(self, step: StoredValue<String>, result: Option<StepResult>) {
        let (project, step) = (self.project, step.get_value());
        self.mark.run(
            async move |api| {
                let body = guru_contracts::LegalStepInput { result };
                api.set_legal_step(project, &step, &body).await
            },
            || {},
        );
    }
    /// «Проверить страницы» with its own label.
    fn run_button(self, label: impl Fn() -> String + Send + Sync + 'static) -> AnyView {
        let project = self.project;
        let pending = self.check.pending;
        let disabled = move || self.busy() || !self.data.with(|data| data.legal.can_check);
        let start = move |_| {
            self.check
                .run(async move |api| api.run_legal_check(project).await, || {});
        };
        view! {
            <button type="button" disabled=disabled on:click=start class=BUTTON>
                {move || if pending.get() { tl("running") } else { label() }}
            </button>
        }
        .into_any()
    }
    fn gate0_link(self, label: impl Fn() -> String + Send + Sync + 'static) -> AnyView {
        view! {
            <A href=gate_path(self.project, GateSlug::StartingPoint) attr:class=LINK>{label}</A>
        }
        .into_any()
    }
    /// «Страница в GURU: «…» в Gate 1» opens the card in the Gate 1 site audit.
    fn gate1_link(self, card: AuditCard) -> AnyView {
        let title = t(&format!("analytics.siteAudit.cards.{}", card.as_str()));
        let href = format!(
            "{}#site-audit-{}",
            gate_path(self.project, GateSlug::Analytics),
            card.as_str()
        );
        view! {
            {tl("inGuru")}" "
            <A href=href attr:class=LINK>{tla("inGate1", &[("title", card_title(&title))])}</A>
        }
        .into_any()
    }
}

#[component]
pub fn LegalBlock(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let legal = Legal {
        project,
        data,
        scope: Save::new(project),
        mark: Save::new(project),
        check: Save::new(project),
    };
    let count = move |key: &str| {
        data.with(|data| {
            let (done, total) = (data.legal.done.to_string(), data.legal.total.to_string());
            tla(key, &[("done", &done), ("total", &total)])
        })
    };
    let policy_missing = Memo::new(move |_| data.with(|data| data.legal.policy_missing));
    let policy = Memo::new(move |_| data.with(|data| data.legal.privacy_url.clone()));
    let status = Signal::derive(move || data.with(|data| data.legal.status));
    let failure = move || legal.scope.error.get().or_else(|| legal.mark.error.get());
    let sections = Memo::new(move |_| {
        data.with(|data| {
            let titles = data.legal.sections.iter().map(|s| s.title.clone());
            titles.collect::<Vec<_>>()
        })
    });
    let related = Signal::derive(move || {
        data.with(|data| data.related.get("company-safety").cloned())
            .unwrap_or_default()
    });
    view! {
        <Disclosure id="g2-company-safety" class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
                <span class="flex min-w-0 flex-1 flex-col gap-1">
                    <span class="flex flex-wrap items-center gap-2">
                        <span class="text-sm font-medium">{ta("traffic.companyTitle", &[("title", &tl("title"))])}</span>
                        <Pill status />
                    </span>
                    <small class="text-xs text-ink-muted">
                        {move || count("verifiedSteps")}
                        {move || policy_missing.get().then(|| view! {
                            " · "{legal.gate0_link(|| tl("policyField"))}
                        })}
                    </small>
                    <progress
                        class="h-1 w-48 overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink"
                        max=move || data.with(|data| data.legal.total.max(1)).to_string()
                        value=move || data.with(|data| data.legal.done).to_string()
                        aria-label=t("traffic.progress")></progress>
                </span>
                {move || {
                    let url = policy.get();
                    if url.is_empty() {
                        view! { <span class="text-xs text-ink-muted">{tl("noPolicy")}</span> }.into_any()
                    } else {
                        view! {
                            <a href=url target="_blank" rel="noopener noreferrer"
                                class="text-xs font-medium text-ink underline-offset-2 hover:underline">{tl("openPolicy")}</a>
                        }
                        .into_any()
                    }
                }}
            </summary>
            <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
                {move || failure().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <Scope legal />
                <AiReview legal />
                <Disclosure preference="legal-block:LegalBlock:2" open=true class_name="flex flex-col gap-4">
                    <summary class="cursor-pointer text-sm font-medium">{move || count("allItems")}</summary>
                    <div class="mt-3 flex flex-col gap-4">
                        <For each=move || sections.get() key=|title| title.clone() let:title>
                            <Section legal title />
                        </For>
                    </div>
                </Disclosure>
                <RelatedSettings project rows=related />
            </div>
        </Disclosure>
    }
}

/// «Применимое законодательство»: the chips follow the saved scope; a confirmed
/// choice saves every change, until then «Подтвердить» saves it.
#[component]
fn Scope(legal: Legal) -> impl IntoView {
    let data = legal.data;
    let saved = Memo::new(move |_| data.with(|data| data.legal.jurisdictions.clone()));
    let chips = RwSignal::new(saved.get_untracked());
    Effect::new(move |_| chips.set(saved.get()));
    let explicit = Memo::new(move |_| data.with(|data| data.legal.explicit));
    let question = Memo::new(move |_| data.with(|data| data.legal.pending_question));
    let agreement = Memo::new(move |_| data.with(|data| data.legal.agreement_label));
    let hidden = Memo::new(move |_| data.with(|data| data.legal.hidden.join(", ")));
    let toggle = move |chip| {
        let next = toggle_jurisdiction(&chips.get_untracked(), chip);
        chips.set(next.clone());
        if explicit.get_untracked() && !next.is_empty() {
            legal.save_scope(next);
        }
    };
    let chip = move |chip: Jurisdiction| {
        view! {
            <label title=tl(&format!("laws.{}", chip.as_str()))
                class="flex items-center gap-1.5 rounded-full border border-line px-3 py-1 text-xs">
                <input type="checkbox" prop:checked=move || chips.with(|chips| chips.contains(&chip))
                    disabled=move || legal.busy() on:change=move |_| toggle(chip) />
                {tl(&format!("jurisdictions.{}", chip.as_str()))}
            </label>
        }
    };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <fieldset class="flex flex-wrap items-center gap-2">
                <legend class="mb-1 text-sm font-semibold">{tl("scope")}</legend>
                {JURISDICTIONS.map(chip).collect_view()}
                {move || (!explicit.get()).then(|| view! {
                    <button type="button" class=BUTTON
                        disabled=move || legal.busy() || chips.with(Vec::is_empty)
                        on:click=move |_| legal.save_scope(chips.get_untracked())>{tl("confirm")}</button>
                })}
            </fieldset>
            <p class="text-sm">
                {move || if explicit.get() { format!("{}.", saved.with(|s| laws(s))) } else { tl("defaultScope") }}
            </p>
            {move || question.get().map(|question| {
                let label = format!("startingPoint.platform.questions.{}.label", question.as_str());
                view! {
                    <p class="text-xs text-ink-muted">{tl("clarify")}" "{legal.gate0_link(move || t(&label))}</p>
                }
            })}
            {move || agreement.get().map(|label| {
                let key = match label.as_str() {
                    "unknown" => "unknown_rules",
                    key => key,
                };
                let label = t(&format!("startingPoint.platform.labels.{key}"));
                view! {
                    <p class="text-xs text-ink-muted">
                        {tla("agreement", &[("label", &label)])}" "{legal.gate0_link(|| tl("agreementLink"))}
                    </p>
                }
            })}
            {move || Some(hidden.get()).filter(|names| !names.is_empty()).map(|names| view! {
                <p class="text-xs text-ink-muted">{tla("hidden", &[("names", &names)])}</p>
            })}
        </section>
    }
}

/// «Проверка сайта и документов»: the state line and what the AI checks. The
/// review itself does not exist yet, so «ИИ» stays disabled.
#[component]
fn AiReview(legal: Legal) -> impl IntoView {
    let data = legal.data;
    let site = Memo::new(move |_| data.with(|data| data.legal.site_https));
    let status = move || {
        data.with(|data| match &data.legal.checked_at {
            _ if !data.legal.site_https => tl("ai.noSite"),
            Some(at) => tla("ai.lastCheck", &[("at", &local_time(at))]),
            None => tl("ai.start"),
        })
    };
    let lines = Memo::new(move |_| {
        data.with(|data| {
            let legal = &data.legal;
            let mut lines = Vec::new();
            if !legal.ai_documents.is_empty() {
                lines.push(tla(
                    "ai.documents",
                    &[
                        ("docs", &legal.ai_documents.join(", ")),
                        ("laws", &laws(&legal.jurisdictions)),
                    ],
                ));
            }
            lines.extend(["forms", "cookies", "services"].map(|key| tl(&format!("ai.{key}"))));
            if !legal.ai_duties.is_empty() {
                lines.push(tla("ai.duties", &[("duties", &legal.ai_duties.join("; "))]));
            }
            lines
        })
    });
    let passport = format!("/projects/{}/passport", legal.project);
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <h5 class="text-sm font-semibold">{tl("ai.title")}</h5>
                <button type="button" class=BUTTON aria-label=tl("ai.runLabel") disabled>{tl("ai.run")}</button>
            </div>
            <p class="text-sm" role="status">{status}</p>
            {move || (!site.get()).then(|| view! {
                <div>
                    <A href=passport.clone()
                        attr:class="rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 inline-block border-line">
                        {tl("ai.openSite")}
                    </A>
                </div>
            })}
            <Disclosure preference="legal-block:AiReview" class_name="text-sm">
                <summary class=HOW>{tl("ai.what")}</summary>
                <ul class="mt-2 flex list-disc flex-col gap-1 pl-5">
                    {move || lines.get().into_iter().map(|line| view! { <li>{line}</li> }).collect_view()}
                </ul>
                <p class="mt-2 text-xs text-ink-muted">{tl("ai.note")}</p>
            </Disclosure>
        </section>
    }
}

#[component]
fn Section(legal: Legal, title: String) -> impl IntoView {
    let found = StoredValue::new(title.clone());
    let numbered = latest(move || {
        legal.data.with(|data| {
            let mut sections = data.legal.sections.iter().enumerate();
            found.with_value(|title| {
                sections
                    .find(|(_, section)| section.title == *title)
                    .map(|(at, section)| (at + 1, section.clone()))
            })
        })
    });
    let number = Memo::new(move |_| numbered.with(|(number, _)| *number));
    let section: Memo<LegalSection> = Memo::new(move |_| numbered.with(|(_, s)| s.clone()));
    let progress = move || {
        section.with(|section| {
            translate(
                if section.verified {
                    "traffic.verifiedSectionSteps"
                } else {
                    "traffic.sectionSteps"
                },
                Options {
                    count: Some(section.total as f64),
                    args: &[("done", &section.done.to_string())],
                    ..Default::default()
                },
            )
        })
    };
    let steps = Memo::new(move |_| {
        section.with(|section| {
            let ids = section.steps.iter().map(|step| step.id.clone());
            ids.collect::<Vec<_>>()
        })
    });
    view! {
        <section class="flex flex-col gap-2">
            <header class="flex flex-wrap items-center gap-2">
                <h4 class="text-sm font-semibold">{number}". "{title}</h4>
                <small class="text-xs text-ink-muted">{progress}</small>
                <Pill status=Signal::derive(move || section.with(|s| s.status)) />
            </header>
            <ol class="flex flex-col gap-2">
                <For each=move || steps.get() key=|id| id.clone() let:id>
                    <Step legal section number id />
                </For>
            </ol>
        </section>
    }
}

/// The badge of a step; a reviewed or unneeded one has none.
fn step_pill(state: StepState, label: Option<&'static str>) -> AnyView {
    let status = match state {
        StepState::Review | StepState::NotNeeded => return ().into_any(),
        StepState::NeedsCheck => {
            return view! {
                <span class="shrink-0 rounded-full border border-status-work/40 px-2 py-0.5 text-xs font-medium text-status-work">
                    {t("traffic.needsCheck")}
                </span>
            }
            .into_any();
        }
        StepState::NotStarted => ServiceStatus::NotStarted,
        StepState::InProgress => ServiceStatus::InProgress,
        StepState::Ready => ServiceStatus::Ready,
        StepState::Problem => ServiceStatus::Problem,
        StepState::Recheck => ServiceStatus::Recheck,
    };
    match label {
        Some(label) => view! { <Pill status label=tl(label) /> }.into_any(),
        None => view! { <Pill status /> }.into_any(),
    }
}

#[component]
fn Step(
    legal: Legal,
    section: Memo<LegalSection>,
    number: Memo<usize>,
    id: String,
) -> impl IntoView {
    let anchor = format!("g2-company-safety-{id}");
    let id = StoredValue::new(id);
    let step = latest(move || {
        section.with(|s| id.with_value(|id| s.steps.iter().find(|step| step.id == *id).cloned()))
    });
    let index = Memo::new(move |_| {
        section
            .with(|s| id.with_value(|id| s.steps.iter().position(|step| step.id == *id)))
            .unwrap_or_default()
    });
    let badge = Memo::new(move |_| step.with(|s| (s.state, pending_label(s))));
    let what = Memo::new(move |_| step.with(|s| s.what.clone()));
    let kind = Memo::new(move |_| step.with(|s| s.kind));
    let required = Memo::new(move |_| step.with(|s| !s.requirements.is_empty()));
    view! {
        <li id=anchor class="rounded-lg border border-line px-4 py-3">
            <div class="flex items-start gap-3">
                <span class="w-8 shrink-0 text-xs font-semibold text-ink-muted">
                    {move || format!("{}.{}", number.get(), index.get() + 1)}
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span class="text-sm font-medium">{move || step.with(|s| s.title.clone())}</span>
                        {move || { let (state, label) = badge.get(); step_pill(state, label) }}
                    </div>
                    {move || Some(what.get()).filter(|what| !what.is_empty()).map(|what| view! {
                        <p class="text-sm text-ink-muted">{what}</p>
                    })}
                    <Guide legal step />
                    {move || match kind.get() {
                        LegalStepKind::Scope => view! {
                            <p class="text-xs text-ink-muted">{tl("scopeNote")}</p>
                        }.into_any(),
                        LegalStepKind::Https => https_context(step),
                        LegalStepKind::Policy => view! { <Policy legal step id /> }.into_any(),
                        LegalStepKind::Check => done_button(legal, step, id),
                        LegalStepKind::Manual => view! { <Manual legal step id /> }.into_any(),
                        LegalStepKind::Result => view! { <TestLead legal step id /> }.into_any(),
                        LegalStepKind::Page => view! { <Document legal step /> }.into_any(),
                        LegalStepKind::Cookie => view! {
                            {move || step.with(|s| s.gate1_card).map(|card| view! {
                                <p class="text-xs text-ink-muted">{legal.gate1_link(card)}</p>
                            })}
                            <p class="text-sm">{tl("cookie")}</p>
                        }.into_any(),
                    }}
                    {move || required.get().then(|| view! { <Requirements legal step id /> })}
                </div>
            </div>
        </li>
    }
}

#[component]
fn Guide(legal: Legal, step: Memo<LegalStep>) -> impl IntoView {
    let project = legal.project;
    let service = StoredValue::new("company-safety".to_owned());
    let parts = Memo::new(move |_| step.with(|s| s.guide.clone()));
    let source = Memo::new(move |_| step.with(|s| s.source_url.clone()));
    view! {
        <Disclosure preference="legal-block:LegalStepGuide" class_name="text-sm">
            <summary class=HOW>{t("traffic.how")}</summary>
            <ol class="mt-2 flex list-decimal flex-col gap-1 pl-5">
                {move || parts.get().into_iter().map(|part| {
                    let links = part.links.into_iter()
                        .map(|link| view! { <GuideLink link service project /> })
                        .collect_view();
                    view! { <li>{part.text}" "{links}</li> }
                }).collect_view()}
            </ol>
            {move || Some(source.get()).filter(|url| !url.is_empty()).map(|url| view! {
                <a href=url target="_blank" rel="noopener noreferrer" class="mt-1 inline-block text-xs underline">
                    {t("traffic.help")}
                </a>
            })}
        </Disclosure>
    }
}

fn done_button(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> AnyView {
    let done = Memo::new(move |_| step.with(|s| s.result == Some(StepResult::Done)));
    view! {
        <div>
            <button type="button" aria-pressed=move || done.get().to_string()
                disabled=move || legal.busy()
                on:click=move |_| legal.mark(id, (!done.get_untracked()).then_some(StepResult::Done))
                class=move || if done.get() { READY } else { BUTTON }>{t("traffic.done")}</button>
        </div>
    }
    .into_any()
}

fn https_context(step: Memo<LegalStep>) -> AnyView {
    let text = move || {
        let ready = step.with(|s| s.state == StepState::Ready);
        tl(if ready { "httpsDone" } else { "httpsNotDone" })
    };
    view! {
        <p class="text-xs text-ink-muted">{tl("httpsContext")}" "<strong class="text-ink">{text}</strong></p>
    }
    .into_any()
}

/// «URL политики из Gate 0», «Готово» and where to enter the address.
#[component]
fn Policy(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> impl IntoView {
    let url = Memo::new(move |_| legal.data.with(|data| data.legal.privacy_url.clone()));
    let missing = Memo::new(move |_| url.with(String::is_empty));
    view! {
        <p class="text-xs text-ink-muted">
            {tl("policyContext")}" "{move || address(url.get(), || tl("noPolicy"))}
        </p>
        {done_button(legal, step, id)}
        {move || missing.get().then(|| view! {
            <p class="text-xs text-status-work">
                {tl("policyHint")}" "{legal.gate0_link(|| tl("policyField"))}
            </p>
        })}
    }
}

/// A linked address, or a note that there is none.
fn address(url: String, none: impl Fn() -> String) -> AnyView {
    if url.is_empty() {
        view! { <strong class="text-ink">{none()}</strong> }.into_any()
    } else {
        let href = url.clone();
        view! {
            <a href=href target="_blank" rel="noopener noreferrer" class="text-ink underline">{url}</a>
        }
        .into_any()
    }
}

/// A duty that only a person can check.
#[component]
fn Manual(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> impl IntoView {
    let project = legal.project;
    let service = StoredValue::new("company-safety".to_owned());
    let done = Memo::new(move |_| step.with(|s| s.result == Some(StepResult::Done)));
    let action = Memo::new(move |_| step.with(|s| s.action.clone()));
    view! {
        <p class="text-sm">{move || tl(if done.get() { "manualDone" } else { "manualPending" })}</p>
        {move || (!done.get()).then(|| action.get()).flatten().map(|link| view! {
            <div><GuideLink link service project /></div>
        })}
        {done_button(legal, step, id)}
    }
}

/// «Работает» / «Не работает» of the test lead.
#[component]
fn TestLead(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> impl IntoView {
    let data = legal.data;
    let website = Memo::new(move |_| data.with(|data| data.website.clone()));
    let result = Memo::new(move |_| step.with(|s| s.result));
    let blocker = Memo::new(move |_| data.with(|data| test_blocker(&data.legal.sections)));
    let button = move |of: StepResult, key: &str, style: &'static str| {
        let pressed = move || result.get() == Some(of);
        let disabled = move || {
            legal.busy() || (of == StepResult::Done && !pressed() && blocker.with(Option::is_some))
        };
        view! {
            <button type="button" aria-pressed=move || pressed().to_string() disabled=disabled
                on:click=move |_| legal.mark(id, (result.get_untracked() != Some(of)).then_some(of))
                class=move || if pressed() { style } else { BUTTON }>{tl(key)}</button>
        }
    };
    let hint = move |blocker: TestBlocker| {
        let status = tl(&format!("blocker.{}", blocker.label));
        let text = tla(
            "testHint",
            &[
                ("n", &blocker.number),
                ("title", &blocker.title),
                ("status", &status),
            ],
        );
        let reveal = move |_| {
            let id = format!("g2-company-safety-{}", blocker.id);
            if let Some(element) = document().get_element_by_id(&id) {
                let options = web_sys::ScrollIntoViewOptions::new();
                options.set_behavior(web_sys::ScrollBehavior::Smooth);
                options.set_block(web_sys::ScrollLogicalPosition::Center);
                element.scroll_into_view_with_scroll_into_view_options(&options);
            }
        };
        view! {
            <p class="text-xs text-ink-muted">
                {text}" "
                <button type="button" class="underline underline-offset-2" on:click=reveal>
                    {tla("openStep", &[("n", &blocker.number)])}
                </button>
            </p>
        }
    };
    view! {
        <p class="text-xs text-ink-muted">
            {t("traffic.siteContext")}" "{move || address(website.get(), || t("traffic.noUrl"))}
        </p>
        <div class="flex flex-wrap gap-2">
            {button(StepResult::Done, "works", READY)}
            {button(StepResult::Failed, "broken", PROBLEM)}
        </div>
        {move || blocker.get().filter(|_| result.get() != Some(StepResult::Done)).map(hint)}
        {move || result.get().is_none().then(|| view! {
            <p class="text-xs text-ink-muted">{tl("testPending")}</p>
        })}
    }
}

fn marker_names(markers: &[Marker]) -> String {
    let names = markers
        .iter()
        .map(|m| tl(&format!("markers.{}", m.as_str())));
    names.collect::<Vec<_>>().join(", ")
}

/// A published document: its Gate 0 address, the state and the next action.
#[component]
fn Document(legal: Legal, step: Memo<LegalStep>) -> impl IntoView {
    let present = Memo::new(move |_| step.with(|s| s.page.is_some()));
    let card = Memo::new(move |_| step.with(|s| s.gate1_card));
    move || {
        if !present.get() {
            return None;
        }
        let page = latest(move || step.with(|s| s.page.clone()));
        let action = Memo::new(move |_| page.with(page_action));
        let action_label =
            move || page.with(|page| tl(&format!("actions.{}", page.state.as_str())));
        Some(view! {
            <p class="text-xs text-ink-muted">
                {move || card.get().map(|card| view! { {legal.gate1_link(card)}" · " })}
                {tl("address")}" "
                {legal.gate0_link(move || page.with(|page| tla("urlField", &[("name", &page.name)])))}
            </p>
            <p class="text-sm">{move || page.with(page_state_text)}</p>
            {move || match action.get()? {
                PageAction::Run => Some(view! {
                    <div>{legal.run_button(action_label)}</div>
                    {move || legal.check.error.get().map(|error| view! {
                        <p role="alert" class="text-xs text-status-problem">{error_message(&error)}</p>
                    })}
                }.into_any()),
                PageAction::Gate0 => Some(view! { <div>{legal.gate0_link(action_label)}</div> }.into_any()),
                PageAction::Open => Some(view! {
                    <div>
                        <a href=move || page.with(|page| page.url.clone()) target="_blank" rel="noopener noreferrer"
                            class=LINK>{action_label}" ↗"</a>
                    </div>
                }.into_any()),
            }}
        })
    }
}

fn page_state_text(page: &LegalPageView) -> String {
    let code = page.check.as_ref().and_then(|check| check.code);
    let code = code.map(|code| code.to_string()).unwrap_or_default();
    let total = page.markers.len().to_string();
    tla(
        &format!("states.{}", page_result_key(page)),
        &[
            ("name", &page.name),
            ("count", &total),
            ("code", &code),
            ("found", &page.found.len().to_string()),
            ("total", &total),
            ("missing", &marker_names(&page.missing)),
        ],
    )
}

/// «Подробности»: the laws, the page check with its markers and the manual
/// confirmation, or what to check by hand.
#[component]
fn Requirements(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> impl IntoView {
    let requirements = Memo::new(move |_| step.with(|s| s.requirements.clone()));
    let page = Memo::new(move |_| step.with(|s| s.page.is_some()));
    let check = Memo::new(move |_| {
        step.with(|s| {
            (s.kind == LegalStepKind::Manual && !s.check.is_empty()).then(|| s.check.clone())
        })
    });
    let laws = move || {
        let law = |r: guru_contracts::LegalRequirement| {
            let source = (!r.source.is_empty()).then(|| view! {
                <a href=r.source target="_blank" rel="noopener noreferrer" class=LINK>{tl("source")}</a>
            });
            view! {
                <li>
                    <strong>{tl(&format!("jurisdictions.{}", r.jurisdiction.as_str()))}"."</strong>
                    " "{r.law}" "{source}
                </li>
            }
        };
        requirements.get().into_iter().map(law).collect_view()
    };
    view! {
        <Disclosure preference="legal-block:LegalRequirements" class_name="text-sm">
            <summary class=HOW>{tl("details")}</summary>
            <div class="mt-2 flex flex-col gap-2">
                <h6 class="text-xs font-semibold">{tl("requirements")}</h6>
                <ul class="flex list-disc flex-col gap-1 pl-5">{laws}</ul>
                {move || page.get().then(|| view! { <PageCheck legal step id /> })}
                {move || check.get().map(|check| view! {
                    <h6 class="text-xs font-semibold">{tl("whatToCheck")}</h6>
                    <p>{check}</p>
                })}
            </div>
        </Disclosure>
    }
}

#[component]
fn PageCheck(legal: Legal, step: Memo<LegalStep>, id: StoredValue<String>) -> impl IntoView {
    let page = latest(move || step.with(|s| s.page.clone()));
    let line = move || {
        page.with(|page| {
            let check = page.check.as_ref();
            let url = if page.url.is_empty() {
                tl("noAddress")
            } else {
                page.url.clone()
            };
            let checked = check.map_or_else(|| tl("checkNever"), |c| local_time(&c.checked_at));
            let code = check.and_then(|check| check.code);
            let code = code.map(|code| code.to_string()).unwrap_or_default();
            let answer = tla(
                &format!("answer.{}", check_answer(page)),
                &[("code", &code)],
            );
            tla(
                "pageCheckLine",
                &[("url", &url), ("checked", &checked), ("answer", &answer)],
            )
        })
    };
    let markers = Memo::new(move |_| page.with(|page| (page.markers.clone(), page.found.clone())));
    let marker_list = move || {
        markers.with(|(markers, found)| {
            let row = |marker: &Marker| {
                let there = found.contains(marker);
                view! {
                    <li data-found=there.to_string()>
                        {if there { "✓" } else { "—" }}" "{tl(&format!("markers.{}", marker.as_str()))}
                    </li>
                }
            };
            (!markers.is_empty()).then(|| view! {
                <ul class="flex flex-col gap-0.5">{markers.iter().map(row).collect_view()}</ul>
            })
        })
    };
    let rerun = Memo::new(move |_| page.with(|page| !page.url.is_empty() && page.same_host));
    let confirm = Memo::new(move |_| page.with(|page| page.can_confirm));
    let confirm_label = move || {
        page.with(|page| {
            tl(match (page.manual, page.service_contract) {
                (true, _) => "unconfirm",
                (false, true) => "confirmContract",
                (false, false) => "confirmManual",
            })
        })
    };
    view! {
        <h6 class="text-xs font-semibold">{tl("pageCheck")}</h6>
        <p>{line}</p>
        {marker_list}
        <p class="text-xs text-ink-muted">{tl("markerNote")}</p>
        {move || rerun.get().then(|| view! { <div>{legal.run_button(|| tl("rerun"))}</div> })}
        {move || confirm.get().then(|| view! {
            <div>
                <button type="button" class=BUTTON disabled=move || legal.busy()
                    on:click=move |_| {
                        let manual = page.with_untracked(|page| page.manual);
                        legal.mark(id, (!manual).then_some(StepResult::Done));
                    }>{confirm_label}</button>
            </div>
        })}
    }
}
