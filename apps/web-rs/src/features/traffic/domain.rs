//! «Домен и HTTPS · Компания»: the automatic check of the passport website. Port
//! of `domain-block.tsx`.

use guru_contracts::{SiteCheckEntry, SiteCheckObservation, TrafficReadiness, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure};
use leptos::prelude::*;

use super::domain_view::{
    certificate_fact, certificates_json, check_json, check_result, days_left, domain_result,
    issue_messages, verdict,
};
use super::guide::local_time;
use super::published_content::PublishedContent;
use super::save::Save;
use super::service::latest;
use super::ui::{Pill, RelatedSettings};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;

const PRE: &str = "whitespace-pre-wrap break-all rounded-lg bg-canvas p-3 text-xs";

fn td(key: &str) -> String {
    t(&format!("traffic.domain.{key}"))
}

#[component]
pub fn DomainBlock(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let run = Save::new(project);
    let status = Signal::derive(move || data.with(|data| data.domain.status));
    let address = Memo::new(move |_| data.with(|data| data.domain.address.clone()));
    let result = Memo::new(move |_| data.with(|data| domain_result(&data.domain)));
    let check = Memo::new(move |_| data.with(|data| data.domain.latest.clone()));
    let total = Memo::new(move |_| data.with(|data| data.domain.history_count));
    let history = Memo::new(move |_| {
        data.with(|data| data.domain.history.iter().map(|e| e.id).collect::<Vec<_>>())
    });
    let related = Signal::derive(move || {
        data.with(|data| data.related.get("company-domain").cloned())
            .unwrap_or_default()
    });
    let disabled = move || address.with(String::is_empty) || run.pending.get();
    let start = move |_| {
        run.run(async move |api| api.run_site_check(project).await, || {});
    };
    let entry = move |id: Uuid| {
        let entry = latest(move || {
            data.with(|data| data.domain.history.iter().find(|e| e.id == id).cloned())
        });
        view! { <HistoryEntry entry /> }
    };
    view! {
        <Disclosure id="g2-company-domain" class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4">
                <span class="text-sm font-medium">{ta("traffic.companyTitle", &[("title", &td("title"))])}</span>
                <Pill status />
            </summary>
            <section class="flex flex-col gap-3 border-t border-line px-5 py-4 text-sm">
                <p>
                    {td("address")}" "
                    <strong>{move || Some(address.get()).filter(|a| !a.is_empty()).unwrap_or_else(|| td("addressMissing"))}</strong>
                </p>
                <div>
                    <Button variant=ButtonVariant::Secondary attr:disabled=disabled on:click=start>
                        {move || td(if run.pending.get() { "checking" } else { "check" })}
                    </Button>
                </div>
                {move || run.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <div aria-live="polite" class="flex flex-col gap-2">
                    <p><strong>{td("result")}" "{move || td(&format!("results.{}", result.get()))}</strong></p>
                    {move || check.with(|check| check.as_ref().map(facts))}
                </div>
                <Disclosure preference="domain-block:DomainBlock:2">
                    <summary class="cursor-pointer font-medium">{td("details")}</summary>
                    <div class="mt-3 flex flex-col gap-3">
                        {move || check.with(|check| match check {
                            Some(check) => details(check),
                            None => view! { <p>{td("notRun")}</p> }.into_any(),
                        })}
                        <p class="font-medium">
                            {move || ta("traffic.domain.history", &[("n", &total.get().to_string())])}
                        </p>
                        <For each=move || history.get() key=|id| *id children=entry />
                        <a href="https://www.ssllabs.com/ssltest/" target="_blank" rel="noopener noreferrer"
                            class="font-medium underline-offset-2 hover:underline">{td("ssl")}</a>
                        <p class="text-xs text-ink-muted">{td("sslNote")}</p>
                    </div>
                </Disclosure>
                <PublishedContent project product=None />
                <RelatedSettings project rows=related />
            </section>
        </Disclosure>
    }
}

/// «HTTPS», «Сертификат», «Домен», «Срок действия», «Переадресации» and the issues.
fn facts(check: &SiteCheckObservation) -> AnyView {
    let certificate = check.certificate.as_ref();
    let fact = |value: Option<bool>, yes: &str| match value {
        Some(true) => td(yes),
        Some(false) => td("problem"),
        None => td("notChecked"),
    };
    let expiry = days_left(certificate, chrono::Utc::now()).map_or_else(
        || td("notChecked"),
        |days| ta("traffic.domain.days", &[("n", &days.to_string())]),
    );
    let lines = [
        ("https", fact(verdict(check.https), "httpsYes")),
        (
            "certificate",
            fact(certificate_fact(certificate), "certificateYes"),
        ),
        ("domain", fact(certificate.map(|c| c.r#match), "domainYes")),
        ("expiry", expiry),
        ("redirects", fact(verdict(check.redirects), "redirectsYes")),
    ];
    let snapshot = ta(
        "traffic.domain.snapshot",
        &[("at", &local_time(&check.checked_at))],
    );
    view! {
        <ul class="list-disc pl-5">
            {lines.map(|(key, value)| view! { <li>{td(key)}" "{value}</li> }).collect_view()}
        </ul>
        <p class="text-xs text-ink-muted">{snapshot}</p>
        {issue_messages(check).into_iter().map(|message| view! {
            <p class="text-status-problem">{message}</p>
        }).collect_view()}
    }
    .into_any()
}

/// Every chain hop by hop, the totals, the note and the certificates as checked.
fn details(check: &SiteCheckObservation) -> AnyView {
    let chains = check.chains.iter().map(|chain| {
        let hops = chain.hops.iter().map(|hop| {
            let answer = match (hop.code, hop.error) {
                (Some(code), _) => code.to_string(),
                (None, Some(error)) => error.as_str().to_owned(),
                (None, None) => td("notChecked"),
            };
            let location = (!hop.location.is_empty()).then(|| format!(" → {}", hop.location));
            view! { <span><br />{hop.url.clone()}" → "{answer}{location}</span> }
        });
        let error = chain.error.as_ref().map(|error| view! { <br />{error.message.clone()} });
        view! { <p class="break-all"><strong>{chain.start.clone()}</strong>{hops.collect_view()}{error}</p> }
    });
    let code = check
        .http_code
        .map_or_else(|| td("notChecked"), |code| code.to_string());
    let summary = ta(
        "traffic.domain.summary",
        &[
            ("code", &code),
            ("requests", &check.requests.to_string()),
            ("ms", &check.duration_ms.to_string()),
        ],
    );
    view! {
        {chains.collect_view()}
        <p>{summary}</p>
        <p class="text-xs text-ink-muted">{check.note.clone()}</p>
        <pre class=PRE>{certificates_json(check)}</pre>
    }
    .into_any()
}

#[component]
fn HistoryEntry(entry: Memo<SiteCheckEntry>) -> impl IntoView {
    let preference = entry.with_untracked(|entry| format!("domain-check:{}", entry.id));
    let time = move || entry.with(|entry| local_time(&entry.observation.checked_at));
    let result = move || {
        entry.with(|entry| {
            td(&format!(
                "results.{}",
                check_result(entry.observation.result)
            ))
        })
    };
    view! {
        <Disclosure preference=preference>
            <summary class="cursor-pointer text-xs">{time}" ·"{" "}{result}</summary>
            <pre class=PRE>{move || entry.with(|entry| check_json(&entry.observation))}</pre>
        </Disclosure>
    }
}
