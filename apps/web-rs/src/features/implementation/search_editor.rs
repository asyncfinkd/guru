//! The editor of a Search ad group. Port of `GroupEditor` and
//! `SearchGroupReadiness` in `search-groups.tsx`.

use guru_contracts::{
    CompanyLaunchPlacement, SearchAdField, SearchBuild, SearchContentEdit, SearchGroupView,
    SearchJtbdView, SearchMissing, SearchSitelinkField, Uuid,
};
use leptos::prelude::*;

use super::blog_model::Rows;
use super::draft_field::DraftField;
use super::message::kept;
use super::plan::SMALL;
use super::search::Search;
use super::search_direct::GroupFacts;
use super::search_forecast::Forecast;
use super::search_groups::tg;
use super::search_phrases::Phrases;
use super::tool_fields::MUTED;
use crate::features::starting_point::company::ta;
use crate::i18n::t;

const K: &str = "implementation.paidTools.editor";
/// The callouts of an ad fit into this many characters together.
const CALLOUTS_LENGTH: u32 = 66;

pub fn te(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tea(key: &str, args: &[(&str, String)]) -> String {
    let args: Vec<_> = args
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    ta(&format!("{K}.{key}"), &args)
}

#[component]
pub fn Section(
    #[prop(into)] title: String,
    #[prop(optional, into)] lead: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-2">
            <h6 class="font-semibold">{title}</h6>
            {move || lead.get().map(|lead| view! { <p class=MUTED>{lead}</p> })}
            {children()}
        </section>
    }
}

/// The lasting numbers of rows that the API knows by position.
fn lasting<T: serde::Serialize>(read: impl Fn() -> Vec<T> + Send + Sync + 'static) -> Memo<Rows> {
    Memo::new(move |previous: Option<&Rows>| {
        let texts = read().into_iter().map(|row| serde_json::to_string(&row));
        let texts: Vec<_> = texts.map(Result::unwrap_or_default).collect();
        previous.unwrap_or(&Rows::default()).next(&texts)
    })
}

fn missing_text(of: &SearchMissing) -> String {
    let (key, args) = match of {
        SearchMissing::Phrases => ("phrases", vec![]),
        SearchMissing::Minus => ("minus", vec![]),
        SearchMissing::Ads { count } => ("ads", vec![("count", count.to_string())]),
        SearchMissing::Callouts { count } => ("callouts", vec![("count", count.to_string())]),
        SearchMissing::CalloutLength { length } => {
            ("callout_length", vec![("length", length.to_string())])
        }
    };
    tea(&format!("missing.{key}"), &args)
}

/// One of the group's writes, bound to its group.
#[derive(Clone, Copy)]
pub struct Edit {
    search: Search,
    group: Uuid,
    pub locked: Memo<bool>,
}

impl Edit {
    pub fn run(self, edit: SearchContentEdit) {
        self.search.edit(self.group, edit);
    }
}

#[component]
pub fn GroupEditor(
    search: Search,
    data: Memo<SearchBuild>,
    jtbd: Memo<SearchJtbdView>,
    group: Memo<SearchGroupView>,
    close: Callback<()>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let locked = Memo::new(move |_| group.with(|group| group.fixed));
    let edit = Edit {
        search,
        group: id,
        locked,
    };
    let text = Memo::new(move |_| jtbd.with(|jtbd| jtbd.text.clone()));
    let title = move || {
        let filled = group.with(|group| group.phrase_count > 0 || group.ad_count > 0);
        te(if filled { "titleEdit" } else { "titleNew" })
    };
    let minus = Signal::derive(move || group.with(|group| group.minus.clone()));
    view! {
        <div class="flex flex-col gap-4 border-t border-line px-3 py-3">
            <div>
                <h6 class="font-semibold">{title}</h6>
                <p class=MUTED>{te("lead")}</p>
                {move || locked.get().then(|| view! { <p class="text-xs text-status-work">{te("fixedNote")}</p> })}
            </div>
            <GroupFacts project=search.project product=Some(search.product)
                placement=CompanyLaunchPlacement::Search group=id />
            <Section title=te("foundation")>
                <dl class="grid gap-1 text-xs sm:grid-cols-[auto_1fr]">
                    <dt class="text-ink-muted">{te("jtbd")}" · "{te("jtbdFixed")}</dt>
                    <dd>{text}</dd>
                    <dt class="text-ink-muted">{te("name")}" · "{te("nameEqual")}</dt>
                    <dd>{text}</dd>
                </dl>
            </Section>
            <Phrases search data jtbd group locked />
            <p class=MUTED>{t("analytics.demand.wordstat.budget_note")}</p>
            <Forecast group edit />
            <Section title=te("minusTitle")>
                <DraftField rows=3 value=minus label=te("minusLabel") placeholder=te("minusPlaceholder")
                    disabled=locked on_save=move |value| edit.run(SearchContentEdit::Minus { value }) />
            </Section>
            <Ads group edit />
            <Callouts group edit />
            <Sitelinks group edit />
            <Readiness search group locked close />
        </div>
    }
}

#[component]
fn AddButton(
    edit: Edit,
    #[prop(into)] shown: Signal<bool>,
    text: &'static str,
    add: SearchContentEdit,
) -> impl IntoView {
    let add = StoredValue::new(add);
    let shown = Memo::new(move |_| shown.get());
    move || {
        shown.get().then(|| {
            view! {
                <button type="button" class=format!("{SMALL} self-start") disabled=move || edit.locked.get()
                    on:click=move |_| edit.run(add.get_value())>
                    {te(text)}
                </button>
            }
        })
    }
}

const BOX: &str = "flex flex-col gap-1 rounded-lg border border-line px-3 py-2";

#[component]
fn Ads(group: Memo<SearchGroupView>, edit: Edit) -> impl IntoView {
    use SearchAdField as F;
    let rows = lasting(move || group.with(|group| group.ads.clone()));
    let row = move |id: u32| {
        let at = kept(move || rows.with(|rows| rows.position(id)));
        let ad = kept(move || group.with(|group| group.ads.get(at.get()).cloned()));
        let field = |field: F, max: u32, label: &str| {
            let value = Signal::derive(move || {
                ad.with(|ad| {
                    let value = match field {
                        F::Title => &ad.title,
                        F::ExtraTitle => &ad.extra_title,
                        F::Text => &ad.text,
                    };
                    value.clone()
                })
            });
            view! {
                <DraftField value max=Some(max) label=te(label) disabled=edit.locked on_save=move |value| {
                    let index = at.get_untracked() as u32;
                    edit.run(SearchContentEdit::Ad { index, field, value });
                } />
            }
        };
        view! {
            <div class=BOX>
                <span class="text-xs font-medium">
                    {move || tea("ad", &[("number", (at.get() + 1).to_string())])}
                </span>
                {field(F::Title, 56, "adTitle")}
                {field(F::ExtraTitle, 30, "adExtra")}
                {field(F::Text, 81, "adText")}
            </div>
        }
    };
    let more = move || group.with(|group| group.ads.len() < 3);
    view! {
        <Section title=te("adsTitle")>
            <For each=move || rows.with(Rows::ids) key=|id| *id children=row />
            <AddButton edit shown=Signal::derive(more) text="adAdd" add=SearchContentEdit::AdAdd />
        </Section>
    }
}

/// Callouts are told apart by their text, repeated ones by their occurrence.
fn callout_keys(texts: &[String]) -> Vec<(String, usize)> {
    let keys = texts.iter().enumerate().map(|(at, text)| {
        let earlier = texts[..at].iter().filter(|known| *known == text);
        (text.clone(), earlier.count())
    });
    keys.collect()
}

#[component]
fn Callouts(group: Memo<SearchGroupView>, edit: Edit) -> impl IntoView {
    let ready = Memo::new(move |_| {
        group.with(|group| {
            (
                group.readiness.filled_callouts,
                group.readiness.callout_length,
            )
        })
    });
    let keys = Memo::new(move |_| group.with(|group| callout_keys(&group.callouts)));
    let row = move |key: (String, usize)| {
        let value = key.0.clone();
        let at = kept(move || keys.with(|keys| keys.iter().position(|of| *of == key)));
        let index = move || at.get_untracked() as u32;
        let label =
            Signal::derive(move || tea("callout", &[("number", (at.get() + 1).to_string())]));
        let many = Memo::new(move |_| keys.with(|keys| keys.len() > 1));
        let remove = move || {
            many.get().then(|| {
                view! {
                    <button type="button" class=SMALL disabled=move || edit.locked.get()
                        on:click=move |_| edit.run(SearchContentEdit::CalloutRemove { index: index() })>
                        {tg("remove")}
                    </button>
                }
            })
        };
        view! {
            <div class="flex items-end gap-2">
                <div class="flex-1">
                    <DraftField value=Signal::stored(value) max=Some(25) label disabled=edit.locked
                        on_save=move |value| edit.run(SearchContentEdit::Callout { index: index(), value }) />
                </div>
                {remove}
            </div>
        }
    };
    let muted = |key: &str| view! { <p class=MUTED>{te(key)}</p> };
    let more = move || keys.with(|keys| keys.len() < 50);
    view! {
        <Section title=te("calloutsTitle") lead=te("calloutsLead")>
            <p class="text-xs">
                {move || tea("calloutsCount", &[("count", ready.get().0.to_string())])}" ·"" "
                {move || tea("calloutsLength", &[("length", ready.get().1.to_string())])}
            </p>
            {move || (ready.get().1 > CALLOUTS_LENGTH).then(|| view! {
                <p class="text-xs text-status-problem">{te("calloutsOver")}</p>
            })}
            {muted("calloutsIndependent")}
            {muted("calloutsRule")}
            <For each=move || keys.get() key=Clone::clone children=row />
            <AddButton edit shown=Signal::derive(more) text="calloutAdd" add=SearchContentEdit::CalloutAdd />
            {muted("calloutsOrder")}
        </Section>
    }
}

#[component]
fn Sitelinks(group: Memo<SearchGroupView>, edit: Edit) -> impl IntoView {
    use SearchSitelinkField as F;
    let rows = lasting(move || group.with(|group| group.sitelinks.clone()));
    let row = move |id: u32| {
        let at = kept(move || rows.with(|rows| rows.position(id)));
        let link = kept(move || group.with(|group| group.sitelinks.get(at.get()).cloned()));
        let field = |field: F, max: Option<u32>, label: &str| {
            let value = Signal::derive(move || {
                link.with(|link| {
                    let value = match field {
                        F::Title => &link.title,
                        F::Description => &link.description,
                        F::Url => &link.url,
                    };
                    value.clone()
                })
            });
            view! {
                <DraftField value max label=te(label) disabled=edit.locked on_save=move |value| {
                    let index = at.get_untracked() as u32;
                    edit.run(SearchContentEdit::Sitelink { index, field, value });
                } />
            }
        };
        view! {
            <div class=BOX>
                <span class="text-xs font-medium">
                    {move || tea("sitelink", &[("number", (at.get() + 1).to_string())])}
                </span>
                {field(F::Title, Some(30), "sitelinkTitle")}
                {field(F::Description, Some(60), "sitelinkDescription")}
                {field(F::Url, None, "sitelinkUrl")}
            </div>
        }
    };
    let more = move || group.with(|group| group.sitelinks.len() < 8);
    view! {
        <Section title=te("sitelinksTitle") lead=te("sitelinksLead")>
            <For each=move || rows.with(Rows::ids) key=|id| *id children=row />
            <AddButton edit shown=Signal::derive(more) text="sitelinkAdd" add=SearchContentEdit::SitelinkAdd />
        </Section>
    }
}

/// «Зафиксировать группу», what it still needs, and «Удалить группу».
#[component]
fn Readiness(
    search: Search,
    group: Memo<SearchGroupView>,
    locked: Memo<bool>,
    close: Callback<()>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let can_fix = Memo::new(move |_| group.with(|group| group.can_fix));
    let missing = move || {
        group.with(|group| {
            let missing = group.readiness.missing.iter().map(missing_text);
            let limit = group.assessment.phrase_limit_exceeded;
            missing
                .chain(limit.then(|| te("phraseLimit")))
                .collect::<Vec<_>>()
        })
    };
    let note = move || {
        let missing = missing();
        if !missing.is_empty() {
            return Some(view! {
                <span class=MUTED>{te("missingPrefix")}{missing.join(", ")}</span>
            });
        }
        let errors = group.with(|group| {
            let errors = group.assessment.errors.iter();
            let errors = errors.map(|error| te(&format!("errors.{}", error.as_str())));
            errors.collect::<Vec<_>>()
        });
        (!errors.is_empty()).then(|| {
            view! {
                <span class="text-xs text-status-problem">{te("checkPrefix")}{errors.join(", ")}</span>
            }
        })
    };
    let body = move || {
        (!locked.get()).then(|| {
            view! {
                <button type="button" class=SMALL disabled=move || !can_fix.get()
                    on:click=move |_| search.fix(id, true, move || close.run(()))>
                    {tg("fix")}
                </button>
                {note}
                <button type="button" class=format!("{SMALL} ml-auto") on:click=move |_| search.remove(id)>
                    {tg("removeGroup")}
                </button>
            }
        })
    };
    view! { <div class="flex flex-wrap items-center gap-2">{body}</div> }
}
