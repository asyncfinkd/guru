//! The audience conditions of a РСЯ group. Port of `RsyaAudienceFields` in
//! `rsya-audience.tsx`.

use guru_contracts::RsyaAudience;
use leptos::prelude::*;

use super::plan::SMALL;
use super::tool_fields::{Choice, LABEL, MUTED, Pick};
use crate::i18n::t;

const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1";
const LENGTH: u32 = 10_000;

fn ta(key: &str) -> String {
    t(&format!("implementation.rsyaAudience.{key}"))
}

#[derive(Clone, Copy)]
enum Condition {
    Segment,
    Include,
    Exclude,
    Domains,
}

impl Condition {
    const ALL: [Self; 4] = [Self::Segment, Self::Include, Self::Exclude, Self::Domains];

    const fn key(self) -> &'static str {
        match self {
            Self::Segment => "segment",
            Self::Include => "include",
            Self::Exclude => "exclude",
            Self::Domains => "domains",
        }
    }

    const fn of(self, audience: &mut RsyaAudience) -> &mut String {
        match self {
            Self::Segment => &mut audience.segment,
            Self::Include => &mut audience.include,
            Self::Exclude => &mut audience.exclude,
            Self::Domains => &mut audience.domains,
        }
    }
}

/// Without key phrases the audience is unknown, with empty ones they are off.
#[component]
pub fn AudienceFields(
    #[prop(into)] value: Signal<RsyaAudience>,
    #[prop(into)] suggestions: Signal<Vec<String>>,
    #[prop(into)] on_change: Callback<RsyaAudience>,
) -> impl IntoView {
    let change = move |edit: &dyn Fn(&mut RsyaAudience)| {
        let mut next = value.get_untracked();
        edit(&mut next);
        on_change.run(next);
    };
    let keywords = Memo::new(move |_| value.with(|value| value.keywords.clone()));
    let off = Memo::new(move |_| keywords.with(|of| of.as_deref() == Some("")));
    let typed = move |event| {
        let text = event_target_value(&event);
        let text = Some(text).filter(|text| !text.is_empty());
        change(&|next| next.keywords = text.clone());
    };
    let state = move || {
        ta(
            match keywords.with(|of| of.as_ref().map(String::is_empty)) {
                Some(true) => "phrasesOff",
                Some(false) => "phrasesChosen",
                None => "phrasesUnknown",
            },
        )
    };
    let switch = move |_| {
        let next = (!off.get_untracked()).then(String::new);
        change(&|audience| audience.keywords = next.clone());
    };
    let some = Memo::new(move |_| suggestions.with(|of| !of.is_empty()));
    let joined = move || suggestions.with(|of| of.join("\n"));
    let offered = move || {
        some.get().then(|| {
            let accept = move |_| {
                let text = suggestions.with_untracked(|of| of.join("\n"));
                change(&|next| next.keywords = Some(text.clone()));
            };
            view! {
                <details class="rounded border border-line p-2 text-xs">
                    <summary class="cursor-pointer">{ta("suggestions")}</summary>
                    <p class="my-2 whitespace-pre-line">{joined}</p>
                    <button type="button" class=SMALL on:click=accept>{ta("useSuggestions")}</button>
                </details>
            }
        })
    };
    let condition = move |of: Condition| {
        let text = move || of.of(&mut value.get()).clone();
        let typed = move |event| {
            let text = event_target_value(&event);
            change(&|next| of.of(next).clone_from(&text));
        };
        view! {
            <label class=LABEL>
                <span>{ta(of.key())}</span>
                <textarea class=FIELD rows=2 maxlength=LENGTH prop:value=text on:input=typed></textarea>
            </label>
        }
    };
    let auto = move || {
        let auto = value.with(|value| value.autotargeting);
        auto.map(|auto| auto.to_string()).unwrap_or_default()
    };
    let options = Signal::derive(|| {
        let options = [("", "unknown"), ("true", "on"), ("false", "off")];
        let options = options.map(|(value, key)| (value.to_owned(), ta(key)));
        options.into_iter().collect::<Vec<Choice>>()
    });
    view! {
        <div class="flex flex-col gap-3">
            <label class=LABEL>
                <span>{ta("keywords")}</span>
                <textarea class=FIELD rows=3 maxlength=LENGTH disabled=move || off.get()
                    prop:value=move || keywords.get().unwrap_or_default() on:input=typed></textarea>
            </label>
            <div class="flex flex-wrap items-center gap-2">
                <p class=MUTED>{state}</p>
                <button type="button" class=SMALL on:click=switch>
                    {move || ta(if off.get() { "enablePhrases" } else { "disablePhrases" })}
                </button>
            </div>
            {offered}
            <div class="grid gap-3 sm:grid-cols-2">{Condition::ALL.map(condition).collect_view()}</div>
            <label class=LABEL>
                <span>{ta("autotargeting")}</span>
                <Pick class=FIELD value=Signal::derive(auto) options
                    on_pick=move |picked: String| change(&|next| next.autotargeting = picked.parse().ok()) />
            </label>
        </div>
    }
}
