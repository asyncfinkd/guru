//! «Конкуренты в сравнении»: the found competitors and their data.

use super::photo::PhotoChange;
use super::*;
use crate::forms::blur::on_leave;

#[component]
pub(super) fn Matches(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
) -> impl IntoView {
    let saved = StoredValue::new(disclosure_preference::<bool>(Some("product-matches")));
    let open = Memo::new(move |_| saved.with_value(DisclosurePreference::get).unwrap_or(true));
    let ids =
        Memo::new(move |_| data.with(|d| d.competitors.iter().map(|c| c.id).collect::<Vec<_>>()));
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));
    view! {
        <div class="rounded-lg border border-line">
            <div class="flex flex-wrap items-center justify-between gap-2 px-3 py-2">
                <button type="button" class="font-medium" aria-expanded=move || open.get().to_string()
                    on:click=move |_| saved.with_value(|saved| saved.set(!open.get_untracked()))>
                    {move || tp_count("guide.matches", ids.with(Vec::len) as f64)}
                </button>
                <span class=MUTED aria-live="polite">
                    {move || tp_count("guide.found", phrase.with(|p| p.counts.total))}
                </span>
            </div>
            {move || open.get().then(|| view! {
                <div class="flex flex-col gap-2 border-t border-line p-3">
                    {move || empty.get().then(|| view! { <small class="text-ink-muted">{tp("guide.noMatches")}</small> })}
                    <For each=move || ids.get() key=|id| *id let:id>
                        <Match editor data phrase competitor=competitor(data, id) />
                    </For>
                </div>
            })}
        </div>
    }
}

#[component]
fn Match(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
    competitor: Memo<ProductCompetitor>,
) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let menu = RwSignal::new(false);
    let confirm = RwSignal::new(false);
    let found = Memo::new(move |_| c.with(|c| phrase.with(|p| c.found.contains(&p.key))));
    let expanded = Memo::new(move |_| editor.expanded() == id.to_string());
    let named =
        move |key: &'static str| move || tp_args(key, &[("name", &c.with(|c| c.title.clone()))]);
    let domain = move || {
        c.with(|c| {
            [c.site_domain.clone(), looks_like_domain(&c.domain)]
                .into_iter()
                .find(|domain| !domain.is_empty())
                .unwrap_or_else(|| tp("guide.domainMissing"))
        })
    };
    let toggle = move |_| {
        editor.expand(if expanded.get_untracked() {
            String::new()
        } else {
            id.to_string()
        });
    };
    let mark = move |_| {
        menu.set(false);
        let key = phrase.with_untracked(|p| p.key.clone());
        c.with_untracked(|c| editor.mark(c, key, !found.get_untracked()));
    };
    let menu_button = move || {
        view! {
            <div class="relative">
                <button type="button" class=SMALL_BUTTON aria-haspopup="menu"
                    aria-expanded=move || menu.get().to_string() aria-label=named("guide.menu")
                    on:click=move |_| menu.update(|menu| *menu = !*menu)
                    on:keydown=move |event| if event.key() == "Escape" { menu.set(false) }>
                    "⋯"
                </button>
                {move || menu.get().then(|| view! {
                    <div role="menu"
                        class="absolute right-0 z-20 mt-1 flex w-56 flex-col rounded-lg border border-line bg-surface p-1 text-xs shadow-lg">
                        <button type="button" role="menuitem" class="rounded px-2 py-1.5 text-left hover:bg-canvas"
                            on:click=mark>
                            {move || tp(if found.get() { "guide.unmarkFound" } else { "guide.markFound" })}
                        </button>
                        <hr class="my-1 border-t border-line" />
                        <button type="button" role="menuitem"
                            class="rounded px-2 py-1.5 text-left text-danger hover:bg-canvas"
                            on:click=move |_| {
                                menu.set(false);
                                confirm.set(true);
                            }>
                            {tp("guide.delete")}
                        </button>
                    </div>
                })}
            </div>
        }
    };
    // React keeps the button in the middle when it leaves the question, so
    // «Отмена» keeps the focus as «Критерии сравнения».
    let actions = view! {
        <div class=move || if confirm.get() {
            "flex items-center gap-2 text-xs"
        } else {
            "flex flex-wrap items-center gap-2"
        }>
            {move || if confirm.get() {
                view! { <span>{named("guide.deleteConfirm")}</span> }.into_any()
            } else {
                view! {
                    <button type="button" class=SMALL_BUTTON aria-expanded=move || expanded.get().to_string() on:click=toggle>
                        {move || tp(if expanded.get() { "guide.hideData" } else { "guide.edit" })}
                    </button>
                }
                .into_any()
            }}
            <button type="button" class=SMALL_BUTTON
                on:click=move |_| if confirm.get_untracked() { confirm.set(false) } else { editor.to_criteria() }>
                {move || tp(if confirm.get() { "guide.cancel" } else { "guide.toCriteria" })}
            </button>
            {move || if confirm.get() {
                view! {
                    <button type="button" class="rounded-lg bg-danger px-2 py-1 text-xs text-surface"
                        on:click=move |_| editor.remove(id)>
                        {tp("guide.deleteYes")}
                    </button>
                }
                .into_any()
            } else {
                menu_button().into_any()
            }}
        </div>
    };
    view! {
        <div id=format!("product-match-{id}") class="flex flex-col gap-2 rounded-lg border border-line p-2">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex flex-col">
                    <b>{move || c.with(|c| c.title.clone())}</b>
                    <small class=MUTED>
                        {domain}{" "}"· "{move || tp_count("guide.foundBy", c.with(|c| c.found.len()) as f64)}
                    </small>
                </div>
                {actions}
            </div>
            {move || expanded.get().then(|| view! { <MatchPanel editor data phrase competitor=c /> })}
        </div>
    }
}

#[component]
fn MatchPanel(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
    competitor: Memo<ProductCompetitor>,
) -> impl IntoView {
    let c = competitor;
    let id = c.with_untracked(|c| c.id);
    let line =
        move |key: &'static str, label: String, name: String, placeholder: &'static str, mode| {
            view! {
                <Labelled label>
                    <SavedInput label=name placeholder=placeholder inputmode=mode class=INPUT
                        value=field(c, key) save=editor.save_field(id, key) />
                </Labelled>
            }
        };
    let lines = move |key: &'static str, label: &'static str, placeholder: &'static str| {
        view! {
            <Labelled label=tp(label)>
                <SavedInput multiline=true label=tp(label) placeholder=tp(placeholder) class=TEXTAREA
                    value=field(c, key) save=editor.save_field(id, key) />
            </Labelled>
        }
    };
    let save_domain = move |domain| {
        let body = ProductCompetitorPatch {
            domain: Some(domain),
            ..Default::default()
        };
        editor.patch(id, body);
    };
    let photo: PhotoChange =
        Callback::new(move |(value, done)| editor.set_field(id, "image", value, done));
    let alt = move || {
        let name = c.with(|c| c.name.clone());
        if name.is_empty() {
            tp("form.photo.alt")
        } else {
            name
        }
    };
    let found_by = move || {
        let found = data.with(|d| {
            c.with(|c| {
                d.phrases
                    .iter()
                    .filter(|p| c.found.contains(&p.key))
                    .count()
            })
        });
        let total = data.with(|d| d.phrases.len()).to_string();
        tp_args(
            "form.foundBy",
            &[("found", &found.to_string()), ("total", &total)],
        )
    };
    let others = move || {
        data.with(|d| {
            let keys = d.phrases.iter().map(|p| p.key.clone());
            phrase.with(|current| keys.filter(|key| *key != current.key).collect::<Vec<_>>())
        })
    };
    let other = move |key: String| {
        let of = key.clone();
        let text = item(move || {
            data.with(|d| {
                d.phrases
                    .iter()
                    .find(|p| p.key == of)
                    .map(|p| p.phrase.clone())
            })
        });
        let of = key.clone();
        let checked = Memo::new(move |_| c.with(|c| c.found.contains(&of)));
        let save = move |found| editor.set_found(id, key.clone(), found);
        view! {
            <li>
                <label class="flex items-center gap-2 text-xs">
                    <SavedCheckbox checked save=Callback::new(save) />
                    <span>{move || text.get()}</span>
                </label>
            </li>
        }
    };
    view! {
        <div class="flex flex-col gap-3 border-t border-line pt-3">
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.serp")}</h4>
                <small class=MUTED>{tp("form.previewNote")}</small>
                <div class="grid gap-2 sm:grid-cols-2">
                    {lines("title", "form.title", "form.titlePlaceholder")}
                    <Labelled label=tp("form.domain")>
                        <SavedInput label=tp("form.domain") placeholder="example.ru" inputmode="url" class=INPUT
                            value=Memo::new(move |_| c.with(|c| c.domain.clone())) save=Callback::new(save_domain) />
                    </Labelled>
                    {lines("description", "form.description", "form.descriptionPlaceholder")}
                    {lines("details", "form.details", "form.details")}
                    <div class="grid grid-cols-3 gap-2">
                        {line("rating", tp("form.rating"), tp("form.rating"), "0", "decimal")}
                        {line("reviews", tp("form.reviews"), tp("form.reviews"), "0", "numeric")}
                        {line("price", price_label(), tp("form.price"), "—", "decimal")}
                    </div>
                    <div class="flex flex-col gap-1 text-xs text-ink-muted">
                        {tp("form.photo.section")}
                        <ProductPhoto editor value=field(c, "image") alt=Signal::derive(alt) size="h-20 w-20"
                            removable=true change=Some(photo) />
                    </div>
                </div>
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.type")}</h4>
                <KindChoice editor competitor=c name="product-type-editor" />
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.landing")}</h4>
                <SavedInput label=tp("form.landingUrl") placeholder=tp("form.landingUrl") inputmode="url" class=INPUT
                    value=field(c, "landingUrl") save=editor.save_field(id, "landingUrl") />
                <div class="grid gap-2 sm:grid-cols-2">
                    <Labelled label=tp("form.name")>
                        <SavedInput label=tp("form.name") placeholder=tp("form.namePlaceholder") class=INPUT
                            value=Memo::new(move |_| c.with(|c| c.name.clone())) save=editor.save_name(id) />
                    </Labelled>
                    {lines("product", "form.about", "form.aboutPlaceholder")}
                    <Ctas editor competitor=c />
                </div>
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.similarity")}</h4>
                <SimilarityChoice editor competitor=c name="product-similarity-editor" />
            </section>
            <div class="flex flex-col gap-1">
                <strong class="text-xs">{found_by}</strong>
                <ul class="flex flex-col gap-1">
                    <For each=others key=|key| key.clone() let:key>{other(key)}</For>
                </ul>
            </div>
        </div>
    }
}

/// The texts of the buttons, saved together when one loses the focus.
#[component]
fn Ctas(editor: Editor, competitor: Memo<ProductCompetitor>) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let saved = Memo::new(move |_| competitor.with(|c| c.ctas.clone()));
    let list = RwSignal::new(saved.with_untracked(|saved| pv::cta_rows(saved, &[])));
    Effect::watch(
        move || saved.get(),
        move |saved, _, _| list.update(|list| *list = pv::cta_rows(saved, list)),
        false,
    );
    let save = move |rows: &[pv::CtaRow]| {
        let ctas: Vec<_> = rows
            .iter()
            .map(|row| js_trim(&row.value).to_owned())
            .filter(|value| !value.is_empty())
            .collect();
        if saved.try_get_untracked().is_some_and(|saved| saved != ctas) {
            let body = ProductCompetitorPatch {
                ctas: Some(ctas),
                ..Default::default()
            };
            editor.patch(id, body);
        }
    };
    let row = move |id: u32| {
        let index = Memo::new(move |previous: Option<&usize>| {
            list.with(|rows| rows.iter().position(|row| row.id == id))
                .or(previous.copied())
                .unwrap_or_default()
        });
        let value = item(move || {
            list.with(|rows| {
                rows.iter()
                    .find(|row| row.id == id)
                    .map(|row| row.value.clone())
            })
        });
        let typed = move |event| {
            let value = event_target_value(&event);
            list.update(|rows| {
                if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                    row.value = value;
                }
            });
        };
        let blur = move |event| {
            on_leave(&event, move |_| list.with_untracked(|rows| save(rows)));
        };
        let remove = move |_| {
            let mut next = list.get_untracked();
            let mut empty = next.clone();
            next.retain(|row| row.id != id);
            save(&next);
            if next.is_empty() {
                pv::append_cta(&mut empty);
                next.extend(empty.pop());
            }
            list.set(next);
        };
        view! {
            <div class="flex gap-1">
                <input class=INPUT placeholder=tp("form.ctaPlaceholder")
                    aria-label=move || format!("CTA {}", index.get() + 1)
                    prop:value=move || value.get() on:input=typed on:blur=blur />
                <button type="button" class="px-2"
                    aria-label=move || tp_args("form.removeCta", &[("n", &(index.get() + 1).to_string())])
                    on:click=remove>
                    "×"
                </button>
            </div>
        }
    };
    view! {
        <div class="flex flex-col gap-1 text-xs text-ink-muted">
            {tp("form.cta")}
            <For each=move || list.with(|rows| rows.iter().map(|row| row.id).collect::<Vec<_>>()) key=|id| *id let:id>
                {row(id)}
            </For>
            <button type="button" class=START_LINK on:click=move |_| list.update(pv::append_cta)>
                {tp("form.addCta")}
            </button>
        </div>
    }
}
