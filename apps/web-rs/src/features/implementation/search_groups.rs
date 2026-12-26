//! «JTBD и группы»: the JTBD cards with their ad groups. Port of
//! `SearchGroupsStep`, `JtbdCard` and `GroupCard` in `search-groups.tsx`.

use guru_contracts::{SearchBuild, SearchGroupView, SearchJtbdView, Uuid};
use guru_ui::{Disclosure, disclosure_preference};
use leptos::prelude::*;

use super::message::kept;
use super::plan::SMALL;
use super::search::Search;
use super::search_editor::GroupEditor;
use super::search_summary::{ControlPlan, LaunchSummary};
use super::tool_fields::{MUTED, ToolPill};
use crate::features::starting_point::company::ta;
use crate::i18n::{Options, t, translate};

const K: &str = "implementation.paidTools.groups";

pub fn tg(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tga(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

/// The group whose editor is open, remembered with the step.
#[derive(Clone, Copy)]
struct Opened {
    id: Memo<Option<Uuid>>,
    set: Callback<Option<Uuid>>,
}

#[component]
pub fn SearchGroups(search: Search, data: Memo<SearchBuild>) -> impl IntoView {
    let saved = StoredValue::new_local(disclosure_preference::<Option<Uuid>>(Some(
        "search-open-group",
    )));
    let opened = Opened {
        id: Memo::new(move |_| saved.with_value(|saved| saved.get()).flatten()),
        set: Callback::new(move |id| saved.with_value(|saved| saved.set(id))),
    };
    let duplicates = Memo::new(move |_| data.with(|data| data.duplicate_count.to_string()));
    let keys = Memo::new(move |_| {
        data.with(|data| {
            data.jtbd
                .iter()
                .map(|of| of.key.clone())
                .collect::<Vec<_>>()
        })
    });
    let semantics = Memo::new(move |_| data.with(|data| data.has_semantics));
    let muted = |key: &'static str| view! { <p class="text-ink-muted">{tg(key)}</p> };
    view! {
        <p>{tg("task")}</p>
        <p class=MUTED>
            {move || tga("duplicates", &[("count", &duplicates.get())])}" "{tg("duplicatesHint")}
        </p>
        {move || keys.with(Vec::is_empty).then(|| muted("noJtbd"))}
        <For each=move || keys.get() key=String::clone let:key>
            <JtbdCard search data opened jtbd=kept(move || {
                data.with(|data| data.jtbd.iter().find(|of| of.key == key).cloned())
            }) />
        </For>
        <LaunchSummary data />
        <ControlPlan data />
        {move || (!semantics.get()).then(|| muted("noSemantics"))}
    }
}

#[component]
fn JtbdCard(
    search: Search,
    data: Memo<SearchBuild>,
    opened: Opened,
    jtbd: Memo<SearchJtbdView>,
) -> impl IntoView {
    let key = StoredValue::new(jtbd.with_untracked(|jtbd| jtbd.key.clone()));
    let text = Memo::new(move |_| jtbd.with(|jtbd| jtbd.text.clone()));
    let status = Memo::new(move |_| jtbd.with(|jtbd| jtbd.status));
    let ids = Memo::new(move |_| {
        jtbd.with(|jtbd| jtbd.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    let count = move || ids.with(Vec::len);
    let line = move || {
        jtbd.with(|jtbd| {
            let fixed = jtbd.groups.iter().filter(|group| group.fixed);
            let fixed: Vec<_> = fixed.map(|group| group.phrase_count).collect();
            if jtbd.groups.is_empty() {
                return tg("noGroups");
            }
            if fixed.is_empty() {
                return tg("draftGroup");
            }
            let phrases = fixed.iter().sum::<u32>().to_string();
            translate(
                &format!("{K}.jtbdSummary"),
                Options {
                    count: Some(fixed.len() as f64),
                    args: &[("phrases", &phrases)],
                    ..Default::default()
                },
            )
        })
    };
    let create = move |_| {
        search.add_group(key.get_value(), move |group| opened.set.run(group));
    };
    let priority = move || {
        let mut ranked = jtbd.with(|jtbd| {
            let ranked = jtbd.groups.iter();
            let ranked = ranked.filter_map(|group| Some((group.launch_rank?, group.number)));
            ranked.collect::<Vec<_>>()
        });
        ranked.sort_by_key(|(rank, _)| *rank);
        (!ranked.is_empty()).then(|| {
            let lines = ranked.into_iter().map(|(rank, number)| {
                let group = tga("group", &[("number", &number.to_string())]);
                let name = format!("{group} · {}", text.get());
                let args = [("rank", rank.to_string()), ("name", name)];
                let args = args.each_ref().map(|(key, value)| (*key, value.as_str()));
                view! { <p>{tga("priorityLine", &args)}</p> }
            });
            view! {
                <div class="rounded-lg bg-canvas px-3 py-2 text-xs">
                    <p class="font-medium">{tg("priorityTitle")}</p>
                    {lines.collect_view()}
                    <p class="text-ink-muted">{tg("priorityNote")}</p>
                </div>
            }
        })
    };
    let number = move || jtbd.with(|jtbd| jtbd.number.to_string());
    view! {
        <Disclosure preference=format!("search-jtbd:{}", key.get_value()) class_name="rounded-lg border border-line"
            open=Signal::derive(move || opened.id.get().is_some_and(|id| ids.with(|ids| ids.contains(&id))))>
            <summary class="flex cursor-pointer items-start justify-between gap-3 px-3 py-2">
                <span class="flex flex-col">
                    <span class=MUTED>{move || tga("jtbd", &[("number", &number())])}</span>
                    <span class="font-medium">{text}</span>
                    <span class=MUTED>{line}</span>
                </span>
                <ToolPill status />
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                <h6 class="font-semibold">{move || tga("groupsTitle", &[("count", &count().to_string())])}</h6>
                {move || ids.with(Vec::is_empty).then(|| view! { <p class="text-ink-muted">{tg("noGroupsYet")}</p> })}
                <For each=move || ids.get() key=|id| *id let:id>
                    <GroupCard search data opened jtbd group=kept(move || {
                        jtbd.with(|jtbd| jtbd.groups.iter().find(|group| group.id == id).cloned())
                    }) />
                </For>
                <button type="button" class=format!("{SMALL} self-start")
                    disabled=move || search.add_group.pending.get() on:click=create>
                    {tg("create")}
                </button>
                {priority}
            </div>
        </Disclosure>
    }
}

#[component]
fn GroupCard(
    search: Search,
    data: Memo<SearchBuild>,
    opened: Opened,
    jtbd: Memo<SearchJtbdView>,
    group: Memo<SearchGroupView>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let open = Memo::new(move |_| opened.id.get() == Some(id));
    let fixed = Memo::new(move |_| group.with(|group| group.fixed));
    let can_fix = Memo::new(move |_| group.with(|group| group.can_fix));
    let status = Memo::new(move |_| group.with(|group| group.status));
    let rank = Memo::new(move |_| group.with(|group| group.launch_rank));
    let meta = move || {
        let (phrases, ads) = group.with(|group| (group.phrase_count, group.ad_count));
        let args = [("phrases", phrases.to_string()), ("ads", ads.to_string())];
        tga(
            "groupMeta",
            &args.each_ref().map(|(key, value)| (*key, value.as_str())),
        )
    };
    let number = move || group.with(|group| group.number.to_string());
    let fix = move || {
        if fixed.get() {
            view! {
                <button type="button" class=SMALL on:click=move |_| search.fix(id, false, || {})>
                    {tg("unfix")}
                </button>
            }
            .into_any()
        } else {
            view! {
                <button type="button" class=SMALL disabled=move || !can_fix.get()
                    on:click=move |_| search.fix(id, true, || {})>
                    {tg("fix")}
                </button>
            }
            .into_any()
        }
    };
    let remove = move || {
        (!fixed.get()).then(|| {
            view! {
                <button type="button" class=SMALL on:click=move |_| search.remove(id)>{tg("remove")}</button>
            }
        })
    };
    let toggle = move |_| {
        let next = !open.get_untracked();
        opened.set.run(next.then_some(id));
    };
    let editor = move || {
        open.get().then(|| {
            let close = Callback::new(move |()| opened.set.run(None));
            view! { <GroupEditor search data jtbd group close /> }
        })
    };
    view! {
        <article id=format!("product-search-group-{id}") class="rounded-lg border border-line">
            <div class="flex flex-wrap items-center gap-2 px-3 py-2">
                <span class="font-medium">{move || tga("group", &[("number", &number())])}</span>
                <span class="text-ink-muted">{move || jtbd.with(|jtbd| jtbd.text.clone())}</span>
                <span class=MUTED>{meta}</span>
                {move || rank.get().map(|rank| view! {
                    <span class="text-xs">{tga("launchRank", &[("rank", &rank.to_string())])}</span>
                })}
                <span class=MUTED>{move || tg(if fixed.get() { "fixed" } else { "editing" })}</span>
                <ToolPill status label=Signal::derive(move || tg(&format!("groupStatus.{}", status.get().as_str()))) />
                <span class="ml-auto flex flex-wrap gap-1">
                    <button type="button" class=SMALL on:click=toggle>
                        {move || tg(if open.get() { "close" } else { "edit" })}
                    </button>
                    {fix}
                    <button type="button" class=SMALL on:click=move |_| search.duplicate(id)>{tg("duplicate")}</button>
                    {remove}
                </span>
            </div>
            {editor}
        </article>
    }
}
