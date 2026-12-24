//! Core and additional Direct reports of the last import. Port of
//! `passport-direct-auxiliary.tsx`.

use guru_contracts::{
    AuxiliaryKind, AuxiliaryReport, AuxiliaryState, DirectImportJob, DirectImportStatus,
    YandexSource,
};
use leptos::prelude::*;

use super::model::{action_text, t_or, tk, tka};
use crate::i18n::t;

fn core_key(job: &DirectImportJob) -> &'static str {
    if job.status == "failed" || job.imports.iter().any(|item| item.failed) {
        "directImport.partial"
    } else if job.status != "done" {
        "directImport.auxiliary.received"
    } else if job.imports.is_empty() {
        "actions.no_statistics"
    } else {
        "directImport.updated"
    }
}

fn status_text(status: AuxiliaryState) -> String {
    t(match status {
        AuxiliaryState::Received => "passportSources.directImport.auxiliary.received",
        AuxiliaryState::Pending => "passportSources.updating",
        AuxiliaryState::Incomplete => "implementation.message.logicView.verdict.partial",
        AuxiliaryState::Unavailable => "navigator.route.list.unavailable",
        AuxiliaryState::NotApplicable => "startingPoint.status.not_required",
    })
}

fn reason_text(reason: &str) -> String {
    if reason == "goal_scope_unconfirmed" {
        return tk("facts.scope.unknown");
    }
    let key = match reason {
        "missing_goal_value" | "missing_metric" => "missing_value",
        reason => reason,
    };
    let code = match reason {
        "invalid_goal_report" | "invalid_gallery_report" => "api_schema",
        reason => reason,
    };
    t_or(
        &format!("passportSources.directImport.auxiliary.reasons.{key}"),
        action_text(code, YandexSource::Direct, None),
    )
}

fn report_row(report: AuxiliaryReport) -> impl IntoView {
    let kind = t(match report.kind {
        AuxiliaryKind::Goal => "evaluation.directGoal.conversions",
        _ => "implementation.directGallery.title",
    });
    let goal = report.goal_id.filter(|goal| !goal.is_empty()).map(|goal| {
        format!(
            " · {} {goal}",
            t("traffic.productYandex.directTracking.goal")
        )
    });
    let problem = matches!(
        report.status,
        AuxiliaryState::Incomplete | AuxiliaryState::Unavailable
    );
    let (from, to) = (report.from.to_string(), report.to.to_string());
    let period = tka(
        if report.status == AuxiliaryState::Received {
            "directImport.fullPeriod"
        } else {
            "directImport.auxiliary.requestedPeriod"
        },
        &[("from", &from), ("to", &to), ("through", &to)],
    );
    let reason = report
        .reason
        .filter(|reason| !reason.is_empty() && reason != "search_only");
    view! {
        <li class="rounded-md border border-line px-3 py-2">
            <div class="flex flex-wrap justify-between gap-2">
                <span>
                    {kind}{" "}"· "{t(&format!("evaluation.tools.{}.label", report.placement.as_str()))}" ·"{" "}
                    {report.campaign_id}{goal}
                </span>
                <span class=if problem { "text-status-problem" } else { "text-ink-muted" }>{status_text(report.status)}</span>
            </div>
            <p class="text-ink-muted">{period}</p>
            {report.retained.then(|| view! {
                <p class="text-ink-muted">{tka("directImport.lastStored", &[("date", &to)])}</p>
            })}
            {reason.map(|reason| view! { <p class="text-ink-muted">{reason_text(&reason)}</p> })}
        </li>
    }
}

#[component]
pub(super) fn DirectAuxiliaryStatus(import: Memo<Option<DirectImportStatus>>) -> impl IntoView {
    let job = Memo::new(move |_| {
        import
            .get()
            .and_then(|status| status.job)
            .filter(|job| job.main_reports_ready == Some(true))
    });
    let ready = Memo::new(move |_| job.with(Option::is_some));
    let reports = Memo::new(move |_| {
        job.with(|job| job.as_ref().and_then(|job| job.auxiliary.clone()))
            .unwrap_or_default()
    });
    let any = Memo::new(move |_| reports.with(|reports| !reports.is_empty()));
    let open = Memo::new(move |_| {
        reports.with(|reports| {
            reports.iter().any(|report| {
                matches!(
                    report.status,
                    AuxiliaryState::Incomplete
                        | AuxiliaryState::Unavailable
                        | AuxiliaryState::Pending
                )
            })
        })
    });
    let core = move || job.with(|job| job.as_ref().map(|job| tk(core_key(job))));
    let counted = move || {
        job.with(|job| {
            let imports = &job.as_ref()?.imports;
            let received = imports.iter().filter(|item| !item.failed).count();
            (!imports.is_empty()).then(|| format!(" ({received}/{})", imports.len()))
        })
    };
    move || {
        ready.get().then(|| view! {
            <div class="mt-3 space-y-2 border-t border-line pt-3 text-sm">
                <p class="font-medium">{tk("directImport.auxiliary.core")}" · "{core}{counted}</p>
                {move || any.get().then(|| view! {
                    <details open=move || open.get()>
                        <summary class="cursor-pointer text-ink-muted">{tk("directImport.auxiliary.title")}</summary>
                        <ul class="mt-2 space-y-2">{move || reports.get().into_iter().map(report_row).collect_view()}</ul>
                    </details>
                })}
            </div>
        })
    }
}
