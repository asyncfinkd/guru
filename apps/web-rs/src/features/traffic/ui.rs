//! Shared parts of Gate 2. Port of `traffic-ui.tsx`, `related-settings.tsx` and
//! `retired-cards.tsx`.

use guru_contracts::{GateSlug, ServiceLink, ServiceStatus, TrafficRelatedRow, Uuid};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos_router::components::A;

use super::view::{
    RETIRED_CARDS, RETIRED_COUNT, RETIRED_SECTIONS, group_progress, group_status, step_anchor,
};
use crate::features::starting_point::company::{LazyDetails, ta};
use crate::i18n::t;

pub(crate) const LINK: &str = "text-xs font-medium underline underline-offset-2";

pub fn gate_path(project: Uuid, gate: GateSlug) -> String {
    format!("/projects/{project}/gates/{}", gate.as_str())
}

const fn tone(status: ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::NotStarted => "border-line text-ink-muted",
        ServiceStatus::InProgress | ServiceStatus::Recheck => {
            "border-status-work/40 text-status-work"
        }
        ServiceStatus::Ready => "border-status-ready/40 text-status-ready",
        ServiceStatus::Problem => "border-status-problem/40 text-status-problem",
        ServiceStatus::NotNeeded => "border-line text-ink-faint",
    }
}

#[component]
pub fn Pill(
    #[prop(into)] status: Signal<ServiceStatus>,
    /// Shown instead of the status word.
    #[prop(optional, into)]
    label: MaybeProp<String>,
) -> impl IntoView {
    view! {
        <span class=move || format!("shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium {}", tone(status.get()))>
            {move || label.get().unwrap_or_else(|| t(&format!("traffic.status.{}", status.get().as_str())))}
        </span>
    }
}

/// The summary of a group: title, badge and «N из M разделов готово».
#[component]
pub fn ReadinessGroupSummary(
    title: String,
    #[prop(optional, into)] description: Option<String>,
    #[prop(into)] services: Signal<Vec<ServiceStatus>>,
) -> impl IntoView {
    let readiness = move || {
        let (ready, total) = services.with(|services| group_progress(services));
        ta(
            "traffic.sectionReadiness",
            &[("done", &ready.to_string()), ("total", &total.to_string())],
        )
    };
    view! {
        <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-5 py-4">
            <span class="flex flex-col gap-0.5">
                <span class="text-sm font-semibold">{title}</span>
                {description.map(|text| view! { <small class="text-xs text-ink-muted">{text}</small> })}
            </span>
            <span class="flex flex-wrap items-center gap-2">
                <Pill status=Signal::derive(move || services.with(|services| group_status(services))) />
                <small class="text-xs text-ink-muted">{readiness}</small>
            </span>
        </summary>
    }
}

/// Open the service, its group and the step's guide, then scroll to the target.
fn reveal_target(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let open = |element: &web_sys::Element| {
        if let Some(details) = element.dyn_ref::<web_sys::HtmlDetailsElement>() {
            details.set_open(true);
        }
    };
    let mut parent = element.parent_element();
    while let Some(current) = parent {
        open(&current);
        parent = current.parent_element();
    }
    if let Ok(Some(guide)) = element.query_selector("details") {
        open(&guide);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Center);
    element.scroll_into_view_with_scroll_into_view_options(&options);
}

/// A link of a written guide: a page, Gate 0, the passport or a step here.
#[component]
pub fn GuideLink(link: ServiceLink, service: StoredValue<String>, project: Uuid) -> impl IntoView {
    let label = link.label;
    if let Some(href) = link.href.filter(|href| !href.is_empty()) {
        return view! {
            <a href=href target="_blank" rel="noopener noreferrer" class=LINK>{label}" ↗"</a>
        }
        .into_any();
    }
    if link.gate0_marketing || link.gate0_platform {
        return view! {
            <A href=gate_path(project, GateSlug::StartingPoint) attr:class=LINK>{label}</A>
        }
        .into_any();
    }
    if link.passport {
        return view! { <A href=format!("/projects/{project}/passport") attr:class=LINK>{label}</A> }
            .into_any();
    }
    let target = if link.site_check {
        "g2-company-domain".to_owned()
    } else {
        match (link.step, link.service) {
            (Some(step), of) => step_anchor(&of.unwrap_or_else(|| service.get_value()), &step),
            (None, Some(of)) => format!("g2-{of}"),
            (None, None) => String::new(),
        }
    };
    view! {
        <button type="button" class=LINK on:click=move |_| reveal_target(&target)>{label}</button>
    }
    .into_any()
}

/// «Связанные настройки»: the retired cards a block replaced or relies on.
#[component]
pub fn RelatedSettings(
    project: Uuid,
    #[prop(into)] rows: Signal<Vec<TrafficRelatedRow>>,
) -> impl IntoView {
    let shown = Memo::new(move |_| rows.with(|rows| !rows.is_empty()));
    let row = move |row: TrafficRelatedRow| {
        let replaced = (!row.replaced_by.is_empty())
            .then(|| ta("traffic.related.replaced", &[("block", &row.replaced_by)]));
        let source = row.source_gate.map(|gate| {
            let n = row.source_gate_number.unwrap_or_default().to_string();
            let label = ta(
                "traffic.related.source",
                &[("n", &n), ("label", &row.source_label)],
            );
            view! {
                <A href=gate_path(project, gate)
                    attr:class="self-start text-xs font-medium underline underline-offset-2">{label}</A>
            }
        });
        view! {
            <li class="flex flex-col gap-1 px-4 py-2">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <span class="text-sm">{ta("traffic.companyTitle", &[("title", &row.title)])}</span>
                    <Pill status=row.status />
                </div>
                {replaced.map(|text| view! { <p class="text-xs text-ink-muted">{text}</p> })}
                {source}
            </li>
        }
    };
    move || {
        shown.get().then(|| view! {
            <Disclosure preference="related-settings:RelatedSettings" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-4 py-2 text-sm font-medium">{t("traffic.related.title")}</summary>
                <ul class="flex flex-col divide-y divide-line border-t border-line">
                    <For each=move || rows.get() key=|row| serde_json::to_string(row).unwrap_or_default() children=row />
                </ul>
            </Disclosure>
        })
    }
}

/// «Ранее сохранённые разделы · 16 карточек»: the read-only archive.
#[component]
pub fn RetiredCards(project: Uuid) -> impl IntoView {
    let tr = |key: &str| t(&format!("traffic.retired.{key}"));
    let summary = move || {
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-5 py-4">
                <span class="text-sm font-semibold text-ink-muted">{tr("title")}</span>
                <small class="text-xs text-ink-faint">
                    {ta("traffic.retired.count", &[("n", &RETIRED_COUNT.to_string())])}
                </small>
            </summary>
        }
    };
    let section = move |(key, total): (&str, usize)| {
        let progress = ta(
            "traffic.retired.sectionProgress",
            &[("done", "0"), ("total", &total.to_string())],
        );
        view! {
            <div class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line px-4 py-3">
                <span class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium">{tr(&format!("sections.{key}"))}</span>
                    <small class="text-xs text-ink-muted">{progress}</small>
                </span>
                <Pill status=ServiceStatus::NotStarted />
            </div>
        }
    };
    let card = move |(i, key): (usize, &str)| {
        let title = ta(
            "traffic.retired.cardTitle",
            &[
                ("n", &(i + 1).to_string()),
                ("title", &tr(&format!("cards.{key}"))),
            ],
        );
        view! {
            <article class="flex flex-wrap items-center justify-between gap-2 rounded-lg border border-line px-4 py-3">
                <span class="text-sm">{title}</span>
                <Pill status=ServiceStatus::NotStarted />
            </article>
        }
    };
    view! {
        <LazyDetails storage_key=format!("{project}:traffic:retired:company")
            class_name="rounded-xl border border-line bg-surface"
            body_class="flex flex-col gap-2 border-t border-line px-4 py-4"
            summary=ViewFn::from(summary)>
            {RETIRED_SECTIONS.map(section).collect_view()}
            <section class="mt-3 flex flex-col gap-2">
                <h3 class="text-sm font-semibold">{tr("listTitle")}</h3>
                {RETIRED_CARDS.into_iter().enumerate().map(card).collect_view()}
            </section>
        </LazyDetails>
    }
}
