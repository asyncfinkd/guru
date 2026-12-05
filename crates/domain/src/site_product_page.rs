//! «Карточка товара · Продукт/Услуга» of Gate 1 (legacy `card-24`, `productCardSectionsV253` v2.3.31 layout):
//! one page per product, created by «+ Добавить содержимое». docs/domain/01-gates-0-2.md «Карточка товара».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::catalog::Continuum;
use crate::gate0::BlockStatus;
use crate::site_audit::Decision;
use crate::site_audit_generic::SETTINGS;

/// The counted sections in live order (`GOAT_PRODUCT_COUNTED_SECTIONS_V553`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductPageSection)]
pub enum Section {
    /// «1. Герой товара» (ST210).
    Hero,
    /// «2. Галерея изделия» (GL17).
    Gallery,
    /// «3. Доставка / оплата / гарантия» (SV501).
    Delivery,
    /// «4. Смысл товара» (TE205+BF101).
    Meaning,
    /// «5. Как создаётся» (VD04).
    Creation,
    /// «6. Отзывы» (TS203).
    Reviews,
    /// «7. Финальный CTA» (BF302 + BF502N).
    FinalCta,
    /// «8. Похожие изделия» (ST340).
    Related,
    /// «Семантика страницы».
    PageSemantics,
    /// «Заголовок и описание страницы».
    PageHeading,
    /// «SEO-сниппет».
    Seo,
}

impl Section {
    pub const ALL: [Section; 11] = [
        Section::Hero,
        Section::Gallery,
        Section::Delivery,
        Section::Meaning,
        Section::Creation,
        Section::Reviews,
        Section::FinalCta,
        Section::Related,
        Section::PageSemantics,
        Section::PageHeading,
        Section::Seo,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Section::Hero => "hero",
            Section::Gallery => "gallery",
            Section::Delivery => "delivery",
            Section::Meaning => "meaning",
            Section::Creation => "creation",
            Section::Reviews => "reviews",
            Section::FinalCta => "final_cta",
            Section::Related => "related",
            Section::PageSemantics => "page_semantics",
            Section::PageHeading => "page_heading",
            Section::Seo => "seo",
        }
    }

    pub fn from_key(key: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|s| s.key() == key)
    }

    /// The template's Tilda codes («не блок Tilda» sections have none).
    pub fn tilda(self) -> &'static str {
        match self {
            Section::Hero => "ST210",
            Section::Gallery => "GL17",
            Section::Delivery => "SV501",
            Section::Meaning => "TE205+BF101",
            Section::Creation => "VD04",
            Section::Reviews => "TS203",
            Section::FinalCta => "BF302 + BF502N",
            Section::Related => "ST340",
            Section::PageSemantics | Section::PageHeading | Section::Seo => "",
        }
    }
}

/// Text keys of the page (legacy `contextFields` and row fields, renamed).
pub const FIELDS: &[&str] = &[
    // 1. Герой товара: H1, Цена, CTA (two buttons), Краткое описание.
    "h1",
    "price",
    "button_primary",
    "button_secondary",
    "short_description",
    // 3. Доставка / оплата / гарантия.
    "delivery_title",
    "delivery_description",
    // 4. Смысл товара.
    "meaning_title",
    "meaning_text",
    "meaning_button",
    // 5. Как создаётся.
    "creation",
    // 6. Отзывы: H2 and «Есть отзывы/кейсы».
    "reviews_title",
    REVIEWS_HAS_CASES,
    // 7. Финальный CTA.
    "final_heading",
    "final_cta_description",
    "final_cta_name",
    "final_cta_phone",
    "final_cta_topic",
    "final_cta_consent",
    "final_cta_consent_link",
    "final_cta_button",
    "final_cta_destination",
];

/// «Есть отзывы/кейсы»: `yes`, `no` or empty («Не указано»).
pub const REVIEWS_HAS_CASES: &str = "reviews_has_cases";

/// docs «Карточка товара · which products» (`gate1LandingPreferredKindV235`): goods («Чистый продукт», «Продукт
/// с сервисом») and products without a continuum get «Карточка товара»; services get «Страница услуги».
pub fn has_product_card(continuum: Option<Continuum>) -> bool {
    matches!(
        continuum,
        None | Some(Continuum::PureProduct | Continuum::ProductWithService)
    )
}

/// A text key of the page: a section text or a page setting.
pub fn valid_key(key: &str) -> bool {
    FIELDS.contains(&key) || SETTINGS.contains(&key)
}

/// A value the key accepts.
pub fn valid_value(key: &str, value: &str) -> bool {
    key != REVIEWS_HAS_CASES || ["", "yes", "no"].contains(&value)
}

/// What a new page starts with (`goatProductCardMigrateRowV514`). The `final_cta_*` keys (not the heading) are CTA
/// fields, so they get the product CTA picker like legacy `productFinalCta*` (`guruStrategicCtaIsPageKeyV1`).
pub const NEW_PAGE: [(&str, &str); 2] = [
    ("final_cta_button", "Отправить заявку"),
    ("final_cta_destination", "Попап BF502N с формой"),
];

/// Shown when the hero buttons are empty (`goatProductCardHeroCtaV515`).
pub const BUTTON_PRIMARY: &str = "Оформить заказ";
pub const BUTTON_SECONDARY: &str = "Задать вопрос";

/// The final CTA preview's texts when a field is empty (`GOAT_PRODUCT_FINAL_CTA_DEFAULTS_V552`).
pub const FINAL_DEFAULTS: [(&str, &str); 8] = [
    ("final_heading", "Обсудить детали"),
    (
        "final_cta_description",
        "Оставьте контакты и тему обращения. Мы ответим, уточним детали и подскажем подходящий вариант.",
    ),
    ("final_cta_name", "Ваше имя"),
    ("final_cta_phone", "Ваш телефон"),
    ("final_cta_topic", "Тема обращения"),
    (
        "final_cta_consent",
        "Я согласен(на) на обработку персональных данных",
    ),
    (
        "final_cta_consent_link",
        "Согласие на обработку персональных данных",
    ),
    ("final_cta_button", "Отправить заявку"),
];

/// What the page shows for an empty text: the hero buttons and the final CTA form.
pub fn defaults() -> BTreeMap<String, String> {
    [
        ("button_primary", BUTTON_PRIMARY),
        ("button_secondary", BUTTON_SECONDARY),
    ]
    .into_iter()
    .chain(FINAL_DEFAULTS)
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect()
}

/// docs «Карточка товара · texts from the catalog» (`guruProductHeroFieldValueV1`): an empty H1 shows the product
/// name and an empty «Краткое описание» the approved product description; resolved on read, never stored.
pub fn resolve_fields(
    stored: &BTreeMap<String, String>,
    name: &str,
    approved: Option<&str>,
) -> BTreeMap<String, String> {
    let mut fields = stored.clone();
    let mut inherit = |key: &str, value: Option<&str>| {
        let empty = fields.get(key).is_none_or(|v| v.trim().is_empty());
        if let Some(value) = value.filter(|v| empty && !v.trim().is_empty()) {
            fields.insert(key.to_owned(), value.to_owned());
        }
    };
    inherit("h1", Some(name));
    inherit("short_description", approved);
    fields
}

/// docs «Карточка товара · status» (`goatProductCardStatusV514`): «Не учитывать» → not counted, «Реализовано» →
/// ready, otherwise in progress — whatever is typed.
pub fn section_status(decision: Option<Decision>) -> BlockStatus {
    match decision {
        Some(Decision::Excluded) => BlockStatus::NotRequired,
        Some(Decision::Implemented) => BlockStatus::Ready,
        None => BlockStatus::InProgress,
    }
}

/// The card: «Не начато» without a page; ready when every counted section is; not counted when none is.
pub fn card_status(decisions: Option<&BTreeMap<Section, Decision>>) -> BlockStatus {
    let Some(decisions) = decisions else {
        return BlockStatus::NotStarted;
    };
    let counted: Vec<BlockStatus> = Section::ALL
        .iter()
        .map(|s| section_status(decisions.get(s).copied()))
        .filter(|s| *s != BlockStatus::NotRequired)
        .collect();
    if counted.is_empty() {
        BlockStatus::NotRequired
    } else if counted.iter().all(|s| *s == BlockStatus::Ready) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// A link of «Текст пути» (`goatProductBreadcrumbHrefV549`): an http(s) URL as is, a site path joined to the
/// «Главная» URL; anything else is shown without a link.
pub fn breadcrumb_href(value: &str, home: &str) -> Option<String> {
    let value = value.trim();
    if value.starts_with('/') {
        if value.len() < 2 || value.starts_with("//") {
            return None;
        }
        let home = url::Url::parse(home.trim()).ok()?;
        return ["http", "https"]
            .contains(&home.scheme())
            .then(|| home.join(value).ok().map(String::from))
            .flatten();
    }
    let url = url::Url::parse(value).ok()?;
    ["http", "https"]
        .contains(&url.scheme())
        .then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn texts_from_the_catalog() {
        let resolved = resolve_fields(
            &map(&[("price", "500 ₽")]),
            "Маргарита",
            Some("Тонкое тесто"),
        );
        assert_eq!(resolved["h1"], "Маргарита");
        assert_eq!(resolved["short_description"], "Тонкое тесто");
        let own = resolve_fields(
            &map(&[("h1", "Пицца Маргарита"), ("short_description", " ")]),
            "Маргарита",
            None,
        );
        assert_eq!(own["h1"], "Пицца Маргарита");
        assert_eq!(own["short_description"], " ");
    }

    #[test]
    fn status() {
        assert_eq!(section_status(None), BlockStatus::InProgress);
        assert_eq!(
            section_status(Some(Decision::Implemented)),
            BlockStatus::Ready
        );
        assert_eq!(
            section_status(Some(Decision::Excluded)),
            BlockStatus::NotRequired
        );
        assert_eq!(card_status(None), BlockStatus::NotStarted);
        let mut decisions = BTreeMap::new();
        assert_eq!(card_status(Some(&decisions)), BlockStatus::InProgress);
        for (i, s) in Section::ALL.into_iter().enumerate() {
            decisions.insert(
                s,
                if i % 2 == 0 {
                    Decision::Implemented
                } else {
                    Decision::Excluded
                },
            );
        }
        assert_eq!(card_status(Some(&decisions)), BlockStatus::Ready);
        for s in Section::ALL {
            decisions.insert(s, Decision::Excluded);
        }
        assert_eq!(card_status(Some(&decisions)), BlockStatus::NotRequired);
    }

    #[test]
    fn which_products() {
        assert!(has_product_card(None) && has_product_card(Some(Continuum::ProductWithService)));
        assert!(
            !has_product_card(Some(Continuum::Hybrid))
                && !has_product_card(Some(Continuum::PureService))
        );
    }

    #[test]
    fn keys() {
        assert!(valid_key("h1") && valid_key("seo_keywords") && !valid_key("name"));
        assert!(valid_value(REVIEWS_HAS_CASES, "yes") && !valid_value(REVIEWS_HAS_CASES, "maybe"));
        assert_eq!(Section::from_key("final_cta"), Some(Section::FinalCta));
        assert_eq!(Section::FinalCta.tilda(), "BF302 + BF502N");
    }

    #[test]
    fn path_links() {
        let home = "https://pizza.ru/";
        assert_eq!(
            breadcrumb_href("/catalog", home).as_deref(),
            Some("https://pizza.ru/catalog")
        );
        assert_eq!(
            breadcrumb_href("https://pizza.ru/a", "").as_deref(),
            Some("https://pizza.ru/a")
        );
        assert_eq!(breadcrumb_href("/catalog", ""), None);
        assert_eq!(breadcrumb_href("//x.ru", home), None);
        assert_eq!(breadcrumb_href("catalog", home), None);
    }
}
