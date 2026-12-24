//! Controls shared by the parts of the product comparison.

use super::*;

/// Pill-shaped radio buttons. They show `value` until it changes, which for a
/// saved one is after the server has answered.
#[component]
pub(super) fn Choice(
    name: String,
    options: Vec<(&'static str, String)>,
    value: Signal<String>,
    #[prop(into)] note: Signal<String>,
    change: Callback<String>,
) -> impl IntoView {
    let node = NodeRef::<html::Div>::new();
    // The browser has already moved the mark; React moves it back.
    let restore = move || {
        let value = value.get_untracked();
        let Some(inputs) = node
            .get_untracked()
            .and_then(|node| node.query_selector_all("input").ok())
        else {
            return;
        };
        for index in 0..inputs.length() {
            if let Some(input) = inputs
                .item(index)
                .and_then(|input| input.dyn_into::<web_sys::HtmlInputElement>().ok())
            {
                input.set_checked(input.value() == value);
            }
        }
    };
    let option = move |(key, label): (&'static str, String)| {
        let checked = Memo::new(move |_| value.with(|value| value == key));
        view! {
            <label class=move || format!(
                "cursor-pointer rounded-full border px-3 py-1 text-xs {}",
                if checked.get() { "border-ink bg-ink text-surface" } else { "border-line" }
            )>
                <input type="radio" class="sr-only" name=name.clone() value=key prop:checked=move || checked.get()
                    on:change=move |_| {
                        change.run(key.to_owned());
                        restore();
                    } />
                {label}
            </label>
        }
    };
    let has_note = Memo::new(move |_| note.with(|note| !note.is_empty()));
    view! {
        <div class="flex flex-col gap-1" role="group">
            <div node_ref=node class="flex flex-wrap gap-1">{options.into_iter().map(option).collect_view()}</div>
            {move || has_note.get().then(|| view! { <small class=MUTED>{move || note.get()}</small> })}
        </div>
    }
}

pub(super) fn kind_options() -> Vec<(&'static str, String)> {
    vec![
        ("direct", tp("form.direct")),
        ("substitute", tp("form.substitute")),
    ]
}

pub(super) fn similarity_options() -> Vec<(&'static str, String)> {
    vec![
        ("yes", tp("form.yes")),
        ("no", tp("form.no")),
        ("", tp("form.unset")),
    ]
}

/// The type chosen by hand; the others are derived and have no option.
#[component]
pub(super) fn KindChoice(
    editor: Editor,
    competitor: Memo<ProductCompetitor>,
    name: &'static str,
) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let value = move || {
        use ProductCompetitorKind::{Direct, Substitute};
        let kind = competitor.with(|c| c.kind);
        if matches!(kind, Direct | Substitute) {
            kind.as_str().to_owned()
        } else {
            String::new()
        }
    };
    view! {
        <Choice name=format!("{name}-{id}") options=kind_options() value=Signal::derive(value)
            note=Signal::derive(move || competitor.with(|c| c.kind_note.clone())) change=editor.save_kind(id) />
    }
}

#[component]
pub(super) fn SimilarityChoice(
    editor: Editor,
    competitor: Memo<ProductCompetitor>,
    name: &'static str,
) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let value = move || {
        let similar = competitor.with(|c| c.similar);
        similar
            .map_or("", |similar| if similar { "yes" } else { "no" })
            .to_owned()
    };
    view! {
        <Choice name=format!("{name}-{id}") options=similarity_options() value=Signal::derive(value)
            note=tp("form.similarityNote") change=editor.save_similarity(id) />
    }
}

/// A field of the competitor (`fields`), empty when it is not set.
pub(super) fn field(competitor: Memo<ProductCompetitor>, key: impl Into<String>) -> Memo<String> {
    let key = key.into();
    Memo::new(move |_| competitor.with(|c| c.fields.get(&key).cloned().unwrap_or_default()))
}
