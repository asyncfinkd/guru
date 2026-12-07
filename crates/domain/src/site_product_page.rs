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

/// docs «Страница услуги · which products»: services («Гибрид», «Сервис с продуктом», «Чистый сервис») and
/// products without a continuum (legacy shows both cards when there is no preferred kind).
pub fn has_service_page(continuum: Option<Continuum>) -> bool {
    !matches!(
        continuum,
        Some(Continuum::PureProduct | Continuum::ProductWithService)
    )
}

/// docs «Семантика и спрос · → На страницу»: the one page of a product whose «Семантика страницы» the analysis
/// writes to. None while the continuum is unset (both pages are shown then, so the page is not decided).
pub fn semantics_page(continuum: Option<Continuum>) -> Option<CardKind> {
    let c = continuum?;
    Some(if has_product_card(Some(c)) {
        CardKind::ProductCard
    } else {
        CardKind::ServicePage
    })
}

/// The card-level decision of «Карточка товара» and «Страница услуги» (`G1_SITE_AUDIT_DECISION_IDS_V631`: one
/// «Реализовано» / «Не учитывать» per card, for every product), kept with the company cards' decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
#[schema(as = ProductCardKind)]
pub enum CardKind {
    /// «Карточка товара» (`card-24`).
    ProductCard,
    /// «Страница услуги» (`card-23`).
    ServicePage,
}

impl CardKind {
    /// The key in the card decisions.
    pub fn key(self) -> &'static str {
        match self {
            CardKind::ProductCard => "product-card",
            CardKind::ServicePage => "service-page",
        }
    }
}

/// A text key of the page: a section text or a page setting.
pub fn valid_key(key: &str) -> bool {
    FIELDS.contains(&key) || SETTINGS.contains(&key) || key == MEANING_PHOTO || review_key(key)
}

/// A value the key accepts.
pub fn valid_value(key: &str, value: &str) -> bool {
    key != REVIEWS_HAS_CASES || ["", "yes", "no"].contains(&value)
}

/// Photos of «Галерея изделия» (also the hero's main photo and thumbnails; `V22_PRODUCT_GALLERY_MAX_PHOTOS`).
pub const MAX_PHOTOS: usize = 4;
/// Conditions of «Доставка / оплата / гарантия».
pub const MAX_CONDITIONS: usize = 20;
/// Review cards of «Отзывы» (`goatProductCardMigrateRowV514` keeps at least three; there is no add).
pub const REVIEWS: usize = 3;
/// «Фото · Иллюстрация смысла товара».
pub const MEANING_PHOTO: &str = "meaning_photo";
/// The parts of a review card: `review_<1..3>_<part>`.
pub const REVIEW_PARTS: [&str; 4] = ["photo", "name", "caption", "text"];

/// A key that holds an uploaded image: «Смысл товара» and the review photos.
pub fn is_photo_key(key: &str) -> bool {
    key == MEANING_PHOTO || (key.starts_with("review_") && key.ends_with("_photo"))
}

fn review_key(key: &str) -> bool {
    key.strip_prefix("review_")
        .and_then(|rest| rest.split_once('_'))
        .is_some_and(|(n, part)| {
            n.parse::<usize>().is_ok_and(|n| (1..=REVIEWS).contains(&n))
                && REVIEW_PARTS.contains(&part)
        })
}

/// A condition of «Доставка / оплата / гарантия».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[schema(as = DeliveryCondition)]
pub struct Condition {
    pub id: uuid::Uuid,
    pub title: String,
    pub description: String,
}

impl Condition {
    pub fn filled(&self) -> bool {
        !self.title.trim().is_empty() || !self.description.trim().is_empty()
    }
}

/// docs «Галерея · photo names» (`guruMediaNormalizeNameV490`): a file named only by a UUID or a 32-digit hex id is
/// renamed «<product> — фото N<ext>», N the smallest number not used by the page's photos; other names are kept.
pub fn photo_name(original: &str, product: &str, used: &[String]) -> String {
    let stem = original.rsplit_once('.').map_or(original, |(s, _)| s);
    let hex = |s: &str| s.chars().all(|c| c.is_ascii_hexdigit());
    let opaque = (stem.len() == 32 && hex(stem))
        || (stem.len() == 36
            && stem.split('-').map(str::len).eq([8, 4, 4, 4, 12])
            && stem.split('-').all(hex));
    if !original.trim().is_empty() && !opaque {
        return original.to_owned();
    }
    let ext = original
        .rsplit_once('.')
        .map(|(_, e)| e)
        .filter(|e| (2..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .map_or(".webp".to_owned(), |e| format!(".{e}"));
    let label = if product.trim().is_empty() {
        "Товар"
    } else {
        product.trim()
    };
    let prefix = format!("{label} — фото ");
    let taken: Vec<u32> = used
        .iter()
        .filter_map(|n| n.strip_prefix(&prefix))
        .filter_map(|r| {
            r.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse()
                .ok()
        })
        .collect();
    let n = (1..).find(|n| !taken.contains(n)).unwrap_or(1);
    format!("{prefix}{n}{ext}")
}

/// docs «Галерея» (`v22ProductGalleryPhotos`): the main photo is the chosen one while it is in the list, else the
/// first.
pub fn main_photo<'a>(photos: &'a [String], chosen: &str) -> Option<&'a String> {
    photos.iter().find(|p| *p == chosen).or(photos.first())
}

/// A block «Скопировать из карточки» copies (`goatProductDeliveryCopyV550`, `goatProductMeaningCopyV560`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductPageCopyBlock)]
pub enum CopyBlock {
    Delivery,
    Meaning,
}

impl CopyBlock {
    /// The text keys copied.
    pub fn keys(self) -> &'static [&'static str] {
        match self {
            CopyBlock::Delivery => &["delivery_title", "delivery_description"],
            CopyBlock::Meaning => &[
                "meaning_title",
                "meaning_text",
                "meaning_button",
                MEANING_PHOTO,
            ],
        }
    }

    /// The page has something in the block: a source to offer, or a target to confirm replacing.
    pub fn has_content(self, fields: &BTreeMap<String, String>, conditions: &[Condition]) -> bool {
        self.keys()
            .iter()
            .any(|k| fields.get(*k).is_some_and(|v| !v.trim().is_empty()))
            || (self == CopyBlock::Delivery && conditions.iter().any(Condition::filled))
    }
}

/// The conditions a copy writes: the source's filled ones, or two empty ones when it has none.
pub fn copied_conditions(
    source: &[Condition],
    new_id: impl FnMut() -> uuid::Uuid,
) -> Vec<Condition> {
    let mut new_id = new_id;
    let filled: Vec<Condition> = source
        .iter()
        .filter(|c| c.filled())
        .map(|c| Condition {
            id: new_id(),
            ..c.clone()
        })
        .collect();
    if filled.is_empty() {
        new_conditions(new_id)
    } else {
        filled
    }
}

/// A new page's two empty conditions (`productCardEnsureDeliveryStructureV255`).
pub fn new_conditions(mut new_id: impl FnMut() -> uuid::Uuid) -> Vec<Condition> {
    (0..2)
        .map(|_| Condition {
            id: new_id(),
            title: String::new(),
            description: String::new(),
        })
        .collect()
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

    /// docs «Семантика и спрос · → На страницу».
    #[test]
    fn semantics_page_of_a_product() {
        assert_eq!(semantics_page(None), None);
        assert_eq!(
            semantics_page(Some(Continuum::PureProduct)),
            Some(CardKind::ProductCard)
        );
        assert_eq!(
            semantics_page(Some(Continuum::ProductWithService)),
            Some(CardKind::ProductCard)
        );
        for c in [
            Continuum::Hybrid,
            Continuum::ServiceWithProduct,
            Continuum::PureService,
        ] {
            assert_eq!(semantics_page(Some(c)), Some(CardKind::ServicePage));
        }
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
    fn photo_names() {
        let used = vec![
            "Маргарита — фото 1.webp".to_owned(),
            "Маргарита — фото 3.webp".to_owned(),
        ];
        assert_eq!(photo_name("pizza.jpg", "Маргарита", &used), "pizza.jpg");
        assert_eq!(
            photo_name("0123456789abcdef0123456789ABCDEF.png", "Маргарита", &used),
            "Маргарита — фото 2.png"
        );
        assert_eq!(
            photo_name("123e4567-e89b-12d3-a456-426614174000", "", &[]),
            "Товар — фото 1.webp"
        );
    }

    #[test]
    fn gallery_main() {
        let photos = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(main_photo(&photos, "b").map(String::as_str), Some("b"));
        assert_eq!(main_photo(&photos, "gone").map(String::as_str), Some("a"));
        assert_eq!(main_photo(&[], "a"), None);
    }

    #[test]
    fn copy_from_card() {
        let mut n = 0u128;
        let mut id = || {
            n += 1;
            uuid::Uuid::from_u128(n)
        };
        let empty = new_conditions(&mut id);
        assert_eq!(empty.len(), 2);
        assert!(!CopyBlock::Delivery.has_content(&BTreeMap::new(), &empty));
        let filled = vec![
            Condition {
                id: id(),
                title: "Курьер".into(),
                description: String::new(),
            },
            empty[0].clone(),
        ];
        assert!(CopyBlock::Delivery.has_content(&BTreeMap::new(), &filled));
        let copied = copied_conditions(&filled, &mut id);
        assert_eq!(copied.len(), 1);
        assert_eq!(copied[0].title, "Курьер");
        assert_ne!(copied[0].id, filled[0].id);
        assert_eq!(copied_conditions(&empty, &mut id).len(), 2);
        assert!(CopyBlock::Meaning.has_content(&map(&[("meaning_photo", "/x")]), &[]));
        assert!(!CopyBlock::Meaning.has_content(&map(&[("delivery_title", "x")]), &[]));
    }

    #[test]
    fn photo_and_review_keys() {
        assert!(
            valid_key("review_1_photo") && valid_key("review_3_text") && valid_key("meaning_photo")
        );
        assert!(
            !valid_key("review_4_text")
                && !valid_key("review_1_rating")
                && !valid_key("review_x_name")
        );
        assert!(
            is_photo_key("review_2_photo")
                && is_photo_key("meaning_photo")
                && !is_photo_key("review_2_name")
        );
    }

    #[test]
    fn which_products() {
        assert!(has_service_page(None) && has_service_page(Some(Continuum::Hybrid)));
        assert!(!has_service_page(Some(Continuum::PureProduct)));
        assert_eq!(CardKind::ServicePage.key(), "service-page");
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
