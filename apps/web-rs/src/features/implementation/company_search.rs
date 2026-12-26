//! «Платные инструменты компании» and «Яндекс Директ / Поиск · Компания»: the
//! groups of each intent. Port of `company-search.tsx`.

use std::collections::HashSet;

use guru_api_client::ApiClient;
use guru_contracts::{
    CompanyLaunchPlacement, CompanySearch, CompanySearchCreate, CompanySearchGroup,
    CompanySearchIntent, CompanySearchUnavailable, CompanySearchUpdate, GateSlug, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::company_groups_model::{Choice, choices, moves, usable};
use super::company_launch::{LaunchGroup, LaunchPanel, PreparationBadge};
use super::company_rsya::CompanyRsyaCard;
use super::group_budget::GroupBudget;
use super::message::kept;
use super::plan::SMALL;
use super::search_direct::GroupFacts;
use super::search_groups::{tg, tga};
use super::search_phrases::{Filters, matches};
use crate::features::analytics::wordstat_frequency::FrequencyReadout;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::queries::use_api_queries;

const K: &str = "implementation.companySearch";
const WORDSTAT: &str = "analytics.demand.wordstat";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tw(key: &str) -> String {
    t(&format!("{WORDSTAT}.{key}"))
}

/// What was read last. A closed plan reads nothing, but its groups and an open
/// editor stay.
pub fn kept_open<T: Clone + PartialEq + Send + Sync + 'static>(
    visible: Signal<bool>,
    read: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<Option<T>> {
    Memo::new(move |previous: Option<&Option<T>>| {
        read().or_else(|| {
            let hidden = !visible.get();
            previous.cloned().flatten().filter(|_| hidden)
        })
    })
}

/// The groups are read once the plan has been opened.
#[component]
pub fn CompanyPaidTools(project: Uuid, #[prop(into)] visible: Signal<bool>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.company_search.observe(move || {
        let key = cache.project_key(Some(project));
        key.filter(|_| visible.get())
    });
    let data = kept_open(visible, move || query.data());
    let failure = kept_open(visible, move || query.failure());
    let open = RwSignal::new(false);
    // A failed read does not say which groups there are.
    let ids = Signal::derive(move || {
        let known = visible.get() && query.failure().is_none();
        let data = query.data().filter(|_| known)?;
        let groups = data.intents.into_iter().flat_map(|of| of.groups);
        let groups = groups.filter(|group| !group.phrases.is_empty());
        Some(groups.map(|group| group.id).collect::<Vec<_>>())
    });
    let waiting = move || open.get() && data.with(Option::is_none) && failure.with(Option::is_none);
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || data.get());
            view! { <Intents project data /> }
        })
    };
    view! {
        <section class="flex flex-col gap-2">
            <h4 class="font-semibold">{tk("title")}</h4>
            <Disclosure id="g4-company-direct-search" preference="company-paid-tools"
                class_name="rounded-lg border border-line" on_toggle=Callback::new(move |next| open.set(next))>
                <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 font-medium">
                    <span>{tk("search")}</span>
                    <PreparationBadge project placement=CompanyLaunchPlacement::Search groups=ids />
                </summary>
                <div class="flex flex-col gap-3 border-t border-line p-3">
                    <h5 class="font-semibold">{tk("step")}</h5>
                    {move || waiting().then(|| view! { <Skeleton class_name="h-20" /> })}
                    {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                    {body}
                </div>
            </Disclosure>
            <CompanyRsyaCard project visible />
        </section>
    }
    .into_any()
}

#[component]
fn Intents(project: Uuid, data: Memo<CompanySearch>) -> impl IntoView {
    let intents = Memo::new(move |_| {
        data.with(|data| data.intents.iter().map(|of| of.intent).collect::<Vec<_>>())
    });
    let empty = move || {
        intents.with(Vec::is_empty).then(|| {
            view! {
                <p class="flex flex-wrap gap-2 text-ink-muted">
                    {tk("empty")}" "<SourceLink project keywords=true />
                </p>
            }
        })
    };
    let forecast = Memo::new(move |_| data.with(|data| data.forecast.clone()));
    let groups = Memo::new(move |_| data.with(launch_groups));
    view! {
        {empty}
        <For each=move || intents.get() key=|intent| *intent let:of>
            <IntentCard project intent=kept(move || {
                data.with(|data| data.intents.iter().find(|intent| intent.intent == of).cloned())
            }) />
        </For>
        {move || forecast.get().map(|of| view! { <GroupBudget assessment=of campaign=true /> })}
        <LaunchPanel project placement=CompanyLaunchPlacement::Search groups />
    }
}

fn launch_groups(data: &CompanySearch) -> Vec<LaunchGroup> {
    let intents = data.intents.iter();
    let groups = intents.flat_map(|of| (1..).zip(&of.groups).map(move |group| (of.intent, group)));
    let groups = groups.filter(|(_, (_, group))| !group.phrases.is_empty());
    let groups = groups.map(|(intent, (number, group))| {
        let intent = t(&format!("startingPoint.intent.names.{}", intent.as_str()));
        let number = i32::to_string(&number);
        let own = ta(
            "implementation.paidTools.groups.group",
            &[("number", &number)],
        );
        let phrases = group.phrases.iter();
        LaunchGroup {
            id: group.id,
            name: format!("{intent} · {own}"),
            phrases: phrases.map(|phrase| phrase.text.clone()).collect(),
            segment: String::new(),
            interests: String::new(),
            forecast: group.forecast.clone(),
        }
    });
    groups.collect()
}

#[component]
fn SourceLink(project: Uuid, keywords: bool) -> impl IntoView {
    let (gate, block, text) = if keywords {
        (
            GateSlug::StartingPoint,
            "gate0-block-keyword-foundation",
            "keywords",
        )
    } else {
        (
            GateSlug::Analytics,
            "analytics-company-comparison",
            "relevance",
        )
    };
    let href = format!("{}#{block}", gate_path(project, gate));
    view! { <A href attr:class="underline underline-offset-2">{tk(text)}</A> }
}

/// The editor that is open in a card: a new group or a saved one as it was when
/// the editor opened.
#[derive(Clone, PartialEq)]
enum Editing {
    New,
    Group(Box<CompanySearchGroup>),
}

#[component]
fn IntentCard(project: Uuid, intent: Memo<CompanySearchIntent>) -> impl IntoView {
    let name = intent.with_untracked(|of| of.intent);
    let editing = RwSignal::new(None::<Editing>);
    let busy = Memo::new(move |_| editing.with(Option::is_some));
    let new = Memo::new(move |_| editing.with(|of| *of == Some(Editing::New)));
    let ids = Memo::new(move |_| {
        intent.with(|of| of.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    let unavailable = Memo::new(move |_| intent.with(|of| of.unavailable));
    let movable = Memo::new(move |_| {
        intent.with(|of| {
            let mut phrases = of.groups.iter().flat_map(|group| &group.phrases);
            phrases.any(usable)
        })
    });
    let closed = move || busy.get() || (unavailable.get().is_some() && !movable.get());
    let create = move || {
        if new.get() {
            view! { <DraftEditor project intent editing /> }.into_any()
        } else {
            view! {
                <button type="button" class=format!("{SMALL} self-start") disabled=closed
                    on:click=move |_| editing.set(Some(Editing::New))>
                    {tg("create")}
                </button>
            }
            .into_any()
        }
    };
    let reason = move || {
        unavailable.get().map(|of| {
            let link = (of != CompanySearchUnavailable::AlreadyAssigned).then(|| {
                let keywords = of == CompanySearchUnavailable::NoConfirmedPhrases;
                view! { <SourceLink project keywords /> }
            });
            view! {
                <p class="flex flex-wrap gap-2 text-ink-muted">
                    {tk(&format!("unavailable.{}", of.as_str()))}
                    {link}
                </p>
            }
        })
    };
    let title = t(&format!("startingPoint.intent.names.{}", name.as_str()));
    view! {
        <Disclosure preference=format!("search-intent:{}", name.as_str()) class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 font-medium">{title}</summary>
            <div class="flex flex-col gap-3 border-t border-line p-3">
                <For each=move || ids.get() key=|id| *id let:id>
                    <GroupCard project intent editing group=kept(move || {
                        intent.with(|of| of.groups.iter().find(|group| group.id == id).cloned())
                    }) />
                </For>
                {create}
                {reason}
            </div>
        </Disclosure>
    }
}

#[component]
fn GroupCard(
    project: Uuid,
    intent: Memo<CompanySearchIntent>,
    editing: RwSignal<Option<Editing>>,
    group: Memo<CompanySearchGroup>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let of_intent = intent.with_untracked(|of| of.intent);
    let number = kept(move || {
        intent.with(|of| {
            let at = of.groups.iter().position(|group| group.id == id)?;
            Some(at + 1)
        })
    });
    let own = Memo::new(move |_| {
        editing.with(|of| matches!(of, Some(Editing::Group(group)) if group.id == id))
    });
    let busy = Memo::new(move |_| editing.with(Option::is_some));
    let edit = move || {
        (!own.get()).then(|| {
            let edit = move |_| editing.set(Some(Editing::Group(Box::new(group.get_untracked()))));
            view! {
                <button type="button" class=format!("{SMALL} ml-auto") disabled=move || busy.get() on:click=edit>
                    {tg("edit")}
                </button>
            }
        })
    };
    let phrases = Memo::new(move |_| group.with(|group| group.phrases.clone()));
    let body = move || {
        if own.get() {
            return view! { <DraftEditor project intent editing /> }.into_any();
        }
        let phrases = phrases.get().into_iter().map(|phrase| {
            view! {
                <li>
                    {phrase.text}
                    <FrequencyReadout frequency=Signal::stored(phrase.frequency)
                        intent=Signal::stored(Some(of_intent)) relevance=Signal::stored(phrase.relevance) />
                </li>
            }
        });
        let phrases = phrases.collect_view();
        view! { <ul class="mt-1 list-disc pl-5 text-ink-muted">{phrases}</ul> }.into_any()
    };
    let forecast = Memo::new(move |_| group.with(|group| group.forecast.clone()));
    view! {
        <article id=format!("company-search-group-{id}") class="rounded-lg border border-line p-3">
            <div class="flex flex-wrap items-center gap-2">
                <h6 class="font-medium">{move || tga("group", &[("number", &number.get().to_string())])}</h6>
                <span class="text-xs text-ink-muted">{tg("draftGroup")}</span>
                {edit}
            </div>
            {body}
            {move || forecast.get().map(|of| view! { <GroupBudget assessment=of /> })}
        </article>
    }
}

#[component]
fn DraftEditor(
    project: Uuid,
    intent: Memo<CompanySearchIntent>,
    editing: RwSignal<Option<Editing>>,
) -> impl IntoView {
    let of_intent = intent.with_untracked(|of| of.intent);
    let group = match editing.get_untracked() {
        Some(Editing::Group(group)) => Some(group),
        _ => None,
    };
    let id = group.as_ref().map(|group| group.id);
    let version = group.as_ref().map(|group| group.version);
    let first: HashSet<String> = match &group {
        Some(group) => group.phrases.iter().map(|of| of.key.clone()).collect(),
        None => intent.with_untracked(|of| of.candidates.iter().map(|of| of.key.clone()).collect()),
    };
    let selected = RwSignal::new(first);
    let band = RwSignal::new("all".to_owned());
    let all = Memo::new(move |_| intent.with(|intent| choices(intent, group.as_deref())));
    let visible = Memo::new(move |_| {
        let band = band.get();
        all.with(|all| {
            let shown = all.iter().filter(|of| {
                let known = of.phrase.frequency.as_ref().map(|of| of.band.as_str());
                matches(&band, known)
            });
            shown.cloned().collect::<Vec<_>>()
        })
    });
    let chosen = Memo::new(move |_| {
        selected.with(|selected| {
            all.with(|all| {
                let chosen = all.iter().filter(|of| selected.contains(&of.phrase.key));
                chosen.cloned().collect::<Vec<_>>()
            })
        })
    });
    let none = Memo::new(move |_| chosen.with(Vec::is_empty));
    let save = Save::new(project);
    let queries = use_api_queries().ok();
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(queries) = queries.clone() else {
            return;
        };
        if none.get_untracked() || save.pending.get_untracked() {
            return;
        }
        let chosen = chosen.get_untracked();
        let phrase_keys: Vec<_> = chosen.iter().map(|of| of.phrase.key.clone()).collect();
        let moves = moves(&chosen);
        let request = async move |api: ApiClient| {
            let answer = match (id, version) {
                (Some(id), Some(version)) => {
                    let body = CompanySearchUpdate {
                        moves,
                        phrase_keys,
                        version,
                    };
                    api.update_company_search_group(project, id, &body).await
                }
                _ => {
                    let body = CompanySearchCreate {
                        intent: of_intent,
                        moves,
                        phrase_keys,
                    };
                    api.create_company_search_group(project, &body).await
                }
            };
            // A refused save reads the groups again: they may have changed.
            if answer.is_err()
                && let Some(key) = queries.cache.project_key(Some(project))
            {
                queries.company_search.refetch(key).await;
            }
            answer
        };
        save.send(
            request,
            |queries, key, next| queries.company_search_saved(key, next),
            move || editing.set(None),
        );
    };
    let row = move |choice: Choice| {
        let Choice { phrase, source } = choice;
        let key = StoredValue::new(phrase.key);
        let checked =
            Memo::new(move |_| selected.with(|of| key.with_value(|key| of.contains(key))));
        let toggle = move |event| {
            let add = event_target_checked(&event);
            selected.update(|selected| {
                if add {
                    selected.insert(key.get_value());
                } else {
                    key.with_value(|key| selected.remove(key));
                }
            });
        };
        let from = source.map(|(.., number)| {
            let number = number.to_string();
            let text = ta(&format!("{WORDSTAT}.move_from"), &[("number", &number)]);
            view! { <span class="block text-status-work text-xs">{text}</span> }
        });
        view! {
            <label class="flex items-start gap-2">
                <input type="checkbox" aria-label=phrase.text.clone() class="mt-1"
                    prop:checked=move || checked.get() on:change=toggle />
                <span>
                    {phrase.text}
                    {from}
                    <FrequencyReadout frequency=Signal::stored(phrase.frequency)
                        intent=Signal::stored(Some(of_intent)) relevance=Signal::stored(phrase.relevance) />
                </span>
            </label>
        }
    };
    let choose = move |_| {
        let keys = visible.with_untracked(|all| {
            let keys = all.iter().map(|of| of.phrase.key.clone());
            keys.collect()
        });
        selected.set(keys);
    };
    let count = move || {
        let count = chosen.with(Vec::len).to_string();
        ta(&format!("{WORDSTAT}.selected"), &[("count", &count)])
    };
    let facts = id.map(|group| {
        view! { <GroupFacts project product=None placement=CompanyLaunchPlacement::Search group /> }
    });
    let pending = move || save.pending.get();
    view! {
        <form class="mt-2 flex flex-col gap-2" on:submit=send>
            {facts}
            <fieldset disabled=pending class="flex flex-col gap-1">
                <legend class="pb-1 font-medium">{tk("review")}</legend>
                <Filters band />
                <p class="text-xs text-ink-muted">{tw("hold")}</p>
                <div class="flex flex-wrap gap-2 text-xs">
                    <button type="button" class=SMALL on:click=choose>{tw("select_visible")}</button>
                    <button type="button" class=SMALL on:click=move |_| selected.set(HashSet::new())>
                        {tw("clear_selection")}
                    </button>
                    <span>{count}</span>
                </div>
                <For each=move || visible.get() key=|of| {
                    let source = of.source;
                    (of.phrase.key.clone(), source, serde_json::to_string(&of.phrase).unwrap_or_default())
                } children=row />
            </fieldset>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div class="flex gap-2">
                <button type="submit" class=SMALL disabled=move || none.get() || pending()>{tk("save")}</button>
                <button type="button" class=SMALL disabled=pending on:click=move |_| editing.set(None)>
                    {t("projects.cancel")}
                </button>
            </div>
        </form>
    }
}
