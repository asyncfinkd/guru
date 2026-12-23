//! Controls shared by the parts of the comparison.

use super::*;

#[component]
pub(super) fn Labelled(label: String, children: Children) -> impl IntoView {
    view! { <label class="flex flex-col gap-1 text-xs text-ink-muted">{label}{children()}</label> }
}

#[component]
pub(super) fn CopyButton(
    #[prop(into)] text: Signal<String>,
    #[prop(optional)] small: bool,
) -> impl IntoView {
    let state = RwSignal::new(None::<&'static str>);
    let copy = move |_| {
        let text = text.get_untracked();
        leptos::task::spawn_local(async move {
            let done = write_clipboard(&text).await;
            state.try_set(Some(if done {
                "columns.copied"
            } else {
                "columns.copyFailed"
            }));
        });
    };
    view! {
        <Button variant=ButtonVariant::Secondary class_name=if small { "h-8 px-2 text-xs" } else { "" }
            on:click=copy on:blur=move |_| { state.try_set(None); }>
            {move || tc(state.get().unwrap_or("copy"))}
        </Button>
    }
}

/// The chosen value of a select that shows the saved one until the server has
/// answered.
pub(super) fn chosen(event: &web_sys::Event, saved: &str) -> String {
    let chosen = event_target_value(event);
    event_target::<web_sys::HtmlSelectElement>(event).set_value(saved);
    chosen
}

#[component]
pub(super) fn RelevanceSelect(editor: Editor, phrase: Memo<ComparisonPhrase>) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    let value = move || phrase.with(|p| p.relevance.map_or("", |value| value.as_str()).to_owned());
    use_controlled_select(node, Signal::derive(value).into());
    let change = move |event| {
        let key = phrase.with_untracked(|p| p.key.clone());
        let chosen = chosen(&event, &untrack(value));
        editor.set_phrase(key, Some(chosen), None);
    };
    view! {
        <label class="flex items-center gap-2 text-xs text-ink-muted">
            {tc("relevance.label")}
            <select node_ref=node class="h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                aria-label=move || format!("{} {}", tc("relevance.label"), phrase.with(|p| p.value.clone()))
                on:change=change>
                <option value="">{tc("relevance.none")}</option>
                <option value="high">{tc("relevance.high")}</option>
                <option value="medium">{tc("relevance.medium")}</option>
                <option value="low">{tc("relevance.low")}</option>
            </select>
        </label>
    }
}

/// A checkbox that shows the saved value until the server has answered.
#[component]
pub(super) fn FoundCheckbox(
    editor: Editor,
    competitor: Memo<ComparisonCompetitor>,
    phrase: String,
) -> impl IntoView {
    let key = phrase.clone();
    let checked = Memo::new(move |_| competitor.with(|c| c.found.contains(&key)));
    let change = move |event| {
        let found = event_target_checked(&event);
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
        editor.set_found(competitor.with_untracked(|c| c.id), phrase.clone(), found);
    };
    view! { <input type="checkbox" prop:checked=move || checked.get() on:change=change /> }
}

/// A text saved on blur when it changed. Only a new server value replaces what
/// was typed.
#[component]
pub(super) fn SavedInput(
    value: Memo<String>,
    label: String,
    placeholder: String,
    #[prop(optional)] multiline: bool,
    save: Callback<String>,
) -> impl IntoView {
    let draft = RwSignal::new(value.get_untracked());
    Effect::watch(
        move || value.get(),
        move |value, _, _| draft.set(value.clone()),
        false,
    );
    let input = move |event| draft.set(event_target_value(&event));
    let blur = move |_| {
        // An input blurred by its own removal has no value any more.
        if let (Some(next), Some(value)) = (draft.try_get_untracked(), value.try_get_untracked())
            && next != value
        {
            save.run(next);
        }
    };
    if multiline {
        view! {
            <textarea aria-label=label placeholder=placeholder rows="2"
                class="w-full resize-y rounded-lg border border-line bg-surface px-2 py-2 text-sm"
                prop:value=move || draft.get() on:input=input on:blur=blur />
        }
        .into_any()
    } else {
        view! {
            <input aria-label=label placeholder=placeholder class=INPUT
                prop:value=move || draft.get() on:input=input on:blur=blur />
        }
        .into_any()
    }
}

#[component]
pub(super) fn PhraseDisclosure(
    title: String,
    count: Signal<usize>,
    #[prop(optional)] id: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    view! {
        <Disclosure attr:id=id preference=format!("phrase-disclosure:{title}") open=true class_name=BOX>
            <summary class="cursor-pointer px-3 py-2 font-medium">
                {title}{" "}<span class="text-ink-muted">"· "{move || count.get()}</span>
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">{children()}</div>
        </Disclosure>
    }
}

#[derive(Clone)]
pub(super) struct Segment {
    pub key: String,
    pub label: String,
    pub pressed: bool,
}

#[component]
pub(super) fn Segmented(items: Signal<Vec<Segment>>, pick: Callback<String>) -> impl IntoView {
    let button = move |Segment {
                           key,
                           label,
                           pressed,
                       }: Segment| {
        let class = if pressed {
            "border-ink bg-ink text-surface"
        } else {
            "border-line"
        };
        view! {
            <button type="button" aria-pressed=pressed.to_string()
                class=format!("rounded-full border px-3 py-1 text-xs {class}")
                on:click=move |_| pick.run(key.clone())>
                {label}
            </button>
        }
    };
    view! {
        <div class="flex flex-wrap gap-1" role="group">
            {move || items.get().into_iter().map(button).collect_view()}
        </div>
    }
}

pub(super) fn chips(queries: Vec<(String, String)>, go_to: Callback<String>) -> impl IntoView {
    queries
        .into_iter()
        .map(|(key, value)| {
            view! {
                <button type="button" class="rounded-full border border-line px-2 py-0.5 text-xs hover:bg-canvas"
                    on:click=move |_| go_to.run(key.clone())>
                    {value}
                </button>
            }
        })
        .collect_view()
}

pub(super) fn arrow(shown: bool, ascending: bool) -> &'static str {
    match (shown, ascending) {
        (false, _) => "",
        (true, true) => " ↑",
        (true, false) => " ↓",
    }
}
