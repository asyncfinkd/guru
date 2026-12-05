//! «Cookie-баннер с согласием · Компания» of «Структура сайта — аудит»: the banner plan agreed in Gate 1
//! (docs/domain/01-gates-0-2.md «Cookie-баннер с согласием · Компания»; legacy `cookieV130Plan`,
//! `cookieT972Config`, `guruCookieBannerEditor`). The check on the published site belongs to Gate 2.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::gate0::BlockStatus;
use crate::platform::{Decision as Rule, Question};

/// Texts of the banner, stored as `legal_cookie_banner_<key>`.
pub const TEXT_PREFIX: &str = "legal_cookie_banner_";
/// «Правовая зона» chosen by hand ("" → automatically by Gate 2).
pub const ZONE: &str = "cookie_zone";
/// «Согласуемые действия посетителя» chosen by hand ("" → automatically).
pub const MODE: &str = "cookie_mode";
/// «Использование на сайте» of an optional T972 category: `cookie_category_<id>`.
pub const CATEGORY_PREFIX: &str = "cookie_category_";
/// «Всегда показывать виджет…»: "no" turns it off.
pub const WIDGET_ALWAYS: &str = "cookie_widget_always";
/// The key of the agreed settings («Согласовать требования»).
pub const APPROVAL: &str = "cookie_approval";

/// The two sections of the banner text, with their notes (`__mode`, `__result`, `__proof`).
pub const SECTIONS: [&str; 2] = ["legal_cookie_banner_hero", "legal_cookie_banner_actions"];
const NOTE_SUFFIXES: [&str; 3] = ["__mode", "__result", "__proof"];

/// T972 widget texts and their defaults (`COOKIE_T972_WIDGET_FIELDS` + the reopen link).
pub const WIDGET_FIELDS: [(&str, &str); 9] = [
    ("heading", "Использование cookie"),
    ("intro", ""),
    ("accept", "Принять все"),
    ("reject", "Отклонить"),
    ("settings", "Настроить"),
    ("settingsTitle", "Настройки cookie"),
    (
        "settingsIntro",
        "Обязательные cookie необходимы для работы сайта. Остальные используются только с вашего согласия.",
    ),
    ("confirm", "Сохранить выбор"),
    ("reopenLabel", "Настройки cookie"),
];

/// T972 categories: id, default title, default description.
pub const CATEGORIES: [(&str, &str, &str); 4] = [
    (
        "essential",
        "Обязательные cookie",
        "Обеспечивают корректную и безопасную работу сайта. Их нельзя отключить.",
    ),
    (
        "analytics",
        "Аналитические cookie",
        "Помогают анализировать посещаемость сайта и улучшать его работу.",
    ),
    (
        "advertising",
        "Рекламные cookie",
        "Используются для оценки эффективности рекламы и персонализации рекламных объявлений.",
    ),
    ("custom", "", ""),
];

/// The link that reopens the T972 settings.
pub const REOPEN_URL: &str = "#opencookiebanner";

/// Gate 0 answers the banner depends on, in the order they are asked.
pub const ANSWERS: [Question; 3] = [
    Question::ProcessesPersonalData,
    Question::DataBasis,
    Question::TrackingConsent,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieZone)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Ru,
    Eu,
    RuEu,
    Other,
}

impl Zone {
    pub fn from_key(key: &str) -> Option<Zone> {
        Some(match key {
            "ru" => Zone::Ru,
            "eu" => Zone::Eu,
            "ru_eu" => Zone::RuEu,
            "other" => Zone::Other,
            _ => return None,
        })
    }

    fn key(self) -> &'static str {
        match self {
            Zone::Ru => "ru",
            Zone::Eu => "eu",
            Zone::RuEu => "ru_eu",
            Zone::Other => "other",
        }
    }

    fn eu(self) -> bool {
        matches!(self, Zone::Eu | Zone::RuEu)
    }

    fn ru(self) -> bool {
        matches!(self, Zone::Ru | Zone::RuEu)
    }
}

/// «Согласуемые действия посетителя».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieMode)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// «Без баннера · только необходимые cookie».
    None,
    NoticeOnly,
    Accept,
    AcceptSettings,
    AcceptReject,
    AcceptRejectSettings,
}

impl Mode {
    pub const ALL: [Mode; 6] = [
        Mode::None,
        Mode::NoticeOnly,
        Mode::Accept,
        Mode::AcceptSettings,
        Mode::AcceptReject,
        Mode::AcceptRejectSettings,
    ];

    pub fn from_key(key: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.key() == key)
    }

    pub fn key(self) -> &'static str {
        match self {
            Mode::None => "none",
            Mode::NoticeOnly => "notice_only",
            Mode::Accept => "accept",
            Mode::AcceptSettings => "accept_settings",
            Mode::AcceptReject => "accept_reject",
            Mode::AcceptRejectSettings => "accept_reject_settings",
        }
    }

    /// The visitor's actions (`COOKIE_V130_ACTIONS`).
    pub fn actions(self) -> &'static [&'static str] {
        match self {
            Mode::None | Mode::NoticeOnly => &[],
            Mode::Accept => &["accept"],
            Mode::AcceptSettings => &["accept", "settings"],
            Mode::AcceptReject => &["accept", "reject"],
            Mode::AcceptRejectSettings => &["accept", "reject", "settings"],
        }
    }
}

/// A document the banner links to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieDocumentKind)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    /// «Политика обработки персональных данных».
    Privacy,
    /// «Политика cookie» (a platform page with that name).
    Cookie,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieDocument)]
pub struct Document {
    pub kind: DocumentKind,
    pub url: String,
}

/// An http(s) address without credentials, normalized (`cookieV130SafeUrl`).
pub fn safe_url(value: &str) -> Option<String> {
    let url = url::Url::parse(value.trim()).ok()?;
    (["http", "https"].contains(&url.scheme())
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some())
    .then(|| url.to_string())
}

fn host(url: &str) -> String {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_owned))
        .unwrap_or_default()
}

/// A site on Tilda by its address (`*.tilda.ws`, `*.tilda.ru`, `*.tilda.cc`).
pub fn tilda_host(url: &str) -> bool {
    let h = host(url).to_lowercase();
    [".tilda.ws", ".tilda.ru", ".tilda.cc"]
        .iter()
        .any(|s| h.ends_with(s))
}

/// «Политика cookie» by its page name (`cookieV130Docs`).
pub fn cookie_policy_name(name: &str) -> bool {
    let n = name.trim().to_lowercase();
    let n = n.strip_suffix("· компания").unwrap_or(&n).trim();
    if ["cookie policy", "cookies policy"].contains(&n) {
        return true;
    }
    let Some(rest) = n
        .strip_prefix("политика ")
        .or_else(|| n.strip_prefix("положение "))
    else {
        return false;
    };
    let rest = ["об использовании ", "использования ", "в отношении "]
        .iter()
        .find_map(|p| rest.strip_prefix(p))
        .unwrap_or(rest);
    ["cookie", "cookie-файлов", "куки", "куки-файлов"].contains(&rest)
}

/// The documents: the privacy policy, then a single cookie policy page that differs from it.
pub fn documents(privacy: &str, cookie_pages: &[String]) -> Vec<Document> {
    let privacy = safe_url(privacy);
    let mut docs: Vec<Document> = privacy
        .iter()
        .map(|url| Document {
            kind: DocumentKind::Privacy,
            url: url.clone(),
        })
        .collect();
    let mut cookie: Vec<String> = cookie_pages.iter().filter_map(|u| safe_url(u)).collect();
    cookie.sort();
    cookie.dedup();
    if let [url] = &cookie[..]
        && Some(url) != privacy.as_ref()
    {
        docs.push(Document {
            kind: DocumentKind::Cookie,
            url: url.clone(),
        });
    }
    docs
}

/// What the plan reads from the project.
pub struct Context<'a> {
    /// The Gate 0 «Cookie-баннер с согласием» row.
    pub rule: Rule,
    /// The Gate 0 «Политика обработки персональных данных» row and its URL.
    pub privacy: Rule,
    pub privacy_url: &'a str,
    /// Gate 0 answers that are asked but not filled.
    pub open_answers: &'a [Question],
    pub documents: Vec<Document>,
    /// The site's main address (Platform «Главная», else the passport).
    pub home: &'a str,
    pub fields: &'a BTreeMap<String, String>,
}

/// An optional T972 category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieCategory)]
pub struct Category {
    pub id: String,
    /// "" (automatically), "yes" or "no".
    pub choice: String,
    /// GURU knows an integration of this kind (Gate 2 is not ported: only «Обязательные»).
    pub known: bool,
    pub enabled: bool,
    pub title: String,
    pub description: String,
}

/// The T972 settings (`cookieT972Config`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieT972)]
pub struct T972 {
    /// Widget texts by key (`WIDGET_FIELDS`), defaults applied.
    pub text: BTreeMap<String, String>,
    pub categories: Vec<Category>,
    /// «Подпись первой ссылки».
    pub policy: String,
    pub widget_always: bool,
}

/// The sentence of the plan (legacy `reason`) and the field it points at (`next`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = CookieMessage)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Message {
    /// «По условиям Gate 0 баннер с согласием не требуется.»
    NotRequired,
    /// «Уточните применимость согласия в Gate 0.»
    Clarify { question: Question },
    /// «Сверьте правовую зону со странами из Gate 2.»
    Zone,
    /// «Выберите сценарий с принятием и отказом.» («Проблема»)
    ChooseReject,
    /// «Укажите адрес политики обработки персональных данных.»
    PrivacyUrl,
    /// «Заполните тексты виджета.»
    FillText { field: String },
    /// «Для T972 выберите сценарий с тремя действиями.»
    ThreeActions,
    /// «Укажите, какими необязательными cookie управляет баннер.»
    Categories,
    /// «Заполните параметр виджета T972.»
    FillWidget { field: String },
    /// «Заполните название и описание включённой категории.»
    FillCategory { field: String },
    /// «Настройки баннера согласованы.»
    Approved,
    /// «Настройки изменились. Согласуйте новую версию.»
    Changed,
    /// «Проверьте заполненные настройки и согласуйте баннер.»
    Approve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub mode: Mode,
    pub auto_mode: Mode,
    /// The zone, and whether it comes from Gate 2 (not chosen by hand).
    pub zone: Option<Zone>,
    pub zone_auto: bool,
    pub requires_consent: bool,
    pub needs_policy_link: bool,
    pub tilda: bool,
    pub config: Option<T972>,
    /// The key «Согласовать требования» stores.
    pub key: String,
    pub approved: bool,
    pub status: BlockStatus,
    pub message: Message,
}

fn value<'a>(fields: &'a BTreeMap<String, String>, key: &str) -> &'a str {
    fields.get(key).map(|v| v.trim()).unwrap_or_default()
}

/// Every field key the card stores.
pub fn valid_key(key: &str) -> bool {
    if [ZONE, MODE, WIDGET_ALWAYS].contains(&key) {
        return true;
    }
    if let Some(id) = key.strip_prefix(CATEGORY_PREFIX) {
        return CATEGORIES[1..].iter().any(|c| c.0 == id);
    }
    if SECTIONS
        .iter()
        .any(|s| NOTE_SUFFIXES.iter().any(|n| key == format!("{s}{n}")))
    {
        return true;
    }
    let Some(text) = key.strip_prefix(TEXT_PREFIX) else {
        return false;
    };
    text == "policy"
        || WIDGET_FIELDS.iter().any(|f| f.0 == text)
        || CATEGORIES.iter().any(|c| {
            text.strip_prefix(c.0)
                .is_some_and(|s| s == "Title" || s == "Description")
        })
}

/// Allowed values of the plan fields; texts take anything.
pub fn check_value(key: &str, value: &str) -> bool {
    match key {
        ZONE => value.is_empty() || Zone::from_key(value).is_some(),
        MODE => value.is_empty() || Mode::from_key(value).is_some(),
        WIDGET_ALWAYS => ["", "no"].contains(&value),
        k if k.starts_with(CATEGORY_PREFIX) => ["", "yes", "no"].contains(&value),
        k if k.ends_with("__mode") => ["", "needed", "not_needed"].contains(&value),
        _ => true,
    }
}

/// docs «Cookie-баннер · T972»: texts with their defaults, categories and the first link's caption.
pub fn t972(fields: &BTreeMap<String, String>, documents: &[Document]) -> T972 {
    // A stored value, even an empty one, replaces the default (legacy `??`).
    let resolve = |key: &str, fallback: &str| {
        fields
            .get(&format!("{TEXT_PREFIX}{key}"))
            .map_or(fallback, String::as_str)
            .trim()
            .to_owned()
    };
    let categories: Vec<Category> = CATEGORIES
        .iter()
        .map(|(id, title, description)| {
            let choice = value(fields, &format!("{CATEGORY_PREFIX}{id}")).to_owned();
            let essential = *id == "essential";
            Category {
                id: (*id).to_owned(),
                enabled: essential || choice == "yes",
                known: essential,
                choice: if essential { String::new() } else { choice },
                title: resolve(&format!("{id}Title"), title),
                description: resolve(&format!("{id}Description"), description),
            }
        })
        .collect();
    let selected: Vec<&str> = categories
        .iter()
        .filter(|c| c.enabled && c.id != "essential")
        .map(|c| c.id.as_str())
        .collect();
    let mut intro = "Мы используем обязательные cookie для работы сайта.".to_owned();
    if !selected.is_empty() {
        let wording = match &selected[..] {
            ["analytics"] => "аналитические cookie",
            ["advertising"] => "рекламные cookie",
            ["analytics", "advertising"] => "аналитические и рекламные cookie",
            _ => "необязательные cookie",
        };
        intro += &format!(
            " С вашего согласия мы также используем {wording}. Вы можете принять, отклонить или настроить их использование."
        );
    }
    let text = WIDGET_FIELDS
        .iter()
        .map(|(key, fallback)| {
            let fallback = if *key == "intro" { &intro } else { *fallback };
            ((*key).to_owned(), resolve(key, fallback))
        })
        .collect();
    let first = match documents.first().map(|d| &d.kind) {
        Some(DocumentKind::Privacy) => "Политика обработки персональных данных",
        Some(DocumentKind::Cookie) => "Политика cookie",
        None => "",
    };
    T972 {
        text,
        categories,
        policy: resolve("policy", first),
        widget_always: value(fields, WIDGET_ALWAYS) != "no",
    }
}

fn rule_key(r: Rule) -> &'static str {
    match r {
        Rule::Required => "required",
        Rule::Recommended => "recommended",
        Rule::NotRequired => "not_required",
        Rule::Unknown => "unknown",
    }
}

/// docs «Cookie-баннер · plan status» (`cookieV130Plan`). Gate 2 is not ported: its countries default
/// to «РФ», the platform and integrations are unknown, so T972 is offered for every mode with actions.
pub fn plan(cx: &Context) -> Plan {
    let fields = cx.fields;
    // Gate 2 «Страны и правовые требования»: the default scope until it is ported.
    let scope = ["ru"];
    let manual = Zone::from_key(value(fields, ZONE));
    let zone = manual.or(Some(Zone::Ru));
    let covers_eu = zone.is_some_and(Zone::eu);
    let covers_ru = zone.is_some_and(Zone::ru);
    let requires_consent = covers_eu || (covers_ru && cx.rule == Rule::Required);
    let optional = cx.rule == Rule::NotRequired && !covers_eu;
    let uncertain = covers_ru && cx.rule == Rule::Unknown;
    let consent_source = ANSWERS
        .into_iter()
        .find(|q| cx.open_answers.contains(q))
        .unwrap_or(Question::TrackingConsent);
    let tilda = safe_url(cx.home).is_some_and(|h| tilda_host(&h));
    let auto_mode = if optional {
        Mode::None
    } else if requires_consent || (uncertain && tilda) {
        Mode::AcceptRejectSettings
    } else {
        Mode::NoticeOnly
    };
    let saved = Mode::from_key(value(fields, MODE));
    let mode = saved.unwrap_or(auto_mode);
    let actions = mode.actions();
    let keys: Vec<&str> = if mode == Mode::None {
        vec![]
    } else {
        ["heading", "intro"]
            .into_iter()
            .chain(actions.iter().copied())
            .chain(["policy"])
            .collect()
    };
    let config = (mode != Mode::None && !actions.is_empty()).then(|| t972(fields, &cx.documents));
    let text: Vec<(String, String)> = keys
        .iter()
        .map(|k| {
            let v = match &config {
                Some(c) if *k == "policy" => c.policy.clone(),
                Some(c) => c.text.get(*k).cloned().unwrap_or_default(),
                None => value(fields, &format!("{TEXT_PREFIX}{k}")).to_owned(),
            };
            ((*k).to_owned(), v)
        })
        .collect();
    let mut urls: Vec<&str> = cx.documents.iter().map(|d| d.url.as_str()).collect();
    urls.sort();
    let signature = config.as_ref().map(|c| {
        (
            WIDGET_FIELDS
                .iter()
                .map(|(k, _)| (*k, c.text[*k].as_str()))
                .collect::<Vec<_>>(),
            c.categories
                .iter()
                .filter(|x| x.enabled)
                .map(|x| (x.id.as_str(), x.title.as_str(), x.description.as_str()))
                .collect::<Vec<_>>(),
            c.widget_always,
            REOPEN_URL,
        )
    });
    let key = serde_json::to_string(&(
        zone.map(Zone::key),
        scope,
        rule_key(cx.rule),
        mode.key(),
        "",
        urls,
        &text,
        signature,
    ))
    .unwrap_or_default();
    let needs_policy_link = !cx.documents.is_empty() || cx.privacy == Rule::Required;
    let missing = text
        .iter()
        .find(|(f, v)| v.is_empty() && (f != "policy" || needs_policy_link))
        .map(|(f, _)| f.clone());
    let valid_actions =
        !requires_consent || (actions.contains(&"accept") && actions.contains(&"reject"));
    let approved = !key.is_empty() && value(fields, APPROVAL) == key;
    let out = |status, message| Plan {
        mode,
        auto_mode,
        zone,
        zone_auto: manual.is_none(),
        requires_consent,
        needs_policy_link,
        tilda,
        config: config.clone(),
        key: key.clone(),
        approved: approved && status == BlockStatus::Ready,
        status,
        message,
    };
    if optional && saved.is_none() {
        return out(BlockStatus::NotRequired, Message::NotRequired);
    }
    if uncertain {
        return out(
            BlockStatus::InProgress,
            Message::Clarify {
                question: consent_source,
            },
        );
    }
    if (mode == Mode::None && cx.rule == Rule::Required) || (mode != Mode::None && !valid_actions) {
        return out(BlockStatus::Problem, Message::ChooseReject);
    }
    if mode != Mode::None && cx.privacy == Rule::Required && safe_url(cx.privacy_url).is_none() {
        return out(BlockStatus::InProgress, Message::PrivacyUrl);
    }
    let mut pending = missing.map(|field| Message::FillText { field });
    if let (Some(c), None) = (&config, &pending) {
        let missing_widget = WIDGET_FIELDS.iter().find(|(k, _)| c.text[*k].is_empty());
        let missing_category = c
            .categories
            .iter()
            .find(|x| x.enabled && (x.title.is_empty() || x.description.is_empty()));
        pending = if actions.len() != 3 {
            Some(Message::ThreeActions)
        } else if requires_consent
            && !c
                .categories
                .iter()
                .any(|x| x.enabled && x.id != "essential")
        {
            Some(Message::Categories)
        } else if let Some((k, _)) = missing_widget {
            Some(Message::FillWidget {
                field: (*k).to_owned(),
            })
        } else {
            missing_category.map(|x| Message::FillCategory {
                field: format!(
                    "{}{}",
                    x.id,
                    if x.title.is_empty() {
                        "Title"
                    } else {
                        "Description"
                    }
                ),
            })
        };
    }
    if let Some(m) = pending {
        return out(BlockStatus::InProgress, m);
    }
    if approved {
        return out(BlockStatus::Ready, Message::Approved);
    }
    let changed = !value(fields, APPROVAL).is_empty();
    out(
        BlockStatus::InProgress,
        if changed {
            Message::Changed
        } else {
            Message::Approve
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }

    fn cx<'a>(rule: Rule, fields: &'a BTreeMap<String, String>) -> Context<'a> {
        Context {
            rule,
            privacy: Rule::Required,
            privacy_url: "https://a.ru/privacy",
            open_answers: &[],
            documents: documents("https://a.ru/privacy", &[]),
            home: "https://a.ru",
            fields,
        }
    }

    #[test]
    fn site_audit_cookie_keys() {
        assert!(
            valid_key("legal_cookie_banner_heading") && valid_key("legal_cookie_banner_policy")
        );
        assert!(
            valid_key("legal_cookie_banner_analyticsTitle") && valid_key("cookie_category_custom")
        );
        assert!(valid_key("legal_cookie_banner_hero__result") && valid_key(ZONE));
        assert!(!valid_key("cookie_category_essential") && !valid_key("legal_cookie_banner_x"));
        assert!(!valid_key(APPROVAL), "approval is set by its own route");
        assert!(check_value(MODE, "accept_reject") && !check_value(MODE, "x"));
        assert!(check_value(ZONE, "ru_eu") && !check_value(WIDGET_ALWAYS, "yes"));
    }

    #[test]
    fn site_audit_cookie_documents() {
        assert!(cookie_policy_name(
            "Политика использования cookie · Компания"
        ));
        assert!(
            cookie_policy_name("Cookie policy")
                && cookie_policy_name("Положение об использовании куки-файлов")
        );
        assert!(!cookie_policy_name("Политика конфиденциальности"));
        let d = documents("https://a.ru/p", &["https://a.ru/c".into()]);
        assert_eq!(d.len(), 2);
        assert_eq!(
            documents("/p", &["https://a.ru/c".into(), "https://a.ru/d".into()]).len(),
            0
        );
        assert!(tilda_host("https://project1.tilda.ws/") && !tilda_host("https://a.ru"));
        assert!(safe_url("https://u:p@a.ru").is_none() && safe_url("ftp://a.ru").is_none());
    }

    #[test]
    fn site_audit_cookie_plan_status() {
        let empty = map(&[]);
        // Gate 0 says no banner: not required.
        let p = plan(&cx(Rule::NotRequired, &empty));
        assert_eq!((p.status, p.mode), (BlockStatus::NotRequired, Mode::None));
        // Unknown: clarify the first open answer.
        let mut c = cx(Rule::Unknown, &empty);
        c.open_answers = &[Question::DataBasis, Question::TrackingConsent];
        let p = plan(&c);
        assert_eq!(
            p.message,
            Message::Clarify {
                question: Question::DataBasis
            }
        );
        assert_eq!(
            (p.mode, p.zone_auto, p.config.is_none()),
            (Mode::NoticeOnly, true, true)
        );
        // Unknown on Tilda: three actions by default.
        let mut c = cx(Rule::Unknown, &empty);
        c.home = "https://x.tilda.ws";
        assert_eq!(plan(&c).auto_mode, Mode::AcceptRejectSettings);
        // Required with notice only: a problem.
        let f = map(&[(MODE, "notice_only")]);
        assert_eq!(plan(&cx(Rule::Required, &f)).status, BlockStatus::Problem);
        // Required, no privacy URL.
        let mut c = cx(Rule::Required, &empty);
        c.privacy_url = "";
        c.documents = vec![];
        assert_eq!(plan(&c).message, Message::PrivacyUrl);
        // Required: T972 needs an optional category.
        let p = plan(&cx(Rule::Required, &empty));
        assert_eq!(
            (p.mode, p.message.clone()),
            (Mode::AcceptRejectSettings, Message::Categories)
        );
        let c = p.config.unwrap();
        assert_eq!(c.policy, "Политика обработки персональных данных");
        assert_eq!(
            c.text["intro"],
            "Мы используем обязательные cookie для работы сайта."
        );
        let f = map(&[("cookie_category_analytics", "yes")]);
        let p = plan(&cx(Rule::Required, &f));
        assert_eq!(p.message, Message::Approve);
        assert!(p.config.unwrap().text["intro"].contains("аналитические cookie"));
        // Approval holds while the key is the same.
        let mut f = f.clone();
        f.insert(APPROVAL.into(), p.key.clone());
        let p = plan(&cx(Rule::Required, &f));
        assert_eq!((p.status, p.approved), (BlockStatus::Ready, true));
        f.insert("legal_cookie_banner_accept".into(), "Да".into());
        assert_eq!(plan(&cx(Rule::Required, &f)).message, Message::Changed);
        // An emptied widget text is pending.
        f.insert("legal_cookie_banner_confirm".into(), " ".into());
        assert_eq!(
            plan(&cx(Rule::Required, &f)).message,
            Message::FillWidget {
                field: "confirm".into()
            }
        );
        // Notice only (not required by law): plain texts.
        let f = map(&[
            (MODE, "notice_only"),
            ("legal_cookie_banner_heading", "Cookie"),
        ]);
        let p = plan(&cx(Rule::NotRequired, &f));
        assert_eq!(
            p.message,
            Message::FillText {
                field: "intro".into()
            }
        );
        // EU zone needs consent whatever Gate 0 says.
        let f = map(&[(ZONE, "eu"), (MODE, "accept")]);
        assert_eq!(
            plan(&cx(Rule::NotRequired, &f)).status,
            BlockStatus::Problem
        );
    }
}
