//! A company service: header, numbered sections and steps with their marks.
//! Port of `ServiceBlock` and `StepItem` in `gate2-page.tsx`. A service that is
//! «Не требуется» is not shown, so those branches of React are not needed here.

use guru_contracts::{
    MetrikaField, Review, ServiceLink, ServiceSection, ServiceStatus, ServiceStep,
    ServiceStepInput, StepResult, StepState, TrafficReadiness, TrafficService, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::{prelude::*, wasm_bindgen::JsCast};

use super::guide::{MarkdownGuide, direct_passport_evidence, direct_personal_guide};
use super::metrika::{MetrikaHtml, MetrikaValue, PrimaryGoal};
use super::page_goals::PageGoals;
use super::save::Save;
use super::step_editor::{StepEditor, StepFieldInputs};
use super::ui::{GuideLink, Pill, RelatedSettings};
use super::view::{
    current_step, review_buttons, section_anchor, step_anchor, step_number, step_offset,
    step_title, step_title_anchor,
};
use super::vk_field::{VkCatalogFields, VkFieldInput};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate};

const DIRECT: &str = "company-yandex-direct";
const METRIKA: &str = "company-yandex-metrika";

/// The latest value; the last one while a removed item is being unmounted.
pub(crate) fn latest<T: Clone + PartialEq + Send + Sync + 'static>(
    find: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<T> {
    Memo::new(move |previous: Option<&T>| {
        find()
            .or_else(|| previous.cloned())
            .expect("mounted with its data")
    })
}

/// What the parts of one service share.
#[derive(Clone, Copy)]
struct Service {
    project: Uuid,
    id: StoredValue<String>,
    data: Memo<TrafficReadiness>,
    service: Memo<TrafficService>,
    save: Save,
}

impl Service {
    /// The answer replaces the whole checklist; the marks change only with it.
    fn mark(self, step: StoredValue<String>, result: Option<StepResult>) {
        let (project, service, step) = (self.project, self.id.get_value(), step.get_value());
        let body = ServiceStepInput { result };
        self.save.run(
            async move |api| api.set_service_step(project, &service, &step, &body).await,
            || {},
        );
    }
}

#[component]
pub fn ServiceBlock(
    project: Uuid,
    data: Memo<TrafficReadiness>,
    id: &'static str,
    #[prop(optional)] readiness_on_right: bool,
) -> impl IntoView {
    let service = latest(move || {
        data.with(|data| {
            data.services
                .iter()
                .find(|service| service.id == id)
                .cloned()
        })
    });
    let block = Service {
        project,
        id: StoredValue::new(id.to_owned()),
        data,
        service,
        save: Save::new(project),
    };
    let status = Signal::derive(move || service.with(|s| s.status));
    let editable = Memo::new(move |_| service.with(|s| s.editable));
    // «Изменить» → the step editor; «Готово» back.
    let editing = RwSignal::new(false);
    let edit = move |event: web_sys::MouseEvent| {
        event.prevent_default();
        editing.update(|editing| *editing = !*editing);
        let button = event_target::<web_sys::Element>(&event);
        let card = button.closest("details").ok().flatten();
        if let Some(card) =
            card.and_then(|card| card.dyn_into::<web_sys::HtmlDetailsElement>().ok())
        {
            card.set_open(true);
        }
    };
    let title = move || service.with(|s| ta("traffic.companyTitle", &[("title", &s.title)]));
    let ready = move || {
        service.with(|s| {
            if s.count_sections {
                s.sections_ready
            } else {
                s.done
            }
        })
    };
    let total = move || {
        service.with(|s| {
            if s.count_sections {
                s.sections_total.max(1)
            } else {
                s.total
            }
        })
    };
    let link = Memo::new(move |_| {
        service.with(|s| {
            let label = if s.open_label.is_empty() {
                t("traffic.openService")
            } else {
                s.open_label.clone()
            };
            (!s.service_url.is_empty()).then(|| (s.service_url.clone(), label))
        })
    });
    view! {
        <Disclosure id=format!("g2-{id}") class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
                <span class=if readiness_on_right {
                    "flex min-w-0 flex-1 flex-col gap-1 basis-40"
                } else {
                    "flex min-w-0 flex-1 flex-col gap-1"
                }>
                    <span class="flex flex-wrap items-center gap-2">
                        <span class="text-sm font-medium">{title}</span>
                        {(!readiness_on_right).then(|| view! { <Pill status /> })}
                    </span>
                    <ProgressText block />
                    <progress
                        class="h-1 w-48 max-w-full overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink"
                        max=move || total().to_string() value=move || ready().to_string()
                        aria-label=t("traffic.progress")></progress>
                </span>
                <span class="ml-auto flex max-w-full flex-wrap items-center justify-end gap-x-5 gap-y-2">
                    {move || link.get().map(|(href, label)| view! {
                        <a href=href target="_blank" rel="noopener noreferrer"
                            class="text-xs font-medium text-ink underline-offset-2 hover:underline">{label}</a>
                    })}
                    {move || editable.get().then(|| view! {
                        <button type="button" class="text-sm font-semibold hover:underline" on:click=edit>
                            {move || t(if editing.get() { "traffic.editor.done" } else { "traffic.editor.edit" })}
                        </button>
                    })}
                    {readiness_on_right.then(|| view! { <Pill status /> })}
                </span>
            </summary>
            <Details block editing=editing.read_only() />
        </Disclosure>
    }
}

/// «N из M шагов» or «N из M разделов готово · K не требуется».
#[component]
fn ProgressText(block: Service) -> impl IntoView {
    let count = |key: &str, done: u64, total: u64| {
        ta(
            &format!("traffic.{key}"),
            &[("done", &done.to_string()), ("total", &total.to_string())],
        )
    };
    let service = block.service;
    let progress = move || {
        service.with(|s| {
            if s.count_sections {
                count("sectionsReady", s.sections_ready, s.sections_total)
            } else if s.verified {
                count("verifiedSteps", s.done, s.total)
            } else {
                count("steps", s.done, s.total)
            }
        })
    };
    let skipped = move || {
        service.with(|s| {
            (s.count_sections && s.sections_not_needed > 0).then(|| {
                ta(
                    "traffic.sectionsNotNeeded",
                    &[("count", &s.sections_not_needed.to_string())],
                )
            })
        })
    };
    let missing = move || {
        (service.with(|s| s.verified) && block.data.with(|data| data.crm.is_empty()))
            .then(|| format!(" · {}", t("traffic.crmMissing")))
    };
    view! { <small class="text-xs text-ink-muted">{progress}{skipped}{missing}</small> }
}

#[component]
fn Details(block: Service, editing: ReadSignal<bool>) -> impl IntoView {
    let Service { service, data, .. } = block;
    let notice = Memo::new(move |_| service.with(|s| s.notice.clone()));
    let sections = Memo::new(move |_| service.with(|s| s.sections.len()));
    let related = Signal::derive(move || {
        data.with(|data| {
            block
                .id
                .with_value(|id| data.related.get(id).cloned())
                .unwrap_or_default()
        })
    });
    view! {
        <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
            {move || Some(notice.get()).filter(|text| !text.is_empty()).map(|text| view! {
                <p class="text-xs text-ink-muted">{text}</p>
            })}
            {move || block.save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || if editing.get() {
                view! { <StepEditor project=block.project id=block.id data service /> }.into_any()
            } else {
                view! {
                    <For each=move || 0..sections.get() key=|at| *at let:at><Section block at /></For>
                    <RelatedSettings project=block.project rows=related />
                }
                .into_any()
            }}
        </div>
    }
}

/// «N из M шагов» of a section; checked steps are «Проверено N из M шагов».
fn section_steps(section: &ServiceSection) -> String {
    let verified = section
        .steps
        .iter()
        .any(|step| step.needs_crm || !step.ok_label.is_empty());
    translate(
        if verified {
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
}

#[component]
fn Section(block: Service, at: usize) -> impl IntoView {
    let service = block.service;
    let section = latest(move || service.with(|s| s.sections.get(at).cloned()));
    let sectioned = Memo::new(move |_| service.with(|s| s.sectioned));
    let title = Memo::new(move |_| section.with(|s| s.title.clone()));
    let purpose = Memo::new(move |_| section.with(|s| s.purpose.clone()));
    let heading = move || {
        if !sectioned.get() {
            return Some(title.get())
                .filter(|title| !title.is_empty())
                .map(|title| view! { <h4 class="text-sm font-semibold">{title}</h4> }.into_any());
        }
        let id = block.id.with_value(|id| section_anchor(id, at + 1));
        Some(
            view! {
                <header id=id class="flex flex-col gap-0.5">
                    <div class="flex flex-wrap items-center gap-2">
                        <h4 class="text-sm font-semibold">{at + 1}". "{title}</h4>
                        <small class="text-xs text-ink-muted">{move || section.with(section_steps)}</small>
                        <Pill status=Signal::derive(move || section.with(|s| s.status)) />
                    </div>
                    {move || Some(purpose.get()).filter(|text| !text.is_empty()).map(|text| view! {
                        <p class="text-xs text-ink-muted">{text}</p>
                    })}
                </header>
            }
            .into_any(),
        )
    };
    let primary_goal = Memo::new(move |_| {
        block.id.with_value(|id| id == METRIKA)
            && section.with(|s| s.steps.iter().any(|step| step.id == "s311"))
    });
    let catalog =
        Memo::new(move |_| section.with(|s| s.steps.iter().any(|step| step.id == "sync_admin")));
    let steps = Memo::new(move |_| {
        section.with(|s| {
            s.steps
                .iter()
                .map(|step| step.id.clone())
                .collect::<Vec<_>>()
        })
    });
    view! {
        <section class="flex flex-col gap-2">
            {heading}
            {move || catalog.get().then(|| view! { <VkCatalogFields project=block.project data=block.data /> })}
            {move || primary_goal.get().then(|| view! { <PrimaryGoal project=block.project data=block.data /> })}
            <ol class="flex flex-col gap-2">
                <For each=move || steps.get() key=|id| id.clone() let:id>
                    <Subsection section id=id.clone() />
                    <Step block section at id />
                </For>
            </ol>
        </section>
    }
}

/// The title of a sub-group («3.1. Основные конверсии») above its first step.
#[component]
fn Subsection(section: Memo<ServiceSection>, id: String) -> impl IntoView {
    let title = Memo::new(move |_| {
        section.with(|section| {
            let found = section.subsections.iter().find(|sub| sub.first_step == id);
            found.map(|sub| sub.title.clone())
        })
    });
    move || {
        title.get().map(|title| {
            view! { <li class="mt-2"><h5 class="text-sm font-semibold">{title}</h5></li> }
        })
    }
}

/// A step's badge: «Требует проверки» when it waits for Gate 0.
fn step_pill(state: StepState) -> AnyView {
    let status = match state {
        StepState::NeedsCheck | StepState::Review => {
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
        StepState::NotNeeded => ServiceStatus::NotNeeded,
        StepState::Recheck => ServiceStatus::Recheck,
    };
    view! { <Pill status /> }.into_any()
}

#[component]
fn Step(block: Service, section: Memo<ServiceSection>, at: usize, id: String) -> impl IntoView {
    let Service {
        project,
        data,
        service,
        save,
        ..
    } = block;
    let pending = save.pending;
    let service_id = block.id.get_value();
    let anchor = step_anchor(&service_id, &id);
    let title_anchor = step_title_anchor(&service_id, &id);
    let direct = service_id == DIRECT && matches!(id.as_str(), "s11" | "s12");
    let personal = direct && id == "s12";
    let preference = format!("instructions:{id}");
    let id = StoredValue::new(id);
    let step = latest(move || {
        section.with(|s| id.with_value(|id| s.steps.iter().find(|step| step.id == *id).cloned()))
    });
    let number = Memo::new(move |_| {
        let index = section.with(|s| {
            id.with_value(|id| s.steps.iter().position(|step| step.id == *id))
                .unwrap_or_default()
        });
        service.with(|s| {
            let index = if s.sectioned {
                index
            } else {
                step_offset(s, at) + index
            };
            step.with(|step| step_number(s.sectioned, at, index, &step.number))
        })
    });
    let plain = Memo::new(move |_| service.with(|s| !s.sectioned));
    let title = Memo::new(move |_| step.with(|s| step_title(s).to_owned()));
    let description = Memo::new(move |_| {
        step.with(|s| (!s.title.is_empty() && !s.what.is_empty()).then(|| s.what.clone()))
    });
    let state = Memo::new(move |_| step.with(|s| s.state));
    let done = Memo::new(move |_| step.with(|s| s.result == Some(StepResult::Done)));
    let passport = Memo::new(move |_| data.with(|data| data.direct_passport.clone()));
    let metrika = Memo::new(move |_| step.with(|s| s.field));
    let company_metrika = block.id.with_value(|id| id == METRIKA);
    let page_goals = company_metrika && id.with_value(|id| id == "s332");
    let html =
        Memo::new(move |_| company_metrika && metrika.get() == Some(MetrikaField::CounterCheck));
    let vk_field = Memo::new(move |_| step.with(|s| s.vk_field));
    let open = Memo::new(move |_| {
        service.with(|s| id.with_value(|id| current_step(s) == Some(id.as_str())))
    });
    let shown = RwSignal::new(false);
    view! {
        <li id=anchor class="rounded-lg border border-line px-4 py-3">
            <div class="flex items-start gap-3">
                {move || plain.get().then(|| view! {
                    <input type="checkbox" class="mt-1" prop:checked=move || done.get()
                        disabled=move || pending.get()
                        aria-label=move || ta("traffic.stepLabel", &[("n", &number.get()), ("title", &title.get())])
                        on:change=move |event| {
                            let checked = event_target_checked(&event);
                            // Controlled: the box changes with the server's answer.
                            event_target::<web_sys::HtmlInputElement>(&event).set_checked(done.get_untracked());
                            block.mark(id, checked.then_some(StepResult::Done));
                        } />
                })}
                <span class="w-8 shrink-0 text-xs font-semibold text-ink-muted">{number}</span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <div id=title_anchor class="flex flex-wrap items-center justify-between gap-2">
                        <span class="text-sm font-medium">{title}</span>
                        {move || (!plain.get()).then(|| step_pill(state.get()))}
                    </div>
                    {move || description.get().map(|text| view! { <p class="text-sm text-ink-muted">{text}</p> })}
                    {move || direct.then(|| passport.with(|proof| direct_passport_evidence(project, proof, personal)))}
                    <Disclosure preference=preference open=open class_name="text-sm"
                        on_toggle=Callback::new(move |open: bool| if open && !shown.get_untracked() { shown.set(true) })>
                        <summary class="cursor-pointer text-xs font-medium text-ink-muted">{t("traffic.how")}</summary>
                        <Guide block step id personal shown=Signal::derive(move || shown.get() || open.get()) />
                    </Disclosure>
                    <Prerequisites block step />
                    <StepFieldInputs project service=block.id step />
                    {move || metrika.get().map(|field| view! { <MetrikaValue project field data /> })}
                    {page_goals.then(|| view! { <PageGoals project /> })}
                    {move || html.get().then(|| view! { <MetrikaHtml data /> })}
                    {move || vk_field.get().map(|field| view! { <VkFieldInput project field data /> })}
                    {move || (!plain.get()).then(|| view! { <Marks block step id direct personal /> })}
                </div>
            </div>
        </li>
    }
}

/// «Как сделать»: the Direct access guide, the Markdown guide, the written parts
/// or the plain texts, then the links.
#[component]
fn Guide(
    block: Service,
    step: Memo<ServiceStep>,
    id: StoredValue<String>,
    personal: bool,
    #[prop(into)] shown: Signal<bool>,
) -> impl IntoView {
    let Service { project, data, .. } = block;
    let service = block.id;
    let website = Signal::derive(move || data.with(|data| data.website.clone()));
    let access = Memo::new(move |_| data.with(|data| data.direct_passport.personal));
    let markdown = Memo::new(move |_| step.with(|s| s.markdown));
    let texts = Memo::new(move |_| {
        step.with(|s| {
            [
                ("where", &s.r#where),
                ("check", &s.check),
                ("troubleshooting", &s.troubleshooting),
                ("reconciliation", &s.reconciliation),
            ]
            .into_iter()
            .filter(|(_, text)| !text.is_empty())
            .map(|(key, text)| (key, text.clone()))
            .collect::<Vec<_>>()
        })
    });
    let parts = Memo::new(move |_| step.with(|s| s.guide.clone()));
    let links = Memo::new(move |_| step.with(|s| (s.links.clone(), s.source_url.clone())));
    let link = move |link: ServiceLink| view! { <GuideLink link service project /> };
    let body = move || {
        if personal {
            return direct_personal_guide(access.get());
        }
        if markdown.get() {
            return (move || {
                shown
                    .get()
                    .then(|| view! { <MarkdownGuide service step=id project website /> })
            })
            .into_any();
        }
        let parts = parts.get();
        if !parts.is_empty() {
            let part = |part: guru_contracts::ServiceGuidePart| {
                let links = part.links.into_iter().map(link).collect_view();
                view! { <p class="text-sm">{part.text}" "{links}</p> }
            };
            return parts.into_iter().map(part).collect_view().into_any();
        }
        let text = |(key, text): (&str, String)| {
            view! {
                <div>
                    <p class="text-xs font-medium text-ink-muted">{t(&format!("traffic.guide.{key}"))}</p>
                    <p class="text-sm">{text}</p>
                </div>
            }
        };
        texts.get().into_iter().map(text).collect_view().into_any()
    };
    let footer = move || {
        let (links, source) = links.get();
        (!links.is_empty() || !source.is_empty()).then(|| {
            view! {
                <p class="flex flex-wrap gap-x-3 gap-y-1">
                    {links.into_iter().map(link).collect_view()}
                    {(!source.is_empty()).then(|| view! {
                        <a href=source target="_blank" rel="noopener noreferrer"
                            class="text-xs underline underline-offset-2">{t("traffic.help")}</a>
                    })}
                </p>
            }
        })
    };
    view! { <div class="mt-2 flex flex-col gap-2">{body}{footer}</div> }
}

/// «CRM из Gate 0» and «Адрес сайта из Gate 0» of a step.
#[component]
fn Prerequisites(block: Service, step: Memo<ServiceStep>) -> impl IntoView {
    let Service { project, data, .. } = block;
    let needs_crm = Memo::new(move |_| step.with(|s| s.needs_crm));
    let site = Memo::new(move |_| step.with(|s| s.site_context));
    let crm = Memo::new(move |_| data.with(|data| data.crm.clone()));
    let website = Memo::new(move |_| data.with(|data| data.website.clone()));
    let crm_link = move || {
        let link = ServiceLink {
            label: t("traffic.crmLink"),
            passport: false,
            gate0_marketing: true,
            gate0_platform: false,
            site_check: false,
            href: None,
            service: None,
            step: None,
        };
        view! { <GuideLink link service=block.id project /> }
    };
    view! {
        {move || needs_crm.get().then(|| {
            let crm = crm.get();
            let missing = crm.is_empty();
            view! {
                <p class="text-xs text-ink-muted">
                    {t("traffic.crmContext")}" "
                    <strong class="text-ink">{if missing { t("traffic.crmNone") } else { crm }}</strong>
                </p>
                {missing.then(|| view! {
                    <p class="text-xs text-status-work">{t("traffic.crmHint")}" "{crm_link()}</p>
                })}
            }
        })}
        {move || site.get().then(|| {
            let website = website.get();
            let href = website.clone();
            let address = if website.is_empty() {
                view! { <strong class="text-ink">{t("traffic.noUrl")}</strong> }.into_any()
            } else {
                view! {
                    <a href=href target="_blank" rel="noopener noreferrer" class="text-ink underline">{website}</a>
                }
                .into_any()
            };
            view! { <p class="text-xs text-ink-muted">{t("traffic.siteContext")}" "{address}</p> }
        })}
    }
}

const fn pressed_style(result: StepResult) -> &'static str {
    match result {
        StepResult::Done => "border-status-ready/40 text-status-ready",
        StepResult::Review => "border-status-work/40 text-status-work",
        StepResult::Failed => "border-status-problem/40 text-status-problem",
        StepResult::NotNeeded => "border-line text-ink-faint",
    }
}

/// The marks of a step in a numbered section: the outcome («Заявка получена»),
/// the review buttons with their hint, or «Готово».
#[component]
fn Marks(
    block: Service,
    step: Memo<ServiceStep>,
    id: StoredValue<String>,
    direct: bool,
    personal: bool,
) -> impl IntoView {
    let result = Memo::new(move |_| step.with(|s| s.result));
    let review = Memo::new(move |_| step.with(|s| s.review));
    let can_pass = Memo::new(move |_| step.with(|s| s.can_pass));
    let hint = Memo::new(move |_| step.with(|s| s.hint.clone().filter(|text| !text.is_empty())));
    let outcome = Memo::new(move |_| {
        step.with(|s| (!s.ok_label.is_empty()).then(|| (s.ok_label.clone(), s.fail_label.clone())))
    });
    // The passport's proof decides about the Direct access.
    let decided = Memo::new(move |_| {
        use guru_contracts::DirectPassportStatus::Confirmed;
        personal
            || direct
                && block
                    .data
                    .with(|data| data.direct_passport.cabinet == Confirmed)
    });
    let button = move |of: StepResult, label: String, gated: bool| {
        let pressed = move || result.get() == Some(of);
        view! {
            <button type="button" aria-pressed=move || pressed().to_string()
                disabled=move || block.save.pending.get() || (gated && of == StepResult::Done && !pressed() && !can_pass.get())
                on:click=move |_| {
                    let next = (result.get_untracked() != Some(of)).then_some(of);
                    block.mark(id, next);
                }
                class=move || format!("rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 {}",
                    if pressed() { pressed_style(of) } else { "border-line" })>{label}</button>
        }
    };
    let buttons = Memo::new(move |_| step.with(|s| review_buttons(s.review, s.optional)));
    view! {
        {move || outcome.get().map(|(ok, fail)| view! {
            <div class="flex flex-wrap gap-2">
                {button(StepResult::Done, ok, false)}
                {button(StepResult::Failed, fail, false)}
            </div>
        })}
        {move || (!buttons.with(Vec::is_empty) && !decided.get()).then(|| {
            let review = review.get();
            let label = |of: StepResult| {
                let key = if of == StepResult::Done && review == Review::Confirm { "confirm" } else { of.as_str() };
                t(&format!("traffic.review.{key}"))
            };
            view! {
                <div class="flex flex-wrap gap-2">
                    {buttons.get().into_iter().map(|of| button(of, label(of), true)).collect_view()}
                </div>
            }
        })}
        {move || hint.get().map(|text| view! { <p class="text-xs text-status-work">{text}</p> })}
        {move || (outcome.with(Option::is_none) && review.get() == Review::None).then(|| view! {
            <div>{button(StepResult::Done, t("traffic.done"), false)}</div>
        })}
    }
}
