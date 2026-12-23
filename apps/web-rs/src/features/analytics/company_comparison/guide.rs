//! «Поисковый запрос»: the guide through the phrases and the form of a found
//! competitor.

use super::*;

#[component]
pub(super) fn Guide(
    editor: Editor,
    data: Data,
    ordered: Memo<Vec<ComparisonPhrase>>,
    phrase: Memo<ComparisonPhrase>,
) -> impl IntoView {
    let finished = Memo::new(move |_| phrase.with(|p| p.finished));
    let ready = Memo::new(move |_| phrase.with(can_leave));
    let single = Memo::new(move |_| data.with(|d| d.phrases.len() < 2));
    let selected = Memo::new(move |_| phrase.with(|p| p.selected));
    let unclassified = Memo::new(move |_| phrase.with(|p| p.counts.unclassified));
    let next = move |_| {
        let current = phrase.get_untracked();
        if !can_leave(&current) {
            return editor.notice.set(tc("guide.nextBlocked"));
        }
        if let Some(next) =
            ordered.with_untracked(|o| cv::next_phrase(o, &current.key).map(|p| p.key.clone()))
        {
            editor.choose(next);
        }
    };
    let key = move || phrase.with_untracked(|p| p.key.clone());
    let result = move || {
        if finished.get() {
            view! {
                <RelevanceSelect editor phrase />
                <Button variant=ButtonVariant::Secondary
                    attr:aria-pressed=move || selected.get().to_string()
                    on:click=move |_| editor.set_phrase(key(), None, Some(!selected.get_untracked()))>
                    {move || tc(if selected.get() { "guide.hide" } else { "guide.show" })}
                </Button>
            }
            .into_any()
        } else {
            view! { <small class=MUTED>{tc("guide.afterFinish")}</small> }.into_any()
        }
    };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-2">
            <strong>{tc("guide.title")}</strong>
            <QueryNavigator editor phrases=ordered phrase />
        </div>
        <p class=MUTED>{tc("guide.text")}</p>
        <div class="flex flex-col">
            <strong class="text-base">{move || phrase.with(|p| p.value.clone())}</strong>
            <small class=MUTED>{move || frequency(phrase.with(|p| p.frequency))}</small>
        </div>
        <div class="flex flex-wrap gap-2">
            <Button variant=ButtonVariant::Secondary
                attr:aria-expanded=move || editor.form_open.get().to_string()
                on:click=move |_| editor.form_open.update(|open| *open = !*open)>
                {tc("guide.addCompetitor")}
            </Button>
            <CopyButton text=Signal::derive(move || phrase.with(|p| p.value.clone())) />
            <Button variant=ButtonVariant::Secondary attr:disabled=move || finished.get()
                on:click=move |_| editor.finish(key())>
                {move || tc(if finished.get() { "guide.finished" } else { "guide.finish" })}
            </Button>
            <Button variant=ButtonVariant::Secondary
                attr:disabled=move || !ready.get() || single.get()
                attr:title=move || tc(if ready.get() { "guide.nextReady" } else { "guide.nextBlocked" })
                on:click=next>
                {tc("guide.next")}
            </Button>
        </div>
        {move || editor.form_open.get().then(|| view! { <AddForm editor data phrase /> })}
        <div class="flex flex-wrap items-center gap-2">{result}</div>
        {move || finished.get().then(|| view! {
            <div role="status" class="flex flex-wrap gap-x-4 gap-y-1 text-xs">
                <span>{tc("guide.found")}{" "}<strong>{move || phrase.with(|p| p.counts.total)}</strong></span>
                {KINDS.map(|kind| view! {
                    <span>{type_label(Some(kind))}{" "}<strong>{move || phrase.with(|p| cv::count(p, kind))}</strong></span>
                }).collect_view()}
                {move || Some(unclassified.get()).filter(|count| *count > 0).map(|count| view! {
                    <span>{tc("types.unknown")}{" "}<strong>{count}</strong></span>
                })}
            </div>
        })}
        <small class=MUTED>
            {move || tc(if ready.get() {
                "guide.ratedNote"
            } else if finished.get() {
                "guide.rateNote"
            } else {
                "guide.pendingNote"
            })}
        </small>
    }
}

#[component]
pub(super) fn QueryNavigator(
    editor: Editor,
    phrases: Memo<Vec<ComparisonPhrase>>,
    phrase: Memo<ComparisonPhrase>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let current = Memo::new(move |_| phrase.with(|p| p.key.clone()));
    let text = move || {
        let text = phrases.with(|phrases| progress_text("guide.processed", phrases));
        let (before, inside) = marked(&text, "strong");
        view! { {before}<strong>{inside}</strong> }
    };
    let position = move || {
        phrases.with(|phrases| {
            let index = phrases.iter().position(|p| p.key == current.get());
            let index = index.map_or(0, |index| index + 1).to_string();
            let total = phrases.len().to_string();
            tc_args("guide.position", &[("index", &index), ("total", &total)])
        })
    };
    let width = move || {
        phrases.with(|phrases| {
            let share = cv::processed(phrases) as f64 / phrases.len().max(1) as f64;
            format!("width: {}%", share * 100.0)
        })
    };
    let row = move |key: String| {
        let id = key.clone();
        let row = item(move || {
            phrases.with(|phrases| {
                let index = phrases.iter().position(|p| p.key == id)?;
                Some((index + 1, phrases[index].clone()))
            })
        });
        let id = key.clone();
        let chosen = Memo::new(move |_| current.with(|current| *current == id));
        let count = move |label: &'static str, read: fn(&ComparisonPhrase) -> u32| {
            view! { <span>{move || tc_count(label, row.with(|(_, p)| read(p)))}</span> }
        };
        view! {
            <button type="button" aria-current=move || chosen.get().to_string()
                class=move || format!(
                    "flex w-full flex-col gap-1 rounded-md px-3 py-2 text-left text-xs hover:bg-canvas {}",
                    if chosen.get() { "bg-canvas" } else { "" }
                )
                on:click=move |_| {
                    open.set(false);
                    editor.pick(key.clone());
                }>
                <span class="flex items-center gap-2">
                    <span class="text-ink-muted">{move || row.with(|(index, _)| *index)}</span>
                    <strong class="flex-1 text-sm">{move || row.with(|(_, p)| p.value.clone())}</strong>
                    <small class="text-ink-muted">
                        {move || tc(if row.with(|(_, p)| p.processed) { "guide.navProcessed" } else { "guide.navPending" })}
                    </small>
                </span>
                <span class="flex flex-wrap gap-x-3 text-ink-muted">
                    {count("guide.navFound", |p| p.counts.total)}
                    {count("guide.navClose", |p| p.counts.close)}
                    {count("guide.navFar", |p| p.counts.far)}
                    {count("guide.navNeighbor", |p| p.counts.neighbor)}
                </span>
            </button>
        }
    };
    view! {
        <div class="relative">
            <button type="button" class="flex items-center gap-3 rounded-lg border border-line px-3 py-1.5 text-xs"
                aria-expanded=move || open.get().to_string()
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
                    <For each=move || phrases.with(|p| p.iter().map(|p| p.key.clone()).collect::<Vec<_>>())
                        key=|key| key.clone() let:key>
                        {row(key)}
                    </For>
                </div>
            })}
        </div>
    }
}

#[component]
pub(super) fn AddForm(editor: Editor, data: Data, phrase: Memo<ComparisonPhrase>) -> impl IntoView {
    let Editor {
        form, form_error, ..
    } = editor;
    // The known competitor's name and whether the phrase already found it.
    let existing = Memo::new(move |_| {
        data.with(|d| {
            let known = form.with(|form| cv::find_competitor(&form.domain, &d.competitors))?;
            let name = if known.name.is_empty() {
                &known.site_domain
            } else {
                &known.name
            };
            Some((name.clone(), phrase.with(|p| known.found.contains(&p.key))))
        })
    });
    let known = Memo::new(move |_| existing.with(Option::is_some));
    let marked = Memo::new(move |_| existing.with(|e| e.as_ref().is_some_and(|(_, m)| *m)));
    let hint = move || {
        if form.with(|form| cv::is_digits(&form.domain)) {
            return tc("form.digits");
        }
        existing
            .get()
            .map(|(name, marked)| {
                let key = if marked {
                    "form.existingMarked"
                } else {
                    "form.existing"
                };
                tc_args(key, &[("name", &name)])
            })
            .unwrap_or_default()
    };
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        editor.add(phrase.with_untracked(|p| p.key.clone()));
    };
    let kind = move |kind: Kind| {
        view! {
            <label class="flex gap-2 rounded-lg border border-line p-2">
                <input type="radio" name="kind" prop:checked=move || form.with(|form| form.kind == Some(kind))
                    on:change=move |_| form.update(|form| form.kind = Some(kind)) />
                <span class="flex flex-col">
                    <b class="font-medium">{type_label(Some(kind))}</b>
                    <small class=MUTED>{tc(&format!("types.{}Hint", kind.as_str()))}</small>
                </span>
            </label>
        }
    };
    view! {
        <form class="flex flex-col gap-3 rounded-lg bg-canvas p-3" on:submit=submit>
            <div class="grid gap-3 sm:grid-cols-3">
                <Labelled label=tc("form.domain")>
                    <input aria-label=tc("form.domain") class=INPUT inputmode="url" required placeholder="example.ru"
                        prop:value=move || form.with(|form| form.domain.clone())
                        on:input=move |event| {
                            form.update(|form| form.domain = event_target_value(&event));
                            form_error.set(String::new());
                        } />
                    <small class=MUTED aria-live="polite">{hint}</small>
                </Labelled>
                {move || (!known.get()).then(|| view! {
                    <Labelled label=tc("form.title")>
                        <input class=INPUT placeholder=tc("form.titlePlaceholder")
                            prop:value=move || form.with(|form| form.title.clone())
                            on:input=move |event| form.update(|form| form.title = event_target_value(&event)) />
                    </Labelled>
                    <Labelled label=tc("form.name")>
                        <input class=INPUT autocomplete="organization" placeholder=tc("form.namePlaceholder")
                            prop:value=move || form.with(|form| form.name.clone())
                            on:input=move |event| form.update(|form| form.name = event_target_value(&event)) />
                    </Labelled>
                })}
            </div>
            {move || (!known.get()).then(|| view! {
                <fieldset class="flex flex-col gap-2">
                    <legend class="mb-1 text-xs text-ink-muted">{tc("form.type")}</legend>
                    <div class="grid gap-2 sm:grid-cols-3">{KINDS.map(kind).collect_view()}</div>
                </fieldset>
            })}
            {move || Some(form_error.get()).filter(|error| !error.is_empty())
                .map(|error| view! { <small role="alert" class="text-xs text-danger">{error}</small> })}
            <div class="flex gap-2">
                <Button button_type="submit" attr:disabled=move || marked.get()>
                    {move || tc(if !known.get() {
                        "form.add"
                    } else if marked.get() {
                        "form.already"
                    } else {
                        "form.mark"
                    })}
                </Button>
                <Button variant=ButtonVariant::Ghost on:click=move |_| editor.reset_form()>{tc("form.cancel")}</Button>
            </div>
        </form>
    }
}
