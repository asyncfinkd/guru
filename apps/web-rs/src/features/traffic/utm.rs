//! The check of an advertising URL and its UTM marks. Port of `product-utm.tsx`.

use guru_contracts::ProductUtmCheck;
use leptos::prelude::*;

use super::guide::local_time;
use crate::features::starting_point::company::ta;
use crate::i18n::{exists, t};

fn tu(key: &str) -> String {
    t(&format!("traffic.productYandex.utm.{key}"))
}

/// «Проверить» and the last check of this very URL.
#[component]
pub fn UtmControl(
    url: Memo<String>,
    check: Memo<Option<ProductUtmCheck>>,
    #[prop(into)] pending: Signal<bool>,
    #[prop(into)] disabled: Signal<bool>,
    on_check: Callback<()>,
    /// A page of the company has error texts of its own.
    #[prop(optional)]
    company: bool,
) -> impl IntoView {
    let current = Memo::new(move |_| {
        check
            .get()
            .filter(|check| url.with(|url| check.product_url == *url))
    });
    let label = move || {
        tu(match (pending.get(), current.with(Option::is_some)) {
            (true, _) => "checking",
            (false, true) => "retry",
            (false, false) => "check",
        })
    };
    move || {
        (!url.with(String::is_empty)).then(|| view! {
            <div class="flex flex-col items-start gap-1 text-xs">
                <button type="button" class="rounded-lg border border-line px-3 py-1.5 disabled:opacity-50"
                    disabled=move || disabled.get() || pending.get()
                    on:click=move |_| on_check.run(())>{label}</button>
                {move || current.get().map(|check| utm_evidence(check, company))}
            </div>
        })
    }
}

/// The text for a page of the company, that of a product or of the crawl.
fn error_text(code: &str, company: bool) -> String {
    let own = [
        format!("traffic.companyPageTraffic.utmError.{code}"),
        format!("traffic.productYandex.utm.error.{code}"),
        format!("traffic.webmaster.issue.{code}"),
    ];
    own.iter()
        .skip(usize::from(!company))
        .find(|key| exists(key))
        .map_or_else(|| tu("unknownError"), |key| t(key))
}

pub fn utm_evidence(check: ProductUtmCheck, company: bool) -> AnyView {
    let tags = match check.utm_preserved {
        None => "unknown",
        Some(true) => "kept",
        Some(false) => "changed",
    };
    let final_url = check.final_url.filter(|url| !url.is_empty());
    let status = check.http_status.map(|code| code.to_string());
    let checked = ta(
        "traffic.productYandex.checked",
        &[("date", &local_time(&check.checked_at))],
    );
    let mut problems: Vec<String> = check
        .issues
        .iter()
        .map(|issue| tu(&format!("issue.{}", issue.as_str())))
        .collect();
    problems.extend(check.error.map(|error| error_text(error.as_str(), company)));
    view! {
        <div aria-live="polite" class="space-y-1">
            <p>
                <strong>{tu(&format!("status.{}", check.result.as_str()))}</strong>" "
                <span class="text-ink-muted">{checked}</span>
            </p>
            <dl class="grid gap-x-3 gap-y-1 sm:grid-cols-[auto_1fr]">
                <dt class="text-ink-muted">{tu("finalUrl")}</dt>
                <dd class="wrap-anywhere">{final_url.unwrap_or_else(|| tu("unavailable"))}</dd>
                <dt class="text-ink-muted">"HTTP"</dt>
                <dd>{status.unwrap_or_else(|| tu("unavailable"))}</dd>
                <dt class="text-ink-muted">"UTM"</dt>
                <dd>{tu(&format!("tags.{tags}"))}</dd>
            </dl>
            {(!problems.is_empty()).then(|| view! {
                <ul class="list-disc pl-5">
                    {problems.into_iter().map(|text| view! { <li>{text}</li> }).collect_view()}
                </ul>
            })}
        </div>
    }
    .into_any()
}
