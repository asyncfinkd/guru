//! «Поисковый запрос»: the guide through the phrases of the product.

use super::*;

#[component]
pub(super) fn Guide(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
) -> impl IntoView {
    let key = move || phrase.with_untracked(|p| p.key.clone());
    let finished = Memo::new(move |_| phrase.with(|p| p.finished));
    let selected = Memo::new(move |_| phrase.with(|p| p.selected));
    let ready =
        Memo::new(move |_| phrase.with(|p| pv::can_go_next(p, data.with(|d| d.phrases.len()))));
    let next = move |_| {
        let next = data.with_untracked(|d| {
            phrase.with_untracked(|p| pv::next_phrase(&d.phrases, &p.key).map(|p| p.key.clone()))
        });
        editor.choose(next);
    };
    let frequency = move || match phrase.with(|p| p.frequency) {
        None => tp("guide.frequencyNone"),
        Some(value) => tp_args("guide.frequency", &[("value", &local_number(value))]),
    };
    let rating = move || {
        if finished.get() {
            view! {
                <RelevanceSelect height="h-8" phrase=Signal::derive(move || phrase.with(|p| p.phrase.clone()))
                    value=Signal::derive(move || phrase.with(|p| p.relevance))
                    save=Callback::new(move |value| editor.set_relevance(key(), value)) />
                <button type="button" class=SMALL_BUTTON aria-pressed=move || selected.get().to_string()
                    on:click=move |_| editor.set_selected(key(), !selected.get_untracked())>
                    {move || tp(if selected.get() { "guide.hide" } else { "guide.show" })}
                </button>
            }
            .into_any()
        } else {
            view! { <small class="text-ink-muted">{tp("guide.afterFinish")}</small> }.into_any()
        }
    };
    let has_notice = Memo::new(move |_| !editor.notice.with(String::is_empty));
    let undo = Memo::new(move |_| {
        editor
            .undo
            .with(|undo| undo.as_ref().map(|u| u.name.clone()))
    });
    let undoable = Memo::new(move |_| undo.with(Option::is_some));
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line p-3">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <strong>{tp("guide.title")}</strong>
                <QueryNavigator editor data phrase />
            </div>
            <p class=MUTED>{tp("guide.text")}</p>
            <div class="flex flex-col">
                <strong class="text-base">{move || phrase.with(|p| p.phrase.clone())}</strong>
                <small class="text-ink-muted">{frequency}</small>
            </div>
            <div class="flex flex-wrap gap-2">
                <button type="button" class=SMALL_BUTTON aria-expanded=move || editor.form_open.get().to_string()
                    on:click=move |_| editor.form_open.update(|open| *open = !*open)>
                    {tp("guide.addCompetitor")}
                </button>
                <CopyPhrase phrase />
                <button type="button" class=SMALL_BUTTON disabled=move || finished.get()
                    on:click=move |_| editor.finish(key())>
                    {move || tp(if finished.get() { "guide.finished" } else { "guide.finish" })}
                </button>
                <button type="button" class=SMALL_BUTTON disabled=move || !ready.get() on:click=next>
                    {tp("guide.next")}
                </button>
            </div>
            {move || editor.form_open.get().then(|| view! { <CompetitorForm editor data phrase /> })}
            <div class="flex flex-wrap items-center gap-3">{rating}</div>
            {move || finished.get().then(|| view! {
                <div class="flex flex-wrap gap-x-4 gap-y-1 text-xs" role="status">
                    <span>{move || tp_count("guide.found", phrase.with(|p| p.counts.total))}</span>
                    {KINDS.map(|kind| view! {
                        <span>
                            {tp(&format!("types.{}", kind.as_str()))}": "
                            <strong>{move || phrase.with(|p| count(&p.counts, kind))}</strong>
                        </span>
                    }).collect_view()}
                </div>
            })}
            {move || has_notice.get().then(|| view! {
                <small role="status" class="text-ink-muted">{move || editor.notice.get()}</small>
            })}
            {move || undoable.get().then(|| view! {
                <div role="status" class="flex items-center gap-3 rounded-lg bg-canvas px-3 py-2 text-xs">
                    <span>{move || tp_args("guide.unmarked", &[("name", &undo.get().unwrap_or_default())])}</span>
                    <button type="button" class=LINK on:click=move |_| editor.take_back()>{tp("guide.undo")}</button>
                </div>
            })}
            <Matches editor data phrase />
        </section>
    }
}

/// «Копировать»: its answer stays for 1.6 s (`useClipboard`).
#[component]
fn CopyPhrase(phrase: Memo<ProductComparisonPhrase>) -> impl IntoView {
    let state = RwSignal::new(None::<bool>);
    let request = StoredValue::new(0_u32);
    let copy = move |_| {
        let text = phrase.with_untracked(|p| p.phrase.clone());
        request.update_value(|request| *request += 1);
        let own = request.get_value();
        let current = move || request.try_get_value() == Some(own);
        leptos::task::spawn_local(async move {
            let copied = write_clipboard(&text).await;
            if !current() {
                return;
            }
            state.set(Some(copied));
            set_timeout(
                move || {
                    if current() {
                        state.set(None);
                    }
                },
                Duration::from_millis(1600),
            );
        });
    };
    let label = move || match state.get() {
        None => tp("guide.copy"),
        Some(true) => tp("guide.copied"),
        Some(false) => t("errors.clipboard"),
    };
    view! { <button type="button" class=SMALL_BUTTON on:click=copy>{label}</button> }
}

#[component]
fn QueryNavigator(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let current = Memo::new(move |_| phrase.with(|p| p.key.clone()));
    let done = Memo::new(move |_| {
        data.with(|d| {
            let done = d.phrases.iter().filter(|p| pv::processed(p)).count();
            (done, d.phrases.len())
        })
    });
    let progress = move |key: &'static str| {
        let (processed, total) = done.get();
        tp_args(
            key,
            &[
                ("processed", &processed.to_string()),
                ("total", &total.to_string()),
            ],
        )
    };
    let text = move || {
        let (before, inside) = marked(&progress("guide.processed"), "strong");
        view! { {before}<strong>{inside}</strong> }
    };
    let position = move || {
        let index = data.with(|d| d.phrases.iter().position(|p| p.key == current.get()));
        let index = index.map_or(0, |index| index + 1).to_string();
        let total = done.get().1.to_string();
        tp_args("guide.position", &[("index", &index), ("total", &total)])
    };
    let width = move || {
        let (processed, total) = done.get();
        let share = processed as f64 / total.max(1) as f64;
        format!("width: {}%", share * 100.0)
    };
    let row = move |key: String| {
        let id = key.clone();
        let row = item(move || {
            data.with(|d| {
                let index = d.phrases.iter().position(|p| p.key == id)?;
                Some((index + 1, d.phrases[index].clone()))
            })
        });
        let id = key.clone();
        let chosen = Memo::new(move |_| current.with(|current| *current == id));
        let state = move || {
            tp(if row.with(|(_, p)| pv::processed(p)) {
                "guide.navProcessed"
            } else {
                "guide.navPending"
            })
        };
        view! {
            <button type="button" aria-current=move || chosen.get().to_string()
                class=move || format!(
                    "flex w-full flex-col gap-1 rounded-md px-3 py-2 text-left text-xs hover:bg-canvas {}",
                    if chosen.get() { "bg-canvas" } else { "" }
                )
                on:click=move |_| {
                    open.set(false);
                    editor.choose(Some(key.clone()));
                }>
                <span class="flex items-center gap-2">
                    <span class="text-ink-muted">{move || row.with(|(index, _)| *index)}</span>
                    <strong class="flex-1 text-sm">{move || row.with(|(_, p)| p.phrase.clone())}</strong>
                    <small class="text-ink-muted">{state}</small>
                </span>
                <span class="flex flex-wrap gap-x-3 text-ink-muted">
                    <span>{move || tp_count("guide.found", row.with(|(_, p)| p.counts.total))}</span>
                    {KINDS[..4].iter().copied().map(|kind| view! {
                        <span>
                            {tp(&format!("types.{}", kind.as_str()))}": "
                            <b>{move || row.with(|(_, p)| count(&p.counts, kind))}</b>
                        </span>
                    }).collect_view()}
                </span>
            </button>
        }
    };
    view! {
        <div class="relative">
            <button type="button" class="flex items-center gap-3 rounded-lg border border-line px-3 py-1.5 text-xs"
                aria-expanded=move || open.get().to_string() aria-label=move || progress("guide.navLabel")
                on:click=move |_| open.update(|open| *open = !*open)
                on:keydown=move |event| if event.key() == "Escape" { open.set(false) }>
                <span>{text}</span>
                <span class="text-ink-muted">{position}</span>
                <span class="h-1.5 w-16 overflow-hidden rounded-full bg-canvas" aria-hidden="true">
                    <span class="block h-full bg-brand" style=width></span>
                </span>
            </button>
            {move || open.get().then(|| view! {
                <div class="absolute right-0 z-20 mt-1 max-h-80 w-96 overflow-y-auto rounded-lg border border-line bg-surface p-1 shadow-lg">
                    <For each=move || data.with(|d| d.phrases.iter().map(|p| p.key.clone()).collect::<Vec<_>>())
                        key=|key| key.clone() let:key>
                        {row(key)}
                    </For>
                </div>
            })}
        </div>
    }
}
