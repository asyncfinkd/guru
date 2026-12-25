//! The report sections after «Точка отсчёта» of the company or a product. Port
//! of `report-sections.tsx`: «Журнал и выводы» with «Отчёт PDF» and «Отчёт
//! CSV»; the company's shows «Все задачи проекта».

use guru_contracts::{ProjectReport, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure, Skeleton, StatusKind, StatusPill};
use leptos::prelude::*;

use super::calendar_actions::CalendarActions;
use super::history::History;
use super::print::{open_printable, printable_table, save_file};
use super::task_journal::TaskJournal;
use crate::features::gates::WorkflowGroup;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, t, translate};
use crate::queries::{CompanyProductKey, use_api_queries};

const K: &str = "reports.sections";
pub const LINK: &str = "text-sm font-medium text-brand underline-offset-2 hover:underline";

fn ts(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// One section: its title, status and lead.
#[component]
fn Section(
    id: String,
    title: String,
    #[prop(into)] status: Signal<Option<String>>,
    #[prop(into)] ready: Signal<bool>,
    lead: String,
    #[prop(optional)] open: bool,
    children: Children,
) -> impl IntoView {
    let kind = Signal::derive(move || {
        if ready.get() {
            StatusKind::Ready
        } else {
            StatusKind::NotStarted
        }
    });
    let shown = Memo::new(move |_| status.with(Option::is_some));
    view! {
        <Disclosure id open class_name="rounded-xl border border-line bg-surface">
            <summary class="cursor-pointer px-5 py-4">
                <span class="inline-flex flex-col gap-0.5 align-top">
                    <span class="flex flex-wrap items-center gap-2">
                        <strong class="text-sm font-semibold">{title}</strong>
                        {move || shown.get().then(|| view! {
                            <StatusPill status=kind label=move || status.get().unwrap_or_default() />
                        })}
                    </span>
                    <span class="text-xs text-ink-muted">{lead}</span>
                </span>
            </summary>
            <div class="flex flex-col items-start gap-3 border-t border-line px-5 py-4 text-sm">
                {children()}
            </div>
        </Disclosure>
    }
}

#[component]
pub fn ReportSections(project: Uuid, product: Option<Uuid>, gate_label: String) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let view = queries.report_sections.observe(move || {
        let project = cache.project_key(Some(project))?;
        Some(CompanyProductKey {
            project,
            product_id: product,
        })
    });
    let failure = Memo::new(move |_| view.failure());
    let data = Memo::new(move |_| view.data());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let problem = RwSignal::new(None::<String>);
    let body = move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-60" /> }.into_any();
        }
        let gate_label = gate_label.clone();
        view! {
            <Results project product data />
            <JournalSection project product data problem gate_label />
        }
        .into_any()
    };
    body.into_any()
}

const fn scope(product: Option<Uuid>) -> &'static str {
    if product.is_some() {
        "product"
    } else {
        "company"
    }
}

/// The group of «История развития».
#[component]
fn Results(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<Option<ProjectReport>>,
) -> impl IntoView {
    let events = Memo::new(move |_| {
        data.with(|data| data.as_ref().map(|data| data.history.clone()))
            .unwrap_or_default()
    });
    let status = Signal::derive(move || {
        let count = events.with(Vec::len).to_string();
        Some(ta(&format!("{K}.history.status"), &[("count", &count)]))
    });
    let scope = scope(product);
    view! {
        <WorkflowGroup title=t("gates.workflow.reportResults") scope label_id=format!("gate6-results-{scope}")>
            <Section id=format!("report-{scope}-history") title=ts("history.title") status
                ready=false lead=ts("history.lead")>
                <History project product events />
            </Section>
            // G06e «Динамика результатов» and «План, прогноз и факт», G06f
            // «Эффективность и факторы».
        </WorkflowGroup>
    }
}

/// «Журнал и выводы».
#[component]
fn JournalSection(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<Option<ProjectReport>>,
    problem: RwSignal<Option<String>>,
    gate_label: String,
) -> impl IntoView {
    let queries = StoredValue::new_local(use_api_queries().ok());
    let counts = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref().map(|data| {
                let journal = &data.journal;
                (journal.done, journal.total, journal.linked, journal.tasks)
            })
        })
        .unwrap_or_default()
    });
    let status = Signal::derive(move || {
        Some(translate(
            &format!("{K}.journal.status"),
            Options {
                count: Some(f64::from(counts.get().3)),
                ..Default::default()
            },
        ))
    });
    let summary = move || {
        let (done, total, linked, _) = counts.get();
        ta(
            &format!("{K}.journal.summary"),
            &[
                ("done", &done.to_string()),
                ("total", &total.to_string()),
                ("linked", &linked.to_string()),
            ],
        )
    };
    let calendar = Memo::new(move |_| {
        data.with(|data| data.as_ref().map(|data| data.calendar.clone()))
            .unwrap_or_default()
    });
    let label = gate_label.clone();
    let print = move |_| {
        let export = data.with_untracked(|data| data.as_ref().map(|data| data.export.clone()));
        let export = export.unwrap_or_default();
        let (header, rows) = match export.split_first() {
            Some((header, rows)) => (header.as_slice(), rows),
            None => (&[][..], &[][..]),
        };
        let gate = [("gate", label.as_str())];
        let html = printable_table(
            &ta(&format!("{K}.journal.pdf.title"), &gate),
            &ta(&format!("{K}.journal.pdf.heading"), &gate),
            header,
            rows,
        );
        let opened = open_printable(&html);
        problem.set((!opened).then(|| t("reports.journal.popupBlocked")));
    };
    let csv = move |_| {
        problem.set(None);
        let Some(queries) = queries.get_value() else {
            return;
        };
        leptos::task::spawn_local(async move {
            match queries.api().export_report_csv(project, product).await {
                Ok(file) => save_file(&file, "guru-report.csv"),
                Err(error) => {
                    problem.try_set(Some(error_message(&error)));
                }
            }
        });
    };
    let scope = scope(product);
    view! {
        <WorkflowGroup title=t("gates.workflow.reportActions") scope label_id=format!("gate6-actions-{scope}")>
            <Section id=format!("report-{scope}-journal") title=ts("journal.title") status
                ready=Signal::derive(move || counts.get().3 > 0) lead=ts("journal.lead") open=true>
                <p>{summary}</p>
                <div class="flex flex-wrap gap-2">
                    <Button variant=ButtonVariant::Secondary on:click=print>{ts("journal.pdf.button")}</Button>
                    <Button variant=ButtonVariant::Secondary on:click=csv>{ts("journal.csv")}</Button>
                </div>
                {move || problem.get().map(|message| view! { <Alert>{message}</Alert> })}
                {move || {
                    let items = calendar.get();
                    (!items.is_empty()).then(|| view! { <CalendarActions project product items /> })
                }}
                {if product.is_some() {
                    view! { <p>{ts("journal.productEmpty")}</p> }.into_any()
                } else {
                    view! { <div class="w-full"><TaskJournal project gate_label /></div> }.into_any()
                }}
            </Section>
        </WorkflowGroup>
    }
}
