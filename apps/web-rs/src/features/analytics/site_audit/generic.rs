//! A page card on the shared page model: «О нас», «Контакты», the legal cards,
//! «Thank you page» and «404». Port of `site-audit-generic.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, GenericPageAudit, GenericSectionState, LegalLabel, LegalNotice,
    LegalPage as LegalPageKind, PageNeeded,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use super::elements::{Choices, ElementField, ElementGrid, Flagged, SavedSelect, choices, flags};
use super::parts::{AuditPill, CardDetails, Decisions, PageTop, SectionFrame, SettingSections};
use super::semantics::PageSemantics;
use super::site::SiteFrame;
use super::state::{Audit, ts, use_audit};
use super::text::{PageTexts, SiteLook, SiteText};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::gates::jump;
use crate::forms::blur::on_leave;
use crate::forms::serial_save::js_trim;
use crate::i18n::{Options, exists, t, translate_value};

pub const COVER_HELP: &str = "https://help-ru.tilda.cc/cover";
pub const TEXT_HELP: &str = "https://tilda.cc/ru/answers/a/grid-on/";
pub const NOTE: &str = "flex flex-col gap-2 rounded-lg border border-line bg-canvas p-3 text-xs";
pub const FOLDED: &str = "rounded-lg border border-line";
pub const FOLDED_TITLE: &str = "cursor-pointer px-3 py-2 text-xs text-ink-muted";

pub fn tg(key: &str) -> String {
    ts(&format!("generic.{key}"))
}

pub fn tlg(key: &str) -> String {
    ts(&format!("generic.legal.{key}"))
}

fn platform(key: &str) -> String {
    t(&format!("startingPoint.platform.{key}"))
}

/// «Пользовательское соглашение» reads an unknown rule as «Не известно».
fn rule_label(page: LegalPageKind, label: LegalLabel) -> String {
    let label = if page == LegalPageKind::UserAgreement && label == LegalLabel::Unknown {
        "unknown_rules"
    } else {
        label.as_str()
    };
    platform(&format!("labels.{label}"))
}

pub fn pill(text: String) -> AnyView {
    view! {
        <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">{text}</span>
    }
    .into_any()
}

/// A page of another site.
pub fn link(href: String, text: String) -> impl IntoView {
    view! {
        <a class="underline" href=href target="_blank" rel="noopener noreferrer">{text}" ↗"</a>
    }
}

/// The legal rules of a card and the way to «Условия проекта».
#[component]
pub fn LegalRules(
    #[prop(into)] legal: Signal<LegalNotice>,
    /// «Доставка / гарантии» reads every rule as it is.
    #[prop(optional)]
    plain: bool,
    button_class: &'static str,
) -> impl IntoView {
    let label = move |page, label: LegalLabel| {
        if plain {
            platform(&format!("labels.{}", label.as_str()))
        } else {
            rule_label(page, label)
        }
    };
    move || {
        let legal = legal.get();
        if legal.rules.is_empty() {
            return None;
        }
        let question = if legal.question_open {
            "openQuestion"
        } else {
            "openTerms"
        };
        let rules = legal.rules.into_iter().map(|rule| {
            let page = rule.page.as_str();
            view! {
                <p>
                    <strong>{platform(&format!("legalPages.{page}"))}" ·"" "{label(rule.page, rule.label)}</strong>
                    " "
                    <span class="text-ink-muted">{platform(&format!("help.{page}"))}" "</span>
                    <a class="underline" href=platform(&format!("helpUrls.{page}")) target="_blank" rel="noopener noreferrer">
                        {tlg("source")}
                    </a>
                </p>
            }
        });
        Some(view! {
            <aside class=NOTE>
                {rules.collect_view()}
                <button type="button" class=button_class on:click=move |_| jump("marketing-system")>{tlg(question)}</button>
            </aside>
        })
    }
}

/// A status and «Не нужна» of a section by its key.
pub fn section_state(
    sections: Memo<Vec<GenericSectionState>>,
    key: String,
) -> Memo<(BlockStatus, bool)> {
    Memo::new(move |_| {
        sections.with(|sections| {
            let of = sections.iter().find(|section| section.key == key);
            of.map_or((BlockStatus::NotStarted, false), |of| (of.status, of.off))
        })
    })
}

pub fn section_status(sections: Memo<Vec<GenericSectionState>>, key: &str) -> Signal<BlockStatus> {
    let state = section_state(sections, key.to_owned());
    Signal::derive(move || state.get().0)
}

/// Keys and texts of the shown sections, which do not change with a save.
pub fn section_keys(
    sections: Memo<Vec<GenericSectionState>>,
    settings: &'static [&'static str],
) -> Memo<Vec<(String, Vec<String>)>> {
    Memo::new(move |_| {
        sections.with(|sections| {
            let shown = sections
                .iter()
                .filter(|section| !settings.contains(&section.key.as_str()));
            shown
                .map(|section| (section.key.clone(), section.fields.clone()))
                .collect()
        })
    })
}

#[derive(Clone, Copy)]
struct Page {
    card: AuditCard,
    texts: PageTexts,
    sections: Memo<Vec<GenericSectionState>>,
    legal: Memo<Option<LegalNotice>>,
}

#[component]
pub fn GenericPageCard(card: AuditCard, anchor: &'static str) -> impl IntoView {
    let audit = use_audit();
    let page = shown(audit, card);
    let state = audit.pick(move |data| {
        let of = data.cards.iter().find(|state| state.card == card);
        of.map(|state| (state.status, state.decision))
    });
    let status = Memo::new(move |_| {
        state
            .get()
            .map_or_else(|| page.with(|page| page.page_status), |(status, _)| status)
    });
    let decision = Memo::new(move |_| state.get().and_then(|(_, decision)| decision));
    let of = Page {
        card,
        texts: PageTexts {
            base: "",
            fields: Memo::new(move |_| page.with(|page| page.fields.clone())),
            set_field: Callback::new(move |(key, value): (String, String)| {
                audit.saver().set_field(card, key, value);
            }),
        },
        sections: Memo::new(move |_| page.with(|page| page.sections.clone())),
        legal: Memo::new(move |_| page.with(|page| page.legal.clone())),
    };
    let legal = of.legal;
    let is_legal = legal.with_untracked(Option::is_some);
    let mark = Memo::new(move |_| {
        legal.with(|legal| {
            let legal = legal.as_ref()?;
            match legal.status_label {
                Some(label) => Some(rule_label(LegalPageKind::UserAgreement, label)),
                None => legal.needs_review.then(|| tlg("needsReview")),
            }
        })
    });
    let in_offer =
        Memo::new(move |_| legal.with(|legal| legal.as_ref().is_some_and(|l| l.in_offer)));
    let locked =
        Memo::new(move |_| legal.with(|legal| legal.as_ref().is_some_and(|l| l.exclusion_locked)));
    let needed = Memo::new(move |_| page.with(|page| page.page_needed));
    let shows = Memo::new(move |_| needed.get() == PageNeeded::Needed);
    let url = Memo::new(move |_| page.with(|page| page.url.clone()));
    let pill = ViewFn::from(move || match mark.get() {
        Some(text) => pill(text),
        None => view! { <AuditPill status /> }.into_any(),
    });
    view! {
        <div id=anchor>
            <CardDetails card anchor pill>
                {is_legal.then(|| view! {
                    <LegalRules legal=Signal::derive(move || legal.get().expect("a legal card keeps its notice"))
                        button_class="self-start text-xs underline" />
                })}
                {move || if in_offer.get() {
                    view! {
                        <button type="button" class="self-start rounded border border-line px-2 py-1 text-xs" on:click=|_| open_offer()>
                            {tlg("openOffer")}
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <PageTop card value=needed url />
                        {move || shows.get().then(|| view! { <Content page=of /> })}
                        {(card == AuditCard::DataConsent).then(|| view! { <FormsCheck texts=of.texts /> })}
                        <Decisions card title=ts(&format!("cards.{}", card.as_str())) decision locked />
                    }.into_any()
                }}
            </CardDetails>
        </div>
    }
}

/// The page of a shown card; its list only changes with the server's cards.
fn shown(audit: Audit, card: AuditCard) -> Memo<GenericPageAudit> {
    Memo::new(move |previous: Option<&GenericPageAudit>| {
        audit
            .data
            .with(|data| data.pages.iter().find(|page| page.card == card).cloned())
            .or_else(|| previous.cloned())
            .expect("a listed page exists when it is mounted")
    })
}

fn open_offer() {
    let Some(offer) = document().get_element_by_id("site-audit-legal-offer") else {
        return;
    };
    if let Ok(Some(details)) = offer.query_selector("details")
        && let Some(details) = details.dyn_ref::<web_sys::HtmlDetailsElement>()
    {
        details.set_open(true);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    offer.scroll_into_view_with_scroll_into_view_options(&options);
}

#[component]
fn Content(page: Page) -> impl IntoView {
    const SETTINGS: &[&str] = &["page_heading", "seo", "final_cta"];
    let Page {
        card,
        texts,
        sections,
        legal,
    } = page;
    let is_legal = legal.with_untracked(Option::is_some);
    let name = ts(&format!("cards.{}", card.as_str()));
    let keys = section_keys(sections, SETTINGS);
    let list = move || {
        let keys = keys.get().into_iter().enumerate();
        keys.map(|(index, (key, fields))| {
            if is_legal {
                view! { <LegalSection page key fields hero=index == 0 /> }.into_any()
            } else {
                view! { <ElementSection page key fields /> }.into_any()
            }
        })
        .collect_view()
    };
    view! {
        <div class="flex flex-col gap-4">
            {list}
            <PageSemantics page=card.as_str() name />
            <SettingSections texts heading=section_status(sections, "page_heading") seo=section_status(sections, "seo")
                seo_tilda=!is_legal />
            <NextSteps page />
        </div>
    }
}

#[component]
fn ElementSection(page: Page, key: String, fields: Vec<String>) -> impl IntoView {
    let card = page.card.as_str();
    let status = section_status(page.sections, &key);
    let field = move |name: String| {
        let base = format!("{card}.fields.{name}");
        view! {
            <ElementField texts=page.texts name label=tg(&format!("{base}.label")) hint=tg(&format!("{base}.hint")) />
        }
    };
    view! {
        <SectionFrame title=tg(&format!("{card}.sections.{key}")) tilda=String::new() status block=format!("{card}:{key}")>
            <ElementGrid>{fields.into_iter().map(field).collect_view()}</ElementGrid>
        </SectionFrame>
    }
}

/// «Нужна ли секция»…: a setting under its caption.
#[component]
fn Choice(
    texts: PageTexts,
    key: String,
    label: String,
    options: Choices,
    fallback: &'static str,
) -> impl IntoView {
    let saved = texts.value(key.clone());
    let value = Signal::derive(move || {
        let saved = saved.get();
        if saved.is_empty() {
            fallback.to_owned()
        } else {
            saved
        }
    });
    let aria = label.clone();
    view! {
        <label class="flex flex-col gap-1">
            <span class="text-xs text-ink-muted">{label}</span>
            <SavedSelect label=aria class="self-start rounded-lg border border-line bg-surface px-2 py-1".to_owned() value options
                on_change=move |value: String| texts.set(key.clone(), value) />
        </label>
    }
}

#[component]
fn NextSteps(page: Page) -> impl IntoView {
    /// The sources in the order of the list.
    const RELATED: [&str; 7] = [
        "company_details",
        "privacy",
        "data_consent",
        "offer",
        "returns",
        "user_agreement",
        "delivery",
    ];
    let Page {
        texts,
        sections,
        legal,
        ..
    } = page;
    let has_cta = Memo::new(move |_| {
        sections.with(|sections| sections.iter().any(|section| section.key == "final_cta"))
    });
    let state = section_state(sections, "final_cta".to_owned());
    let off = Memo::new(move |_| state.get().1);
    let related = move || {
        let rules = legal.with(|legal| {
            let rules = legal.iter().flat_map(|legal| &legal.rules);
            rules.map(|rule| rule.page.as_str()).collect::<Vec<_>>()
        });
        let names = RELATED.iter().filter(|kind| !rules.contains(*kind));
        names
            .map(|kind| tlg(&format!("relatedNames.{kind}")))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    view! {
        {move || has_cta.get().then(|| view! {
            <SectionFrame title=tlg("cta") tilda=String::new() status=Signal::derive(move || state.get().0)>
                <Choice texts key="cta_mode".to_owned() label=tlg("ctaMode")
                    options=choices("generic.legal.ctaModes", &["needed", "not_needed"], "") fallback="needed" />
                <small class="text-xs text-ink-muted">{tlg("ctaModeHint")}</small>
                {move || (!off.get()).then(|| view! {
                    <Flagged texts name="final_cta" label=tlg("ctaText.label") hint=tlg("ctaText.hint") />
                })}
            </SectionFrame>
        })}
        {legal.with_untracked(Option::is_some).then(|| view! {
            <Disclosure preference="site-audit-generic:GenericPageNextSteps" class_name=FOLDED>
                <summary class=FOLDED_TITLE>{tlg("related")}</summary>
                <p class="border-t border-line p-3 text-xs">{related}</p>
            </Disclosure>
        })}
    }
}

/// «1. Первый экран» without its number.
fn unnumbered(title: &str) -> &str {
    let rest = title.trim_start_matches(|c: char| c.is_ascii_digit());
    if rest.len() == title.len() {
        return title;
    }
    rest.strip_prefix('.').map_or(title, str::trim_start)
}

#[component]
fn LegalSection(page: Page, key: String, fields: Vec<String>, hero: bool) -> impl IntoView {
    let card = page.card.as_str();
    let texts = page.texts;
    let state = section_state(page.sections, key.clone());
    let title = tg(&format!("{card}.sections.{key}"));
    let heading = (!hero).then(|| unnumbered(&title).to_owned());
    let labelled = fields.iter().map(|name| {
        let label = tg(&format!("{card}.fields.{name}.label"));
        (name.clone(), label)
    });
    let labelled = labelled.collect();
    view! {
        <SectionFrame title tilda=String::new() status=Signal::derive(move || state.get().0)
            label=Signal::derive(move || state.get().1.then(|| ts("notNeededSection"))) block=format!("{card}:{key}")>
            <CopyAll texts fields />
            <LegalPage title=heading fields=labelled texts />
            <Purpose texts card key hero />
        </SectionFrame>
    }
}

#[component]
fn Purpose(texts: PageTexts, card: &'static str, key: String, hero: bool) -> impl IntoView {
    let own = |part: &str| format!("analytics.siteAudit.generic.{card}.{part}.{key}");
    let task = if hero {
        tlg("heroTask")
    } else {
        t(&own("tasks"))
    };
    let standard = if exists(&own("standards")) {
        t(&own("standards"))
    } else {
        tlg(if hero { "heroStandard" } else { "textStandard" })
    };
    let checklist = if exists(&own("checklists")) {
        translate_value(&own("checklists"), Options::default())
    } else {
        serde_json::Value::Null
    };
    let items = checklist.as_array().into_iter().flatten();
    let items = items.filter_map(|item| Some(view! { <li>{item.as_str()?.to_owned()}</li> }));
    let items = items.collect::<Vec<_>>();
    let flagged = |part: &str, multiline: bool| {
        view! {
            <Flagged texts name=format!("{key}__{part}") label=tlg(&format!("{part}.label"))
                hint=tlg(&format!("{part}.hint")) multiline />
        }
    };
    let (result, proof) = (flagged("result", true), flagged("proof", false));
    view! {
        <Disclosure preference="site-audit-generic:GenericPagePurpose" class_name=FOLDED>
            <summary class=FOLDED_TITLE>{tlg("purpose")}</summary>
            <div class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                <p>{task}</p>
                <a class="self-start underline" href=if hero { COVER_HELP } else { TEXT_HELP } target="_blank" rel="noopener noreferrer">
                    {tlg(if hero { "cover" } else { "text" })}
                </a>
                <p>{standard}</p>
                {(!items.is_empty()).then(|| view! { <ul class="list-disc pl-5">{items}</ul> })}
                <Choice texts key=format!("{key}__mode") label=tlg("mode")
                    options=choices("generic.legal.modes", &["needed", "not_needed"], "") fallback="needed" />
                {result}
                {proof}
            </div>
        </Disclosure>
    }
}

/// The section's texts, one per paragraph.
pub fn joined(texts: PageTexts, keys: &[String]) -> String {
    let texts = texts.fields.with_untracked(|fields| {
        let texts = keys.iter().filter_map(|key| fields.get(key));
        texts
            .filter(|text| !js_trim(text).is_empty())
            .cloned()
            .collect::<Vec<_>>()
    });
    texts.join("\n\n")
}

/// «Копировать все»; its outcome stays.
#[component]
fn CopyAll(texts: PageTexts, fields: Vec<String>) -> impl IntoView {
    let outcome = RwSignal::new(None::<bool>);
    let request = StoredValue::new(0_u32);
    let copy = move |_| {
        let text = joined(texts, &fields);
        request.update_value(|request| *request += 1);
        let own = request.get_value();
        leptos::task::spawn_local(async move {
            let copied = write_clipboard(&text).await;
            if request.try_get_value() == Some(own) {
                outcome.set(Some(copied));
            }
        });
    };
    let shown = move || match outcome.get() {
        None => tlg("copyAll"),
        Some(true) => tlg("copied"),
        Some(false) => t("errors.clipboard"),
    };
    view! {
        <button type="button" class="self-end rounded border border-line px-2 py-0.5 text-xs" on:click=copy>{shown}</button>
    }
}

/// A section of a document page drawn as the page: the first screen is the H1
/// and the short description typed in place; a content section is its H2, then
/// each text under its H3. `children` go under the texts.
#[component]
pub fn LegalPage(
    /// The H2 of a content section; `None` on the first screen.
    title: Option<String>,
    /// Text keys with their labels.
    fields: Vec<(String, String)>,
    texts: PageTexts,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let text = move |key: String, label: String, look: SiteLook| {
        let class_name = if look == SiteLook::Area {
            "[&_textarea]:font-semibold"
        } else {
            ""
        };
        view! {
            <SiteText label=label.clone() value=texts.value(key.clone()) placeholder=label look class_name
                on_save=move |value: String| texts.set(key.clone(), value) />
        }
    };
    let body = match title {
        None => {
            let fields = fields.into_iter().enumerate();
            let look = |i| if i == 0 { SiteLook::H1 } else { SiteLook::Area };
            fields
                .map(|(i, (key, label))| text(key, label, look(i)))
                .collect_view()
                .into_any()
        }
        Some(title) => view! {
            <h2 class="text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em]">{title}</h2>
            {fields.into_iter().map(|(key, label)| view! {
                <div class="flex min-w-0 flex-col gap-2">
                    <h3 class="text-[clamp(18px,1.6vw,22px)] leading-snug font-bold tracking-[-0.015em]">{label.clone()}</h3>
                    {text(key, label, SiteLook::Area)}
                </div>
            }).collect_view()}
        }
        .into_any(),
    };
    view! { <SiteFrame>{body}{children.map(|children| children())}</SiteFrame> }
}

/// «Проверка согласия в формах» of «Согласие»: data only, no status.
#[component]
fn FormsCheck(texts: PageTexts) -> impl IntoView {
    const PLACES: [&str; 10] = [
        "home", "service", "landing", "product", "cart", "contacts", "footer", "popup", "auth",
        "other",
    ];
    const COLUMNS: [&str; 7] = ["place", "form", "pdn", "policy", "ad", "status", "evidence"];
    const ANSWERS: [&str; 4] = ["", "yes", "no", "not_required"];
    let tf = |key: &str| tg(&format!("forms.{key}"));
    let select = move |key: String, options: Choices, label: String| {
        view! {
            <SavedSelect label class="rounded border border-line bg-surface px-1 py-0.5".to_owned() value=texts.value(key.clone())
                options on_change=move |value: String| texts.set(key.clone(), value) />
        }
    };
    let evidence = move |key: String, label: String| {
        let value = texts.value(key.clone());
        let field = move |saved: String| {
            let (key, initial) = (key.clone(), saved.clone());
            let left = Callback::new(move |next: String| {
                if next != saved {
                    texts.set(key.clone(), next);
                }
            });
            view! {
                <input aria-label=label.clone() class="w-full rounded border border-line bg-surface px-1 py-0.5"
                    placeholder=tf("evidencePlaceholder") prop:value=initial
                    on:blur=move |event| on_leave(&event, move |text| left.run(text)) />
            }
        };
        view! { <For each=move || [value.get()] key=|value| value.clone() children=field /> }
    };
    let row = move |place: &'static str| {
        let names = translate_value(
            &format!("analytics.siteAudit.generic.forms.places.{place}"),
            Options::default(),
        );
        let name = |i: usize| names[i].as_str().unwrap_or_default().to_owned();
        let (title, form) = (name(0), name(1));
        let key = |column: &str| format!("forms_{place}_{column}");
        let label = |column: &str| format!("{title} · {}", tf(&format!("columns.{column}")));
        let answers = ["pdn", "policy", "ad"].map(|column| {
            let options = choices(&format!("generic.forms.{column}"), &ANSWERS, "");
            view! { <td class="px-1 py-1">{select(key(column), options, label(column))}</td> }
        });
        view! {
            <tr class="border-t border-line">
                <td class="px-1 py-1 font-medium whitespace-nowrap">{title.clone()}</td>
                <td class="px-1 py-1 text-ink-muted">{form}</td>
                {answers}
                <td class="px-1 py-1">{select(key("status"), flags(), label("status"))}</td>
                <td class="px-1 py-1">{evidence(key("evidence"), label("evidence"))}</td>
            </tr>
        }
    };
    view! {
        <Disclosure preference="site-audit-generic:FormsCheck" class_name=FOLDED>
            <summary class=FOLDED_TITLE>{tf("title")}</summary>
            <div class="flex flex-col gap-3 border-t border-line p-3 text-xs">
                <label class="flex items-center gap-2">
                    {tf("zone")}
                    {select("forms_zone".to_owned(), choices("generic.forms.zones", &["", "ru", "eu", "ru_eu"], ""), tf("zone"))}
                </label>
                <div class="overflow-x-auto">
                    <table class="w-full text-left">
                        <thead>
                            <tr>
                                {COLUMNS.map(|c| view! {
                                    <th class="px-1 py-1 font-medium text-ink-muted">{tf(&format!("columns.{c}"))}</th>
                                })}
                            </tr>
                        </thead>
                        <tbody>{PLACES.map(row)}</tbody>
                    </table>
                </div>
            </div>
        </Disclosure>
    }
}
