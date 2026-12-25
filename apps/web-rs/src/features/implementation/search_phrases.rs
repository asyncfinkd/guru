//! The phrases of a Search ad group: filters, the table, exclusions and the
//! copy button. Port of `SearchGroupPhrases` and `PhraseMovement` in
//! `search-groups.tsx`, `search-copy-phrases.tsx` and `WordstatFilters`.

use std::time::Duration;

use guru_contracts::{
    SearchBuild, SearchCostStatus, SearchGroupView, SearchJtbdView, SearchPhraseRow,
    SearchPhraseSlot,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::message::kept;
use super::plan::SMALL;
use super::search::Search;
use super::search_editor::{Section, te, tea};
use super::tool_fields::{Choice, Pick};
use super::tool_numbers::num;
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::analytics::wordstat_frequency::FrequencyReadout;
use crate::i18n::t;

const WORDSTAT: &str = "analytics.demand.wordstat";
const FILTER: &str = "rounded-md border border-line bg-surface px-2 py-1";
const CELL: &str = "px-1 py-1";
const COPIED: Duration = Duration::from_secs(2);

fn tw(key: &str) -> String {
    t(&format!("{WORDSTAT}.{key}"))
}

/// The filters keep their value as text: `all`, `unknown` or a name.
pub fn matches(filter: &str, name: Option<&str>) -> bool {
    filter == "all" || name.unwrap_or("unknown") == filter
}

/// The company's groups have one intent each and no filter for it.
#[component]
pub fn Filters(
    band: RwSignal<String>,
    #[prop(optional)] intent: Option<RwSignal<String>>,
) -> impl IntoView {
    let options = |all: &str, unknown: &str, names: Vec<Choice>| {
        let first = [
            ("all".to_owned(), tw(all)),
            ("unknown".to_owned(), tw(unknown)),
        ];
        Signal::stored(first.into_iter().chain(names).collect::<Vec<_>>())
    };
    let bands = ["low", "medium", "high"].map(|of| (of.to_owned(), tw(&format!("bands.{of}"))));
    let intents = [
        "informational",
        "navigational",
        "commercial",
        "transactional",
    ]
    .map(|of| {
        (
            of.to_owned(),
            t(&format!("startingPoint.intent.names.{of}")),
        )
    });
    let intent = intent.map(|intent| {
        view! {
            <label class="flex flex-col gap-1">
                {tw("all_intents")}
                <Pick class=FILTER value=intent on_pick=move |of| intent.set(of)
                    options=options("all_intents", "unknown_intent", intents.into()) />
            </label>
        }
    });
    view! {
        <div class="flex flex-wrap gap-2 text-xs">
            <label class="flex flex-col gap-1">
                {tw("count")}
                <Pick class=FILTER value=band on_pick=move |of| band.set(of)
                    options=options("all_bands", "unknown_band", bands.into()) />
            </label>
            {intent}
        </div>
    }
}

#[component]
pub fn Phrases(
    search: Search,
    data: Memo<SearchBuild>,
    jtbd: Memo<SearchJtbdView>,
    group: Memo<SearchGroupView>,
    locked: Memo<bool>,
) -> impl IntoView {
    let (band, intent) = (
        RwSignal::new("all".to_owned()),
        RwSignal::new("all".to_owned()),
    );
    let visible = Memo::new(move |_| {
        let (band, intent) = (band.get(), intent.get());
        group.with(|group| {
            let rows = group.phrases.iter().filter(|row| {
                let known = row.frequency.as_ref().map(|of| of.band.as_str());
                matches(&band, known) && matches(&intent, row.intent.map(|of| of.as_str()))
            });
            rows.map(|row| row.key.clone()).collect::<Vec<_>>()
        })
    });
    let lead = Signal::derive(move || {
        let gate1 = jtbd.with(|jtbd| jtbd.gate1_phrases.to_string());
        let own = group.with(|group| group.phrase_count.to_string());
        Some(tea("phrasesLead", &[("gate1", gate1), ("own", own)]))
    });
    let head = [
        "phrase",
        "impressions",
        "clicks",
        "budget",
        "cpc",
        "index",
        "status",
        "action",
    ]
    .map(|of| view! { <th class="px-1 py-1 font-normal">{te(&format!("col.{of}"))}</th> });
    let overpaid = move || {
        let rows = group.with(|group| {
            let rows = group.phrases.iter().filter(|row| {
                row.slot == SearchPhraseSlot::Own && row.cost.status == SearchCostStatus::Overpay
            });
            rows.map(|row| (row.text.clone(), row.cost.index))
                .collect::<Vec<_>>()
        });
        let rows = rows.into_iter().map(|(phrase, index)| {
            let args = [("phrase", phrase), ("index", num(index, 2))];
            view! {
                <p class="text-xs text-status-problem">
                    {tea("overpayNote", &args)}" ""· "{te("overpayAction")}
                </p>
            }
        });
        rows.collect_view()
    };
    let own = Memo::new(move |_| {
        group.with(|group| {
            let own = group.phrases.iter();
            let own = own.filter(|row| row.slot == SearchPhraseSlot::Own);
            own.map(|row| row.text.clone()).collect::<Vec<_>>()
        })
    });
    let id = group.with_untracked(|group| group.id);
    view! {
        <Section title=te("phrasesTitle") lead>
            <Filters band intent />
            <p class="text-xs text-ink-muted">{tw("hold")}</p>
            <div class="overflow-x-auto">
                <table class="w-full text-xs">
                    <thead class="text-left text-ink-muted"><tr>{head.into_iter().collect_view()}</tr></thead>
                    <tbody>
                        <For each=move || visible.get() key=String::clone let:key>
                            <PhraseRow search jtbd group locked row=kept(move || {
                                group.with(|group| group.phrases.iter().find(|row| row.key == key).cloned())
                            }) />
                        </For>
                    </tbody>
                </table>
            </div>
            {move || search.phrase.error.with(Option::is_some).then(|| view! {
                <p class="text-xs text-status-problem">{t("errors.generic")}</p>
            })}
            {overpaid}
            <Excluded search data preference=format!("search-phrases:{id}") />
            // Other phrases start the button anew, as React's `key`.
            <For each=move || [own.get()] key=Clone::clone let:phrases><CopyPhrases phrases /></For>
        </Section>
    }
}

#[component]
fn PhraseRow(
    search: Search,
    jtbd: Memo<SearchJtbdView>,
    group: Memo<SearchGroupView>,
    locked: Memo<bool>,
    row: Memo<SearchPhraseRow>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let key = StoredValue::new(row.with_untracked(|row| row.key.clone()));
    let slot = Memo::new(move |_| row.with(|row| row.slot));
    let number = move |read: fn(&SearchPhraseRow) -> Option<f64>, digits: usize| {
        view! { <td class=CELL>{move || num(row.with(read), digits)}</td> }
    };
    // The editable group of the same JTBD that has the phrase now.
    let source = Memo::new(move |_| {
        jtbd.with(|jtbd| {
            let mut groups = jtbd.groups.iter().filter(|other| other.id != id);
            let source = groups.find(|other| {
                let mut rows = other.phrases.iter();
                rows.any(|of| {
                    of.slot == SearchPhraseSlot::Own && key.with_value(|key| of.key == *key)
                })
            })?;
            (!source.fixed).then_some(source.id)
        })
    });
    let busy = move || locked.get() || search.phrase.pending.get();
    let move_button = move |text: String, included: bool, from: Option<guru_contracts::Uuid>| {
        view! {
            <button type="button" class=SMALL disabled=busy
                on:click=move |_| search.phrase(id, key.get_value(), included, from)>
                {text}
            </button>
        }
    };
    let actions = move || {
        let slot = slot.get();
        let add = (slot == SearchPhraseSlot::Free).then(|| move_button(te("add"), true, None));
        let movement = match (slot, source.get()) {
            (SearchPhraseSlot::Own, _) => Some(move_button(tw("unassign"), false, None)),
            (SearchPhraseSlot::Other, Some(from)) => {
                Some(move_button(tw("move_here"), true, Some(from)))
            }
            _ => None,
        };
        let exclude = matches!(slot, SearchPhraseSlot::Own | SearchPhraseSlot::Free).then(|| {
            view! {
                <button type="button" class=SMALL disabled=move || locked.get()
                    on:click=move |_| search.exclude(key.get_value(), true)>
                    {te("exclude")}
                </button>
            }
        });
        (add, movement, exclude)
    };
    let place = move || {
        let number = row.with(|row| row.other_group);
        let number = number.map(|number| number.to_string()).unwrap_or_default();
        tea(
            &format!("slot.{}", slot.get().as_str()),
            &[("number", number)],
        )
    };
    let status = move || match slot.get() {
        SearchPhraseSlot::Own => te(&format!(
            "cost.{}",
            row.with(|row| row.cost.status.as_str())
        )),
        _ => "—".to_owned(),
    };
    view! {
        <tr class="border-t border-line">
            <td class=CELL>
                {move || row.with(|row| row.text.clone())}
                <FrequencyReadout frequency=Signal::derive(move || row.with(|row| row.frequency.clone()))
                    intent=Signal::derive(move || row.with(|row| row.intent))
                    relevance=Signal::derive(move || row.with(|row| row.relevance)) />
                <span class="block text-ink-faint">{place}</span>
            </td>
            {number(|row| row.impressions, 0)}
            {number(|row| row.clicks, 1)}
            {number(|row| row.budget, 2)}
            {number(|row| row.cost.cpc, 2)}
            {number(|row| row.cost.index, 2)}
            <td class=CELL>{status}</td>
            <td class=CELL><span class="flex gap-1">{actions}</span></td>
        </tr>
    }
}

/// «Исключённые для кампании · N».
#[component]
fn Excluded(search: Search, data: Memo<SearchBuild>, preference: String) -> impl IntoView {
    let excluded = Memo::new(move |_| data.with(|data| data.excluded.clone()));
    let count = move || excluded.with(Vec::len).to_string();
    view! {
        <Disclosure preference class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-1 text-xs">
                {move || tea("excludedTitle", &[("count", count())])}
            </summary>
            <div class="flex flex-col gap-1 border-t border-line px-3 py-2 text-xs">
                <p class="text-ink-muted">{te("excludedLead")}</p>
                {move || excluded.with(Vec::is_empty).then(|| view! {
                    <p class="text-ink-muted">{te("excludedEmpty")}</p>
                })}
                <For each=move || excluded.get() key=|of| (of.key.clone(), of.text.clone()) let:phrase>
                    <span class="flex items-center gap-2">
                        {phrase.text}
                        <button type="button" class=SMALL
                            on:click=move |_| search.exclude(phrase.key.clone(), false)>
                            {te("restore")}
                        </button>
                    </span>
                </For>
            </div>
        </Disclosure>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Copy {
    Idle,
    Copying,
    Copied,
    Failed,
}

#[component]
fn CopyPhrases(phrases: Vec<String>) -> impl IntoView {
    let count = phrases.len();
    let phrases = StoredValue::new(phrases);
    let status = RwSignal::new(Copy::Idle);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(timer) = timer.try_get_value().flatten() {
            timer.clear();
        }
    };
    on_cleanup(stop);
    let copy = move |_| {
        stop();
        status.set(Copy::Copying);
        let text = phrases.with_value(|phrases| phrases.join("\n"));
        leptos::task::spawn_local(async move {
            if !write_clipboard(&text).await {
                status.try_set(Copy::Failed);
                return;
            }
            // `try_set` gives the value back when the button is gone.
            if status.try_set(Copy::Copied).is_none() {
                let idle = set_timeout_with_handle(
                    move || {
                        status.try_set(Copy::Idle);
                    },
                    COPIED,
                );
                timer.try_set_value(idle.ok());
            }
        });
    };
    let failed = move || status.get() == Copy::Failed;
    let text = move || match status.get() {
        Copy::Copied => te("copied"),
        _ => tea("copyPhrases", &[("count", count.to_string())]),
    };
    view! {
        <button type="button" class=format!("{SMALL} self-start") on:click=copy
            disabled=move || count == 0 || status.get() == Copy::Copying>
            {text}
        </button>
        <p role="status" aria-live="polite"
            class=move || if failed() { "text-xs text-status-problem" } else { "sr-only" }>
            {move || failed().then(|| te("copyPhrasesFailed"))}
        </p>
    }
}
