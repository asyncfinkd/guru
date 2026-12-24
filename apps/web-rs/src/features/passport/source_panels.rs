//! «Как предоставить доступ» and «Подробности» of a source card. Port of
//! `passport-source-panels.tsx` and `passport-webmaster-summary.tsx`.

use guru_contracts::{
    DirectImportStatus, YandexConnectionState, YandexGuideNote, YandexSource, YandexSourceView,
    YandexSources,
};
use guru_ui::use_controlled_select;
use leptos::{ev::SubmitEvent, html, prelude::*, task::spawn_local};
use serde_json::Value;
use wasm_bindgen_futures::JsFuture;

use super::model::{K, filled, resource_label, role_key, t_or, tk, tka, updated_text};
use super::page::short_time;
use super::source_actions::{Pending, SourceActions};
use crate::forms::serial_save::js_trim;
use crate::i18n::{Options, translate, translate_value};
use crate::queries::{ProjectKey, use_api_queries};

const BUTTON: &str =
    "rounded-lg border border-line bg-surface px-3 py-1 text-sm disabled:opacity-50";

/// Where each guide sends the owner; labels are in i18n `passportSources.docs`.
fn links(source: YandexSource) -> (&'static str, &'static [&'static str]) {
    match source {
        YandexSource::Webmaster => (
            "https://webmaster.yandex.ru/",
            &["https://yandex.ru/support/webmaster/ru/service/rights-management"],
        ),
        YandexSource::Metrika => (
            "https://metrika.yandex.ru/",
            &["https://yandex.ru/support/metrica/ru/general/access"],
        ),
        YandexSource::Wordstat => (
            "https://console.yandex.cloud/",
            &["https://aistudio.yandex.ru/ru/docs/search-api/concepts/wordstat"],
        ),
        YandexSource::Direct => (
            "https://direct.yandex.ru/",
            &[
                "https://yandex.ru/support/direct/ru/campaigns/mcc",
                "https://yandex.ru/support/direct/ru/campaigns/representatives",
                "https://yandex.ru/dev/direct/doc/ru/concepts/access",
            ],
        ),
    }
}

fn texts(key: &str) -> Vec<String> {
    match translate_value(&format!("{K}.{key}"), Options::default()) {
        Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    }
}

/// `value || t('unconfirmed')`.
fn or_unconfirmed(value: &str) -> String {
    if value.is_empty() {
        tk("unconfirmed")
    } else {
        value.to_owned()
    }
}

#[component]
pub(super) fn Guide(
    source: YandexSource,
    view: Memo<YandexSourceView>,
    data: Memo<YandexSources>,
) -> impl IntoView {
    let s = source.as_str();
    let (home, docs) = links(source);
    let labels = texts(&format!("docs.{s}"));
    let copied = RwSignal::new(None::<String>);
    view! {
        <div id=format!("passport-{s}-guide") class="mt-3 flex flex-col gap-2 text-sm">
            {(source != YandexSource::Wordstat).then(|| view! { <ConnectionSummary source view data copied /> })}
            <h4 class="font-semibold">{tk("whatTitle")}</h4>
            <p>{tk(&format!("what.{s}"))}</p>
            <h4 class="font-semibold">{tk("stepsTitle")}</h4>
            <ol class="list-decimal pl-5">
                <li>
                    <a href=home target="_blank" rel="noopener noreferrer" class="text-brand underline">{tk(&format!("open.{s}"))}</a>
                    "."
                </li>
                {texts(&format!("steps.{s}")).into_iter().map(|step| view! { <li>{step}</li> }).collect_view()}
            </ol>
            <h4 class="font-semibold">{tk("checkTitle")}</h4>
            <p>{tk(&format!("check.{s}"))}</p>
            <p>
                {docs.iter().zip(labels).enumerate().map(|(i, (href, label))| view! {
                    <span>
                        {(i > 0).then_some(" · ")}
                        <a href=*href target="_blank" rel="noopener noreferrer" class="text-brand underline">{label}</a>
                    </span>
                }).collect_view()}
            </p>
            {move || copied.get().map(|text| view! { <span role="status" class="text-ink-muted">{text}</span> })}
        </div>
    }
}

#[component]
fn ConnectionSummary(
    source: YandexSource,
    view: Memo<YandexSourceView>,
    data: Memo<YandexSources>,
    copied: RwSignal<Option<String>>,
) -> impl IntoView {
    let value = Memo::new(move |_| {
        view.with(|view| {
            let resource = view.resource.as_ref();
            let id = resource.map(|r| r.id.as_str()).filter(|id| !id.is_empty());
            match source {
                YandexSource::Webmaster => data.with(|data| data.target.clone()),
                YandexSource::Metrika => id
                    .map(str::to_owned)
                    .unwrap_or_else(|| data.with(|data| data.counter.clone())),
                _ => resource
                    .map(|r| r.owner.as_str())
                    .filter(|owner| !owner.is_empty())
                    .or(id)
                    .unwrap_or_default()
                    .to_owned(),
            }
        })
    });
    let from_settings = Memo::new(move |_| {
        source != YandexSource::Webmaster
            && view.with(|view| view.resource.is_none())
            && value.with(|value| !value.is_empty())
    });
    let login = Memo::new(move |_| {
        view.with(|view| {
            view.account
                .as_ref()
                .filter(|_| view.state != YandexConnectionState::Reauthorize)
                .map(|account| account.login.clone())
                .unwrap_or_default()
        })
    });
    let known = Memo::new(move |_| login.with(|login| !login.is_empty()));
    let direct = source == YandexSource::Direct;
    let role = move || {
        view.with(|view| view.account.as_ref().map(|account| account.role.clone()))
            .filter(|role| direct && known.get() && !role.is_empty())
            .map(|role| format!(" · {role}"))
    };
    let role_note = move || {
        view.with(role_key)
            .filter(|_| direct && known.get())
            .map(|key| view! { <p class="text-ink-muted">{tk(&format!("directRole.{key}"))}</p> })
    };
    let copy = move |_| {
        let write = window()
            .navigator()
            .clipboard()
            .write_text(&login.get_untracked());
        spawn_local(async move {
            let key = match JsFuture::from(write).await {
                Ok(_) => "copied",
                Err(_) => "copyFailed",
            };
            copied.try_set(Some(tk(key)));
        });
    };
    view! {
        <div class="flex flex-col gap-1">
            <p>
                {tk(&format!("resource.{}", source.as_str()))}" · "{move || value.with(|value| or_unconfirmed(value))}
                {move || from_settings.get().then(|| tk("fromSettings"))}
            </p>
            <p>
                {tk("login")}" · "{move || login.with(|login| or_unconfirmed(login))}
                {role}
                {move || known.get().then(|| view! {
                    <button type="button" class="ml-2 text-brand underline" on:click=copy>{tk("copyLogin")}</button>
                })}
            </p>
            {role_note}
            <p role="status" class="text-ink-muted">
                {move || view.with(|view| data.with(|data| note_text(view, &data.target)))}
            </p>
        </div>
    }
}

fn note_text(view: &YandexSourceView, target: &str) -> String {
    if view.note == YandexGuideNote::Denied {
        let code =
            view.error
                .as_deref()
                .unwrap_or(if view.state == YandexConnectionState::Reauthorize {
                    "authorization_revoked"
                } else {
                    ""
                });
        let denied = view.source == YandexSource::Metrika
            && code == "permission_missing"
            && view.metrika_read_scope == Some(true);
        return tk("deniedPrefix")
            + &if denied {
                tk("feedback.metrikaResourceDenied")
            } else {
                t_or(&format!("{K}.actions.{code}"), tk("deniedFallback"))
            };
    }
    if target.is_empty() {
        tk("noSite")
    } else {
        tk(&format!("note.{}", view.note.as_str()))
    }
}

fn source_facts(
    view: &YandexSourceView,
    updated: Option<&DirectImportStatus>,
    data: &YandexSources,
) -> Vec<(&'static str, String)> {
    let source = view.source;
    let or = |text: &str, key: &str| {
        if text.is_empty() {
            tk(&format!("facts.{key}"))
        } else {
            text.to_owned()
        }
    };
    let account = match &view.account {
        _ if source == YandexSource::Wordstat => tk(if authorized(view) {
            "facts.serverKey"
        } else {
            "facts.accountValue"
        }),
        Some(account) if authorized(view) => {
            let name = if account.login.is_empty() {
                &account.id
            } else {
                &account.login
            };
            let name = or(name, "authorizedValue");
            if account.role.is_empty() {
                name
            } else {
                format!("{name} · {}", account.role)
            }
        }
        _ => tk("facts.accountValue"),
    };
    let denied = view.access.as_deref() == Some("forbidden")
        || (source == YandexSource::Metrika
            && view.error.as_deref() == Some("permission_missing")
            && view.metrika_read_scope == Some(true));
    let api = tk(if view.state == YandexConnectionState::Connected {
        "facts.apiConfirmed"
    } else if denied {
        "facts.apiDenied"
    } else {
        "facts.apiValue"
    });
    let mut facts = vec![("account", account)];
    if source == YandexSource::Metrika {
        facts.push(("counter", or(&data.counter, "counterUnknown")));
        facts.push(("target", or(&data.target, "resourceValue")));
        facts.push((
            "oauthScope",
            tk(match view.metrika_read_scope {
                None => "facts.scope.unknown",
                Some(true) => "facts.scope.granted",
                Some(false) => "facts.scope.missing",
            }),
        ));
    }
    facts.push((
        "resource",
        view.resource
            .as_ref()
            .map_or_else(|| tk("facts.resourceValue"), resource_label),
    ));
    if let Some(resource) = view
        .resource
        .as_ref()
        .filter(|resource| source == YandexSource::Direct && !resource.campaigns.is_empty())
    {
        facts.push(("campaigns", resource.campaigns.join(", ")));
    }
    facts.push(("api", api));
    facts.push((
        "checked",
        view.checked_at.map_or_else(
            || tk("facts.checkedValue"),
            |at| short_time(&at.to_rfc3339()),
        ),
    ));
    facts.push((
        "updated",
        updated_text(updated, short_time).unwrap_or_else(|| tk("facts.updatedValue")),
    ));
    if let Some(error) = filled(&view.error) {
        facts.push(("diagnostics", error.to_owned()));
    }
    facts
}

fn authorized(view: &YandexSourceView) -> bool {
    matches!(
        view.state,
        YandexConnectionState::Authorized | YandexConnectionState::Connected
    )
}

/// «Подробности» with «Отключить».
#[component]
pub(super) fn Details(
    source: YandexSource,
    view: Memo<YandexSourceView>,
    data: Memo<YandexSources>,
    /// The Direct API import, for «Последнее обновление».
    import: Memo<Option<DirectImportStatus>>,
    actions: SourceActions,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] checking: Signal<bool>,
) -> impl IntoView {
    let direct = source == YandexSource::Direct;
    let facts = Memo::new(move |_| {
        let import = if direct { import.get() } else { None };
        view.with(|view| data.with(|data| source_facts(view, import.as_ref(), data)))
    });
    let granted = Memo::new(move |_| view.with(authorized));
    let actionable = Memo::new(move |_| {
        source != YandexSource::Wordstat
            && (granted.get() || view.with(|view| view.state == YandexConnectionState::Reauthorize))
    });
    let unverified = Memo::new(move |_| {
        view.with(|view| view.resource.as_ref()?.unverified_campaign_count)
            .filter(|count| direct && *count > 0)
    });
    let choosing = Memo::new(move |_| {
        actions.pending.with(|pending| {
            pending
                .get(&source)
                .is_some_and(|pending| !pending.options.is_empty())
        })
    });
    view! {
        <div id=format!("passport-{}-details", source.as_str()) class="mt-3 flex flex-col gap-3 text-sm">
            <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                {move || facts.get().into_iter().map(|(fact, value)| {
                    let label = match fact {
                        "campaigns" => tk("advertiser.campaigns"),
                        fact => tk(&format!("facts.{fact}")),
                    };
                    view! {
                        <div class="contents">
                            <dt class="text-ink-muted">{label}</dt>
                            <dd>{value}</dd>
                        </div>
                    }
                }).collect_view()}
            </dl>
            {move || unverified.get().map(|count| {
                let text = translate(
                    &format!("{K}.advertiser.unverifiedCampaigns"),
                    Options { count: Some(count as f64), ..Default::default() },
                );
                view! { <p class="text-ink-muted">{text}</p> }
            })}
            {move || (source == YandexSource::Metrika && granted.get()).then(|| view! {
                <p class="text-ink-muted">{tk("feedback.chooseMetrikaAccount")}</p>
            })}
            {move || choosing.get().then(|| view! { <ResourceChoice source actions /> })}
            {move || (direct && granted.get()).then(|| view! { <AdvertiserForm view busy actions /> })}
            {move || actionable.get().then(|| view! {
                <div class="flex flex-wrap gap-2">
                    {move || granted.get().then(|| view! {
                        <button type="button" class=BUTTON disabled=move || busy.get() on:click=move |_| actions.check(source)>
                            {move || tk(if checking.get() { "checking" } else { "checkRights" })}
                        </button>
                    })}
                    <button type="button" class=BUTTON disabled=move || busy.get() on:click=move |_| actions.connect(source)>
                        {tk("reauthorize")}
                    </button>
                    <button type="button" class=BUTTON disabled=move || busy.get() on:click=move |_| actions.disconnect(source)>
                        {tk("disconnect")}
                    </button>
                </div>
            })}
        </div>
    }
}

#[component]
fn ResourceChoice(source: YandexSource, actions: SourceActions) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    let with = move |read: fn(&Pending) -> String| {
        Signal::derive(move || {
            actions
                .pending
                .with(|pending| pending.get(&source).map(read).unwrap_or_default())
        })
    };
    let selected = with(|pending| pending.selected.clone());
    use_controlled_select(node, selected.into());
    let options = Memo::new(move |_| {
        actions.pending.with(|pending| {
            pending
                .get(&source)
                .map(|pending| pending.options.clone())
                .unwrap_or_default()
        })
    });
    view! {
        <label class="flex flex-col gap-1">
            {tk("chooseResource")}
            <select node_ref=node id=format!("passport-{}-choice", source.as_str())
                class="rounded-lg border border-line bg-surface px-2 py-1"
                prop:value=move || selected.get()
                on:change=move |event| actions.choose(source, event_target_value(&event))>
                <option value="">{tk("notChosen")}</option>
                {move || options.get().into_iter().map(|resource| view! {
                    <option value=resource.id.clone()>{resource_label(&resource)}</option>
                }).collect_view()}
            </select>
        </label>
    }
}

/// Direct «Логин рекламодателя»: the advertiser whose campaigns belong to the
/// project (a managed advertiser or an agency sub-client).
#[component]
fn AdvertiserForm(
    view: Memo<YandexSourceView>,
    busy: Signal<bool>,
    actions: SourceActions,
) -> impl IntoView {
    let login = RwSignal::new(view.with_untracked(|view| view.advertiser.clone()));
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        actions.advertiser(login.with_untracked(|login| js_trim(login).to_owned()));
    };
    view! {
        <form class="flex flex-col gap-1" on:submit=submit>
            <label for="passport-direct-advertiser">{tk("advertiser.label")}</label>
            <div class="flex flex-wrap gap-2">
                <input id="passport-direct-advertiser" class="rounded-lg border border-line bg-surface px-2 py-1"
                    prop:value=move || login.get() maxlength="100" autocomplete="off" spellcheck="false"
                    on:input=move |event| login.set(event_target_value(&event)) />
                <button type="submit" disabled=move || busy.get() class=BUTTON>{tk("advertiser.find")}</button>
            </div>
            <p class="text-ink-muted">{tk("advertiser.hint")}</p>
        </form>
    }
}

/// «Сводка Яндекса» under a connected Webmaster card: SQI, pages in search and
/// excluded, site problems by severity.
#[component]
pub(super) fn WebmasterSummary(project_key: ProjectKey) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let query = queries.webmaster_summary.observe(move || Some(project_key));
    let state = Memo::new(move |_| {
        if query.error().is_some() {
            Some(Err(()))
        } else {
            query.data().map(Ok)
        }
    });
    let tw = |key: &str| tk(&format!("webmasterSummary.{key}"));
    let count = |n: Option<u64>| n.map_or_else(|| "—".to_owned(), |n| n.to_string());
    (move || match state.get() {
        None => view! { <p class="mt-2 text-sm text-ink-muted">{tw("loading")}</p> }.into_any(),
        Some(Err(())) => {
            view! { <p class="mt-2 text-sm text-status-problem">{tw("error")}</p> }.into_any()
        }
        Some(Ok(summary)) => {
            let line = tka(
                "webmasterSummary.line",
                &[
                    ("searchable", &count(summary.searchable_pages)),
                    ("excluded", &count(summary.excluded_pages)),
                ],
            );
            let sqi = summary.sqi.map(|sqi| {
                format!(
                    " {}",
                    tka("webmasterSummary.sqi", &[("value", &sqi.to_string())])
                )
            });
            let problems = tka(
                "webmasterSummary.problems",
                &[
                    ("fatal", &count(summary.fatal)),
                    ("critical", &count(summary.critical)),
                    ("possible", &count(summary.possible_problem)),
                    ("recommendation", &count(summary.recommendation)),
                ],
            );
            view! {
                <section aria-label=tw("title") class="mt-2 text-sm">
                    <h4 class="font-medium">{tw("title")}</h4>
                    <p>{line}{sqi}</p>
                    <p class="text-ink-muted">{problems}</p>
                </section>
            }
            .into_any()
        }
    })
    .into_any()
}
