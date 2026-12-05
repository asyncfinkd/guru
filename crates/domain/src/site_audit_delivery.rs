//! «Доставка / гарантии · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md
//! «Доставка / гарантии · Компания»; legacy `guruDeliverySectionsV1`, `guruDeliveryContentV1`, `guruDeliveryAudit`).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::gate0::BlockStatus;
use crate::platform::{Decision as Rule, LegalPage, LegalRow};
use crate::site_audit::Decision;

/// A section of the page and its texts (all required for its status).
pub struct Section {
    pub key: &'static str,
    pub fields: &'static [&'static str],
}

pub const SECTIONS: [Section; 6] = [
    Section {
        key: "hero",
        fields: &["h1", "delivery_intro"],
    },
    Section {
        key: "service",
        fields: &[
            "delivery_geography",
            "delivery_formats",
            "delivery_timing",
            "delivery_cost",
            "delivery_receipt",
        ],
    },
    Section {
        key: "payment",
        fields: &[
            "delivery_payment",
            "delivery_payment_moment",
            "delivery_confirmation",
        ],
    },
    Section {
        key: "returns",
        fields: &[
            "delivery_cancellation",
            "delivery_return_good",
            "delivery_return_defect",
            "delivery_return_procedure",
            "delivery_return_transfer",
        ],
    },
    Section {
        key: "guarantees",
        fields: &[
            "delivery_guarantees",
            "delivery_defect_review",
            "delivery_buyer_rights",
            "delivery_claims",
        ],
    },
    Section {
        key: "contacts",
        fields: &["delivery_contact_intro"],
    },
];

/// «Заголовок и описание страницы» and «SEO-сниппет».
pub const SETTINGS: [&str; 5] = [
    "page_title",
    "page_description",
    "seo_title",
    "seo_description",
    "seo_keywords",
];

/// Gate 0 rows shown on this card (`GURU_LEGAL_ROWS` → `card-28`).
pub const RULES: [LegalPage; 2] = [LegalPage::Delivery, LegalPage::Payment];

pub fn valid_key(key: &str) -> bool {
    SETTINGS.contains(&key) || SECTIONS.iter().any(|s| s.fields.contains(&key))
}

fn filled(fields: &BTreeMap<String, String>, key: &str) -> bool {
    fields.get(key).is_some_and(|v| !v.trim().is_empty())
}

/// What decides which sections apply: the Gate 0 rows and whether only services are sold.
pub struct Applicability<'a> {
    pub rows: &'a [LegalRow],
    pub services_sale: bool,
}

impl Applicability<'_> {
    fn row(&self, page: LegalPage) -> Option<&LegalRow> {
        self.rows.iter().find(|r| r.page == page)
    }

    /// `guruDeliveryContentV1 · active`: delivery, payment and returns follow their Gate 0 row (returns for
    /// services only drop out); guarantees drop out when only services are sold.
    pub fn active(&self, section: &Section) -> bool {
        let page = match section.key {
            "service" => Some(LegalPage::Delivery),
            "payment" => Some(LegalPage::Payment),
            "returns" => Some(LegalPage::Returns),
            _ => None,
        };
        let rule = page.and_then(|p| self.row(p));
        !rule.is_some_and(|r| r.decision == Rule::NotRequired || r.services_only)
            && !(section.key == "guarantees" && self.services_sale)
    }
}

/// docs «Доставка / гарантии · section status»: not applicable → «Не требуется»; else its texts.
pub fn section_status(
    section: &Section,
    fields: &BTreeMap<String, String>,
    active: bool,
) -> BlockStatus {
    if !active {
        return BlockStatus::NotRequired;
    }
    match section.fields.iter().filter(|k| filled(fields, k)).count() {
        0 => BlockStatus::NotStarted,
        n if n == section.fields.len() => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

/// A site link the page may show (`guruSiteChromeValidUrlV497`): a site path or an http(s) address.
pub fn valid_url(value: &str) -> bool {
    let url = value.trim();
    if let Some(rest) = url.strip_prefix('/') {
        return !rest.is_empty() && !rest.starts_with('/');
    }
    ["http://", "https://"].iter().any(|p| {
        url.strip_prefix(p)
            .is_some_and(|h| h.chars().next().is_some_and(|c| c.is_alphanumeric()))
    })
}

/// The sentence of «Как считается статус».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Message {
    /// «По условиям проекта доставка и сведения об оплате в этом блоке не требуются.»
    NotRequired,
    /// «Уточните условия проекта, чтобы определить применимость доставки и оплаты.»
    Clarify,
    /// «Блок исключён вручную по результатам аудита.»
    Excluded,
    /// «Готово по отметке «Реализовано».»
    Implemented,
    /// «Укажите в Платформе адрес для «<page>».»
    Url { page: LegalPage },
    /// «Заполните «<field>».» (`seo_title` / `seo_description` read «SEO · Title» / «SEO · Description»).
    Fill { field: String },
    /// «Адреса и применимые поля модели заполнены. …»
    Ready,
}

/// Where «Как считается статус» links to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// «Открыть условия проекта в Gate 0».
    Terms,
    /// «Открыть поле URL в Gate 0».
    Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assessment {
    pub status: BlockStatus,
    pub message: Message,
    /// «Заполнено разделов: done из total.» over the applicable sections.
    pub done: usize,
    pub total: usize,
    pub target: Option<Target>,
}

/// docs «Доставка / гарантии · card status» (`guruDeliveryAudit`; CWV is not ported).
pub fn assess(
    fields: &BTreeMap<String, String>,
    applicability: &Applicability,
    decision: Option<Decision>,
) -> Assessment {
    let active: Vec<&Section> = SECTIONS
        .iter()
        .filter(|s| applicability.active(s))
        .collect();
    let done = active
        .iter()
        .filter(|s| section_status(s, fields, true) == BlockStatus::Ready)
        .count();
    let result = |status, message, target| Assessment {
        status,
        message,
        done,
        total: active.len(),
        target,
    };
    let rules: Vec<&LegalRow> = RULES.iter().filter_map(|p| applicability.row(*p)).collect();
    if !rules.is_empty() && rules.iter().all(|r| r.decision == Rule::NotRequired) {
        return result(
            BlockStatus::NotRequired,
            Message::NotRequired,
            Some(Target::Terms),
        );
    }
    if rules.iter().any(|r| r.decision == Rule::Unknown) {
        return result(
            BlockStatus::InProgress,
            Message::Clarify,
            Some(Target::Terms),
        );
    }
    match decision {
        // Every rule is required here, so «Не учитывать» never applies (legacy allows it only for
        // «review» / «not_required» rules).
        Some(Decision::Implemented) => {
            return result(BlockStatus::Ready, Message::Implemented, None);
        }
        Some(Decision::Excluded) if rules.iter().all(|r| r.decision == Rule::NotRequired) => {
            return result(BlockStatus::NotRequired, Message::Excluded, None);
        }
        _ => {}
    }
    let checks: Vec<&str> = active
        .iter()
        .flat_map(|s| s.fields.iter().copied())
        .chain(["seo_title", "seo_description"])
        .collect();
    let any = checks.iter().any(|k| filled(fields, k));
    let started = if any {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    };
    if let Some(r) = rules
        .iter()
        .find(|r| r.decision != Rule::NotRequired && !valid_url(&r.url))
    {
        return result(started, Message::Url { page: r.page }, Some(Target::Url));
    }
    match checks.iter().find(|k| !filled(fields, k)) {
        Some(k) => result(
            started,
            Message::Fill {
                field: (*k).to_owned(),
            },
            None,
        ),
        None => result(BlockStatus::Ready, Message::Ready, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::{LegalAnswers, legal_rows};

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }

    fn rows(decision: Rule, url: &str) -> Vec<LegalRow> {
        let mut rows = legal_rows(&LegalAnswers::default(), &BTreeMap::new());
        for r in &mut rows {
            r.decision = decision;
            r.url = url.into();
            r.services_only = false;
        }
        rows
    }

    #[test]
    fn site_audit_delivery_valid_url() {
        assert!(valid_url("/delivery") && valid_url("https://a.ru/d"));
        assert!(
            !valid_url("/")
                && !valid_url("//a.ru")
                && !valid_url("delivery")
                && !valid_url("https://")
        );
    }

    #[test]
    fn site_audit_delivery_active_sections() {
        let mut r = rows(Rule::Required, "/d");
        let a = Applicability {
            rows: &r,
            services_sale: true,
        };
        assert!(!a.active(&SECTIONS[4]) && a.active(&SECTIONS[3]));
        r.iter_mut()
            .find(|x| x.page == LegalPage::Returns)
            .unwrap()
            .services_only = true;
        let a = Applicability {
            rows: &r,
            services_sale: false,
        };
        assert!(!a.active(&SECTIONS[3]) && a.active(&SECTIONS[4]));
        assert_eq!(
            section_status(&SECTIONS[3], &map(&[]), false),
            BlockStatus::NotRequired
        );
    }

    #[test]
    fn site_audit_delivery_status() {
        let unknown = rows(Rule::Unknown, "");
        let a = Applicability {
            rows: &unknown,
            services_sale: false,
        };
        let s = assess(&map(&[]), &a, Some(Decision::Implemented));
        assert_eq!(
            (s.status, s.message, s.total),
            (BlockStatus::InProgress, Message::Clarify, 6)
        );

        let none = rows(Rule::NotRequired, "");
        let a = Applicability {
            rows: &none,
            services_sale: false,
        };
        let s = assess(&map(&[]), &a, None);
        assert_eq!((s.status, s.total), (BlockStatus::NotRequired, 3));

        let no_url = rows(Rule::Required, "");
        let a = Applicability {
            rows: &no_url,
            services_sale: false,
        };
        let s = assess(&map(&[("h1", "Доставка")]), &a, None);
        assert_eq!(s.status, BlockStatus::InProgress);
        assert_eq!(
            s.message,
            Message::Url {
                page: LegalPage::Delivery
            }
        );
        assert_eq!(
            assess(&map(&[]), &a, Some(Decision::Implemented)).status,
            BlockStatus::Ready
        );

        let ok = rows(Rule::Required, "/delivery");
        let a = Applicability {
            rows: &ok,
            services_sale: false,
        };
        let s = assess(&map(&[]), &a, None);
        assert_eq!(s.message, Message::Fill { field: "h1".into() });
        assert_eq!(s.status, BlockStatus::NotStarted);
        let mut all: Vec<(&str, &str)> = SECTIONS
            .iter()
            .flat_map(|s| s.fields.iter().map(|f| (*f, "x")))
            .collect();
        all.extend([("seo_title", "t"), ("seo_description", "d")]);
        let s = assess(&map(&all), &a, None);
        assert_eq!(
            (s.status, s.message, s.done),
            (BlockStatus::Ready, Message::Ready, 6)
        );
    }
}
