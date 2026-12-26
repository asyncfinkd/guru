//! «Яндекс Директ / РСЯ · Компания»: the ad groups of the company. Port of
//! `company-rsya.tsx`.

use guru_api_client::ApiClient;
use guru_contracts::{
    CompanyLaunchPlacement, CompanyRsya, CompanyRsyaDraft, CompanyRsyaGroup, CompanyRsyaUpdate,
    GateSlug, RsyaAudience, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton, use_controlled_select};
use leptos::{html, prelude::*};
use leptos_router::components::A;

use super::company_groups_model::offers;
use super::company_launch::{EditGroup, LaunchGroup, LaunchPanel, PreparationBadge};
use super::company_search::kept_open;
use super::message::kept;
use super::plan::SMALL;
use super::rsya_audience::AudienceFields;
use super::rsya_groups::CompetitorSites;
use super::search_groups::tg;
use super::tool_fields::{Choice, INPUT, LABEL};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::queries::use_api_queries;

const K: &str = "implementation.companyRsya";
const FIELDS: &str = "implementation.paidTools.rsya.groups";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

fn tf(key: &str) -> String {
    t(&format!("{FIELDS}.{key}"))
}

/// The editor that is open: a new group or a saved one as it was when the
/// editor opened.
#[derive(Clone, PartialEq)]
enum Editing {
    New,
    Group(CompanyRsyaGroup),
}

#[component]
pub fn CompanyRsyaCard(project: Uuid, #[prop(into)] visible: Signal<bool>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.company_rsya.observe(move || {
        let key = cache.project_key(Some(project));
        key.filter(|_| visible.get())
    });
    let data = kept_open(visible, move || query.data());
    let failure = kept_open(visible, move || query.failure());
    let open = RwSignal::new(false);
    let editing = RwSignal::new(None::<Editing>);
    // The groups are read again, unless that is happening already.
    let groups = StoredValue::new_local(queries.company_rsya);
    let edit = Callback::new(move |of: Editing| {
        editing.set(Some(of));
        if !query.fetching.get_untracked()
            && let Some(key) = cache.project_key(Some(project))
        {
            groups.with_value(|groups| groups.invalidate_exact(&key));
        }
    });
    // A failed read does not say which groups there are.
    let ids = Signal::derive(move || {
        let known = visible.get() && query.failure().is_none();
        let data = query.data().filter(|_| known)?;
        Some(data.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    let waiting = move || open.get() && data.with(Option::is_none) && failure.with(Option::is_none);
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || data.get());
            view! { <Groups project data editing edit /> }
        })
    };
    view! {
        <Disclosure id="g4-company-direct-rsya" preference="company-rsya:CompanyRsyaCard"
            class_name="rounded-lg border border-line" on_toggle=Callback::new(move |next| open.set(next))>
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 font-medium">
                <span>{tk("title")}</span>
                <PreparationBadge project placement=CompanyLaunchPlacement::Rsya groups=ids />
            </summary>
            <div class="flex flex-col gap-3 border-t border-line p-3">
                <h5 class="font-semibold">{tf("editingTitle")}</h5>
                {move || waiting().then(|| view! { <Skeleton class_name="h-20" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </div>
        </Disclosure>
    }
    .into_any()
}

#[component]
fn Groups(
    project: Uuid,
    data: Memo<CompanyRsya>,
    editing: RwSignal<Option<Editing>>,
    edit: Callback<Editing>,
) -> impl IntoView {
    let ids = Memo::new(move |_| {
        data.with(|data| data.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    let busy = Memo::new(move |_| editing.with(Option::is_some));
    let new = Memo::new(move |_| editing.with(|of| *of == Some(Editing::New)));
    let groups = Memo::new(move |_| {
        data.with(|data| {
            let group = |(number, of): (usize, &CompanyRsyaGroup)| {
                let mut segments = data.segments.iter();
                let segment = segments.find(|item| Some(item.id) == of.segment_id);
                let name = if of.name.is_empty() {
                    let key = "implementation.paidTools.rsya.groups.title";
                    ta(key, &[("number", &number.to_string())])
                } else {
                    of.name.clone()
                };
                LaunchGroup {
                    id: of.id,
                    name,
                    phrases: Vec::new(),
                    segment: segment.map(|item| item.name.clone()).unwrap_or_default(),
                    interests: of.interests.clone(),
                    forecast: None,
                }
            };
            (1..).zip(&data.groups).map(group).collect::<Vec<_>>()
        })
    });
    let launch_edit = EditGroup {
        free: Signal::derive(move || !busy.get()),
        open: Callback::new(move |id: Uuid| {
            let group =
                data.with_untracked(|data| data.groups.iter().find(|of| of.id == id).cloned());
            let Some(group) = group else {
                return;
            };
            edit.run(Editing::Group(group));
            if let Some(card) = document().get_element_by_id(&format!("company-rsya-group-{id}")) {
                card.scroll_into_view();
            }
        }),
    };
    let add = move || {
        if new.get() {
            return view! { <GroupEditor project data editing /> }.into_any();
        }
        view! {
            <button type="button" class=format!("{SMALL} self-start") disabled=move || busy.get()
                on:click=move |_| edit.run(Editing::New)>
                {tf("add")}
            </button>
        }
        .into_any()
    };
    view! {
        <For each=move || ids.get() key=|id| *id let:id>
            <GroupCard project data editing edit id />
        </For>
        {add}
        <LaunchPanel project placement=CompanyLaunchPlacement::Rsya groups edit=launch_edit />
    }
}

#[component]
fn GroupCard(
    project: Uuid,
    data: Memo<CompanyRsya>,
    editing: RwSignal<Option<Editing>>,
    edit: Callback<Editing>,
    id: Uuid,
) -> impl IntoView {
    let place = kept(move || {
        data.with(|data| {
            let at = data.groups.iter().position(|group| group.id == id)?;
            Some((at + 1, data.groups[at].clone()))
        })
    });
    let name = move || {
        let (number, group) = place.get();
        if group.name.is_empty() {
            ta(
                &format!("{FIELDS}.title"),
                &[("number", &number.to_string())],
            )
        } else {
            group.name
        }
    };
    let own = Memo::new(move |_| {
        editing.with(|of| matches!(of, Some(Editing::Group(group)) if group.id == id))
    });
    let busy = Memo::new(move |_| editing.with(Option::is_some));
    let button = move || {
        (!own.get()).then(|| {
            let open = move |_| edit.run(Editing::Group(place.get_untracked().1));
            view! {
                <button type="button" class=format!("{SMALL} ml-auto") disabled=move || busy.get() on:click=open>
                    {tg("edit")}
                </button>
            }
        })
    };
    let segment = move || {
        let of = place.with(|(_, group)| group.segment_id);
        let name = data.with(|data| {
            let segment = data.segments.iter().find(|item| Some(item.id) == of);
            segment.map(|item| item.name.clone())
        });
        name.filter(|name| !name.is_empty()).unwrap_or_else(|| {
            tk(if of.is_some() {
                "segmentUnavailable"
            } else {
                "noSegment"
            })
        })
    };
    let page = move || {
        let of = place.with(|(_, group)| group.page_key.clone());
        let name = data.with(|data| {
            let page = data
                .pages
                .iter()
                .find(|item| Some(&item.key) == of.as_ref());
            page.map(|item| item.name.clone())
        });
        name.filter(|name| !name.is_empty()).unwrap_or_else(|| {
            let some = of.is_some_and(|key| !key.is_empty());
            tk(if some { "pageUnavailable" } else { "noPage" })
        })
    };
    let body = move || {
        if own.get() {
            return view! { <GroupEditor project data editing /> }.into_any();
        }
        view! { <p class="mt-1 break-words text-ink-muted">{segment}" · "{page}</p> }.into_any()
    };
    view! {
        <article id=format!("company-rsya-group-{id}") class="rounded-lg border border-line p-3">
            <div class="flex flex-wrap items-center gap-2">
                <h6 class="font-medium">{name}</h6>
                <span class="text-xs text-ink-muted">{tk("draft")}</span>
                {button}
            </div>
            {body}
        </article>
    }
}

/// A select over a draft, where a value that is no longer offered stays as a
/// disabled option.
#[component]
fn DraftSelect(
    text: &'static str,
    none: &'static str,
    unavailable: &'static str,
    value: RwSignal<String>,
    #[prop(into)] options: Signal<Vec<Choice>>,
) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    use_controlled_select(node, (move || value.get()).into());
    let gone = Memo::new(move |_| {
        let value = value.get();
        let known = value.is_empty() || options.with(|all| all.iter().any(|(of, _)| *of == value));
        (!known).then_some(value)
    });
    let gone = move || {
        let gone = gone.get();
        gone.map(|value| view! { <option value=value disabled=true>{tk(unavailable)}</option> })
    };
    let all = move || {
        let options = options.get().into_iter();
        let options = options.map(|(value, text)| view! { <option value=value>{text}</option> });
        options.collect_view()
    };
    view! {
        <label class=LABEL>
            <span>{tk(text)}</span>
            <select node_ref=node class=INPUT on:change=move |event| value.set(event_target_value(&event))>
                <option value="">{tk(none)}</option>
                {gone}
                {all}
            </select>
        </label>
    }
}

/// The link shown while there is nothing to choose from.
fn source(project: Uuid, gate: GateSlug, block: &str, text: &str) -> impl IntoView + use<> {
    let href = format!("{}#{block}", gate_path(project, gate));
    let text = tk(text);
    view! { <A href attr:class="self-start underline">{text}</A> }
}

#[component]
fn GroupEditor(
    project: Uuid,
    data: Memo<CompanyRsya>,
    editing: RwSignal<Option<Editing>>,
) -> impl IntoView {
    let group = match editing.get_untracked() {
        Some(Editing::Group(group)) => Some(group),
        _ => None,
    };
    let saved = group.as_ref().map(|group| (group.id, group.version));
    let group = group.unwrap_or_else(|| CompanyRsyaGroup {
        audience: None,
        id: Uuid::nil(),
        interests: String::new(),
        name: String::new(),
        page_key: None,
        segment_id: None,
        version: 0,
    });
    let name = RwSignal::new(group.name);
    let segment = group.segment_id.map(|id| id.to_string());
    let segment = RwSignal::new(segment.unwrap_or_default());
    let page = RwSignal::new(group.page_key.unwrap_or_default());
    let interests = RwSignal::new(group.interests);
    let audience = RwSignal::new(group.audience.unwrap_or_default());
    let segments = Memo::new(move |_| {
        data.with(|data| {
            let all = data.segments.iter();
            all.map(|item| (item.id.to_string(), item.name.clone()))
                .collect::<Vec<Choice>>()
        })
    });
    let pages = Memo::new(move |_| {
        data.with(|data| {
            let all = data.pages.iter().map(|item| {
                let text = if item.name == item.url {
                    item.url.clone()
                } else {
                    format!("{} · {}", item.name, item.url)
                };
                (item.key.clone(), text)
            });
            all.collect::<Vec<Choice>>()
        })
    });
    let no_segments = Memo::new(move |_| segments.with(Vec::is_empty));
    let no_pages = Memo::new(move |_| pages.with(Vec::is_empty));
    let offers =
        Memo::new(move |_| segment.with(|segment| data.with(|data| offers(data, segment))));
    let offered = move || {
        let offers = offers.get();
        if offers.is_empty() {
            let link = source(
                project,
                GateSlug::StartingPoint,
                "gate0-block-offer",
                "openOffer",
            );
            return link.into_any();
        }
        let offers = offers
            .into_iter()
            .map(|(_, text)| view! { <p class="whitespace-pre-wrap">{text}</p> });
        offers.collect_view().into_any()
    };
    let domains = Memo::new(move |_| data.with(|data| data.competitor_domains.clone()));

    let save = Save::new(project);
    let queries = use_api_queries().ok();
    let send = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(queries) = queries.clone() else {
            return;
        };
        if save.pending.get_untracked() {
            return;
        }
        let draft = CompanyRsyaDraft {
            audience: Some(audience.get_untracked()),
            interests: interests.get_untracked(),
            name: name.get_untracked(),
            page_key: Some(page.get_untracked()).filter(|key| !key.is_empty()),
            segment_id: segment.with_untracked(|segment| segment.parse().ok()),
        };
        let request = async move |api: ApiClient| {
            let answer = match saved {
                Some((id, version)) => {
                    let body = CompanyRsyaUpdate { draft, version };
                    api.update_company_rsya_group(project, id, &body).await
                }
                None => api.create_company_rsya_group(project, &draft).await,
            };
            // A refused save reads the groups again: they may have changed.
            if answer.is_err()
                && let Some(key) = queries.cache.project_key(Some(project))
            {
                queries.company_rsya.refetch(key).await;
            }
            answer
        };
        save.send(
            request,
            |queries, key, next| queries.company_rsya_saved(key, next),
            move || editing.set(None),
        );
    };
    let pending = move || save.pending.get();
    let change = move |next: RsyaAudience| audience.set(next);
    let typed = move |of: RwSignal<String>| move |event| of.set(event_target_value(&event));
    view! {
        <form class="mt-2 flex flex-col gap-3" on:submit=send>
            <fieldset disabled=pending class="flex flex-col gap-3">
                <label class=LABEL>
                    <span>{tf("name")}</span>
                    <input class=INPUT maxlength=200 prop:value=move || name.get() on:input=typed(name) />
                </label>
                <div class="grid gap-3 sm:grid-cols-2">
                    <div class="flex flex-col gap-1">
                        <DraftSelect text="segment" none="noSegment" unavailable="segmentUnavailable"
                            value=segment options=segments />
                        {move || no_segments.get().then(|| {
                            source(project, GateSlug::Analytics, "gate1-target-audience", "openSegments")
                        })}
                    </div>
                    <div class="flex flex-col gap-1">
                        <DraftSelect text="page" none="noPage" unavailable="pageUnavailable"
                            value=page options=pages />
                        {move || no_pages.get().then(|| {
                            source(project, GateSlug::StartingPoint, "gate0-block-marketing-system", "openPages")
                        })}
                    </div>
                </div>
                <div class="flex flex-col gap-1 rounded-lg border border-dashed border-line p-2">
                    <h6 class="font-medium">{tk("offer")}</h6>
                    {offered}
                </div>
                <AudienceFields value=audience suggestions=Signal::stored(Vec::new()) on_change=change />
                <div class="grid gap-3 sm:grid-cols-2">
                    <label class=LABEL>
                        <span>{tf("interests")}</span>
                        <textarea class=INPUT rows=3 maxlength=10000 prop:value=move || interests.get()
                            on:input=typed(interests)></textarea>
                    </label>
                    <CompetitorSites project product=None domains />
                </div>
            </fieldset>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div class="flex gap-2">
                <button type="submit" class=SMALL disabled=pending>{tk("save")}</button>
                <button type="button" class=SMALL disabled=pending on:click=move |_| editing.set(None)>
                    {t("projects.cancel")}
                </button>
            </div>
        </form>
    }
}
