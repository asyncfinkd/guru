//! «Футер: навигация, доверие и юридическая база · Компания». Port of
//! `site-audit-footer.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, Decision, FooterAudit, FooterItem, FooterReason, Group, LegalPage,
    SectionPage,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::elements::SavedSelect;
use super::generic::{FOLDED, pill};
use super::parts::AuditCardFrame;
use super::state::{ts, ts_args, use_audit};
use super::text::{PageTexts, Text};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::gates::jump;
use crate::features::starting_point::company::StatusPill;
use crate::i18n::{Options, exists, t, translate, translate_value};

const CARD: AuditCard = AuditCard::Footer;
const BUTTON: &str = "rounded border border-line px-2 py-0.5 text-xs";
const BASE: &str = "analytics.siteAudit.footer";

fn tf(key: &str) -> String {
    ts(&format!("footer.{key}"))
}

/// Opens another audit card and scrolls to it, or to a control in it.
fn open_card(card: &str, control: Option<String>) {
    let root = document().get_element_by_id(&format!("site-audit-{card}"));
    let details = root
        .as_ref()
        .and_then(|root| root.query_selector("details").ok()?);
    if let Some(details) = details.and_then(|d| d.dyn_into::<web_sys::HtmlDetailsElement>().ok()) {
        details.set_open(true);
    }
    let target = match control {
        Some(id) => document().get_element_by_id(&id),
        None => root,
    };
    let Some(target) = target else {
        return;
    };
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Center);
    target.scroll_into_view_with_scroll_into_view_options(&options);
    if let Some(input) = target.dyn_ref::<web_sys::HtmlInputElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = input.focus_with_options(&options);
    }
}

fn check_id(key: &str) -> String {
    let key = String::from(js_sys::encode_uri_component(key));
    format!("footer-check-{key}")
}

fn legal_page(page: LegalPage) -> String {
    t(&format!(
        "startingPoint.platform.legalPages.{}",
        page.as_str()
    ))
}

fn item_name(item: &FooterItem) -> String {
    match (&item.name, item.page) {
        (Some(name), _) => name.clone(),
        (None, Some(page)) => legal_page(page),
        (None, None) => tf(&format!("items.{}", item.key)),
    }
}

/// Where a reason is fixed.
enum Fix {
    Gate0,
    Card(&'static str),
    Check(String),
}

impl Fix {
    fn run(&self) {
        match self {
            Self::Gate0 => jump("marketing-system"),
            Self::Card(card) => open_card(card, None),
            Self::Check(key) => open_card("footer", Some(check_id(key))),
        }
    }
}

/// The dictionary's name, or the key itself.
fn named(group: &str, key: &str) -> String {
    let path = format!("{BASE}.{group}.{key}");
    if exists(&path) {
        t(&path)
    } else {
        key.to_owned()
    }
}

/// Why something is not ready, and the button to the place where it is fixed.
fn reason(reason: &FooterReason, footer: &FooterAudit) -> AnyView {
    const CONTACTS: Fix = Fix::Card("contacts");
    let why = |key: &str| tf(&format!("reasons.{key}"));
    let about =
        |key: &str, name: &str| ts_args(&format!("footer.reasons.{key}"), &[("name", name)]);
    let how = |key: &str| tf(&format!("actions.{key}"));
    let (text, action, fix) = match reason {
        FooterReason::Question { question } => {
            let name = t(&format!(
                "startingPoint.platform.questions.{}.label",
                question.as_str()
            ));
            (about("question", &name), how("answer"), Fix::Gate0)
        }
        FooterReason::Url { page } => (about("url", &legal_page(*page)), how("url"), Fix::Gate0),
        FooterReason::Confirm { card } => (
            about("confirm", &ts(&format!("cards.{}", card.as_str()))),
            how("confirm"),
            Fix::Card(card.as_str()),
        ),
        FooterReason::Phone => (why("phone"), how("phone"), CONTACTS),
        FooterReason::Email => (why("email"), how("email"), CONTACTS),
        FooterReason::Address => (why("address"), how("address"), CONTACTS),
        FooterReason::Seller { missing } => {
            let missing = missing
                .iter()
                .map(|part| tf(&format!("sellerParts.{part}")));
            let missing = missing.collect::<Vec<_>>().join(", ");
            let text = ts_args("footer.reasons.seller", &[("missing", &missing)]);
            (text, how("seller"), CONTACTS)
        }
        FooterReason::Unmarked { key } => {
            let item = footer.items.iter().find(|item| item.key == *key);
            let name = item.map_or_else(|| key.clone(), item_name);
            (
                about("unmarked", &name),
                how("unmarked"),
                Fix::Check(key.clone()),
            )
        }
        FooterReason::PageNeeded => return why("pageNeeded").into_any(),
        FooterReason::PageUrl => (why("pageUrl"), how("url"), Fix::Gate0),
        FooterReason::Section {
            missing,
            page,
            section,
        } => {
            let section = named("sections", section);
            let text = if missing.is_empty() {
                ts_args("footer.reasons.sectionOpen", &[("section", &section)])
            } else {
                let fields = missing.iter().map(|field| named("fields", field));
                let fields = fields.collect::<Vec<_>>().join(", ");
                ts_args(
                    "footer.reasons.section",
                    &[("section", &section), ("fields", &fields)],
                )
            };
            let action = match missing.first().map(String::as_str) {
                Some("trust_has_reviews") => how("reviews"),
                Some("trust_reference") => how("review"),
                _ => ts_args("footer.actions.fill", &[("section", &section)]),
            };
            let card = match page {
                SectionPage::Hub => "catalog-hub",
                SectionPage::Category => "categories",
            };
            (text, action, Fix::Card(card))
        }
        FooterReason::NoCategories => (
            why("noCategories"),
            how("addCategory"),
            Fix::Card("catalog-hub"),
        ),
        FooterReason::ShowcaseUrl { name } => {
            (about("showcaseUrl", name), how("categoryUrl"), Fix::Gate0)
        }
        FooterReason::ShowcaseText { name } => (
            about("showcaseText", name),
            how("showcaseText"),
            Fix::Card("catalog-hub"),
        ),
        FooterReason::NoProducts => (why("noProducts"), how("addProducts"), Fix::Gate0),
        FooterReason::ProductDescription { name } => (
            about("productDescription", name),
            how("productDescription"),
            Fix::Card("categories"),
        ),
        FooterReason::ProductUrl { invalid, name } => {
            let (text, action) = if *invalid {
                ("productUrlInvalid", "productUrlFix")
            } else {
                ("productUrl", "productUrlSet")
            };
            (about(text, name), how(action), Fix::Gate0)
        }
        FooterReason::Delivery { .. } => (why("delivery"), how("delivery"), Fix::Card("delivery")),
        FooterReason::CookieSettings => (why("cookie"), how("cookie"), Fix::Card("cookie")),
    };
    view! {
        {text}" "
        <button type="button" class="underline" on:click=move |_| fix.run()>{action}</button>
    }
    .into_any()
}

#[derive(Clone, Copy)]
struct Footer {
    data: Memo<FooterAudit>,
    texts: PageTexts,
    /// What was copied last.
    copied: RwSignal<String>,
}

impl Footer {
    fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&FooterAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.data.with(&read))
    }

    fn copy_button(self, text: String, label: String) -> impl IntoView {
        let (name, title) = (label.clone(), label.clone());
        let copy = move |_| {
            let (text, label) = (text.clone(), label.clone());
            leptos::task::spawn_local(async move {
                let done = write_clipboard(&text).await;
                self.copied
                    .try_set(if done { label } else { String::new() });
            });
        };
        view! { <button type="button" class=BUTTON aria-label=name title=title on:click=copy>"⧉"</button> }
    }
}

#[component]
pub fn FooterCard() -> impl IntoView {
    let audit = use_audit();
    let data = audit.pick(|data| data.footer.clone());
    let footer = Footer {
        data,
        texts: PageTexts {
            base: "",
            fields: Memo::new(move |_| data.with(|footer| footer.fields.clone())),
            set_field: Callback::new(move |(key, value): (String, String)| {
                audit.saver().set_field(CARD, key, value);
            }),
        },
        copied: RwSignal::new(String::new()),
    };
    let excluded = audit.pick(|data| {
        let mut cards = data.cards.iter();
        cards.any(|state| state.card == CARD && state.decision == Some(Decision::Excluded))
    });
    let checks = move || {
        if excluded.get() {
            return None;
        }
        data.with(|footer| {
            let checks = footer.checks.iter();
            let checks = checks
                .map(|check| view! { <li>{reason(check, footer)}</li> })
                .collect::<Vec<_>>();
            (!checks.is_empty()).then(|| view! {
                <aside class="flex flex-col gap-1 rounded-[10px] border border-line bg-surface p-3 text-xs" aria-label=tf("checks")>
                    <strong>{tf("checks")}</strong>
                    <ul class="list-disc pl-5">{checks}</ul>
                </aside>
            })
        })
    };
    view! {
        <div id="site-audit-footer">
            <AuditCardFrame card=CARD>
                {checks}
                <Reference />
                <Proposal footer />
            </AuditCardFrame>
        </div>
    }
}

/// «1. Эталонный футер».
#[component]
fn Reference() -> impl IntoView {
    let columns = translate_value(&format!("{BASE}.referenceColumns"), Options::default());
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_owned();
    let columns = columns.as_array().into_iter().flatten().map(|column| {
        let items = column[1].as_array().into_iter().flatten();
        let items = items.map(|item| view! { <span class="text-ink-muted">{text(item)}</span> });
        view! {
            <div class="flex flex-col gap-1">
                <strong class="text-[13px]">{text(&column[0])}</strong>
                {items.collect_view()}
            </div>
        }
    });
    let columns = columns.collect_view();
    view! {
        <section class="flex flex-col gap-2 rounded-[14px] border border-line bg-surface p-4">
            <h4 class="font-bold">{tf("reference")}</h4>
            <div class="grid gap-3 rounded-[10px] border border-line bg-surface p-3 text-xs sm:grid-cols-4">{columns}</div>
            <p class="text-xs text-ink-muted">{tf("referenceNote")}</p>
        </section>
    }
}

/// «2. Предложение для этого проекта».
#[component]
fn Proposal(footer: Footer) -> impl IntoView {
    const GROUPS: [Group; 5] = [
        Group::Navigation,
        Group::Buyers,
        Group::Legal,
        Group::Contacts,
        Group::Seller,
    ];
    let Footer { texts, copied, .. } = footer;
    let needs_contacts = footer.pick(|footer| footer.items.iter().any(|item| item.missing_data));
    let group = move |group: Group| {
        // Every item with the ones inside it.
        let keys = footer.pick(move |footer| {
            let own = footer.items.iter();
            let own = own.filter(|item| item.group == group && item.parent.is_none());
            own.flat_map(|item| {
                let nested = footer.items.iter();
                let nested = nested.filter(|of| of.parent.as_ref() == Some(&item.key));
                std::iter::once((item.key.clone(), false))
                    .chain(nested.map(|of| (of.key.clone(), true)))
            })
            .collect::<Vec<_>>()
        });
        let any = Memo::new(move |_| keys.with(|keys| !keys.is_empty()));
        move || {
            any.get().then(|| view! {
                <div class="flex flex-col gap-2">
                    <h5 class="text-sm font-bold">{tf(&format!("groups.{}", group.as_str()))}</h5>
                    <ul class="flex flex-col gap-2">
                        <For each=move || keys.get() key=Clone::clone
                            children=move |(key, nested)| view! { <Item footer key nested /> } />
                    </ul>
                </div>
            })
        }
    };
    view! {
        <section class="flex flex-col gap-3 rounded-[14px] border border-line bg-surface p-4">
            <h4 class="font-bold">{tf("proposal")}</h4>
            <p class="text-xs text-ink-muted">{tf("proposalIntro")}</p>
            {move || Some(copied.get()).filter(|copied| !copied.is_empty())
                .map(|copied| view! { <span class="sr-only" role="status">{copied}</span> })}
            {GROUPS.map(group)}
            {move || needs_contacts.get().then(open_contacts)}
            <Text label=tf("contactSocial") placeholder=tf("contactSocialPlaceholder") value=texts.value("contact_social")
                multiline=true rows=3 on_save=move |value: String| texts.set("contact_social", value) />
            <Sources footer needs_contacts />
        </section>
    }
}

fn open_contacts() -> impl IntoView {
    view! {
        <button type="button" class=format!("{BUTTON} self-start") on:click=|_| open_card("contacts", None)>
            {tf("openContacts")}
        </button>
    }
}

/// «Реквизиты и готовность документов».
#[component]
fn Sources(footer: Footer, needs_contacts: Memo<bool>) -> impl IntoView {
    let texts = footer.texts;
    let source = move |label: &str, read: fn(&FooterAudit) -> &String| {
        let value = footer.pick(move |footer| read(footer).clone());
        let shown = move || {
            Some(value.get())
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| tf("notFilled"))
        };
        view! {
            <div class="flex flex-col text-xs"><strong>{tf(label)}</strong><span>{shown}</span></div>
        }
    };
    let cards = footer.pick(|footer| footer.legal_cards.clone());
    let cards = move || {
        let cards = cards.get().into_iter().map(|of| {
            let card = of.card.as_str();
            view! {
                <button type="button" class=BUTTON on:click=move |_| open_card(card, None)>{legal_page(of.page)}</button>
            }
        });
        cards.collect_view()
    };
    let manual = footer.pick(|footer| footer.manual_statuses.clone());
    let manual = move || {
        let pages = manual.get().into_iter().map(|page| {
            let key = if page == LegalPage::Offer {
                "offer_status"
            } else {
                "return_status"
            };
            let options = vec![
                ("", t("startingPoint.status.not_started")),
                ("ready", t("startingPoint.status.ready")),
            ];
            view! {
                <label class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tf(&format!("manual.{}", page.as_str()))}</span>
                    <SavedSelect class="rounded-lg border border-line bg-surface px-2 py-1.5".to_owned()
                        value=texts.value(key) options on_change=move |value: String| texts.set(key, value) />
                </label>
            }
        });
        pages.collect_view()
    };
    let question = footer.pick(|footer| footer.question_open);
    view! {
        <Disclosure preference="site-audit-footer:FooterProposal" class_name=FOLDED>
            <summary class="flex cursor-pointer items-center gap-2 px-3 py-2 text-sm">
                {tf("sources")}" "<StatusPill status=footer.pick(|footer| footer.legal_status) />
            </summary>
            <div class="flex flex-col gap-2 border-t border-line p-3">
                {source("sourceLegal", |footer| &footer.contacts_legal)}
                {source("sourceAddress", |footer| &footer.contacts_address)}
                {source("sourceEmail", |footer| &footer.contacts_email)}
                {move || (!needs_contacts.get()).then(open_contacts)}
                <div class="flex flex-wrap gap-2">{cards}</div>
                {manual}
                <button type="button" class=format!("{BUTTON} self-start") on:click=move |_| jump("marketing-system")>
                    {move || tf(if question.get() { "clarifyTerms" } else { "openTerms" })}
                </button>
            </div>
        </Disclosure>
    }
}

/// An item of the footer: whether the site has it, its page and what is missing.
#[component]
fn Item(footer: Footer, key: String, nested: bool) -> impl IntoView {
    let own = key.clone();
    let item = Memo::new(move |previous: Option<&FooterItem>| {
        footer
            .data
            .with(|footer| footer.items.iter().find(|item| item.key == own).cloned())
            .or_else(|| previous.cloned())
            .expect("a listed item exists when it is mounted")
    });
    let name = Memo::new(move |_| item.with(item_name));
    let status = Memo::new(move |_| item.with(|item| item.status));
    let saved = footer.texts.value(format!("check:{key}"));
    let checked = Memo::new(move |_| saved.with(|saved| saved == "yes"));
    let field = StoredValue::new(format!("check:{key}"));
    let change = move |event| {
        let next = event_target_checked(&event);
        // Controlled: the box changes with the answer.
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
        footer
            .texts
            .set(field.get_value(), if next { "yes" } else { "" });
    };
    let copy_name = move || {
        status.get()?;
        let name = name.get();
        let label = ts_args("footer.copyName", &[("name", &name)]);
        Some(footer.copy_button(name, label))
    };
    let missing = Memo::new(move |_| item.with(|item| item.missing_data));
    let mark = move || {
        let status = status.get()?;
        Some(if missing.get() {
            pill(tf("missingData"))
        } else if status == BlockStatus::InProgress {
            pill(tf("pageInProgress"))
        } else {
            view! { <StatusPill status=Signal::stored(status) /> }.into_any()
        })
    };
    let url = Memo::new(move |_| {
        item.with(|item| (item.status.is_some() && item.show_url).then(|| item.url.clone()))
    });
    let address = move || {
        let url = url.get()?;
        let label = ts_args("footer.copyUrl", &[("name", &name.get())]);
        let shown = if url.is_empty() {
            ts("noUrl")
        } else {
            url.clone()
        };
        Some(view! {
            <span class="text-xs text-ink-muted">{shown}</span>
            {(!url.is_empty()).then(|| footer.copy_button(url, label))}
        })
    };
    let label = if key == "contacts" {
        "copyText.contacts"
    } else {
        "copyText.seller"
    };
    let text = Memo::new(move |_| item.with(|item| item.copy_text.clone()));
    let text = move || {
        let text = text.get().filter(|text| !text.is_empty())?;
        Some(view! {
            <p class="flex items-center gap-2 text-xs">
                <span>{text.clone()}</span>
                {footer.copy_button(text, tf(label))}
            </p>
        })
    };
    let note = move || {
        let note = item.with(|item| item.note)?;
        let note = t(&format!("startingPoint.platform.labels.{}", note.as_str()));
        Some(view! { <p class="text-xs text-ink-muted">{note}</p> })
    };
    let reasons = Memo::new(move |_| item.with(|item| item.reasons.clone()));
    let reasons = move || {
        let reasons = reasons.get();
        let (first, rest) = reasons.split_first()?;
        let shown = |of: &FooterReason| footer.data.with_untracked(|footer| reason(of, footer));
        let others = (!rest.is_empty()).then(|| {
            let options = Options {
                count: Some(f64::from(u32::try_from(rest.len()).unwrap_or(u32::MAX))),
                ..Options::default()
            };
            let title = translate(&format!("{BASE}.otherReasons"), options);
            let rest = rest.iter().map(|of| view! { <li>{shown(of)}</li> });
            let rest = rest.collect::<Vec<_>>();
            view! {
                <Disclosure preference="site-audit-footer:FooterCard">
                    <summary class="cursor-pointer text-ink-muted">{title}</summary>
                    <ul class="list-disc pl-5">{rest}</ul>
                </Disclosure>
            }
        });
        Some(view! { <div class="text-xs"><p>{shown(first)}</p>{others}</div> })
    };
    let surface = if nested { "bg-canvas" } else { "bg-surface" };
    view! {
        <li class=format!("flex flex-col gap-1 rounded-[10px] border border-line px-3 py-2 {surface}")>
            <div class="flex flex-wrap items-center gap-2 text-sm">
                <input id=check_id(&key) type="checkbox" aria-label=move || format!("{} · {}", name.get(), tf("onSite"))
                    prop:checked=checked on:change=change />
                <span class="font-bold">{name}</span>
                {copy_name}
                {mark}
                {address}
                <small class="ml-auto text-xs text-ink-muted">
                    {move || tf(if checked.get() { "onSite" } else { "notOnSite" })}
                </small>
            </div>
            {text}
            {note}
            {reasons}
        </li>
    }
}
