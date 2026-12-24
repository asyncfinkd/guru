//! «Cookie-баннер с согласием · Компания»: the banner plan, the plain layout and
//! its sources. Port of `site-audit-cookie.tsx`; the editor of the Tilda widget
//! is in `cookie_widget.rs`.

use guru_contracts::{
    AuditCard, BlockStatus, CookieAudit, CookieDocumentKind, CookieMessage, CookieMode, CookieZone,
    Decision,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos_router::components::A;

use super::cookie_widget::WidgetEditor;
use super::elements::{Choices, SavedSelect};
use super::generic::{FOLDED, NOTE, link};
use super::parts::{AuditPill, CardDetails};
use super::state::{ts, ts_args, use_audit};
use super::text::{PageTexts, Text};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::gates::jump;
use crate::forms::serial_save::js_trim;
use crate::i18n::{Options, t, translate_value};

const CARD: AuditCard = AuditCard::Cookie;
const PREFIX: &str = "legal_cookie_banner_";
const SECTIONS: [&str; 2] = ["legal_cookie_banner_hero", "legal_cookie_banner_actions"];
const PROJECTS: &str = "https://tilda.ru/projects/";
pub const COOKIE_HELP: &str = "https://help-ru.tilda.cc/cookies-consent";
pub const CHROME_HELP: &str = "https://help-ru.tilda.cc/header-footer";
pub const INPUT: &str = "rounded-lg border border-line bg-surface px-2 py-1.5";
pub const BUTTON: &str = "self-start rounded border border-line px-2 py-0.5 text-xs";
const TITLE: &str = "cursor-pointer px-3 py-2 text-sm";
const SMALL_TITLE: &str = "cursor-pointer px-3 py-2 text-xs";

pub fn tc(key: &str) -> String {
    ts(&format!("cookie.{key}"))
}

/// The buttons of the banner in a mode.
const fn actions(mode: CookieMode) -> &'static [&'static str] {
    match mode {
        CookieMode::None | CookieMode::NoticeOnly => &[],
        CookieMode::Accept => &["accept"],
        CookieMode::AcceptSettings => &["accept", "settings"],
        CookieMode::AcceptReject => &["accept", "reject"],
        CookieMode::AcceptRejectSettings => &["accept", "reject", "settings"],
    }
}

/// Opens the folds around a control and focuses it.
fn focus(id: &str) {
    const FIELDS: &str = "input, select, textarea";
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let mut fold = element.closest("details").ok().flatten();
    while let Some(details) = fold {
        if let Some(details) = details.dyn_ref::<web_sys::HtmlDetailsElement>() {
            details.set_open(true);
        }
        let around = details.parent_element();
        fold = around.and_then(|around| around.closest("details").ok().flatten());
    }
    let target = if element.matches(FIELDS).unwrap_or(false) {
        None
    } else {
        element.query_selector(FIELDS).ok().flatten()
    };
    let nearest = web_sys::ScrollIntoViewOptions::new();
    nearest.set_block(web_sys::ScrollLogicalPosition::Nearest);
    element.scroll_into_view_with_scroll_into_view_options(&nearest);
    let target = target.unwrap_or(element);
    if let Some(target) = target.dyn_ref::<web_sys::HtmlElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = target.focus_with_options(&options);
    }
}

/// The shown plan and how to change it.
#[derive(Clone, Copy)]
pub struct Cookie {
    pub data: Memo<CookieAudit>,
    pub texts: PageTexts,
    /// How the last copying went. It stays when the layout changes.
    pub copied: RwSignal<String>,
}

impl Cookie {
    pub fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&CookieAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.data.with(&read))
    }

    /// A text of the banner; `fallback` stands while it has never been saved.
    pub fn field(
        self,
        key: impl Into<String>,
        label: String,
        rows: Option<u32>,
        fallback: impl Fn(&CookieAudit) -> String + Send + Sync + 'static,
    ) -> AnyView {
        let key: String = key.into();
        let saved = format!("{PREFIX}{key}");
        let name = saved.clone();
        let value = self.pick(move |cookie| {
            let own = cookie.fields.get(&name).cloned();
            own.unwrap_or_else(|| fallback(cookie))
        });
        view! {
            <div id=format!("cookie-text-{key}")>
                <Text label value placeholder="" multiline=rows.is_some() rows=rows.unwrap_or(2)
                    on_save=move |value: String| self.texts.set(saved.clone(), value) />
            </div>
        }
        .into_any()
    }

    fn plain(self, key: &str) -> AnyView {
        let rows = (key == "intro").then_some(3);
        self.field(key, tc(&format!("fields.{key}")), rows, |_| String::new())
    }
}

pub fn document_name(kind: CookieDocumentKind) -> String {
    tc(&format!("documents.{}", kind.as_str()))
}

/// The documents for copying, one per line.
pub fn document_lines(cookie: &CookieAudit) -> impl Iterator<Item = String> + '_ {
    let documents = cookie.documents.iter();
    documents.map(|document| format!("{} — {}", document_name(document.kind), document.url))
}

/// Copies the text and says how it went.
pub fn copy(content: String, outcome: RwSignal<String>) {
    if content.is_empty() {
        outcome.set(tc("copyEmpty"));
        return;
    }
    leptos::task::spawn_local(async move {
        let key = if write_clipboard(&content).await {
            "copied"
        } else {
            "copyFailed"
        };
        outcome.try_set(tc(key));
    });
}

#[component]
pub fn CopyOutcome(copied: RwSignal<String>) -> impl IntoView {
    move || {
        Some(copied.get())
            .filter(|text| !text.is_empty())
            .map(|text| view! { <span class="text-xs text-ink-muted" role="status">{text}</span> })
    }
}

/// A select under its caption.
#[component]
pub fn CookieSelect(
    #[prop(optional, into)] id: Option<String>,
    label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Choices>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{label}</span>
            <SavedSelect attr:id=id class=INPUT.to_owned() value options on_change />
        </label>
    }
}

fn approve_button() -> AnyView {
    let audit = use_audit();
    let approve = move |_| {
        audit
            .saver()
            .save(async move |api, project| api.approve_site_audit_cookie(project).await);
    };
    view! { <button type="button" class=BUTTON on:click=approve>{tc("approve")}</button> }
        .into_any()
}

fn verification_link() -> AnyView {
    let project = use_audit().project;
    view! {
        <A href=format!("/projects/{project}/gates/traffic-readiness") attr:class="self-start text-xs underline">
            {tc("openVerification")}
        </A>
    }
    .into_any()
}

#[component]
pub fn CookieCard() -> impl IntoView {
    let audit = use_audit();
    let data = audit.pick(|data| data.cookie.clone());
    let cookie = Cookie {
        data,
        texts: PageTexts {
            base: "",
            fields: Memo::new(move |_| data.with(|cookie| cookie.fields.clone())),
            set_field: Callback::new(move |(key, value): (String, String)| {
                audit.saver().set_field(CARD, key, value);
            }),
        },
        copied: RwSignal::new(String::new()),
    };
    let state = audit.pick(|data| {
        let of = data.cards.iter().find(|state| state.card == CARD);
        of.map(|state| (state.status, state.decision))
    });
    let status = Memo::new(move |_| state.get().map_or(BlockStatus::NotStarted, |of| of.0));
    let decision = Memo::new(move |_| state.get().and_then(|of| of.1));
    let widget = cookie.pick(|cookie| cookie.config.is_some());
    let message = cookie.pick(|cookie| cookie.message.clone());
    let pill = ViewFn::from(move || view! { <AuditPill status /> });
    view! {
        <div id="site-audit-cookie">
            <CardDetails card=CARD anchor="site-audit-cookie" pill>
                <aside class=NOTE role="status">
                    <p>{move || message.with(|message| tc(&format!("messages.{}", message_kind(message))))}</p>
                    {move || message.with(|message| next_action(message, widget.get()))}
                </aside>
                {move || if widget.get() {
                    let approve = Memo::new(move |_| message.with(|message| {
                        matches!(message, CookieMessage::Approve | CookieMessage::Changed)
                    }));
                    let approved = cookie.pick(|cookie| cookie.approved);
                    view! {
                        <WidgetEditor cookie
                            plan=move || view! { <PlanFields cookie /> }
                            approve=move || approve.get().then(approve_button)
                            verify=move || approved.get().then(verification_link)
                            notes=move || view! { <Notes cookie /> } />
                    }.into_any()
                } else {
                    view! {
                        <PlainEditor cookie />
                        <Setup cookie />
                        <Sources cookie decision />
                    }.into_any()
                }}
            </CardDetails>
        </div>
    }
}

const fn message_kind(message: &CookieMessage) -> &'static str {
    match message {
        CookieMessage::NotRequired => "not_required",
        CookieMessage::Clarify { .. } => "clarify",
        CookieMessage::Zone => "zone",
        CookieMessage::ChooseReject => "choose_reject",
        CookieMessage::PrivacyUrl => "privacy_url",
        CookieMessage::FillText { .. } => "fill_text",
        CookieMessage::ThreeActions => "three_actions",
        CookieMessage::Categories => "categories",
        CookieMessage::FillWidget { .. } => "fill_widget",
        CookieMessage::FillCategory { .. } => "fill_category",
        CookieMessage::Approved => "approved",
        CookieMessage::Changed => "changed",
        CookieMessage::Approve => "approve",
    }
}

fn next_action(message: &CookieMessage, widget: bool) -> Option<AnyView> {
    let gate0 = |label: String| {
        view! {
            <button type="button" class=BUTTON on:click=move |_| jump("marketing-system")>{label}</button>
        }
        .into_any()
    };
    let focused = |id: String, label: &str| {
        view! { <button type="button" class=BUTTON on:click=move |_| focus(&id)>{tc(label)}</button> }
            .into_any()
    };
    Some(match message {
        CookieMessage::Clarify { question } => {
            let name = tc(&format!("answers.{}", question.as_str()));
            gate0(ts_args("cookie.openAnswer", &[("name", &name)]))
        }
        CookieMessage::PrivacyUrl => gate0(tc("openPrivacyUrl")),
        CookieMessage::Zone => focused("cookie-zone".to_owned(), "actions.zone"),
        CookieMessage::ChooseReject | CookieMessage::ThreeActions => {
            focused("cookie-mode".to_owned(), "actions.mode")
        }
        CookieMessage::Categories => {
            focused("cookie-category-analytics".to_owned(), "actions.categories")
        }
        CookieMessage::FillText { field }
        | CookieMessage::FillWidget { field }
        | CookieMessage::FillCategory { field } => {
            focused(format!("cookie-text-{field}"), "actions.text")
        }
        CookieMessage::Approve | CookieMessage::Changed if !widget => approve_button(),
        CookieMessage::Approved if !widget => verification_link(),
        _ => return None,
    })
}

/// «Правовая зона» and «Согласуемые действия посетителя».
#[component]
fn PlanFields(cookie: Cookie) -> impl IntoView {
    const MODES: [CookieMode; 5] = [
        CookieMode::NoticeOnly,
        CookieMode::Accept,
        CookieMode::AcceptSettings,
        CookieMode::AcceptReject,
        CookieMode::AcceptRejectSettings,
    ];
    let zones = [
        CookieZone::Ru,
        CookieZone::Eu,
        CookieZone::RuEu,
        CookieZone::Other,
    ];
    let zones = zones.map(|zone| (zone.as_str(), tc(&format!("zones.{}", zone.as_str()))));
    let zones: Choices = std::iter::once(("", tc("zoneAuto"))).chain(zones).collect();
    let saved = cookie.texts.value("cookie_mode");
    let modes = Memo::new(move |_| {
        let saved = saved.get();
        cookie.data.with(|cookie| {
            let label = |mode: CookieMode| tc(&format!("modes.{}", mode.as_str()));
            // Consent needs a way to refuse.
            let mut shown = MODES
                .into_iter()
                .filter(|mode| !cookie.requires_consent || actions(*mode).contains(&"reject"))
                .collect::<Vec<_>>();
            if cookie.none_allowed {
                shown.insert(0, CookieMode::None);
            }
            let known = std::iter::once(CookieMode::None).chain(MODES);
            if let Some(mode) = known.into_iter().find(|mode| mode.as_str() == saved)
                && !shown.contains(&mode)
            {
                shown.push(mode);
            }
            let auto = if shown.contains(&cookie.auto_mode) {
                label(cookie.auto_mode)
            } else {
                tc("byTerms")
            };
            let shown = shown.into_iter().map(|mode| (mode.as_str(), label(mode)));
            std::iter::once(("", format!("{} · {auto}", tc("auto"))))
                .chain(shown)
                .collect::<Choices>()
        })
    });
    let texts = cookie.texts;
    view! {
        <div class="grid gap-3 sm:grid-cols-2">
            <CookieSelect id="cookie-zone" label=tc("zone") value=texts.value("cookie_zone") options=zones
                on_change=move |value: String| texts.set("cookie_zone", value) />
            <CookieSelect id="cookie-mode" label=tc("mode") value=saved options=modes
                on_change=move |value: String| texts.set("cookie_mode", value) />
        </div>
    }
}

fn not_empty(cookie: &CookieAudit, key: &str) -> bool {
    let text = cookie.fields.get(&format!("{PREFIX}{key}"));
    text.is_some_and(|text| !js_trim(text).is_empty())
}

/// What is copied from the plain layout: its texts, then the documents.
fn plain_copy(cookie: &CookieAudit) -> String {
    let policy = cookie.needs_policy_link && cookie.mode != CookieMode::None;
    let keys = ["heading", "intro"]
        .into_iter()
        .chain(actions(cookie.mode).iter().copied())
        .chain(policy.then_some("policy"));
    let texts = keys.filter_map(|key| cookie.fields.get(&format!("{PREFIX}{key}")));
    let mut texts = texts
        .map(|text| js_trim(text).to_owned())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>();
    if texts.is_empty() {
        return String::new();
    }
    texts.extend(document_lines(cookie));
    texts.join("\n\n")
}

/// «Макет баннера» without the Tilda widget.
#[component]
fn PlainEditor(cookie: Cookie) -> impl IntoView {
    let copied = cookie.copied;
    let none = cookie.pick(|cookie| cookie.mode == CookieMode::None);
    let active = cookie.pick(|cookie| actions(cookie.mode).to_vec());
    let policy = cookie.pick(|cookie| cookie.mode != CookieMode::None && cookie.needs_policy_link);
    let archived = Memo::new(move |_| {
        let (active, policy) = (active.get(), policy.get());
        cookie.data.with(|cookie| {
            let keys = ["accept", "reject", "settings", "policy"].into_iter();
            keys.filter(|key| {
                !active.contains(key) && !(*key == "policy" && policy) && not_empty(cookie, key)
            })
            .collect::<Vec<_>>()
        })
    });
    let has_archived = Memo::new(move |_| archived.with(|keys| !keys.is_empty()));
    let documents = cookie.pick(|cookie| {
        let own = cookie.fields.get(&format!("{PREFIX}policy")).cloned();
        let own = own.filter(|own| !js_trim(own).is_empty());
        let documents = cookie.documents.iter().enumerate();
        let named = documents.map(|(i, document)| {
            // The saved name belongs to the first document.
            let name = own
                .as_deref()
                .filter(|_| i == 0)
                .map(|own| js_trim(own).to_owned());
            let name = name.unwrap_or_else(|| document_name(document.kind));
            (document.url.clone(), name)
        });
        named.collect::<Vec<_>>()
    });
    view! {
        <Disclosure preference="site-audit-cookie:SimpleEditor" class_name=FOLDED>
            <summary class=TITLE>{move || tc(if none.get() { "savedTexts" } else { "layout" })}</summary>
            <div class="flex flex-col gap-3 border-t border-line p-3">
                {cookie.plain("heading")}
                {cookie.plain("intro")}
                <For each=move || active.get() key=|key| *key children=move |key| cookie.plain(key) />
                {move || Some(documents.get()).filter(|all| !all.is_empty()).map(|all| view! {
                    <div class="flex flex-col gap-1 text-xs">
                        {all.into_iter().map(|(url, name)| link(url, name)).collect_view()}
                    </div>
                })}
                {move || policy.get().then(|| view! {
                    <Disclosure preference="site-audit-cookie:SimpleEditor:2" class_name=FOLDED>
                        <summary class=SMALL_TITLE>{tc("fields.policy")}</summary>
                        <div class="border-t border-line p-3">{cookie.plain("policy")}</div>
                    </Disclosure>
                })}
                <button type="button" class=BUTTON on:click=move |_| copy(cookie.data.with_untracked(plain_copy), copied)>
                    {tc("copy")}
                </button>
                <CopyOutcome copied />
                <Disclosure preference="site-audit-cookie:SimpleEditor:3" class_name=FOLDED>
                    <summary class=SMALL_TITLE>{tc("options")}</summary>
                    <div class="flex flex-col gap-3 border-t border-line p-3">
                        <DraftSection texts=cookie.texts section=SECTIONS[0] name="sections.text" />
                        <DraftSection texts=cookie.texts section=SECTIONS[1] name="sections.actions" />
                        {move || has_archived.get().then(|| view! {
                            <Disclosure preference="site-audit-cookie:SimpleEditor:4" class_name=FOLDED>
                                <summary class=SMALL_TITLE>{tc("archived")}</summary>
                                <div class="flex flex-col gap-2 border-t border-line p-3">
                                    <For each=move || archived.get() key=|key| *key children=move |key| cookie.plain(key) />
                                </div>
                            </Disclosure>
                        })}
                    </div>
                </Disclosure>
            </div>
        </Disclosure>
    }
}

/// «Учитывать раздел при генерации ИИ».
#[component]
fn DraftMode(texts: PageTexts, section: &'static str, label: String) -> impl IntoView {
    let key = format!("{section}__mode");
    let saved = texts.value(key.clone());
    let value = move || {
        let off = saved.with(|saved| saved == "not_needed");
        if off { "not_needed" } else { "needed" }.to_owned()
    };
    let options = vec![("needed", tc("yes")), ("not_needed", tc("no"))];
    view! {
        <CookieSelect label value=Signal::derive(value) options on_change=move |value: String| texts.set(key.clone(), value) />
    }
}

/// «Указание для черновика» or «Дополнительный источник» of a section.
fn draft_text(texts: PageTexts, section: &str, part: &str, label: String) -> AnyView {
    let key = format!("{section}__{part}");
    view! {
        <Text label value=texts.value(key.clone()) placeholder="" multiline=part == "result"
            on_save=move |value: String| texts.set(key.clone(), value) />
    }
    .into_any()
}

#[component]
fn DraftSection(texts: PageTexts, section: &'static str, name: &'static str) -> impl IntoView {
    view! {
        <fieldset class="flex flex-col gap-2 rounded-lg border border-line p-3">
            <legend class="px-1 text-xs font-medium">{tc(name)}</legend>
            <DraftMode texts section label=tc("aiMode") />
            {draft_text(texts, section, "result", tc("result"))}
            {draft_text(texts, section, "proof", tc("proof"))}
        </fieldset>
    }
}

/// «Ранее сохранённые заметки» of the widget editor, kept from the plain layout.
#[component]
fn Notes(cookie: Cookie) -> impl IntoView {
    let texts = cookie.texts;
    let has = move |section: &'static str, part: &'static str| {
        let saved = texts.value(format!("{section}__{part}"));
        Memo::new(move |_| saved.with(|saved| !saved.is_empty()))
    };
    let shown = SECTIONS.map(|section| {
        let (result, proof) = (has(section, "result"), has(section, "proof"));
        let mode = texts.value(format!("{section}__mode"));
        let any = Memo::new(move |_| {
            result.get() || proof.get() || mode.with(|mode| mode == "not_needed")
        });
        (section, result, proof, any)
    });
    let any = Memo::new(move |_| shown.iter().any(|(_, _, _, any)| any.get()));
    let body = move || {
        shown.map(|(section, result, proof, any)| {
            let place = if section == SECTIONS[0] {
                "widget"
            } else {
                "actions"
            };
            let name = move |part: &str| {
                let place = tc(&format!("t972.notes.{place}"));
                format!("{place} · {}", tc(&format!("t972.notes.{part}")))
            };
            let text = move |has: Memo<bool>, part: &'static str| {
                move || {
                    has.get()
                        .then(|| draft_text(texts, section, part, name(part)))
                }
            };
            move || {
                any.get().then(|| {
                    view! {
                        <div class="flex flex-col gap-2">
                            {text(result, "result")}
                            {text(proof, "proof")}
                            <DraftMode texts section label=name("mode") />
                        </div>
                    }
                })
            }
        })
    };
    move || {
        any.get().then(|| {
            view! {
                <Disclosure preference="site-audit-cookie:Notes" class_name=FOLDED>
                    <summary class=SMALL_TITLE>{tc("t972.notes.title")}</summary>
                    <div class="flex flex-col gap-3 border-t border-line p-3">{body()}</div>
                </Disclosure>
            }
        })
    }
}

pub fn tilda_projects() -> impl IntoView {
    link(PROJECTS.to_owned(), tc("openTilda"))
}

/// A list of steps from the dictionary.
pub fn steps(key: &str) -> impl IntoView {
    let steps = translate_value(
        &format!("analytics.siteAudit.cookie.{key}"),
        Options::default(),
    );
    let steps = steps.as_array().into_iter().flatten();
    let steps = steps.filter_map(|step| Some(view! { <li>{step.as_str()?.to_owned()}</li> }));
    steps.collect::<Vec<_>>()
}

/// «Настройка для Tilda».
#[component]
fn Setup(cookie: Cookie) -> impl IntoView {
    let shown = cookie.pick(|cookie| cookie.mode != CookieMode::None);
    let tilda = cookie.pick(|cookie| cookie.tilda);
    move || {
        shown.get().then(|| {
            view! {
                <Disclosure preference="site-audit-cookie:CookieCard" class_name=FOLDED>
                    <summary class=TITLE>
                        {move || tc(if tilda.get() { "setup.noticeTitle" } else { "setup.title" })}
                    </summary>
                    <div class="flex flex-col gap-2 border-t border-line p-3 text-xs">
                        {move || tilda.get().then(tilda_projects)}
                        <ol class="list-decimal pl-5">{steps("setup.steps")}</ol>
                        {link(COOKIE_HELP.to_owned(), tc("helpCookie"))}
                        {link(CHROME_HELP.to_owned(), tc("helpChrome"))}
                    </div>
                </Disclosure>
            }
        })
    }
}

/// «Сценарий и источники».
#[component]
fn Sources(cookie: Cookie, decision: Memo<Option<Decision>>) -> impl IntoView {
    let project = use_audit().project;
    let home = cookie.pick(|cookie| (cookie.home.clone(), cookie.home_from_platform));
    let privacy = cookie.pick(|cookie| {
        let documents = cookie.documents.iter();
        let mut privacy = documents.filter(|document| document.kind == CookieDocumentKind::Privacy);
        privacy.next().map(|document| document.url.clone())
    });
    let answers = cookie.pick(|cookie| cookie.answers.clone());
    let zone = cookie.pick(|cookie| (cookie.zone, cookie.zone_auto));
    let or_none = |address: String| {
        if address.is_empty() {
            tc("noAddress")
        } else {
            address
        }
    };
    let home = move || {
        let (home, platform) = home.get();
        let used = !home.is_empty() && platform;
        let used = used.then(|| format!(" · {}", tc("usedInGate0")));
        view! { {or_none(home)}{used} }
    };
    let answers = move || {
        let answers = answers.get().into_iter().map(|answer| {
            let question = answer.question.as_str();
            let value = answer.value.filter(|value| !value.is_empty());
            let value = value.map_or_else(
                || tc("toFill"),
                |value| {
                    t(&format!(
                        "startingPoint.platform.questions.{question}.options.{value}"
                    ))
                },
            );
            view! {
                <div class="contents">
                    <dt>
                        <button type="button" class="underline" on:click=move |_| jump("marketing-system")>
                            {tc(&format!("answers.{question}"))}" · Gate 0"
                        </button>
                    </dt>
                    <dd>{value}</dd>
                </div>
            }
        });
        answers.collect_view()
    };
    let zone = move || {
        let (zone, auto) = zone.get();
        let name = zone.map_or_else(
            || tc("zoneUnknown"),
            |zone| tc(&format!("zones.{}", zone.as_str())),
        );
        let auto = (zone.is_some() && auto).then(|| format!(" · {}", tc("fromGate2")));
        view! { {name}{auto} }
    };
    let prior = move || {
        let label = match decision.get()? {
            Decision::Implemented => "implemented",
            Decision::Excluded => "exclude",
        };
        let prior = ts_args("cookie.prior", &[("decision", &ts(label))]);
        Some(view! { <p class="text-xs text-ink-muted">{prior}</p> })
    };
    view! {
        <Disclosure preference="site-audit-cookie:CookieSources" class_name=FOLDED>
            <summary class=TITLE>{tc("sources")}</summary>
            <div class="flex flex-col gap-3 border-t border-line p-3 text-xs">
                <PlanFields cookie />
                <dl class="grid gap-2 sm:grid-cols-[auto_1fr]">
                    <dt><A href=format!("/projects/{project}/passport") attr:class="underline">{tc("home")}</A></dt>
                    <dd>{home}</dd>
                    <dt>
                        <button type="button" class="underline" on:click=move |_| jump("marketing-system")>{tc("privacyUrl")}</button>
                    </dt>
                    <dd>{move || or_none(privacy.get().unwrap_or_default())}</dd>
                    {answers}
                </dl>
                <p><strong>{tc("zone")}</strong>" ·"" "{zone}</p>
                {link(t("startingPoint.platform.helpUrls.cookie_banner"), tc("requirements"))}
                {prior}
            </div>
        </Disclosure>
    }
}

/// «Автоматически · …», «Используются» and «Не используются» of a category.
pub fn category_choices(known: bool) -> Choices {
    let known = tc(if known { "t972.known" } else { "t972.unknown" });
    let mut all = vec![("", format!("{} · {known}", tc("auto")))];
    all.push(("yes", tc("t972.used")));
    all.push(("no", tc("t972.notUsed")));
    all
}
