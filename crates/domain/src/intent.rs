//! «Интент» of the «Платформа» pages: the search intent detected from the page's role and name, or chosen by hand.
//! docs/domain/01-gates-0-2.md «Текущее состояние маркетинговой системы · Компания» → «Интент».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::platform::{CustomPage, FIXED_KEYS, PageGroup, PageType};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Intent {
    Informational,
    Commercial,
    Transactional,
    Navigational,
}

impl Intent {
    pub const ALL: [Intent; 4] = [
        Intent::Informational,
        Intent::Commercial,
        Intent::Transactional,
        Intent::Navigational,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Intent::Informational => "Информационное",
            Intent::Commercial => "Коммерческое",
            Intent::Transactional => "Транзакционное",
            Intent::Navigational => "Навигационное",
        }
    }

    /// Generated example queries for a page name.
    fn examples(self, name: &str) -> Vec<String> {
        let n = name.trim();
        match self {
            Intent::Informational => vec![
                format!("что такое {n}"),
                format!("как выбрать {n}"),
                format!("{n} советы"),
            ],
            Intent::Commercial => vec![
                format!("{n} цены"),
                format!("лучшие {n}"),
                format!("{n} отзывы"),
            ],
            Intent::Transactional => vec![
                format!("заказать {n}"),
                format!("записаться на {n}"),
                format!("{n} рядом"),
            ],
            Intent::Navigational => vec![
                format!("{n} официальный сайт"),
                format!("{n} адрес"),
                format!("{n} контакты"),
            ],
        }
    }
}

/// A hand-chosen intent («Изменить»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ManualIntent {
    pub primary: Intent,
    #[serde(default)]
    pub secondary: Vec<Intent>,
}

/// What a page is, for the detection rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageKind<'a> {
    /// A fixed page by key (`home`, `catalog`, `contacts`, …, the legal keys).
    Fixed(&'a str),
    Category,
    Product,
    Custom(PageType),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub primary: Option<Intent>,
    pub secondary: Vec<Intent>,
    pub confidence: u8,
    pub rationale: &'static str,
    pub manual: bool,
}

fn has(text: &str, words: &[&str]) -> bool {
    words.iter().any(|w| text.contains(w))
}

/// Detection from the page's role and name, in rule order.
pub fn detect(kind: PageKind<'_>, name: &str) -> Detected {
    use Intent::*;
    let heading = name.to_lowercase();
    let fixed = |key: &str| kind == PageKind::Fixed(key);
    let set =
        |primary: Intent, secondary: &[Intent], confidence: u8, rationale: &'static str| Detected {
            primary: Some(primary),
            secondary: secondary.to_vec(),
            confidence,
            rationale,
            manual: false,
        };
    if fixed("not_found") {
        return Detected {
            primary: None,
            secondary: vec![],
            confidence: 0,
            rationale: "Страница 404 не предназначена для поискового входа.",
            manual: false,
        };
    }
    if fixed("home") {
        return set(
            Navigational,
            &[Commercial],
            88,
            "Главная помогает найти бренд и перейти к предложениям.",
        );
    }
    if fixed("contacts") || has(&heading, &["контакт", "адрес", "телефон"]) {
        return set(
            Navigational,
            &[Transactional],
            85,
            "Страница помогает найти компанию и связаться с ней.",
        );
    }
    if fixed("about") || has(&heading, &["о компании", "о нас", "история бренда"])
    {
        return set(
            Navigational,
            &[Informational],
            82,
            "Страница рассказывает о компании и помогает проверить бренд.",
        );
    }
    if fixed("delivery") {
        return set(
            Informational,
            &[Transactional],
            78,
            "Страница объясняет условия доставки и оплаты перед заказом.",
        );
    }
    if [
        "company_details",
        "privacy",
        "data_consent",
        "offer",
        "returns",
        "user_agreement",
    ]
    .iter()
    .any(|k| fixed(k))
    {
        return set(
            Informational,
            &[],
            76,
            "Страница объясняет юридические условия и правила работы компании.",
        );
    }
    if fixed("blog")
        || has(
            &heading,
            &["блог", "статья", "faq", "вопросы", "как выбрать", "советы"],
        )
    {
        return set(
            Informational,
            &[],
            85,
            "Страница отвечает на вопросы и раскрывает тему.",
        );
    }
    if kind == PageKind::Category
        || fixed("catalog")
        || has(&heading, &["каталог", "категория", "направление"])
    {
        return set(
            Commercial,
            &[Transactional],
            82,
            "Страница объединяет предложения для сравнения и выбора.",
        );
    }
    if has(&heading, &["цены", "цена", "стоимость", "прайс"]) {
        return set(
            Commercial,
            &[Transactional],
            83,
            "Страница помогает сравнить стоимость и условия.",
        );
    }
    if heading.contains("консьерж") {
        return set(
            Transactional,
            &[Commercial],
            88,
            "Консьерж-сервис описывает конкретную услугу и ведёт к обращению.",
        );
    }
    if matches!(
        kind,
        PageKind::Product | PageKind::Custom(PageType::Product)
    ) || has(&heading, &["услуг", "сервис", "заказ", "запис", "вызов"])
    {
        return set(
            Transactional,
            &[Commercial],
            82,
            "Страница описывает конкретный товар или услугу и ведёт к действию.",
        );
    }
    if kind == PageKind::Custom(PageType::Landing) {
        let generic = matches!(
            name.trim().to_lowercase().as_str(),
            "лендинг" | "без названия"
        );
        return set(
            Transactional,
            &[Commercial],
            if generic { 45 } else { 64 },
            "Лендинг обычно ведёт к заявке или заказу; данных о содержании пока мало.",
        );
    }
    Detected {
        primary: None,
        secondary: vec![],
        confidence: 45,
        rationale: "Недостаточно признаков назначения страницы; проверьте поисковое намерение.",
        manual: false,
    }
}

/// The hand-chosen intent replaces detection: confidence 100.
pub fn manual(m: &ManualIntent) -> Detected {
    Detected {
        primary: Some(m.primary),
        secondary: m.secondary.clone(),
        confidence: 100,
        rationale: "Поисковое намерение выбрано вручную.",
        manual: true,
    }
}

impl Detected {
    /// Badge: «—» for the 404 page, «Требует проверки» below 60 or without a primary intent, else «Коммерческое +1».
    pub fn label(&self) -> String {
        match self.primary {
            None if self.confidence == 0 => "—".to_owned(),
            Some(p) if self.confidence >= 60 => {
                if self.secondary.is_empty() {
                    p.label().to_owned()
                } else {
                    format!("{} +{}", p.label(), self.secondary.len())
                }
            }
            _ => "Требует проверки".to_owned(),
        }
    }

    pub fn confidence_label(&self) -> &'static str {
        match self.confidence {
            80.. => "Высокая",
            60..=79 => "Средняя",
            _ => "Требует проверки",
        }
    }

    /// Example queries for the primary and secondary intents.
    pub fn examples(&self, name: &str) -> BTreeMap<Intent, Vec<String>> {
        self.primary
            .iter()
            .chain(&self.secondary)
            .map(|i| (*i, i.examples(name)))
            .collect()
    }
}

/// Clean a hand-chosen intent: secondary intents unique, without the primary, at most two.
pub fn clean(m: ManualIntent) -> ManualIntent {
    let mut secondary: Vec<Intent> = Vec::new();
    for i in m.secondary {
        if i != m.primary && !secondary.contains(&i) && secondary.len() < 2 {
            secondary.push(i);
        }
    }
    ManualIntent {
        primary: m.primary,
        secondary,
    }
}

/// Whether `key` names a page: `fixed:<key>` (with `home`), `category:<id>`, `product:<id>` or `custom:<id>`.
pub fn valid_key(key: &str) -> bool {
    match key.split_once(':') {
        Some(("fixed", k)) => k == "home" || FIXED_KEYS.contains(&k),
        Some(("category" | "product" | "custom", id)) => Uuid::parse_str(id).is_ok(),
        _ => false,
    }
}

/// Displayed names of the fixed pages (the hub uses its own name).
pub fn fixed_name(key: &str) -> &'static str {
    match key {
        "home" => "Главная страница",
        "contacts" => "Контакты",
        "about" => "О нас / история бренда",
        "blog" => "СТРАНИЦА БЛОГА",
        "not_found" => "Страница 404",
        "thank_you" => "Страница «Спасибо»",
        "company_details" => "Контакты и сведения о продавце",
        "privacy" => "Политика обработки персональных данных",
        "data_consent" => "Согласие на обработку персональных данных",
        "offer" => "Публичная оферта",
        "user_agreement" => "Пользовательское соглашение",
        "returns" => "Условия возврата",
        "delivery" => "Доставка / гарантии",
        "payment" => "Оплата",
        _ => "",
    }
}

/// Every page of the platform with its key, kind and name.
pub fn pages<'a>(
    hub_name: &'a str,
    categories: &'a [(Uuid, String)],
    products: &'a [(Uuid, String)],
    custom: &'a [CustomPage],
) -> Vec<(String, PageKind<'a>, &'a str)> {
    let mut out: Vec<(String, PageKind<'a>, &'a str)> = std::iter::once("home")
        .chain(FIXED_KEYS)
        .map(|k| {
            let name = if k == "catalog" {
                hub_name
            } else {
                fixed_name(k)
            };
            (format!("fixed:{k}"), PageKind::Fixed(k), name)
        })
        .collect();
    out.extend(
        categories
            .iter()
            .map(|(id, n)| (format!("category:{id}"), PageKind::Category, n.as_str())),
    );
    out.extend(
        products
            .iter()
            .map(|(id, n)| (format!("product:{id}"), PageKind::Product, n.as_str())),
    );
    // Conversion pages have no page type in legacy: only their name counts.
    out.extend(custom.iter().map(|p| {
        let kind = match p.group {
            PageGroup::Commercial => PageKind::Custom(p.page_type),
            PageGroup::Conversion => PageKind::Custom(PageType::Other),
        };
        (format!("custom:{}", p.id), kind, p.name.as_str())
    }));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(kind: PageKind<'_>, name: &str) -> String {
        detect(kind, name).label()
    }

    /// «Текущее состояние маркетинговой системы · Компания» → «Интент»: detection.
    #[test]
    fn platform_intent_detection() {
        assert_eq!(
            label(PageKind::Fixed("home"), "Главная страница"),
            "Навигационное +1"
        );
        assert_eq!(
            label(PageKind::Fixed("contacts"), "Контакты"),
            "Навигационное +1"
        );
        assert_eq!(label(PageKind::Fixed("catalog"), ""), "Коммерческое +1");
        assert_eq!(label(PageKind::Category, "Кофе"), "Коммерческое +1");
        assert_eq!(label(PageKind::Product, "Эфиопия"), "Транзакционное +1");
        assert_eq!(
            label(
                PageKind::Fixed("company_details"),
                "Контакты и сведения о продавце"
            ),
            "Навигационное +1"
        );
        assert_eq!(
            label(PageKind::Fixed("privacy"), "Политика"),
            "Информационное"
        );
        assert_eq!(
            label(PageKind::Fixed("delivery"), "Доставка / гарантии"),
            "Информационное +1"
        );
        assert_eq!(
            label(PageKind::Fixed("payment"), "Оплата"),
            "Требует проверки"
        );
        assert_eq!(
            label(PageKind::Fixed("about"), "О нас / история бренда"),
            "Навигационное +1"
        );
        assert_eq!(
            label(PageKind::Fixed("blog"), "СТРАНИЦА БЛОГА"),
            "Информационное"
        );
        assert_eq!(label(PageKind::Fixed("not_found"), "Страница 404"), "—");
        assert_eq!(
            label(PageKind::Fixed("thank_you"), "Страница «Спасибо»"),
            "Требует проверки"
        );
        assert_eq!(
            label(PageKind::Custom(PageType::Landing), "Лендинг"),
            "Требует проверки"
        );
        assert_eq!(
            label(PageKind::Custom(PageType::Landing), "Акция"),
            "Транзакционное +1"
        );
        assert_eq!(
            label(PageKind::Custom(PageType::Other), "Прайс"),
            "Коммерческое +1"
        );
        assert_eq!(
            label(PageKind::Custom(PageType::Other), "Акция"),
            "Требует проверки"
        );
        let d = detect(PageKind::Fixed("home"), "Главная страница");
        assert_eq!(d.confidence_label(), "Высокая");
        assert_eq!(
            d.examples("Главная")[&Intent::Commercial],
            ["Главная цены", "лучшие Главная", "Главная отзывы"]
        );
    }

    /// «Текущее состояние маркетинговой системы · Компания» → «Интент»: manual choice.
    #[test]
    fn platform_intent_manual() {
        let m = clean(ManualIntent {
            primary: Intent::Commercial,
            secondary: vec![
                Intent::Commercial,
                Intent::Informational,
                Intent::Informational,
                Intent::Navigational,
                Intent::Transactional,
            ],
        });
        assert_eq!(m.secondary, [Intent::Informational, Intent::Navigational]);
        let d = manual(&m);
        assert_eq!(
            (d.label(), d.confidence_label()),
            ("Коммерческое +2".to_owned(), "Высокая")
        );
        assert!(valid_key("fixed:home") && valid_key("fixed:payment"));
        assert!(valid_key(&format!("custom:{}", Uuid::nil())));
        assert!(!valid_key("fixed:nope") && !valid_key("category:x") && !valid_key("home"));
    }
}
