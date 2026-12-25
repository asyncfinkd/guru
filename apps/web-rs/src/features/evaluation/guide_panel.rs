//! «Как выгрузить и импортировать отчёт». Port of `guide-panel.tsx`.

use guru_contracts::EvaluationTool;
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::export_guide::{GuideReport, GuideScope, Place, export_guide};
use crate::i18n::t;

const LINK: &str = "text-xs font-medium underline underline-offset-2";
const SUB: &str = "rounded-md border border-line";
const SUB_SUMMARY: &str = "cursor-pointer px-3 py-2 text-xs font-medium";

fn tg(key: &str) -> String {
    t(&format!("evaluation.guide.{key}"))
}

/// The guide is built when it is first opened and stays.
#[component]
pub fn GuidePanel(
    tool: EvaluationTool,
    place: Place,
    #[prop(into)] scope: Signal<GuideScope>,
) -> impl IntoView {
    let opened = RwSignal::new(false);
    let on_toggle = Callback::new(move |open| {
        if open {
            opened.set(true);
        }
    });
    view! {
        <Disclosure preference=format!("export-guide:{}", tool.as_str())
            class_name="rounded-lg border border-line" attr:data-export-guide=tool.as_str() on_toggle>
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{tg("title")}</summary>
            <Show when=move || opened.get()>
                <GuideBody tool place scope />
            </Show>
        </Disclosure>
    }
}

#[component]
fn GuideBody(tool: EvaluationTool, place: Place, scope: Signal<GuideScope>) -> impl IntoView {
    move || {
        let guide = scope.with(|scope| export_guide(tool, place, scope));
        view! {
            <div class="flex flex-col gap-2 border-t border-line px-3 py-3 text-sm">
                <p class="text-xs text-ink-muted">{guide.context}</p>
                {guide.reports.into_iter().map(report).collect_view()}
            </div>
        }
    }
}

fn report(report: GuideReport) -> impl IntoView {
    let link = |href: &'static str, label: String| {
        view! { <a href=href target="_blank" rel="noopener noreferrer" class=LINK>{label}</a> }
    };
    let items = |items: Vec<String>| {
        let item = |text| view! { <li>{text}</li> };
        items.into_iter().map(item).collect_view()
    };
    let service = match report.service {
        Some(href) => link(href, tg("openService")).into_any(),
        None => view! { <p>{tg("noService")}</p> }.into_any(),
    };
    view! {
        <Disclosure preference=format!("export-report:{}", report.id) class_name=SUB
            attr:data-export-report=report.id>
            <summary class=SUB_SUMMARY>{report.title}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                <Disclosure preference="guide-panel:GuideBody:2" class_name=SUB>
                    <summary class=SUB_SUMMARY>{tg("what")}</summary>
                    <div class="flex flex-col gap-1 border-t border-line px-3 py-2">
                        {report.what.map(|text| view! { <p>{text}</p> }).collect_view()}
                    </div>
                </Disclosure>
                <Disclosure preference="guide-panel:GuideBody:3" class_name=SUB>
                    <summary class=SUB_SUMMARY>{tg("where")}</summary>
                    <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                        {service}
                        <ol class="list-decimal pl-5">{items(report.steps)}</ol>
                        {report.help.into_iter().map(|(href, label)| link(href, label)).collect_view()}
                        <p class="text-xs text-ink-muted">{tg("helpChecked")}</p>
                    </div>
                </Disclosure>
                <Disclosure preference="guide-panel:GuideBody:4" class_name=SUB>
                    <summary class=SUB_SUMMARY>{tg("check")}</summary>
                    <ol class="list-decimal border-t border-line py-2 pr-3 pl-8">{items(report.checks)}</ol>
                </Disclosure>
            </div>
        </Disclosure>
    }
}
