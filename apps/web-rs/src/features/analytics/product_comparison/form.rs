//! «+ Конкурент»: the form of a competitor found by the current phrase.

use super::photo::PhotoChange;
use super::*;

/// The value in the field after typing: a price keeps digits and one separator.
fn typed(event: &web_sys::Event, price: bool) -> String {
    let value = event_target_value(event);
    if !price {
        return value;
    }
    let clean = pv::clean_price(&value);
    if clean != value {
        // An unchanged signal would leave the refused character in the field.
        event_target::<web_sys::HtmlInputElement>(event).set_value(&clean);
    }
    clean
}

type Draft = ProductCompetitorInput;
/// One text of the form.
type Text = fn(&mut Draft) -> &mut String;

#[component]
pub(super) fn CompetitorForm(
    editor: Editor,
    data: Data,
    phrase: Memo<ProductComparisonPhrase>,
) -> impl IntoView {
    let form = RwSignal::new(Draft {
        ctas: Vec::new(),
        description: String::new(),
        domain: String::new(),
        image: String::new(),
        key: String::new(),
        kind: None,
        landing_url: String::new(),
        name: String::new(),
        price: String::new(),
        product: String::new(),
        rating: String::new(),
        reviews: String::new(),
        similar: None,
        title: String::new(),
        without_landing: false,
    });
    let ctas = RwSignal::new(pv::cta_rows(&[], &[]));
    let error = RwSignal::new(String::new());
    let known = Memo::new(move |_| {
        let site = form.with(|form| looks_like_domain(&form.domain));
        if site.is_empty() {
            return None;
        }
        data.with(|d| {
            d.known
                .iter()
                .find(|known| known.site_domain == site)
                .cloned()
        })
    });
    let is_known = Memo::new(move |_| known.with(Option::is_some));
    let known_text = move || {
        known.get().map(|known| {
            let name = if known.name.is_empty() {
                &known.site_domain
            } else {
                &known.name
            };
            tp_args("form.known", &[("label", &known.label), ("name", name)])
        })
    };
    let submit = move |without_landing: bool| {
        let mut body = form.get_untracked();
        body.key = phrase.with_untracked(|p| p.key.clone());
        body.ctas = ctas.with_untracked(|rows| rows.iter().map(|row| row.value.clone()).collect());
        body.without_landing = without_landing;
        editor.add(body, error);
    };
    let input = move |text: Text, price: bool| {
        move |event: web_sys::Event| {
            let value = typed(&event, price);
            error.set(String::new());
            form.update(|form| *text(form) = value);
        }
    };
    let value =
        move |text: Text| Memo::new(move |_| form.with(|form| text(&mut form.clone()).clone()));
    let line = move |label: String, placeholder: String, text: Text, price: bool| {
        let value = value(text);
        view! {
            <Labelled label>
                <input class=INPUT placeholder=placeholder prop:value=move || value.get() on:input=input(text, price) />
            </Labelled>
        }
    };
    let lines = move |label: &'static str, placeholder: &'static str, text: Text| {
        let value = value(text);
        view! {
            <Labelled label=tp(label)>
                <textarea class=TEXTAREA rows="2" placeholder=tp(placeholder) prop:value=move || value.get()
                    on:input=input(text, false) />
            </Labelled>
        }
    };
    let photo: PhotoChange = Callback::new(move |(image, done): (String, Done)| {
        form.update(|form| form.image = image);
        done();
    });
    let set_kind = move |kind| form.update(|form| form.kind = Some(kind));
    let set_similar = move |similar: String| {
        let similar = (!similar.is_empty()).then(|| similar == "yes");
        form.update(|form| form.similar = similar);
    };
    let kind = move || form.with(|form| form.kind.clone().unwrap_or_default());
    let similar = move || {
        let similar = form.with(|form| form.similar);
        similar
            .map_or("", |similar| if similar { "yes" } else { "no" })
            .to_owned()
    };
    let landing = value(|form| &mut form.landing_url);
    let row = move |id: u32| {
        let index = Memo::new(move |previous: Option<&usize>| {
            ctas.with(|rows| rows.iter().position(|row| row.id == id))
                .or(previous.copied())
                .unwrap_or_default()
        });
        let value = item(move || {
            ctas.with(|rows| {
                rows.iter()
                    .find(|row| row.id == id)
                    .map(|row| row.value.clone())
            })
        });
        let typed = move |event| {
            let value = event_target_value(&event);
            ctas.update(|rows| {
                if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                    row.value = value;
                }
            });
        };
        view! {
            <div class="flex gap-1">
                <input class=INPUT placeholder=tp("form.ctaPlaceholder")
                    aria-label=move || format!("CTA {}", index.get() + 1)
                    prop:value=move || value.get() on:input=typed />
                {move || (index.get() > 0).then(|| view! {
                    <button type="button" class="px-2"
                        aria-label=move || tp_args("form.removeCta", &[("n", &(index.get() + 1).to_string())])
                        on:click=move |_| ctas.update(|rows| rows.retain(|row| row.id != id))>
                        "×"
                    </button>
                })}
            </div>
        }
    };
    let action = move || {
        tp(known.with(|known| match known {
            Some(known) if known.scope == "current" => "form.mark",
            Some(_) => "form.reuse",
            None => "form.add",
        }))
    };
    let has_error = Memo::new(move |_| !error.with(String::is_empty));
    view! {
        <form class="flex flex-col gap-3 rounded-lg border border-line bg-canvas/40 p-3"
            on:submit=move |event: SubmitEvent| {
                event.prevent_default();
                submit(false);
            }>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.serp")}</h4>
                <small class=MUTED>{tp("form.previewNote")}</small>
                <div class="grid gap-2 sm:grid-cols-2">
                    {lines("form.title", "form.titlePlaceholder", |form| &mut form.title)}
                    <div class="flex flex-col gap-1">
                        {line(tp("form.domain"), "example.ru".to_owned(), |form| &mut form.domain, false)}
                        {move || is_known.get().then(|| view! {
                            <small class=MUTED aria-live="polite">{known_text}</small>
                        })}
                    </div>
                    {lines("form.description", "form.descriptionPlaceholder", |form| &mut form.description)}
                    <div class="grid grid-cols-3 gap-2">
                        {line(tp("form.rating"), "0".to_owned(), |form| &mut form.rating, false)}
                        {line(tp("form.reviews"), "0".to_owned(), |form| &mut form.reviews, false)}
                        {line(price_label(), "—".to_owned(), |form| &mut form.price, true)}
                    </div>
                    <div class="flex flex-col gap-1 text-xs text-ink-muted">
                        {tp("form.photo.section")}
                        <ProductPhoto editor value=value(|form| &mut form.image) alt=tp("form.photo.alt") size="h-20 w-20"
                            removable=true change=Some(photo) />
                    </div>
                </div>
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.type")}</h4>
                <Choice name="product-comparison-draft-type".to_owned() options=kind_options()
                    value=Signal::derive(kind) note=tp("form.chooseType") change=Callback::new(set_kind) />
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.landing")}</h4>
                <input class=INPUT type="url" inputmode="url" placeholder=tp("form.landingUrl")
                    aria-label=tp("form.landingUrl") prop:value=move || landing.get()
                    on:input=input(|form| &mut form.landing_url, false) />
                <div class="grid gap-2 sm:grid-cols-2">
                    {line(tp("form.name"), tp("form.namePlaceholder"), |form| &mut form.name, false)}
                    {line(price_label(), "—".to_owned(), |form| &mut form.price, true)}
                    {lines("form.about", "form.aboutPlaceholder", |form| &mut form.product)}
                    <div class="flex flex-col gap-1 text-xs text-ink-muted">
                        {tp("form.cta")}
                        <For each=move || ctas.with(|rows| rows.iter().map(|row| row.id).collect::<Vec<_>>())
                            key=|id| *id let:id>
                            {row(id)}
                        </For>
                        <button type="button" class=START_LINK on:click=move |_| ctas.update(pv::append_cta)>
                            {tp("form.addCta")}
                        </button>
                    </div>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                    <button type="button" class=SMALL_BUTTON on:click=move |_| submit(true)>
                        {tp("form.withoutLanding")}
                    </button>
                    <small class=MUTED>{tp("form.withoutLandingNote")}</small>
                </div>
            </section>
            <section class="flex flex-col gap-2">
                <h4 class=SECTION>{tp("form.similarity")}</h4>
                <Choice name="product-comparison-draft-similarity".to_owned() options=similarity_options()
                    value=Signal::derive(similar) note=tp("form.similarityNote") change=Callback::new(set_similar) />
            </section>
            {move || has_error.get().then(|| view! {
                <small role="alert" class="text-xs text-danger">{move || error.get()}</small>
            })}
            <div class="flex gap-2">
                <button type="submit" class="rounded-lg bg-ink px-3 py-1.5 text-xs text-surface">{action}</button>
                <button type="button" class=SMALL_BUTTON on:click=move |_| editor.form_open.set(false)>
                    {tp("guide.cancel")}
                </button>
            </div>
        </form>
    }
}
