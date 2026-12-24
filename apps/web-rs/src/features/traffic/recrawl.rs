//! «Переобход страниц компании» of step 3.4. Port of
//! `webmaster-company-recrawl.tsx`.

use std::collections::BTreeSet;

use guru_api_client::ApiError;
use guru_contracts::{
    CompanyRecrawlAction, CompanyRecrawlInput, CompanyRecrawlPage, CompanyRecrawlResult,
    CompanyRecrawlTask, ProductWebmasterRecrawlStatus, Uuid, WebmasterService,
};
use leptos::prelude::*;

use super::service::latest;
use crate::i18n::{Options, exists, t, translate};
use crate::queries::use_api_queries;

const BUTTON: &str = "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";

fn tr(key: &str) -> String {
    t(&format!("traffic.webmaster.recrawl.{key}"))
}

/// The code of a refused batch; a rejected field names itself in the message.
fn error_code(error: &ApiError) -> String {
    let body = error.body().map(|body| &body.error);
    match body {
        Some(body) if body.code == "validation_failed" => body.message.clone(),
        Some(body) => body.code.clone(),
        None => "fallback".to_owned(),
    }
}

fn error_text(code: &str) -> String {
    let errors = "traffic.productYandex.recrawl.error";
    [
        format!("traffic.webmaster.recrawl.error.{code}"),
        format!("{errors}.{code}"),
    ]
    .iter()
    .find(|key| exists(key))
    .map_or_else(|| t(&format!("{errors}.fallback")), |key| t(key))
}

/// The answers of this visit by URL, in the order of their first arrival.
type Results = Vec<CompanyRecrawlResult>;

fn result_of(results: &Results, url: &str) -> Option<CompanyRecrawlResult> {
    results.iter().find(|result| result.url == url).cloned()
}

#[component]
pub fn CompanyRecrawl(
    project: Uuid,
    service: Memo<WebmasterService>,
    #[prop(into)] busy: Signal<bool>,
) -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::<String>::new());
    let results = RwSignal::new(Results::new());
    let pending = RwSignal::new(false);
    let pages = Memo::new(move |_| service.with(|s| s.recrawl.pages.clone()));
    let unchecked = Memo::new(move |_| service.with(|s| s.recrawl.unchecked));
    let bound = Memo::new(move |_| service.with(|s| s.connection.resource.is_some()));
    let empty = Memo::new(move |_| pages.with(Vec::is_empty));
    let checked = Memo::new(move |_| {
        pages.with(|pages| {
            selected.with(|selected| {
                let urls = pages.iter().map(|page| &page.url);
                urls.filter(|url| selected.contains(*url))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        })
    });
    // While a run lasts its own answers are newer than the page's.
    let task = move |page: &CompanyRecrawlPage| -> Option<CompanyRecrawlTask> {
        let latest = results.with(|results| result_of(results, &page.url)?.task);
        if pending.get() {
            latest.or_else(|| page.task.clone())
        } else {
            page.task.clone().or(latest)
        }
    };
    let queued = Memo::new(move |_| {
        pages.with(|pages| {
            let waits = |page: &&CompanyRecrawlPage| {
                task(page).is_some_and(|t| t.status == ProductWebmasterRecrawlStatus::Queued)
            };
            let waiting = pages.iter().filter(waits);
            waiting.map(|page| page.url.clone()).collect::<Vec<_>>()
        })
    });
    let disabled = Memo::new(move |_| busy.get() || pending.get() || !bound.get());
    let missing = Memo::new(move |_| {
        pages.with(|pages| {
            results.with(|results| {
                let lost = results.iter().filter_map(|result| {
                    let error = result.error.clone().filter(|error| !error.is_empty())?;
                    let listed = pages.iter().any(|page| page.url == result.url);
                    (!listed).then(|| (result.url.clone(), error))
                });
                lost.collect::<Vec<_>>()
            })
        })
    });
    // The batches spend the same host quota: one request after another.
    let start = move |action: CompanyRecrawlAction, urls: Vec<String>| {
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let Some(key) = queries.cache.project_key(Some(project)) else {
            return;
        };
        let size = service.with_untracked(|s| s.recrawl.batch_size.max(1)) as usize;
        pending.set(true);
        leptos::task::spawn_local(async move {
            for batch in urls.chunks(size) {
                let body = CompanyRecrawlInput {
                    action,
                    urls: batch.to_vec(),
                };
                let request = queries.api();
                let answer = request.act_on_company_webmaster_recrawl(project, &body);
                let answers = match answer.await {
                    Ok(answer) => answer.results,
                    Err(error) => {
                        let code = error_code(&error);
                        let refused = batch.iter().map(|url| CompanyRecrawlResult {
                            url: url.clone(),
                            error: Some(code.clone()),
                            reused: false,
                            task: None,
                        });
                        refused.collect()
                    }
                };
                results.try_update(|results| {
                    for answer in answers {
                        match results.iter_mut().find(|r| r.url == answer.url) {
                            Some(result) => *result = answer,
                            None => results.push(answer),
                        }
                    }
                });
            }
            queries.cache.mutation_succeeded(key.session.epoch, &[]);
            queries.traffic_changed(key);
            queries.traffic_readiness.fetch(key).await;
            pending.try_set(false);
        });
    };
    let keys = Memo::new(move |_| {
        pages.with(|pages| pages.iter().map(|p| p.url.clone()).collect::<Vec<_>>())
    });
    let row = move |url: String| {
        let url = StoredValue::new(url);
        let page = latest(move || {
            pages.with(|pages| url.with_value(|url| pages.iter().find(|p| p.url == *url).cloned()))
        });
        let name = Memo::new(move |_| page.with(|page| page.name.clone()));
        let result = Memo::new(move |_| results.with(|r| url.with_value(|url| result_of(r, url))));
        let saved = Memo::new(move |_| page.with(task));
        let reused = move || {
            let id = saved.get()?.task_id;
            result
                .get()
                .is_some_and(|r| r.reused && r.task.is_some_and(|task| task.task_id == id))
                .then(|| view! { <span class="text-ink-muted">{tr("reused")}</span> })
        };
        let failure = move || {
            let error = result.get()?.error.filter(|error| !error.is_empty())?;
            Some(view! {
                <span class="text-status-problem" role="status">{error_text(&error)}</span>
            })
        };
        view! {
            <li class="flex flex-wrap items-start justify-between gap-2 py-2 text-xs">
                <div class="min-w-0">
                    <label class="flex items-start gap-2 text-sm">
                        <input type="checkbox" disabled=move || disabled.get()
                            prop:checked=move || selected.with(|s| url.with_value(|url| s.contains(url)))
                            on:change=move |event| {
                                let on = event_target_checked(&event);
                                selected.update(|selected| {
                                    if on {
                                        selected.insert(url.get_value());
                                    } else {
                                        url.with_value(|url| selected.remove(url));
                                    }
                                });
                            } />
                        <span class="break-all">
                            {move || Some(name.get()).filter(|n| !n.is_empty()).unwrap_or_else(|| url.get_value())}
                        </span>
                    </label>
                    {move || (!name.with(String::is_empty)).then(|| view! {
                        <span class="ml-5 block break-all text-ink-muted">{url.get_value()}</span>
                    })}
                </div>
                <div class="flex max-w-full flex-col gap-0.5">
                    {move || saved.get().map(|task| view! {
                        <span>{t(&format!("traffic.productYandex.recrawl.status.{}", task.status.as_str()))}</span>
                    })}
                    {reused}
                    {failure}
                </div>
            </li>
        }
    };
    let all = move |event| {
        let on = event_target_checked(&event);
        selected.set(if on {
            keys.get_untracked().into_iter().collect()
        } else {
            BTreeSet::new()
        });
    };
    let list = move || {
        (!empty.get()).then(|| view! {
            <label class="flex items-center gap-2 text-sm">
                <input type="checkbox" disabled=move || disabled.get() on:change=all
                    prop:checked=move || checked.with(Vec::len) == keys.with(Vec::len) />
                {tr("all")}
            </label>
            <ul class="max-h-80 divide-y divide-line overflow-y-auto rounded-lg border border-line px-2">
                <For each=move || keys.get() key=|url| url.clone() children=row />
            </ul>
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class=BUTTON
                    disabled=move || disabled.get() || checked.with(Vec::is_empty)
                    on:click=move |_| start(CompanyRecrawlAction::Send, checked.get_untracked())>
                    {tr("send")}
                </button>
                {move || (!queued.with(Vec::is_empty)).then(|| view! {
                    <button type="button" class=BUTTON disabled=move || disabled.get()
                        on:click=move |_| start(CompanyRecrawlAction::Refresh, queued.get_untracked())>
                        {tr("refresh")}
                    </button>
                })}
                {move || pending.get().then(|| view! {
                    <span role="status" class="text-xs text-ink-muted">{tr("pending")}</span>
                })}
            </div>
        })
    };
    let muted = |text: String| view! { <p class="text-xs text-ink-muted">{text}</p> };
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line p-3"
            aria-busy=move || pending.get().to_string()>
            <h5 class="text-sm font-medium">{tr("title")}</h5>
            {move || Some(unchecked.get()).filter(|n| *n > 0).map(|n| muted(translate(
                "traffic.webmaster.recrawl.unchecked",
                Options { count: Some(n as f64), ..Default::default() },
            )))}
            {move || (!bound.get()).then(|| muted(tr("connect")))}
            {move || (empty.get() && unchecked.get() == 0).then(|| muted(tr("empty")))}
            {list}
            {move || (!missing.with(Vec::is_empty)).then(|| view! {
                <ul class="list-disc break-all pl-4 text-xs text-status-problem">
                    {missing.get().into_iter().map(|(url, error)| view! {
                        <li>{url}" · "{error_text(&error)}</li>
                    }).collect_view()}
                </ul>
            })}
        </section>
    }
}
