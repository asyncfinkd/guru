//! «Доставка / гарантии · Компания». Port of `site-audit-delivery.tsx`.

use guru_contracts::{AuditCard, BlockStatus, DeliveryAssessment, DeliveryAudit, Message, Target};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::generic::{
    COVER_HELP, LegalPage, LegalRules, NOTE, TEXT_HELP, joined, pill, section_keys, section_status,
    tlg,
};
use super::parts::{
    AuditPill, CardDetails, Decisions, Group, PageAddress, SectionFrame, SettingSections,
};
use super::semantics::PageSemantics;
use super::state::{Audit, ts, ts_args, use_audit};
use super::text::PageTexts;
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::gates::jump;
use crate::i18n::{Options, exists, t, translate_value};

const CARD: AuditCard = AuditCard::Delivery;
const FOLDED: &str = "rounded-lg border border-line";
const FOLDED_TITLE: &str = "cursor-pointer px-3 py-2 text-xs text-ink-muted";

fn td(key: &str) -> String {
    ts(&format!("delivery.{key}"))
}

fn pick<T: PartialEq + Send + Sync + 'static>(
    audit: Audit,
    read: impl Fn(&DeliveryAudit) -> T + Send + Sync + 'static,
) -> Memo<T> {
    audit.pick(move |data| read(&data.delivery))
}

/// The objects of a list in the dictionary, or none.
fn listed(key: &str) -> Vec<serde_json::Value> {
    let key = format!("analytics.siteAudit.delivery.{key}");
    if !exists(&key) {
        return Vec::new();
    }
    match translate_value(&key, Options::default()) {
        serde_json::Value::Array(items) => items,
        _ => Vec::new(),
    }
}

fn text_of(item: &serde_json::Value, key: &str) -> String {
    item[key].as_str().unwrap_or_default().to_owned()
}

fn link(href: String, text: String) -> impl IntoView {
    view! {
        <a class="underline" href=href target="_blank" rel="noopener noreferrer">{text}" ↗"</a>
    }
}

fn message(message: &Message) -> String {
    let plain = |kind: &str| td(&format!("messages.{kind}"));
    match message {
        Message::Url { page } => {
            let page = t(&format!(
                "startingPoint.platform.legalPages.{}",
                page.as_str()
            ));
            ts_args("delivery.messages.url", &[("page", &page)])
        }
        Message::Fill { field } => {
            let field = if field.starts_with("seo_") {
                td(field)
            } else {
                td(&format!("fields.{field}.label"))
            };
            ts_args("delivery.messages.fill", &[("field", &field)])
        }
        Message::NotRequired => plain("not_required"),
        Message::Clarify => plain("clarify"),
        Message::Excluded => plain("excluded"),
        Message::Implemented => plain("implemented"),
        Message::Ready => plain("ready"),
    }
}

#[component]
pub fn DeliveryCard() -> impl IntoView {
    let audit = use_audit();
    let state = audit.pick(|data| {
        let of = data.cards.iter().find(|state| state.card == CARD);
        of.map(|state| (state.status, state.decision))
    });
    let status = Memo::new(move |_| state.get().map_or(BlockStatus::NotStarted, |of| of.0));
    let decision = Memo::new(move |_| state.get().and_then(|of| of.1));
    let review = pick(audit, |delivery| delivery.legal.needs_review);
    let locked = pick(audit, |delivery| delivery.legal.exclusion_locked);
    let pill = ViewFn::from(move || {
        if review.get() {
            pill(tlg("needsReview"))
        } else {
            view! { <AuditPill status /> }.into_any()
        }
    });
    view! {
        <div id="site-audit-delivery">
            <CardDetails card=CARD anchor="site-audit-delivery" pill>
                <Assessment assessment=pick(audit, |delivery| delivery.assessment.clone()) />
                <LegalRules legal=pick(audit, |delivery| delivery.legal.clone()) plain=true button_class="self-start underline" />
                <div class="grid gap-3 sm:grid-cols-2">
                    <PageAddress url=pick(audit, |delivery| delivery.url.clone()) />
                </div>
                <Sections audit />
                <Bases />
                <div id="site-audit-delivery-implemented">
                    <Decisions card=CARD title=ts("cards.delivery") decision locked />
                </div>
            </CardDetails>
        </div>
    }
}

/// «Как считается статус».
#[component]
fn Assessment(assessment: Memo<DeliveryAssessment>) -> impl IntoView {
    let progress = move || {
        assessment.with(|of| {
            let (done, total) = (of.done.to_string(), of.total.to_string());
            ts_args("delivery.progress", &[("done", &done), ("total", &total)])
        })
    };
    let target = move || {
        let key = match assessment.with(|of| of.target)? {
            Target::Url => "openUrl",
            Target::Terms => "openTerms",
        };
        Some(view! {
            <button type="button" class="self-start underline" on:click=move |_| jump("marketing-system")>{td(key)}</button>
        })
    };
    let confirm = move || {
        assessment.with(|of| of.confirm).then(|| {
            view! {
                // The browser's own jump inside the page, not a navigation of the router.
                <a class="self-start underline" href="#site-audit-delivery-implemented" on:click=|event| event.stop_propagation()>
                    {td("confirm")}
                </a>
            }
        })
    };
    view! {
        <aside class=NOTE>
            <strong>{td("how")}</strong>
            <p>{progress}" "{move || assessment.with(|of| message(&of.message))}</p>
            {target}
            {confirm}
        </aside>
    }
}

#[component]
fn Sections(audit: Audit) -> impl IntoView {
    const SETTINGS: &[&str] = &["page_heading", "seo"];
    let texts = PageTexts {
        base: "",
        fields: pick(audit, |delivery| delivery.fields.clone()),
        set_field: Callback::new(move |(key, value): (String, String)| {
            audit.saver().set_field(CARD, key, value);
        }),
    };
    let sections = pick(audit, |delivery| delivery.sections.clone());
    let keys = section_keys(sections, SETTINGS);
    let shown = move |first: bool| {
        let keys = keys.get().into_iter().enumerate();
        keys.filter(|(i, _)| (*i == 0) == first)
            .map(|(_, (key, fields))| {
                let status = section_status(sections, &key);
                view! { <Section audit texts key fields status /> }
            })
            .collect_view()
    };
    view! {
        <Group title=ts("home.first")>{move || shown(true)}</Group>
        <Group title=ts("home.below")>
            {move || shown(false)}
            <PageSemantics page="delivery" name=ts("cards.delivery") />
            <SettingSections texts heading=section_status(sections, "page_heading") seo=section_status(sections, "seo") seo_tilda=false />
        </Group>
    }
}

#[component]
fn Section(
    audit: Audit,
    texts: PageTexts,
    key: String,
    fields: Vec<String>,
    status: Signal<BlockStatus>,
) -> impl IntoView {
    let hero = key == "hero";
    let refs = listed(&format!("refs.{key}"));
    let labelled = fields.iter().map(|name| {
        let label = td(&format!("fields.{name}.label"));
        (name.clone(), label)
    });
    let labelled = labelled.collect();
    let copy = move |_| {
        let text = joined(texts, &fields);
        leptos::task::spawn_local(async move {
            write_clipboard(&text).await;
        });
    };
    let is_contacts = key == "contacts";
    let heading = (!hero).then(|| td(&format!("headings.{key}")));
    let task = td(&format!("tasks.{key}"));
    let help = tlg(if hero { "cover" } else { "text" });
    let help = help.strip_suffix(" ↗").unwrap_or(&help).to_owned();
    view! {
        <SectionFrame title=td(&format!("sections.{key}")) tilda=String::new() status block=format!("delivery:{key}")>
            <button type="button" class="self-end rounded border border-line px-2 py-0.5 text-xs" on:click=copy>
                {tlg("copyAll")}
            </button>
            <LegalPage title=heading fields=labelled texts>
                {is_contacts.then(|| view! { <SellerContacts audit /> })}
                {(!refs.is_empty()).then(|| view! {
                    <aside class="flex flex-wrap gap-x-2 text-xs text-ink-muted">
                        {td("basesLabel")}" "
                        {refs.iter().map(|of| link(text_of(of, "url"), text_of(of, "name"))).collect_view()}
                    </aside>
                })}
            </LegalPage>
            <Disclosure preference="site-audit-delivery:DeliveryCard" class_name=FOLDED>
                <summary class=FOLDED_TITLE>{tlg("purpose")}</summary>
                <div class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                    <p>{task}</p>
                    <p>{link(if hero { COVER_HELP } else { TEXT_HELP }.to_owned(), help)}</p>
                    <p>{td(if hero { "standardHero" } else { "standard" })}</p>
                </div>
            </Disclosure>
        </SectionFrame>
    }
}

/// Seller contacts and documents from their own cards and «Платформа».
#[component]
fn SellerContacts(audit: Audit) -> impl IntoView {
    let contacts = pick(audit, |delivery| delivery.contacts.clone());
    let url = pick(audit, |delivery| delivery.contacts_url.clone());
    let documents = pick(audit, |delivery| delivery.documents.clone());
    view! {
        <div class="flex flex-col gap-1 text-sm">
            {move || contacts.get().into_iter().map(|contact| view! { <p>{contact}</p> }).collect_view()}
            {move || url.get().filter(|url| !url.is_empty()).map(|url| view! { <p>{link(url, td("sellerContacts"))}</p> })}
            {move || documents.get().into_iter().map(|document| {
                let name = td(&format!("documents.{}", document.page.as_str()));
                view! { <p>{link(document.url, name)}</p> }
            }).collect_view()}
        </div>
    }
}

/// «Правовые основания и ограничения».
#[component]
fn Bases() -> impl IntoView {
    let items = listed("bases.items");
    let items = items.iter().map(|item| {
        view! { <p>{text_of(item, "text")}" "{link(text_of(item, "url"), text_of(item, "link"))}</p> }
    });
    let items = items.collect_view();
    view! {
        <Disclosure preference="site-audit-delivery:DeliveryCard:2" class_name=FOLDED>
            <summary class=FOLDED_TITLE>{td("bases.title")}</summary>
            <div class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                <p>{td("bases.intro")}</p>
                {items}
                <p>{td("bases.model")}</p>
            </div>
        </Disclosure>
    }
}
