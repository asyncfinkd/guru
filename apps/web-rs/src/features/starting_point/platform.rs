//! «Платформа · Компания» of the marketing system. The page tables with addresses and intents,
//! and the legal questions.

use guru_contracts::{CustomPage, LegalLabel, LegalPage, LegalRow, PageGroup, PageType, Uuid};
use guru_ui::{Button, ButtonVariant, Disclosure, disclosure_preference, use_controlled_select};
use leptos::{attr::custom::custom_attribute, html, prelude::*};
use leptos_router::components::A;

use super::company::ta;
use super::intent::IntentCell;
use super::marketing::{CELL, Form, INPUT};
use super::marketing_model::{
    CatalogRow, UrlOf, answer, categorized, commercial_pages, question, seo_url_from_name,
    set_answer, uncategorized, url_slug,
};
use crate::forms::serial_save::js_trim;
use crate::i18n::t;
use crate::queries::use_api_queries;

const SELECT: &str = "rounded-md border border-line bg-surface px-2 py-1 text-sm";
const HEADING: &str = "px-2 pt-3 pb-1 text-xs font-semibold text-ink-muted";

fn tp(key: &str) -> String {
    t(&format!("startingPoint.platform.{key}"))
}

fn tpa(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("startingPoint.platform.{key}"), args)
}

fn random_id() -> Option<Uuid> {
    web_sys::window()?.crypto().ok()?.random_uuid().parse().ok()
}

#[component]
pub(super) fn PlatformSection(form: Form) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let (cache, project) = (queries.cache, form.project);
    let catalog = queries
        .catalog
        .observe(move || cache.project_key(Some(project)));
    let profile = queries
        .profile
        .observe(move || cache.project_key(Some(project)));
    let website = Memo::new(move |_| {
        profile
            .data()
            .and_then(|profile| profile.website)
            .unwrap_or_default()
    });
    let pages = Pages { form, website };
    view! {
        <section class="flex flex-col gap-4">
            <div>
                <strong class="text-sm">{tp("title")}</strong>
                <p class="mt-1 text-xs text-ink-muted">{tp("hint")}</p>
            </div>

            <Sub title=tp("fundamental")>
                <PageTable columns=&["page", "url", "intent", "source"]>
                    <tr>
                        <td class=format!("{CELL} font-medium")>{tp("home")}</td>
                        <td class=CELL>
                            <A href=format!("/projects/{project}/passport")
                                attr:class="inline-flex h-8 items-center rounded-md border border-line px-2 text-sm hover:bg-canvas">
                                {move || website.with(|site| if site.is_empty() { tp("setWebsite") } else { site.clone() })}
                            </A>
                        </td>
                        {pages.intent("fixed:home", tp("home"))}
                        {pages.audit()}
                    </tr>
                    {pages.fixed_row("contacts", "contacts", true)}
                </PageTable>
            </Sub>

            <CommercialPages pages
                categories=Memo::new(move |_| catalog.data().map(|catalog| catalog.categories).unwrap_or_default())
                products=Memo::new(move |_| catalog.data().map(|catalog| catalog.products).unwrap_or_default()) />

            <Sub title=tp("legal")><LegalSection pages /></Sub>

            <Sub title=tp("conversion")>
                <PageTable columns=&["page", "url", "intent", "source"]>
                    {pages.fixed_row("about", "about", true)}
                    {pages.fixed_row("blog", "blog", true)}
                    <For each=move || form.doc.with(|doc| {
                        doc.platform.pages.iter().filter(|page| page.group == PageGroup::Conversion).map(|page| page.id).collect::<Vec<_>>()
                    }) key=|id| *id let:id>
                        <tr data-platform-page=move || pages.name(id).with(|name| js_trim(name).to_owned())>
                            <td class=CELL>
                                <div class="flex items-center gap-1">{pages.name_input(id)}{pages.remove(id)}</div>
                            </td>
                            <td class=CELL><UrlField pages of=UrlOf::Page(id) name=pages.name(id) /></td>
                            {pages.intent(&format!("custom:{id}"), pages.name(id))}
                            <td class=format!("{CELL} text-xs text-ink-muted")>{tp("manual")}</td>
                        </tr>
                    </For>
                </PageTable>
                {pages.add(PageGroup::Conversion)}
            </Sub>

            <Sub title=tp("service")>
                <PageTable columns=&["page", "url", "intent", "source"]>
                    {pages.fixed_row("not_found", "notFound", false)}
                    {pages.fixed_row("thank_you", "thankYou", false)}
                </PageTable>
            </Sub>
        </section>
    }
    .into_any()
}

/// The cells shared by the page tables.
#[derive(Clone, Copy)]
struct Pages {
    form: Form,
    website: Memo<String>,
}

impl Pages {
    /// «Интент» of a page; a choice is saved at once, `None` returns to
    /// detection.
    fn intent(self, key: &str, name: impl Into<Signal<String>>) -> AnyView {
        let form = self.form;
        let name = name.into();
        let own = key.to_owned();
        let intent = Memo::new(move |_| form.intents.with(|intents| intents.get(&own).cloned()));
        let key = key.to_owned();
        let on_choose = Callback::new(move |choice| {
            form.save(|doc| {
                match choice {
                    Some(choice) => doc.platform.intents.insert(key.clone(), choice),
                    None => doc.platform.intents.remove(&key),
                };
            });
        });
        view! { <td class=CELL><IntentCell name intent on_choose /></td> }.into_any()
    }

    /// «Источник»: the page's audit card (Gate 1 «Аналитика»).
    fn audit(self) -> impl IntoView + use<> {
        view! {
            <td class=CELL>
                <A href=format!("/projects/{}/gates/analytics", self.form.project)
                    attr:class="inline-flex h-7 items-center rounded-md border border-line px-2 text-xs whitespace-nowrap hover:bg-canvas">
                    {tp("auditCard")}
                </A>
            </td>
        }
    }

    fn fixed_row(self, key: &'static str, title: &str, audited: bool) -> impl IntoView + use<> {
        let name = tp(title);
        view! {
            <tr>
                <td class=format!("{CELL} font-medium")>{name.clone()}</td>
                <td class=CELL><UrlField pages=self of=UrlOf::Fixed(key.to_owned()) name=name.clone() /></td>
                {self.intent(&format!("fixed:{key}"), name)}
                {if audited { self.audit().into_any() } else { view! { <td class=CELL /> }.into_any() }}
            </tr>
        }
    }

    fn page(self, id: Uuid) -> Memo<Option<CustomPage>> {
        let doc = self.form.doc;
        Memo::new(move |_| doc.with(|doc| doc.platform.page(id).cloned()))
    }

    fn name(self, id: Uuid) -> Signal<String> {
        let doc = self.form.doc;
        Signal::derive(move || {
            doc.with(|doc| {
                doc.platform
                    .page(id)
                    .map(|page| page.name.clone())
                    .unwrap_or_default()
            })
        })
    }

    fn name_input(self, id: Uuid) -> impl IntoView + use<> {
        let (form, name) = (self.form, self.name(id));
        view! {
            <input aria-label=tp("pageName") placeholder=tp("pageName") class=INPUT
                prop:value=move || name.get()
                on:input=move |event| {
                    let name = event_target_value(&event);
                    form.edit(|doc| doc.platform.edit_page(id, |page| page.name = name));
                }
                on:blur=move |_| form.commit() />
        }
    }

    fn remove(self, id: Uuid) -> impl IntoView + use<> {
        let form = self.form;
        view! {
            <Button variant=ButtonVariant::Ghost class_name="!h-7 !px-2" attr:aria-label=tp("remove")
                on:click=move |_| form.save(|doc| doc.platform.pages.retain(|page| page.id != id))>"×"</Button>
        }
    }

    fn add(self, group: PageGroup) -> impl IntoView + use<> {
        let form = self.form;
        let add = move |_| {
            let Some(id) = random_id() else { return };
            form.save(|doc| {
                doc.platform.pages.push(CustomPage {
                    category_id: None,
                    group,
                    id,
                    name: String::new(),
                    page_type: PageType::Landing,
                    url: String::new(),
                });
            });
        };
        view! {
            <div>
                <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=add>{tp("addPage")}</Button>
            </div>
        }
    }
}

#[component]
fn UrlField(
    pages: Pages,
    of: UrlOf,
    #[prop(into)] name: Signal<String>,
    /// Shown while the page has no address of its own (legal rows).
    #[prop(optional, into)]
    fallback: Signal<String>,
) -> impl IntoView {
    let form = pages.form;
    let of = StoredValue::new(of);
    let value = Memo::new(move |_| {
        form.doc
            .with(|doc| of.with_value(|of| doc.platform.url(of).map(str::to_owned)))
            .unwrap_or_else(|| fallback.get())
    });
    let offered = Memo::new(move |_| {
        value.with(|value| js_trim(value).is_empty())
            && !name.with(|name| url_slug(name)).is_empty()
    });
    let from_name = move |_| {
        let current = value.get_untracked();
        form.save(|doc| {
            let site = pages.website.get_untracked();
            let mut occupied = doc.platform.occupied(&site);
            occupied.retain(|url| *url != current);
            let url = seo_url_from_name(&name.get_untracked(), &site, &occupied);
            of.with_value(|of| doc.platform.set_url(of, url));
        });
    };
    view! {
        <div class="flex items-center gap-1">
            {move || offered.get().then(|| view! {
                <Button variant=ButtonVariant::Ghost class_name="!h-7 !px-2 text-xs whitespace-nowrap"
                    attr:aria-label=move || tpa("fromNameLabel", &[("name", &name.get())]) on:click=from_name>
                    {tp("fromName")}
                </Button>
            })}
            <input data-platform-url="true" aria-label=move || tpa("urlLabel", &[("name", &name.get())])
                inputmode="url" autocapitalize="none" {..custom_attribute("autocorrect", "off")} spellcheck="false"
                placeholder=tp("urlPlaceholder") class=INPUT
                prop:value=move || value.get()
                on:input=move |event| {
                    let url = event_target_value(&event);
                    form.edit(|doc| of.with_value(|of| doc.platform.set_url(of, url)));
                }
                on:blur=move |_| form.commit() />
        </div>
    }
}

#[component]
fn CommercialPages(
    pages: Pages,
    categories: Memo<Vec<guru_contracts::Category>>,
    products: Memo<Vec<guru_contracts::Product>>,
) -> impl IntoView {
    let form = pages.form;
    let hub = Signal::derive(move || form.doc.with(|doc| doc.platform.hub_name.clone()));
    let catalog = Memo::new(move |_| {
        let ids: Vec<_> = categories.with(|list| list.iter().map(|c| c.id).collect());
        products.with(|products| categorized(&ids, products))
    });
    let loose = Memo::new(move |_| products.with(|products| uncategorized(products)));
    let has_loose = Memo::new(move |_| loose.with(|rows| !rows.is_empty()));
    let custom = move |catalog| {
        form.doc
            .with(|doc| commercial_pages(&doc.platform.pages, catalog))
    };
    let row = move |row: CatalogRow| view! { <CatalogPage pages row categories products /> };
    view! {
        <Sub title=tp("commercial")>
            <PageTable columns=&["page", "type", "what", "url", "intent", "source", "×"]>
                <tr>
                    <td class=CELL>
                        <input aria-label=tp("pageName") class=INPUT prop:value=move || hub.get()
                            on:input=move |event| form.edit(|doc| doc.platform.hub_name = event_target_value(&event))
                            on:blur=move |_| form.commit() />
                    </td>
                    <td class=format!("{CELL} text-xs text-ink-muted")>{tp("types.hub")}</td>
                    <td class=CELL />
                    <td class=CELL><UrlField pages of=UrlOf::Fixed("catalog".to_owned()) name=hub /></td>
                    {pages.intent("fixed:catalog", hub)}
                    {pages.audit()}
                    <td class=CELL />
                </tr>
                <For each=move || catalog.get() key=|row| row.clone() children=row />
                {move || has_loose.get().then(|| view! { <tr><td colspan="7" class=HEADING>{tp("uncategorized")}</td></tr> })}
                <For each=move || loose.get() key=|row| row.clone() children=row />
                <For each=move || custom(true) key=|id| *id let:id><CommercialPage pages id categories /></For>
                <tr><td colspan="7" class=HEADING>{tp("additional")}</td></tr>
                <For each=move || custom(false) key=|id| *id let:id><CommercialPage pages id categories /></For>
            </PageTable>
            {pages.add(PageGroup::Commercial)}
        </Sub>
    }
}

/// A category or product of the passport's catalog.
#[component]
fn CatalogPage(
    pages: Pages,
    row: CatalogRow,
    categories: Memo<Vec<guru_contracts::Category>>,
    products: Memo<Vec<guru_contracts::Product>>,
) -> impl IntoView {
    let (key, of, product) = match row {
        CatalogRow::Category(id) => (format!("category:{id}"), UrlOf::Category(id), None),
        CatalogRow::Product(_, id) => (format!("product:{id}"), UrlOf::Product(id), Some(id)),
    };
    let name = Memo::new(move |_| {
        let name = match row {
            CatalogRow::Category(id) => {
                categories.with(|list| list.iter().find(|c| c.id == id).map(|c| c.name.clone()))
            }
            CatalogRow::Product(_, id) => {
                products.with(|list| list.iter().find(|p| p.id == id).map(|p| p.name.clone()))
            }
        };
        name.unwrap_or_default()
    });
    let continuum = move || {
        products
            .with(|list| {
                list.iter()
                    .find(|p| Some(p.id) == product)
                    .and_then(|p| p.continuum)
            })
            .map(|c| t(&format!("startingPoint.continuum.{}", c.as_str())))
    };
    let (indent, kind) = if product.is_some() {
        ("pl-6", "types.product")
    } else {
        ("font-medium", "types.category")
    };
    view! {
        <tr id=product.map(|id| super::gate::source_anchor("marketing-system", &id.to_string()))>
            <td class=format!("{CELL} {indent}")>
                <A href=format!("/projects/{}/passport", pages.form.project)
                    attr:class="text-sm underline-offset-2 hover:underline">
                    {move || name.get()}{" ↗"}
                </A>
            </td>
            <td class=format!("{CELL} text-xs text-ink-muted")>{tp(kind)}</td>
            {if product.is_some() {
                view! { <td class=format!("{CELL} text-xs text-ink-muted")>{continuum}</td> }.into_any()
            } else {
                view! { <td class=CELL /> }.into_any()
            }}
            <td class=CELL><UrlField pages of name /></td>
            {pages.intent(&key, name)}
            {pages.audit()}
            <td class=CELL />
        </tr>
    }
}

const PAGE_TYPES: [PageType; 4] = [
    PageType::Category,
    PageType::Product,
    PageType::Landing,
    PageType::Other,
];

/// A commercial page added by hand.
#[component]
fn CommercialPage(
    pages: Pages,
    id: Uuid,
    categories: Memo<Vec<guru_contracts::Category>>,
) -> impl IntoView {
    let form = pages.form;
    let page = pages.page(id);
    let page_type = Memo::new(move |_| {
        page.with(|page| page.as_ref().map(|p| p.page_type).unwrap_or_default())
    });
    let category = Memo::new(move |_| page.with(|page| page.as_ref().and_then(|p| p.category_id)));
    let is_product = Memo::new(move |_| page_type.get() == PageType::Product);
    let types = NodeRef::<html::Select>::new();
    use_controlled_select(types, TextProp::from(move || page_type.get().as_str()));
    let category_select = move || {
        let select = NodeRef::<html::Select>::new();
        use_controlled_select(
            select,
            TextProp::from(move || category.get().map(|id| id.to_string()).unwrap_or_default()),
        );
        view! {
            <select node_ref=select aria-label=tp("productCategory") class=SELECT
                on:change=move |event| {
                    let category = event_target_value(&event).parse().ok();
                    form.save(|doc| doc.platform.edit_page(id, |page| page.category_id = category));
                }>
                <option value="">{tp("uncategorized")}</option>
                <For each=move || categories.with(|list| list.iter().map(|c| (c.id, c.name.clone())).collect::<Vec<_>>())
                    key=|category| category.clone() let((id, name))>
                    <option value=id.to_string()>{tpa("categoryOption", &[("name", &name)])}</option>
                </For>
            </select>
        }
    };
    view! {
        <tr data-platform-page=move || pages.name(id).with(|name| js_trim(name).to_owned())>
            <td class=CELL>
                <div class="flex flex-col gap-1">
                    {pages.name_input(id)}
                    {move || is_product.get().then(category_select)}
                </div>
            </td>
            <td class=CELL>
                <select node_ref=types aria-label=tp("type") class=SELECT
                    on:change=move |event| {
                        let value = event_target_value(&event);
                        if let Some(next) = PAGE_TYPES.into_iter().find(|kind| kind.as_str() == value) {
                            form.save(|doc| doc.platform.edit_page(id, |page| page.page_type = next));
                        }
                    }>
                    {PAGE_TYPES.map(|kind| view! {
                        <option value=kind.as_str()>{tp(&format!("types.{}", kind.as_str()))}</option>
                    }).collect_view()}
                </select>
            </td>
            <td class=CELL />
            <td class=CELL><UrlField pages of=UrlOf::Page(id) name=pages.name(id) /></td>
            {pages.intent(&format!("custom:{id}"), pages.name(id))}
            {pages.audit()}
            <td class=CELL>{pages.remove(id)}</td>
        </tr>
    }
}

#[component]
fn LegalSection(pages: Pages) -> impl IntoView {
    let form = pages.form;
    let model = form.model;
    let help = StoredValue::new(disclosure_preference::<Option<String>>(Some(
        "platform-legal-help",
    )));
    let shown_help = Memo::new(move |_| help.with_value(|help| help.get()).flatten());
    let questions = Memo::new(move |_| {
        model.with(|model| {
            model
                .questions
                .iter()
                .map(|q| q.question)
                .collect::<Vec<_>>()
        })
    });
    let groups = move || {
        let mut groups = Vec::new();
        for (group, _) in questions.get().into_iter().map(question) {
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
        groups
    };
    let in_group = move |group: &'static str| {
        let mut questions = questions.get();
        questions.retain(|q| question(*q).0 == group);
        questions
    };
    let rows =
        move || model.with(|model| model.rows.iter().map(|row| row.page).collect::<Vec<_>>());
    view! {
        <div class="flex flex-col gap-2">
            <Disclosure preference="platform:LegalSection" class_name="rounded-lg border border-line px-3 py-2">
                <summary class="flex cursor-pointer flex-wrap gap-x-4 text-sm">
                    <span aria-live="polite">
                        {move || model.with(|model| tpa("legalSummary", &[
                            ("required", &model.required.to_string()),
                            ("unknown", &model.unknown.to_string()),
                            ("done", &model.urls_done.to_string()),
                            ("total", &model.urls_total.to_string()),
                        ]))}
                    </span>
                    <span class="text-ink-muted">
                        {move || model.with(|model| tpa("legalAnswers", &[
                            ("answered", &model.answered.to_string()),
                            ("count", &model.question_count.to_string()),
                        ]))}
                    </span>
                </summary>
                <p class="mt-2 text-xs text-ink-muted">{tp("legalIntro")}</p>
                <For each=groups key=|group| *group let:group>
                    <fieldset class="mt-3 flex flex-col gap-3">
                        <legend class="text-xs font-semibold text-ink-muted">{tp(&format!("groups.{group}"))}</legend>
                        <For each=move || in_group(group) key=|q| *q let:q>
                            <LegalAnswer form q />
                        </For>
                    </fieldset>
                </For>
            </Disclosure>
            <PageTable columns=&["legalPageColumn", "legalUrlColumn", "intent", "source"]>
                <For each=rows key=|page| *page let:page>
                    <LegalPageRow pages page shown_help on_help=Callback::new(move |next| help.with_value(|help| help.set(next))) />
                </For>
            </PageTable>
            <small class="text-xs text-ink-muted">{tp("legalNote")}</small>
        </div>
    }
}

#[component]
fn LegalAnswer(form: Form, q: guru_contracts::Question) -> impl IntoView {
    let key = q.as_str();
    let hint = format!("legal-hint-{key}");
    let text = move |part: &str| tp(&format!("questions.{key}.{part}"));
    let select = NodeRef::<html::Select>::new();
    let current = Memo::new(move |_| form.doc.with(|doc| answer(&doc.platform.legal, q)));
    use_controlled_select(select, TextProp::from(move || current.get()));
    view! {
        <label class="flex flex-col gap-1 text-sm">
            <span>{text("label")}</span>
            <small id=hint.clone() class="text-xs text-ink-muted">{text("hint")}</small>
            <select node_ref=select aria-describedby=hint class=format!("{SELECT} max-w-xl")
                on:change=move |event| {
                    let option = event_target_value(&event);
                    form.save(|doc| set_answer(&mut doc.platform.legal, q, &option));
                }>
                <option value="">{tp("clarify")}</option>
                {question(q).1.iter().map(|option| view! {
                    <option value=*option>{text(&format!("options.{option}"))}</option>
                }).collect_view()}
            </select>
        </label>
    }
}

#[component]
fn LegalPageRow(
    pages: Pages,
    page: LegalPage,
    shown_help: Memo<Option<String>>,
    on_help: Callback<Option<String>>,
) -> impl IntoView {
    let model = pages.form.model;
    let key = page.as_str();
    let row = Memo::new(move |previous: Option<&Option<LegalRow>>| {
        model
            .with(|model| model.rows.iter().find(|row| row.page == page).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let name = tp(&format!("legalPages.{key}"));
    let help_id = format!("legal-help-{key}");
    let expanded = Memo::new(move |_| shown_help.with(|help| help.as_deref() == Some(key)));
    let label = move || {
        row.with(|row| {
            let label = row.as_ref().map(|row| match row.label {
                LegalLabel::Unknown if page == LegalPage::UserAgreement => "unknown_rules",
                label => label.as_str(),
            });
            label.map(|label| tp(&format!("labels.{label}")))
        })
    };
    let banner = Memo::new(move |_| row.with(|row| row.as_ref().is_some_and(|row| row.banner)));
    // `None`: the terms live in the offer.
    let url_key = Memo::new(move |_| {
        row.with(|row| {
            row.as_ref()
                .filter(|row| !row.in_offer)
                .map(|row| row.url_key.clone())
        })
    });
    let fallback = Signal::derive(move || {
        row.with(|row| row.as_ref().map(|r| r.url.clone()).unwrap_or_default())
    });
    let url_name = name.clone();
    let intent_name = name.clone();
    view! {
        <tr class=move || row.with(|row| if row.as_ref().is_some_and(|row| row.needed) { "" } else { "opacity-50" })>
            <td class=CELL>
                <div class="font-medium">{name.clone()}</div>
                <div class="text-xs text-ink-muted">
                    <span>{label}</span>{" ·"}{" "}
                    <button type="button" aria-label=tpa("whenRequiredLabel", &[("name", &name)])
                        aria-expanded=move || expanded.get().to_string() aria-controls=help_id.clone()
                        on:click=move |_| on_help.run((!expanded.get_untracked()).then(|| key.to_owned()))
                        class="underline-offset-2 hover:underline">
                        {tp("whenRequired")}
                    </button>
                </div>
                <p id=help_id hidden=move || !expanded.get() class="mt-1 max-w-xl text-xs">
                    {tp(&format!("help.{key}"))}{" "}
                    <a href=tp(&format!("helpUrls.{key}")) target="_blank" rel="noopener noreferrer" class="underline">
                        {tp("sourceLink")}
                    </a>
                </p>
            </td>
            <td class=CELL>
                {move || {
                    let note = |key| view! { <span class="text-xs text-ink-muted">{tp(key)}</span> }.into_any();
                    if banner.get() {
                        return note("bannerValue");
                    }
                    match url_key.get() {
                        None => note("inOffer"),
                        Some(key) => view! { <UrlField pages of=UrlOf::Fixed(key) name=url_name.clone() fallback /> }.into_any(),
                    }
                }}
            </td>
            {move || if banner.get() {
                view! { <td class=format!("{CELL} text-xs")>{tp("banner")}</td> }.into_any()
            } else {
                pages.intent(&format!("fixed:{key}"), intent_name.clone())
            }}
            {pages.audit()}
        </tr>
    }
}

#[component]
fn Sub(title: String, children: Children) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            <span class="text-xs font-semibold tracking-wide text-ink-muted uppercase">{title}</span>
            {children()}
        </div>
    }
}

/// `columns` are string keys, or «×» itself.
#[component]
fn PageTable(columns: &'static [&'static str], children: Children) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class="w-full border-collapse text-left text-sm">
                <thead class="text-xs text-ink-muted">
                    <tr>
                        {columns.iter().map(|column| view! {
                            <th class=CELL>{if *column == "×" { "×".to_owned() } else { tp(column) }}</th>
                        }).collect_view()}
                    </tr>
                </thead>
                <tbody>{children()}</tbody>
            </table>
        </div>
    }
}
