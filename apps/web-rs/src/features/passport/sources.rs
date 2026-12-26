//! Passport «Подключение источников данных»: Yandex OAuth per source, the project resource found
//! and bound through the API, «Проверить права», «Авторизовать заново», «Отключить». Wordstat
//! uses the server Cloud key and runs no request from here.

use std::time::Duration;

use guru_contracts::{
    DirectImportStatus, PassportWebmasterRefresh, Uuid, YandexConnectionState, YandexSource,
    YandexSourceView, YandexSources,
};
use guru_ui::{Alert, Card};
use leptos::prelude::*;

use super::assortment::row_memo;
use super::direct_auxiliary::DirectAuxiliaryStatus;
use super::model::{
    Feedback, action_text, card_line, direct_import_coverage, direct_import_line, import_active,
    import_busy, needs_metrika_account_choice, tk, tka,
};
use super::source_actions::{CHECKING, Panel, SourceActions};
use super::source_panels::{Details, Guide, WebmasterSummary};
use crate::features::starting_point::company::error_message;
use crate::queries::{ProjectKey, use_api_queries};

#[component]
pub(super) fn SourcesSection(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let Some(key) = queries.cache.project_key(Some(project)) else {
        return ().into_any();
    };
    let sources = queries.yandex_sources.observe(move || Some(key));
    let direct = queries.direct_import.observe(move || Some(key));
    let metrics = queries.passport_metrics.observe(move || Some(key));
    let webmaster = Memo::new(move |_| {
        metrics
            .data()
            .and_then(|metrics| metrics.sources.webmaster_refresh)
    });
    queries
        .direct_import
        .poll(direct, key, Duration::from_secs(2), import_active);
    let actions = SourceActions::new(queries, key);
    actions.returned();
    let failure = Memo::new(move |_| sources.error().map(|error| error_message(&error)));
    let data = Memo::new(move |_| sources.data());
    let import = Memo::new(move |_| direct.data());
    let ready = Memo::new(move |_| data.with(Option::is_some));
    (move || {
        if let Some(message) = failure.get() {
            return Some(view! { <Alert>{message}</Alert> }.into_any());
        }
        ready.get().then(|| {
            let initial = data.get_untracked().expect("mounted with data");
            let data = row_memo(initial, move || data.get());
            view! { <SourceCards project_key=key data import webmaster actions /> }.into_any()
        })
    })
    .into_any()
}

#[component]
fn SourceCards(
    project_key: ProjectKey,
    data: Memo<YandexSources>,
    import: Memo<Option<DirectImportStatus>>,
    webmaster: Memo<Option<PassportWebmasterRefresh>>,
    actions: SourceActions,
) -> impl IntoView {
    let no_target = Memo::new(move |_| data.with(|data| data.target.is_empty()));
    view! {
        <Card class_name="p-6">
            <h2 class="mb-2 text-lg font-semibold">{tk("title")}</h2>
            {move || no_target.get().then(|| view! { <p class="mb-2 text-sm text-ink-muted">{tk("noSite")}</p> })}
            <div class="flex flex-col gap-2">
                <For each=move || data.with(|data| data.sources.clone()) key=|view| view.source let:initial>
                    {
                        let source = initial.source;
                        let card = row_memo(initial, move || data.with(|data| {
                            data.sources.iter().find(|view| view.source == source).cloned()
                        }));
                        view! { <SourceCard project_key source view=card data import webmaster no_target actions /> }
                    }
                </For>
            </div>
        </Card>
    }
}

fn webmaster_refresh_line(result: &PassportWebmasterRefresh) -> (String, bool) {
    let line = |status: &str, issue: Option<&str>| {
        let text = tk(&format!("webmasterRefresh.{status}"));
        issue.map_or(text.clone(), |code| {
            format!(
                "{text} {}",
                action_text(code, YandexSource::Webmaster, None)
            )
        })
    };
    let site = line(&result.site, result.site_issue.as_deref());
    let pages = line(&result.pages, result.page_issue.as_deref());
    (
        tka(
            "webmasterRefresh.summary",
            &[("site", &site), ("pages", &pages)],
        ),
        result.site == "failed" || result.pages == "failed",
    )
}

#[component]
fn SourceCard(
    project_key: ProjectKey,
    source: YandexSource,
    view: Memo<YandexSourceView>,
    data: Memo<YandexSources>,
    import: Memo<Option<DirectImportStatus>>,
    webmaster: Memo<Option<PassportWebmasterRefresh>>,
    no_target: Memo<bool>,
    actions: SourceActions,
) -> impl IntoView {
    let s = source.as_str();
    let direct = source == YandexSource::Direct;
    let connected =
        Memo::new(move |_| view.with(|view| view.state == YandexConnectionState::Connected));
    let importing = Memo::new(move |_| {
        direct && connected.get() && import.with(|import| import_busy(import.as_ref()))
    });
    let working = Memo::new(move |_| actions.busy.with(Option::is_some));
    let disabled = Memo::new(move |_| {
        working.get()
            || importing.get()
            || no_target.get()
            || (source != YandexSource::Wordstat
                && view.with(|view| view.state == YandexConnectionState::NotConfigured))
    });
    let mine = Memo::new(move |_| {
        actions
            .busy
            .get()
            .filter(|busy| busy.source == source)
            .map(|busy| busy.label)
    });
    let button_text = Memo::new(move |_| {
        tk(match mine.get() {
            Some(label) => label,
            None if importing.get() => "updating",
            None if connected.get() => "update",
            None if view.with(needs_metrika_account_choice) => "reauthorize",
            None => "connect",
        })
    });
    let panel = Memo::new(move |_| actions.open.with(|open| open.get(&source).copied()));
    let feedback = Memo::new(move |_| {
        actions
            .feedback
            .with(|feedback| feedback.get(&source).cloned())
    });
    let line = Memo::new(move |_| {
        let choice = actions.pending.with(|pending| {
            pending
                .get(&source)
                .is_some_and(|pending| !pending.options.is_empty())
        });
        let (line, error) =
            view.with(|view| feedback.with(|f| card_line(view, f.as_ref(), choice)))?;
        let text = match line {
            Feedback::Key(key) => tk(key),
            Feedback::Code(code) => {
                action_text(&code, source, view.with(|view| view.metrika_read_scope))
            }
        };
        Some((text, error))
    });
    let import_line = Memo::new(move |_| {
        if !direct || !connected.get() || feedback.with(Option::is_some) {
            return None;
        }
        let line =
            import.with(|import| direct_import_line(import.as_ref(), actions.requested.get()))?;
        let text = match line.code {
            Some(code) => action_text(&code, source, None),
            None if line.key.ends_with("exhausted") => tk("directImport.pressUpdate"),
            None => tk("directImport.notReceived"),
        };
        Some((tka(line.key, &[("text", &text)]), line.error))
    });
    let last_stored = Memo::new(move |_| {
        import_line
            .with(|line| line.as_ref().is_some_and(|(_, error)| *error))
            .then_some(())?;
        import.with(|import| {
            let import = import.as_ref()?;
            let date = import.data_through?;
            let explained = import.job.as_ref().is_some_and(|job| {
                job.note.as_deref() == Some("partial_auxiliary")
                    && job
                        .auxiliary
                        .as_ref()
                        .is_some_and(|reports| !reports.is_empty())
            });
            (!explained).then(|| tka("directImport.lastStored", &[("date", &date.to_string())]))
        })
    });
    let coverage = Memo::new(move |_| {
        if !direct || !connected.get() {
            return None;
        }
        let coverage = import.with(|import| direct_import_coverage(import.as_ref()))?;
        Some(tka(
            if coverage.partial {
                "directImport.partialPeriod"
            } else {
                "directImport.fullPeriod"
            },
            &[
                ("from", &coverage.from.to_string()),
                ("through", &coverage.through.to_string()),
                ("end", &coverage.end.to_string()),
            ],
        ))
    });
    let toggle = move |own: Panel| {
        view! {
            <button type="button" aria-expanded=move || (panel.get() == Some(own)).to_string()
                aria-controls=format!("passport-{s}-{}", own.name()) class="text-brand hover:underline"
                on:click=move |_| actions.show(source, (panel.get_untracked() != Some(own)).then_some(own))>
                <span aria-hidden="true">"›"</span>
                {tk(own.name())}
            </button>
        }
    };
    let status_line = |(text, error): (String, bool)| {
        view! {
            <p role="status" class=format!("mt-2 text-sm {}", if error { "text-status-problem" } else { "text-ink-muted" })>
                {text}
            </p>
        }
    };
    let muted = |text: String| view! { <p class="mt-2 text-sm text-ink-muted">{text}</p> };
    view! {
        <article data-source=s id=format!("passport-source-{s}") class="rounded-lg border border-line px-4 py-3">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <h3 class="text-sm font-semibold">{tk(&format!("name.{s}"))}</h3>
                    <span class=move || format!("text-xs {}", if connected.get() { "text-status-ready" } else { "text-ink-muted" })>
                        <span aria-hidden="true">"● "</span>
                        {move || tk(if connected.get() { "connected" } else { "notConnected" })}
                    </span>
                </div>
                <button type="button" disabled=move || disabled.get()
                    on:click=move |_| actions.primary(&view.get_untracked())
                    class=move || format!("rounded-lg border px-3 py-1 text-sm disabled:opacity-50 {}",
                        if connected.get() { "border-line bg-surface" } else { "border-brand bg-brand text-on-brand" })>
                    {move || button_text.get()}
                </button>
            </div>
            <div class="mt-2 flex gap-4 text-sm">{toggle(Panel::Guide)}{toggle(Panel::Details)}</div>
            {move || (source == YandexSource::Webmaster && connected.get()).then(|| view! {
                <WebmasterSummary project_key />
                {move || webmaster.with(|result| result.as_ref().map(webmaster_refresh_line)).map(status_line)}
            })}
            {move || (panel.get() == Some(Panel::Guide)).then(|| view! { <Guide source view data /> })}
            {move || (panel.get() == Some(Panel::Details)).then(|| view! {
                <Details source view data import actions
                    busy=Signal::derive(move || working.get() || no_target.get())
                    checking=Signal::derive(move || mine.get() == Some(CHECKING)) />
            })}
            {move || import_line.get().map(status_line)}
            {move || last_stored.get().map(muted)}
            {move || (direct && connected.get()).then(|| view! { <DirectAuxiliaryStatus import /> })}
            {move || coverage.get().map(muted)}
            {move || line.get().filter(|_| import_line.with(Option::is_none)).map(status_line)}
        </article>
    }
}
