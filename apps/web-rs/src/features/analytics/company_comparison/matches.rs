//! «Конкуренты в сравнении»: the competitors of the current phrase.

use super::*;

pub(super) fn competitor(data: Data, id: Uuid) -> Memo<ComparisonCompetitor> {
    item(move || data.with(|d| d.competitors.iter().find(|c| c.id == id).cloned()))
}

/// The competitors of one phrase.
#[component]
pub(super) fn Matches(
    editor: Editor,
    data: Data,
    phrase: String,
    domain_errors: RwSignal<HashMap<Uuid, String>>,
) -> impl IntoView {
    let opened = StoredValue::new(disclosure_preference::<Vec<Uuid>>(Some(&format!(
        "matches-open:{phrase}"
    ))));
    let ids =
        Memo::new(move |_| data.with(|d| d.competitors.iter().map(|c| c.id).collect::<Vec<_>>()));
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));
    let preference = format!("matches:{phrase}");
    let phrase = StoredValue::new(phrase);
    let row = move |id: Uuid| {
        let c = competitor(data, id);
        let open = Memo::new(move |_| {
            opened
                .with_value(|opened| opened.get())
                .is_some_and(|open| open.contains(&id))
        });
        let toggle = move |_| {
            opened.with_value(|opened| {
                let mut open = opened.get().unwrap_or_default();
                if open.contains(&id) {
                    open.retain(|open| *open != id);
                } else {
                    open.push(id);
                }
                opened.set(open);
            });
        };
        let node = NodeRef::<html::Select>::new();
        let kind = move || c.with(|c| c.kind.map_or("", Kind::as_str).to_owned());
        use_controlled_select(node, Signal::derive(kind).into());
        let change = move |event| {
            let value = chosen(&event, &untrack(kind));
            if let Some(kind) = KINDS.into_iter().find(|kind| kind.as_str() == value) {
                editor.set_kind(id, kind);
            }
        };
        let name = move || {
            c.with(|c| {
                if c.name.is_empty() {
                    &c.site_domain
                } else {
                    &c.name
                }
                .clone()
            })
        };
        let domain = move || {
            let domain = c.with(|c| c.site_domain.clone());
            if domain.is_empty() {
                tc("companies.noDomain")
            } else {
                domain
            }
        };
        view! {
            <div class="flex flex-col gap-2 border-t border-line pt-2 first:border-t-0 first:pt-0">
                <div class="flex flex-wrap items-center gap-3">
                    <label class="flex flex-1 items-center gap-2">
                        <FoundCheckbox editor competitor=c phrase=phrase.get_value() />
                        <span class="flex flex-col">
                            <b class="font-medium">{move || c.with(|c| c.title.clone())}</b>
                            <small class=MUTED>{domain}</small>
                        </span>
                        <small class=MUTED>{tc("matches.foundBy")}</small>
                    </label>
                    <select node_ref=node class="h-9 rounded-lg border border-line bg-surface px-2 text-sm"
                        aria-label=move || tc_args("matches.typeLabel", &[("name", &name())]) on:change=change>
                        <option value="">{type_label(None)}</option>
                        {KINDS.map(|kind| view! { <option value=kind.as_str()>{type_label(Some(kind))}</option> }).collect_view()}
                    </select>
                    <Button variant=ButtonVariant::Ghost
                        attr:aria-label=move || tc_args("matches.removeLabel", &[("name", &c.with(|c| c.title.clone()))])
                        on:click=move |_| editor.remove(&c.get_untracked())>
                        {tc("matches.remove")}
                    </Button>
                    <Button variant=ButtonVariant::Secondary attr:aria-expanded=move || open.get().to_string() on:click=toggle>
                        {move || tc_count("matches.data", c.with(|c| c.found.len()))}
                    </Button>
                </div>
                {move || open.get().then(|| view! { <MatchPanel editor data competitor=c domain_errors /> })}
            </div>
        }
    };
    view! {
        <Disclosure preference=preference open=true class_name=BOX>
            <summary class="cursor-pointer px-3 py-2 font-medium">{tc("matches.title")}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-3">
                {move || empty.get().then(|| view! { <small class=MUTED>{tc("matches.empty")}</small> })}
                <For each=move || ids.get() key=|id| *id let:id>{row(id)}</For>
            </div>
        </Disclosure>
    }
}

#[component]
pub(super) fn MatchPanel(
    editor: Editor,
    data: Data,
    competitor: Memo<ComparisonCompetitor>,
    domain_errors: RwSignal<HashMap<Uuid, String>>,
) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let save_domain = move |value: String| {
        editor.set_field(id, Field::Domain, value, move |ok| {
            let error = if ok {
                String::new()
            } else {
                tc("matches.domainInvalid")
            };
            domain_errors.try_update(|errors| errors.insert(id, error));
        });
    };
    let text = move |read: fn(&ComparisonCompetitor) -> String| Memo::new(move |_| c.with(read));
    let save = move |field| Callback::new(move |value| editor.set_field(id, field, value, |_| ()));
    let queries = move || {
        let count = c.with(|c| c.found.len()).to_string();
        let total = data.with(|d| d.phrases.len()).to_string();
        tc_args("matches.queries", &[("count", &count), ("total", &total)])
    };
    let phrase = move |key: String| {
        let id = key.clone();
        let value = item(move || {
            data.with(|d| {
                let phrase = d.phrases.iter().find(|p| p.key == id);
                phrase.map(|p| p.value.clone())
            })
        });
        view! {
            <li>
                <label class="flex items-center gap-2 text-xs">
                    <FoundCheckbox editor competitor=c phrase=key />
                    {move || value.get()}
                </label>
            </li>
        }
    };
    view! {
        <div class="flex flex-col gap-3 rounded-lg bg-canvas p-3">
            <div class="grid gap-3 sm:grid-cols-3">
                <Labelled label=tc("form.domain")>
                    <SavedInput label=tc("form.domain") placeholder="example.ru".to_owned()
                        value=text(|c| if c.domain.is_empty() { c.site_domain.clone() } else { c.domain.clone() })
                        save=Callback::new(save_domain) />
                    <small class="text-xs text-danger" aria-live="polite">
                        {move || domain_errors.with(|errors| errors.get(&id).cloned()).unwrap_or_default()}
                    </small>
                </Labelled>
                <Labelled label=tc("form.title")>
                    <SavedInput label=tc("form.title") placeholder=tc("form.titlePlaceholder")
                        value=text(|c| c.serp_title.clone()) save=save(Field::SerpTitle) />
                </Labelled>
                <Labelled label=tc("form.name")>
                    <SavedInput label=tc("form.name") placeholder=tc("form.namePlaceholder")
                        value=text(|c| c.name.clone()) save=save(Field::Name) />
                </Labelled>
            </div>
            <div>
                <strong class="text-xs">{queries}</strong>
                <ul class="mt-1 flex flex-col gap-1">
                    <For each=move || data.with(|d| d.phrases.iter().map(|p| p.key.clone()).collect::<Vec<_>>())
                        key=|key| key.clone() let:key>
                        {phrase(key)}
                    </For>
                </ul>
            </div>
        </div>
    }
}
