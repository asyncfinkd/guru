//! Page cards of «Структура сайта — аудит» built on the shared legacy page model (`v22TemplateForCard`): numbered
//! sections of text fields, a status select per field, the settings sections. docs/domain/01-gates-0-2.md
//! «Common page model».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::platform::{
    CustomPage, Decision as PlatformDecision, LegalLabel, LegalRow, PageGroup, PageType, Platform,
};
use crate::site_audit::{AuditCard, Decision};

/// A section of a generic page: its key and the text keys it shows (all required for its status).
pub struct Section {
    pub key: &'static str,
    pub fields: &'static [&'static str],
}

/// «О нас · Компания» (`card-26`, template `about`).
const ABOUT: &[Section] = &[
    Section {
        key: "about_hero",
        fields: &["h1", "about_hero_photo", "about_factoids"],
    },
    Section {
        key: "about_people",
        fields: &["about_founder", "about_team", "about_backstage"],
    },
    Section {
        key: "about_trust_cta",
        fields: &["about_client_wall", "about_certificates", "about_final_cta"],
    },
];

/// «Контакты · Компания» (`card-27`, legal kind `company_details`): «1. Первый экран» then the `contacts` template.
const CONTACTS: &[Section] = &[
    Section {
        key: "contacts_hero",
        fields: &["h1", "contacts_intro"],
    },
    Section {
        key: "contacts_communication",
        fields: &[
            "contacts_phone",
            "contacts_messengers",
            "contacts_email",
            "contacts_hours",
        ],
    },
    Section {
        key: "contacts_map",
        fields: &[
            "contacts_map",
            "contacts_address",
            "contacts_legal",
            "contacts_form",
        ],
    },
];

/// The offer section of the site rules (`shared` in `guruGate1LegalSections`): shown only while the site rules
/// are placed in the offer.
pub const OFFER_SITE_RULES: &str = "offer_site_rules";

/// «Публичная оферта · Компания» (`card-legal-offer`, `GATE1_LEGAL_CONTENT.offer`).
const OFFER: &[Section] = &[
    Section {
        key: "offer_hero",
        fields: &["h1", "offer_intro"],
    },
    Section {
        key: "offer_seller",
        fields: &["offer_seller"],
    },
    Section {
        key: "offer_order",
        fields: &["offer_order"],
    },
    Section {
        key: "offer_delivery",
        fields: &["offer_delivery"],
    },
    Section {
        key: OFFER_SITE_RULES,
        fields: &["offer_site_rules"],
    },
];

/// «Условия возврата · Компания» (`card-legal-returns`).
const RETURNS: &[Section] = &[
    Section {
        key: "returns_hero",
        fields: &["h1", "returns_intro"],
    },
    Section {
        key: "returns_conditions",
        fields: &["returns_conditions"],
    },
    Section {
        key: "returns_process",
        fields: &["returns_process"],
    },
];

/// «Политика обработки персональных данных · Компания» (`card-29`): «1. Первый экран» then the `policy` template.
const PRIVACY: &[Section] = &[
    Section {
        key: "privacy_hero",
        fields: &["h1", "privacy_intro"],
    },
    Section {
        key: "policy_legal",
        fields: &[
            "policy_who",
            "policy_data",
            "policy_cookies",
            "policy_rights",
        ],
    },
];

/// «Согласие на обработку персональных данных · Компания» (`card-37`).
const DATA_CONSENT: &[Section] = &[
    Section {
        key: "data_consent_hero",
        fields: &["h1", "data_consent_intro"],
    },
    Section {
        key: "data_consent_scope",
        fields: &["data_consent_scope"],
    },
    Section {
        key: "data_consent_withdrawal",
        fields: &["data_consent_withdrawal"],
    },
];

/// «Пользовательское соглашение · Компания» (`card-legal-user-agreement`).
const USER_AGREEMENT: &[Section] = &[
    Section {
        key: "user_agreement_hero",
        fields: &["h1", "user_agreement_intro"],
    },
    Section {
        key: "user_agreement_access",
        fields: &["user_agreement_access"],
    },
    Section {
        key: "user_agreement_roles",
        fields: &["user_agreement_roles"],
    },
    Section {
        key: "user_agreement_requests",
        fields: &["user_agreement_requests"],
    },
];

/// «Thank you page · Компания» (`card-31`, template `thankyou`).
const THANK_YOU: &[Section] = &[Section {
    key: "thankyou_confirm",
    fields: &["h1", "thankyou_text", "thankyou_warmup", "thankyou_goal"],
}];

/// «404 · Компания» (`card-30`, template `notfound`).
const NOT_FOUND: &[Section] = &[Section {
    key: "notfound_exit",
    fields: &[
        "h1",
        "notfound_search",
        "notfound_home_button",
        "notfound_top_links",
    ],
}];

/// «Лендинг · Компания» (`card-32`, template `landing`): one template for each landing page of the card (docs
/// «Лендинг · Компания»), so it is not in `template`.
pub const LANDING: &[Section] = &[
    Section {
        key: "landing_hero",
        fields: &[
            "h1",
            "landing_subhead",
            "landing_visual",
            "landing_social_proof",
            "landing_mini_block",
            "landing_main_button",
        ],
    },
    Section {
        key: "landing_social",
        fields: &["landing_logos", "landing_numbers"],
    },
    Section {
        key: "landing_pains",
        fields: &["landing_pain_title", "landing_pains", "landing_pain_bridge"],
    },
    Section {
        key: "landing_solution",
        fields: &[
            "landing_solution_title",
            "landing_solution_text",
            "landing_result_formula",
            "landing_solution_cta",
        ],
    },
    Section {
        key: "landing_process",
        fields: &["landing_process_title", "landing_process_steps"],
    },
    Section {
        key: "landing_cases",
        fields: &["landing_cases", "landing_client_quote", "landing_cases_cta"],
    },
    Section {
        key: "landing_packages",
        fields: &["landing_packages", "landing_recommended"],
    },
    Section {
        key: "landing_price",
        fields: &["landing_price", "landing_form", "landing_answer_promise"],
    },
    Section {
        key: "landing_faq",
        fields: &["landing_faq", "landing_faq_button"],
    },
    Section {
        key: "landing_final_cta",
        fields: &[
            "landing_final_cta_headline",
            "landing_final_cta_button",
            "landing_final_cta_alt",
        ],
    },
];

/// «Страница услуги · Продукт/Услуга» (`card-23`, template `service`): one page per service product (docs
/// «Страница услуги»), so it is not in `template`.
pub const SERVICE: &[Section] = &[
    Section {
        key: "service_hero",
        fields: &[
            "h1",
            "service_subhead",
            "service_social_proof",
            "service_mini_block",
            "service_hero_button",
        ],
    },
    Section {
        key: "service_pain_solution",
        fields: &[
            "service_pain_title",
            "service_pain_solutions",
            "service_pain_button",
        ],
    },
    Section {
        key: "service_cases",
        fields: &["service_cases", "service_reviews", "service_cases_format"],
    },
    Section {
        key: "service_process",
        fields: &[
            "service_process_title",
            "service_process_steps",
            "service_video",
            "service_process_buttons",
        ],
    },
    Section {
        key: "service_packages",
        fields: &[
            "service_packages_title",
            "service_packages_subtitle",
            "service_packages",
            "service_package_cards",
        ],
    },
    Section {
        key: "service_price",
        fields: &[
            "service_price_title",
            "service_price",
            "service_bonus",
            "service_payment",
            "service_calculator",
            "service_price_buttons",
        ],
    },
    Section {
        key: "service_faq",
        fields: &["service_faq", "service_faq_button"],
    },
    Section {
        key: "service_contacts",
        fields: &[
            "service_contact_form",
            "service_contact_phone",
            "service_contact_messengers",
            "service_contact_hours",
        ],
    },
    Section {
        key: "service_cross",
        fields: &[
            "service_final_offer",
            "service_final_trust",
            "service_final_button",
            "service_other_services",
        ],
    },
];

/// A key of a service page: a text, its flag or its note, or a page setting.
pub fn valid_service_key(key: &str) -> bool {
    let base = key
        .strip_suffix(FLAG)
        .or_else(|| key.strip_suffix(NOTE))
        .unwrap_or(key);
    SETTINGS.contains(&key) || SERVICE.iter().any(|s| s.fields.contains(&base))
}

/// A key of a landing page: a text, its flag or its note, or a page setting.
pub fn valid_landing_key(key: &str) -> bool {
    let base = key
        .strip_suffix(FLAG)
        .or_else(|| key.strip_suffix(NOTE))
        .unwrap_or(key);
    SETTINGS.contains(&key) || LANDING.iter().any(|s| s.fields.contains(&base))
}

/// Pages added by hand to «Лендинг».
pub const MAX_LANDING_PAGES: usize = 50;

/// Where a landing page of the card comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandingSource {
    /// A «Платформа» commercial page of type «Лендинг» (legacy `platformPageIdV2`).
    Platform(Uuid),
    /// A page added by hand on the card.
    Own(Uuid),
    /// The card's first page «Лендинг» while it has no other (legacy default `pageRows`).
    Default,
}

/// The «Платформа» pages the card follows (legacy `megaPlatformReconcileManualAuditRows`: commercial, type landing).
pub fn landing_platform_pages(platform: &Platform) -> Vec<&CustomPage> {
    platform
        .pages
        .iter()
        .filter(|p| p.group == PageGroup::Commercial && p.page_type == PageType::Landing)
        .collect()
}

/// docs «Лендинг · pages»: the «Платформа» landing pages in their order, then the pages added by hand; with
/// neither, one default «Лендинг».
pub fn landing_pages(platform: &[Uuid], own: &[Uuid]) -> Vec<LandingSource> {
    let pages: Vec<LandingSource> = platform
        .iter()
        .map(|id| LandingSource::Platform(*id))
        .chain(own.iter().map(|id| LandingSource::Own(*id)))
        .collect();
    if pages.is_empty() {
        vec![LandingSource::Default]
    } else {
        pages
    }
}

/// The generic template of a card; `None` for cards with their own model.
pub fn template(card: AuditCard) -> Option<&'static [Section]> {
    match card {
        AuditCard::About => Some(ABOUT),
        AuditCard::Contacts => Some(CONTACTS),
        AuditCard::LegalOffer => Some(OFFER),
        AuditCard::LegalReturns => Some(RETURNS),
        AuditCard::Privacy => Some(PRIVACY),
        AuditCard::DataConsent => Some(DATA_CONSENT),
        AuditCard::LegalUserAgreement => Some(USER_AGREEMENT),
        AuditCard::ThankYou => Some(THANK_YOU),
        AuditCard::NotFound => Some(NOT_FOUND),
        _ => None,
    }
}

/// Legal pages (`GATE1_LEGAL_EDITOR`): each section has «Нужна ли секция», «Результат секции», «Доказательство»;
/// the page has «Финальный CTA» and the Gate 0 legal rule.
pub fn legal(card: AuditCard) -> bool {
    matches!(
        card,
        AuditCard::Contacts
            | AuditCard::LegalOffer
            | AuditCard::LegalReturns
            | AuditCard::Privacy
            | AuditCard::DataConsent
            | AuditCard::LegalUserAgreement
    )
}

/// «Финальный CTA» stays on the legal pages built on an existing template («Контакты», «Политика»).
pub fn final_cta(card: AuditCard) -> bool {
    matches!(card, AuditCard::Contacts | AuditCard::Privacy)
}

/// Section suffixes of a legal page: `<section>__mode`, `__result`, `__proof`.
pub const MODE: &str = "__mode";
pub const RESULT: &str = "__result";
pub const PROOF: &str = "__proof";
/// «Нужен ли финальный CTA» and «Текст финального CTA».
pub const CTA_MODE: &str = "cta_mode";
pub const FINAL_CTA: &str = "final_cta";

/// «Заголовок и описание страницы» and «SEO-сниппет» of every page.
pub const SETTINGS: [&str; 5] = [
    "page_title",
    "page_description",
    "seo_title",
    "seo_description",
    "seo_keywords",
];

/// «Заголовок и описание страницы» and «SEO-сниппет» as sections (after the template's).
pub const SETTINGS_SECTIONS: [Section; 2] = [
    Section {
        key: "page_heading",
        fields: &["page_title", "page_description"],
    },
    Section {
        key: "seo",
        fields: &["seo_title", "seo_description", "seo_keywords"],
    },
];

/// Values of the per-field select «Статус элемента».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldFlag {
    /// «Работает».
    Works,
    /// «Требует улучшения» — keeps the text and adds «Вариант улучшения».
    NeedsImprovement,
    /// «Не работает» — the field holds the plan.
    Broken,
    /// «Отсутствует» — the field holds the plan.
    Missing,
    /// «Не требуется».
    NotNeeded,
}

impl FieldFlag {
    pub const ALL: [FieldFlag; 5] = [
        FieldFlag::Works,
        FieldFlag::NeedsImprovement,
        FieldFlag::Broken,
        FieldFlag::Missing,
        FieldFlag::NotNeeded,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FieldFlag::Works => "works",
            FieldFlag::NeedsImprovement => "needs_improvement",
            FieldFlag::Broken => "broken",
            FieldFlag::Missing => "missing",
            FieldFlag::NotNeeded => "not_needed",
        }
    }

    pub fn from_key(key: &str) -> Option<FieldFlag> {
        FieldFlag::ALL.into_iter().find(|f| f.key() == key)
    }

    /// «Не работает» / «Отсутствует»: the field shows the note in place of the text.
    pub fn inline(self) -> bool {
        matches!(self, FieldFlag::Broken | FieldFlag::Missing)
    }
}

/// Suffix of a field's flag («Статус элемента») and of its note («Вариант улучшения»).
pub const FLAG: &str = "__flag";
pub const NOTE: &str = "__flagNote";

fn fields(card: AuditCard) -> impl Iterator<Item = &'static str> {
    template(card)
        .unwrap_or_default()
        .iter()
        .flat_map(|s| s.fields.iter().copied())
}

/// A key the card's page accepts: a text, its flag or its note; on a legal page also the section mode, result
/// and proof (with flags) and the final CTA.
pub fn valid_key(card: AuditCard, key: &str) -> bool {
    let Some(sections) = template(card) else {
        return false;
    };
    let base = key
        .strip_suffix(FLAG)
        .or_else(|| key.strip_suffix(NOTE))
        .unwrap_or(key);
    if SETTINGS.contains(&key) || fields(card).any(|f| f == base) {
        return true;
    }
    if !legal(card) {
        return false;
    }
    if card == AuditCard::DataConsent && (key == FORMS_ZONE || form_cell(key).is_some()) {
        return true;
    }
    let section_of = |suffix: &str, k: &str| {
        k.strip_suffix(suffix)
            .is_some_and(|s| sections.iter().any(|x| x.key == s))
    };
    (final_cta(card) && (key == CTA_MODE || base == FINAL_CTA))
        || section_of(MODE, key)
        || section_of(RESULT, base)
        || section_of(PROOF, base)
}

/// «Проверка согласия в формах» of «Согласие» (`CONSENT_V130_PLACES`): the places a form may collect data.
pub const FORM_PLACES: [&str; 10] = [
    "home", "service", "landing", "product", "cart", "contacts", "footer", "popup", "auth", "other",
];
/// Its columns: ПДн, Политика, Реклама, Статус, Источник.
pub const FORM_COLUMNS: [&str; 5] = ["pdn", "policy", "ad", "status", "evidence"];
/// «Правовая зона» of the table.
pub const FORMS_ZONE: &str = "forms_zone";

/// The (place, column) of a table key `forms_<place>_<column>`.
fn form_cell(key: &str) -> Option<(&str, &str)> {
    let rest = key.strip_prefix("forms_")?;
    let (place, col) = rest.rsplit_once('_')?;
    (FORM_PLACES.contains(&place) && FORM_COLUMNS.contains(&col)).then_some((place, col))
}

/// `Err` when a flag or a mode gets an unknown value ("" clears a flag).
pub fn check_value(key: &str, value: &str) -> Result<(), &'static str> {
    let allowed: Option<&[&str]> = if key == FORMS_ZONE {
        Some(&["", "ru", "eu", "ru_eu"])
    } else {
        match form_cell(key).map(|(_, c)| c) {
            Some("pdn" | "policy" | "ad") => Some(&["", "yes", "no", "not_required"]),
            _ => None,
        }
    };
    if allowed.is_some_and(|a| !a.contains(&value)) {
        return Err("Выберите значение из списка.");
    }
    let status = form_cell(key).is_some_and(|(_, c)| c == "status");
    if (key.ends_with(FLAG) || status) && !value.is_empty() && FieldFlag::from_key(value).is_none()
    {
        Err("Выберите статус из списка.")
    } else if (key.ends_with(MODE) || key == CTA_MODE) && !["needed", "not_needed"].contains(&value)
    {
        Err("Выберите значение из списка.")
    } else {
        Ok(())
    }
}

/// Stored values after a flag change (`g1PreserveFlagTextOnStatusChange`): leaving «Не работает» /
/// «Отсутствует» keeps the visible note as the text; entering them copies the text into the empty note.
pub fn flag_change(
    fields: &BTreeMap<String, String>,
    field: &str,
    next: &str,
) -> Vec<(String, String)> {
    let get = |k: String| fields.get(&k).cloned().unwrap_or_default();
    let previous = FieldFlag::from_key(&get(format!("{field}{FLAG}")));
    let next_flag = FieldFlag::from_key(next);
    let mut source = get(field.to_owned());
    let note = get(format!("{field}{NOTE}"));
    let mut out = Vec::new();
    if previous.is_some_and(FieldFlag::inline) && !note.trim().is_empty() {
        source = note.clone();
        out.push((field.to_owned(), source.clone()));
    }
    if next_flag.is_some_and(FieldFlag::inline)
        && note.trim().is_empty()
        && !source.trim().is_empty()
    {
        out.push((format!("{field}{NOTE}"), source));
    }
    out.push((format!("{field}{FLAG}"), next.to_owned()));
    out
}

/// docs «Common page model · section status»: its texts all filled → ready, some → in progress (flags do not count).
pub fn section_status(section: &Section, fields: &BTreeMap<String, String>) -> BlockStatus {
    let n = section
        .fields
        .iter()
        .filter(|k| fields.get(**k).is_some_and(|v| !v.trim().is_empty()))
        .count();
    if n == 0 {
        BlockStatus::NotStarted
    } else if n == section.fields.len() {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

fn has(fields: &BTreeMap<String, String>, key: &str) -> bool {
    fields.get(key).is_some_and(|v| !v.trim().is_empty())
}

/// «Нужна ли секция» = «Не нужна» on a legal page.
pub fn section_off(section: &Section, fields: &BTreeMap<String, String>) -> bool {
    fields
        .get(&format!("{}{MODE}", section.key))
        .map(String::as_str)
        == Some("not_needed")
}

/// docs «Common page model · legal section status» (`v22SectionStatus`): «Не нужна» → ready; else its texts,
/// «Результат секции» and «Доказательство» all filled → ready, some → in progress.
pub fn legal_section_status(section: &Section, fields: &BTreeMap<String, String>) -> BlockStatus {
    if section_off(section, fields) {
        return BlockStatus::Ready;
    }
    let checks: Vec<bool> = section
        .fields
        .iter()
        .map(|k| has(fields, k))
        .chain([
            has(fields, &format!("{}{RESULT}", section.key)),
            has(fields, &format!("{}{PROOF}", section.key)),
        ])
        .collect();
    match checks.iter().filter(|c| **c).count() {
        0 => BlockStatus::NotStarted,
        n if n == checks.len() => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

/// «Финальный CTA»: «Не нужен» or a filled text → ready.
pub fn cta_status(fields: &BTreeMap<String, String>) -> BlockStatus {
    if fields.get(CTA_MODE).map(String::as_str) == Some("not_needed") || has(fields, FINAL_CTA) {
        BlockStatus::Ready
    } else {
        BlockStatus::NotStarted
    }
}

/// The Gate 0 legal rules of a legal card (`g1LegalAuditRules`) as the card status needs them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    Required,
    NotRequired,
    Unknown,
}

/// «Не учитывать» is locked while a rule is required or unknown.
pub fn exclusion_locked(rules: &[Rule]) -> bool {
    rules
        .iter()
        .any(|r| matches!(r, Rule::Required | Rule::Unknown))
}

/// docs «Common page model · legal card status» (`recalculateStatusForCard` v631): every rule «Не требуется» →
/// «Не учитывается» (not on «Контакты», `auto_exclude` false); an unknown rule → «В работе» (pill «Нужно
/// уточнить»); «Реализовано» → ready; «Не учитывать» counts only when no rule is required or unknown; a required
/// rule never leaves the card «Не учитывается».
pub fn legal_card_status(
    page: BlockStatus,
    decision: Option<Decision>,
    rules: &[Rule],
    auto_exclude: bool,
) -> BlockStatus {
    if auto_exclude && !rules.is_empty() && rules.iter().all(|r| *r == Rule::NotRequired) {
        return BlockStatus::NotRequired;
    }
    if rules.contains(&Rule::Unknown) {
        return BlockStatus::InProgress;
    }
    let status = match decision {
        Some(Decision::Implemented) => BlockStatus::Ready,
        Some(Decision::Excluded) if !exclusion_locked(rules) => BlockStatus::NotRequired,
        _ => page,
    };
    if status == BlockStatus::NotRequired && rules.contains(&Rule::Required) {
        BlockStatus::InProgress
    } else {
        status
    }
}

/// The rule «Реализовано» was confirmed against (`guruSiteRulesConfirmationKey`): site functions, placement and a
/// plain https URL; empty when the rules are not required on a page of their own or the URL is not such a link.
pub fn agreement_key(functions: &str, row: &LegalRow) -> String {
    let url = row.url.trim();
    let authority = url
        .strip_prefix("https://")
        .map(|r| r.split(['/', '?', '#']).next().unwrap_or(""));
    match authority {
        Some(a) if agreement_on_page(row) && !a.is_empty() && !a.contains('@') => {
            format!("{functions}|page|{url}")
        }
        _ => String::new(),
    }
}

/// Stored with «Реализовано» on «Пользовательское соглашение»: the rule it confirmed.
pub const AGREEMENT_KEY: &str = "agreement_key";

/// The site rules are required on a page of their own.
fn agreement_on_page(row: &LegalRow) -> bool {
    row.decision == PlatformDecision::Required && row.label == LegalLabel::RulesRequired
}

/// docs «Legal page cards · Пользовательское соглашение»: the rules not required on a page of their own →
/// «Не учитывается» (the pill reads the Gate 0 label); else a URL and a still valid «Реализовано» → ready, a URL →
/// in progress, none → not started.
pub fn agreement_status(row: &LegalRow, confirmed: bool) -> BlockStatus {
    if !agreement_on_page(row) {
        BlockStatus::NotRequired
    } else if row.url.trim().is_empty() {
        BlockStatus::NotStarted
    } else if confirmed {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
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

    #[test]
    fn site_audit_generic_keys() {
        assert!(valid_key(AuditCard::About, "about_team"));
        assert!(valid_key(AuditCard::About, "h1__flag"));
        assert!(valid_key(AuditCard::About, "about_team__flagNote"));
        assert!(valid_key(AuditCard::About, "seo_title"));
        assert!(!valid_key(AuditCard::About, "nope"));
        assert!(valid_key(AuditCard::ThankYou, "thankyou_goal__flag"));
        assert!(valid_key(AuditCard::NotFound, "notfound_top_links"));
        assert!(!valid_key(AuditCard::ThankYou, "notfound_search"));
        assert!(!valid_key(AuditCard::NotFound, "notfound_exit__mode"));
        assert!(
            valid_landing_key("landing_faq__flagNote")
                && valid_landing_key("landing_final_cta_alt")
        );
        assert!(valid_landing_key("seo_title") && valid_landing_key("h1__flag"));
        assert!(valid_service_key("service_faq__flag") && valid_service_key("seo_title"));
        assert!(valid_service_key("h1") && valid_service_key("service_other_services__flagNote"));
        assert!(!valid_service_key("landing_faq") && !valid_service_key("service_faq__mode"));
        assert_eq!(SERVICE.len(), 9);
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        assert_eq!(landing_pages(&[], &[]), vec![LandingSource::Default]);
        assert_eq!(
            landing_pages(&[a], &[b]),
            vec![LandingSource::Platform(a), LandingSource::Own(b)]
        );
        assert!(!valid_landing_key("landing_hero__mode") && !valid_key(AuditCard::Landing, "h1"));
        assert!(!valid_key(AuditCard::Home, "about_team"));
        assert!(check_value("h1__flag", "broken").is_ok());
        assert!(check_value("h1__flag", "").is_ok());
        assert!(check_value("h1__flag", "x").is_err());
    }

    #[test]
    fn site_audit_generic_section_status() {
        let s = &ABOUT[0];
        assert_eq!(section_status(s, &map(&[])), BlockStatus::NotStarted);
        assert_eq!(
            section_status(s, &map(&[("h1", "Миссия")])),
            BlockStatus::InProgress
        );
        let all = map(&[
            ("h1", "a"),
            ("about_hero_photo", "b"),
            ("about_factoids", "c"),
        ]);
        assert_eq!(section_status(s, &all), BlockStatus::Ready);
    }

    #[test]
    fn site_audit_generic_legal_keys() {
        assert!(valid_key(AuditCard::Contacts, "contacts_phone"));
        assert!(valid_key(AuditCard::Contacts, "contacts_map__mode"));
        assert!(valid_key(AuditCard::Contacts, "contacts_map__result__flag"));
        assert!(valid_key(AuditCard::Contacts, "contacts_hero__proof"));
        assert!(valid_key(AuditCard::Contacts, "final_cta__flagNote"));
        assert!(valid_key(AuditCard::Contacts, "cta_mode"));
        assert!(!valid_key(AuditCard::About, "about_hero__mode"));
        assert!(!valid_key(AuditCard::Contacts, "nope__mode"));
        assert!(check_value("contacts_map__mode", "x").is_err());
        assert!(check_value("cta_mode", "not_needed").is_ok());
    }

    #[test]
    fn site_audit_generic_legal_section_status() {
        let s = &CONTACTS[0];
        assert_eq!(legal_section_status(s, &map(&[])), BlockStatus::NotStarted);
        let texts = map(&[("h1", "Контакты"), ("contacts_intro", "Как связаться")]);
        assert_eq!(legal_section_status(s, &texts), BlockStatus::InProgress);
        let all = map(&[
            ("h1", "Контакты"),
            ("contacts_intro", "Как связаться"),
            ("contacts_hero__result", "Проверено"),
            ("contacts_hero__proof", "https://a.ru"),
        ]);
        assert_eq!(legal_section_status(s, &all), BlockStatus::Ready);
        let off = map(&[("contacts_hero__mode", "not_needed")]);
        assert_eq!(legal_section_status(s, &off), BlockStatus::Ready);
        assert_eq!(cta_status(&map(&[])), BlockStatus::NotStarted);
        assert_eq!(
            cta_status(&map(&[("cta_mode", "not_needed")])),
            BlockStatus::Ready
        );
    }

    #[test]
    fn site_audit_generic_legal_card_status() {
        use BlockStatus::*;
        let unknown = [Rule::Unknown];
        assert_eq!(
            legal_card_status(Ready, Some(Decision::Implemented), &unknown, false),
            InProgress
        );
        assert_eq!(
            legal_card_status(
                NotStarted,
                Some(Decision::Implemented),
                &[Rule::Required],
                false
            ),
            Ready
        );
        assert_eq!(
            legal_card_status(
                NotStarted,
                Some(Decision::Excluded),
                &[Rule::Required],
                false
            ),
            NotStarted
        );
        assert_eq!(
            legal_card_status(NotRequired, None, &[Rule::Required], false),
            InProgress
        );
        assert_eq!(
            legal_card_status(
                NotStarted,
                Some(Decision::Excluded),
                &[Rule::NotRequired],
                false
            ),
            NotRequired
        );
        assert!(exclusion_locked(&unknown) && !exclusion_locked(&[Rule::NotRequired]));
        // Other legal cards drop out when every rule is «Не требуется»; «Контакты» does not.
        let none = [Rule::NotRequired];
        assert_eq!(
            legal_card_status(NotStarted, None, &none, true),
            NotRequired
        );
        assert_eq!(
            legal_card_status(NotStarted, None, &none, false),
            NotStarted
        );
        assert!(valid_key(AuditCard::LegalOffer, "offer_site_rules__mode"));
        assert!(valid_key(AuditCard::Privacy, "policy_who"));
        assert!(final_cta(AuditCard::Privacy) && !final_cta(AuditCard::DataConsent));
        assert!(!valid_key(AuditCard::LegalReturns, "cta_mode"));
        assert!(valid_key(AuditCard::DataConsent, "forms_cart_pdn"));
        assert!(valid_key(AuditCard::DataConsent, "forms_zone"));
        assert!(!valid_key(AuditCard::Privacy, "forms_cart_pdn"));
        assert!(!valid_key(AuditCard::DataConsent, "forms_nowhere_pdn"));
        assert!(check_value("forms_cart_pdn", "maybe").is_err());
        assert!(check_value("forms_cart_status", "works").is_ok());
        assert!(check_value("forms_cart_status", "x").is_err());
        assert!(check_value("forms_zone", "eu").is_ok());
        assert!(check_value("forms_cart_evidence", "скрин").is_ok());
        // Пользовательское соглашение.
        let mut ua = crate::platform::legal_rows(&Default::default(), &BTreeMap::new())
            .into_iter()
            .find(|r| r.page == crate::platform::LegalPage::UserAgreement)
            .unwrap();
        assert_eq!(agreement_status(&ua, true), NotRequired);
        assert_eq!(agreement_key("info", &ua), "");
        ua.decision = PlatformDecision::Required;
        ua.label = LegalLabel::RulesRequired;
        assert_eq!(agreement_status(&ua, true), NotStarted);
        ua.url = "https://a.ru/rules".into();
        assert_eq!(agreement_status(&ua, false), InProgress);
        assert_eq!(agreement_status(&ua, true), Ready);
        assert_eq!(agreement_key("info", &ua), "info|page|https://a.ru/rules");
        ua.url = "https://u:p@a.ru/rules".into();
        assert_eq!(agreement_key("info", &ua), "");
    }

    #[test]
    fn site_audit_generic_flag_change() {
        // Entering «Отсутствует» copies the text into the note.
        let out = flag_change(&map(&[("h1", "Текст")]), "h1", "missing");
        assert_eq!(
            out,
            [
                ("h1__flagNote".into(), "Текст".into()),
                ("h1__flag".into(), "missing".into())
            ]
        );
        // Leaving it keeps the note as the text.
        let f = map(&[
            ("h1", "old"),
            ("h1__flag", "broken"),
            ("h1__flagNote", "План"),
        ]);
        let out = flag_change(&f, "h1", "works");
        assert_eq!(
            out,
            [
                ("h1".into(), "План".into()),
                ("h1__flag".into(), "works".into())
            ]
        );
    }
}
