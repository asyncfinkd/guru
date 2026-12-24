//! Controls shared by the parts of the comparison.

use super::*;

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

#[component]
pub(super) fn PhraseRelevance(editor: Editor, phrase: Memo<ComparisonPhrase>) -> impl IntoView {
    let save = move |relevance| {
        editor.set_phrase(
            phrase.with_untracked(|p| p.key.clone()),
            Some(relevance),
            None,
        );
    };
    view! {
        <RelevanceSelect height="h-9" phrase=Signal::derive(move || phrase.with(|p| p.value.clone()))
            value=Signal::derive(move || phrase.with(|p| p.relevance)) save=Callback::new(save) />
    }
}

#[component]
pub(super) fn FoundCheckbox(
    editor: Editor,
    competitor: Memo<ComparisonCompetitor>,
    phrase: String,
) -> impl IntoView {
    let key = phrase.clone();
    let checked = Memo::new(move |_| competitor.with(|c| c.found.contains(&key)));
    let save =
        move |found| editor.set_found(competitor.with_untracked(|c| c.id), phrase.clone(), found);
    view! { <SavedCheckbox checked save=Callback::new(save) /> }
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
