//! The checklist of one Search group.

use guru_contracts::{
    CompanyLaunchPlacement, SearchBuild, SearchGroupView, SearchLaunch, SearchPhraseSlot, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::direct_links::{AdLinks, LinkScope};
use super::message::kept;
use super::paid_launch_target::search_group;
use super::search::Search;
use super::search_launch::{Checks, Point, counted, points, texts, tl, tla};

const QUIET: &str = "text-ink-muted";
const HEAD: &str = "cursor-pointer px-3 py-2 font-medium";
/// The points of an ad that Direct shows for Search.
const AD_NUMBERS: [usize; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14];

#[component]
pub fn LaunchGroup(
    search: Search,
    data: Memo<SearchBuild>,
    launch: Memo<SearchLaunch>,
    checks: Checks,
    id: Uuid,
) -> impl IntoView {
    let own = kept(move || {
        launch.with(|launch| {
            let mut groups = launch.groups.iter();
            groups.find(|group| group.id == id).cloned()
        })
    });
    let group = Memo::new(move |_| {
        data.with(|data| {
            let mut groups = data.jtbd.iter().flat_map(|jtbd| &jtbd.groups);
            groups.find(|group| group.id == id).cloned()
        })
    });
    let fixed = Memo::new(move |_| own.with(|own| own.fixed));
    let title = move || {
        let (key, number, label) = own.with(|own| {
            let key = if own.fixed {
                "groupTitle"
            } else {
                "groupEditingTitle"
            };
            (key, own.number.to_string(), own.label.clone())
        });
        tla(key, [("number", number), ("label", label)])
    };
    let context = Signal::derive(move || {
        let landing = launch.with(|of| {
            if of.final_url.is_empty() {
                of.landing_url.clone()
            } else {
                of.final_url.clone()
            }
        });
        group.with(|group| {
            let ads = group.as_ref().map(|group| &group.ads);
            serde_json::to_string(&(landing, ads)).unwrap_or_default()
        })
    });
    let scope = LinkScope {
        project: search.project,
        product: Some(search.product),
        placement: CompanyLaunchPlacement::Search,
        group: id,
    };
    let phrases = move || {
        own.with(|own| {
            let of = &own.phrase_state;
            let mut line = tla(
                "phraseState",
                [
                    ("overpay", of.overpay.to_string()),
                    ("under", of.under.to_string()),
                ],
            );
            if of.zero > 0 {
                line += &counted("phraseZero", of.zero);
            }
            if of.missing > 0 {
                line += &counted("phraseMissing", of.missing);
            }
            line
        })
    };
    let callouts = move || {
        own.with(|own| {
            tl(if own.callouts_ready {
                "calloutsOk"
            } else if own.filled_callouts < 4 {
                "calloutsFew"
            } else {
                "calloutsOver"
            })
        })
    };
    let length = move || {
        let length = own.with(|own| own.callout_length);
        tla("calloutLength", [("length", length.to_string())])
    };
    let extra = move |number: usize| match number {
        5 => Some(
            (move || group.with(|group| group.as_ref().map(|group| words(phrases(), group))))
                .into_any(),
        ),
        7 => Some(
            (move || {
                group.with(|group| {
                    let group = group.as_ref()?;
                    Some(view! {
                        <div class="flex flex-col gap-1">
                            <span>{length()}" "<small>{callouts()}</small></span>
                            {additions(group)}
                        </div>
                    })
                })
            })
            .into_any(),
        ),
        _ => None,
    };
    move || {
        if !fixed.get() {
            return view! {
                <Disclosure id=search_group(id) preference=format!("search-launch-group:{id}") class_name="rounded-lg border border-line">
                    <summary class=HEAD>{title}</summary>
                    <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                        <p class=QUIET>{tl("editingNote")}</p>
                        <AdLinks scope context />
                    </div>
                </Disclosure>
            }
            .into_any();
        }
        let notes = texts("groupNotes");
        let notes = notes.into_iter().map(|note| view! { <p>{note}</p> });
        let items = points("groupItems").into_iter().enumerate();
        let items = items.map(move |(index, lines)| {
            let number = index + 1;
            view! {
                <li class="flex flex-col gap-1">
                    <ul><Point number key=format!("group:{id}:{number}") lines checks after=None /></ul>
                    {extra(number)}
                </li>
            }
        });
        let ads = points("adItems").into_iter().enumerate();
        let ads = ads.map(move |(index, lines)| {
            let number = AD_NUMBERS.get(index).copied().unwrap_or(index + 1);
            view! { <Point number key=format!("group:{id}:ad:{number}") lines checks after=None /> }
        });
        view! {
            <Disclosure id=search_group(id) preference=format!("search-launch-ads:{id}") class_name="rounded-lg border border-line">
                <summary class=HEAD>{title}</summary>
                <div class="flex flex-col gap-3 border-t border-line px-3 py-2">
                    <div class=QUIET>{notes.collect_view()}</div>
                    <ol class="flex flex-col gap-3">{items.collect_view()}</ol>
                    <h6 class="font-semibold">{tl("adLevel")}</h6>
                    <ol class="flex flex-col gap-3">{ads.collect_view()}</ol>
                    <p class=QUIET>{tl("adFinal")}</p>
                    <AdLinks scope context />
                </div>
            </Disclosure>
        }
        .into_any()
    }
}

fn words(state: String, group: &SearchGroupView) -> impl IntoView + use<> {
    let own = group.phrases.iter();
    let own = own.filter(|phrase| phrase.slot == SearchPhraseSlot::Own);
    let own = own.map(|phrase| phrase.text.as_str()).collect::<Vec<_>>();
    view! {
        <div class="flex flex-col gap-1">
            <span>{state}</span>
            <span class="font-medium">{tl("phrases")}</span>
            <span class="whitespace-pre-wrap">{own.join("\n")}</span>
            <span class="font-medium">{tl("minus")}</span>
            <span class="whitespace-pre-wrap">{group.minus.clone()}</span>
        </div>
    }
}

fn additions(group: &SearchGroupView) -> impl IntoView + use<> {
    let ads = group.ads.iter().cloned().map(|ad| {
        let extra = (!ad.extra_title.is_empty()).then(|| format!("· {}", ad.extra_title));
        view! { <span>{ad.title}" "{extra}" — "{ad.text}</span> }
    });
    let callouts = group.callouts.iter().map(String::as_str);
    let callouts = callouts.filter(|text| !text.trim().is_empty());
    let callouts = callouts.collect::<Vec<_>>().join(" · ");
    let links = group.sitelinks.iter();
    let links = links.filter(|of| !of.title.trim().is_empty() || !of.url.trim().is_empty());
    let links = links.cloned().map(|of| {
        view! { <span>{of.title}" — "{of.description}" — "{of.url}</span> }
    });
    view! {
        <span class="font-medium">{tl("ads")}</span>
        {ads.collect_view()}
        <span class="font-medium">{tl("callouts")}</span>
        <span>{callouts}</span>
        <span class="font-medium">{tl("sitelinks")}</span>
        {links.collect_view()}
    }
}
