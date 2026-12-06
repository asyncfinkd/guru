//! Gate 3 «Реализация» → «Платные инструменты продукта» → «Яндекс Директ / Мастер кампаний · Продукт/Услуга»: the
//! generic campaign card of a Gate 0 paid channel — decision, launch status, name, objective, landing, budget, UTM —
//! and its status. docs/domain/02-gates-3-5.md «Яндекс Директ / Мастер кампаний · Продукт/Услуга (live 2.3.526)».

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;

/// «Решение».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MasterCampaignDecision)]
pub enum Decision {
    /// «Готовим запуск».
    Prepare,
    /// «Не запускаем сейчас».
    Hold,
    /// «Запущено».
    Launched,
}

/// «Статус запуска».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MasterCampaignLaunchStatus)]
pub enum LaunchStatus {
    /// «Черновик».
    Draft,
    /// «Готово к запуску».
    Ready,
    /// «Запущено».
    Launched,
    /// «Пауза».
    Paused,
}

impl Decision {
    pub fn key(self) -> &'static str {
        match self {
            Decision::Prepare => "prepare",
            Decision::Hold => "hold",
            Decision::Launched => "launched",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        [Decision::Prepare, Decision::Hold, Decision::Launched]
            .into_iter()
            .find(|d| d.key() == v)
    }
}

impl LaunchStatus {
    pub fn key(self) -> &'static str {
        match self {
            LaunchStatus::Draft => "draft",
            LaunchStatus::Ready => "ready",
            LaunchStatus::Launched => "launched",
            LaunchStatus::Paused => "paused",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        [
            LaunchStatus::Draft,
            LaunchStatus::Ready,
            LaunchStatus::Launched,
            LaunchStatus::Paused,
        ]
        .into_iter()
        .find(|s| s.key() == v)
    }
}

/// The values the status reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Campaign {
    pub decision: Option<Decision>,
    pub launch_status: Option<LaunchStatus>,
    pub name: String,
    pub objective: String,
    pub budget: String,
    pub utm: String,
    /// «Креатив / объявление» (counts as operational, not required).
    pub creative: String,
}

/// docs «Статус кампании» (`g4CampaignStatus`): «Не запускаем сейчас» → not required; launched with a landing →
/// ready; nothing operational (the landing and the creative count) → not started; every required field (the product always is)
/// with «Готово к запуску» → ready; else in progress.
pub fn status(c: &Campaign, landing: &str) -> BlockStatus {
    if c.decision == Some(Decision::Hold) {
        return BlockStatus::NotRequired;
    }
    let landing = landing.trim();
    if c.launch_status == Some(LaunchStatus::Launched) && !landing.is_empty() {
        return BlockStatus::Ready;
    }
    let filled = |v: &str| !v.trim().is_empty();
    let operational = c.decision.is_some()
        || filled(&c.name)
        || filled(&c.objective)
        || !landing.is_empty()
        || filled(&c.budget)
        || filled(&c.utm)
        || filled(&c.creative)
        || c.launch_status.is_some();
    if !operational {
        return BlockStatus::NotStarted;
    }
    // The product is always set: the card belongs to it.
    let required = [
        c.decision.is_some(),
        true,
        filled(&c.name),
        filled(&c.objective),
        !landing.is_empty(),
        filled(&c.budget),
        filled(&c.utm),
        c.launch_status.is_some(),
    ];
    if required.iter().all(|r| *r) && c.launch_status == Some(LaunchStatus::Ready) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// The pill text (`g4CampaignStatusLabel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MasterCampaignLabel)]
pub enum Label {
    /// «Не запускаем».
    NotLaunching,
    /// «Запущено».
    Launched,
    /// The status label.
    Status,
}

pub fn label(c: &Campaign) -> Label {
    if c.decision == Some(Decision::Hold) {
        Label::NotLaunching
    } else if c.launch_status == Some(LaunchStatus::Launched) {
        Label::Launched
    } else {
        Label::Status
    }
}

/// «Название кампании» placeholder: «Media · <платформа> · <тип> · <товар>».
pub fn default_name(platform: &str, kind: &str, product: &str) -> String {
    ["Media", platform, kind, product]
        .iter()
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

/// «Оффер / цель» placeholder: the offer, else the CTA, else the media default.
pub fn default_objective(offer: &str, cta: &str) -> Option<String> {
    [offer, cta]
        .iter()
        .map(|v| v.trim())
        .find(|v| !v.is_empty())
        .map(str::to_owned)
}

/// A value of the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MasterCampaignField)]
pub enum Field {
    /// «Решение»: `prepare`, `hold`, `launched` or empty.
    Decision,
    /// «Статус запуска»: `draft`, `ready`, `launched`, `paused` or empty.
    LaunchStatus,
    /// «Название кампании».
    CampaignName,
    /// «Оффер / цель».
    Objective,
    /// «Бюджет / лимит».
    Budget,
    /// «UTM».
    Utm,
    /// «Креатив / объявление».
    Creative,
    /// «Следующее действие».
    Notes,
    /// «JTBD выбранного товара для этого сегмента»: `primary`, a JTBD id or empty.
    Jtbd,
    Geography,
    Age,
    Gender,
    SearchQueries,
    Interests,
    Communities,
    CustomerBases,
    SiteVisitors,
    Lookalikes,
}

impl Field {
    /// «Настройки поиска аудитории в канале», live order.
    pub const TARGETING: [Field; 9] = [
        Field::Geography,
        Field::Age,
        Field::Gender,
        Field::SearchQueries,
        Field::Interests,
        Field::Communities,
        Field::CustomerBases,
        Field::SiteVisitors,
        Field::Lookalikes,
    ];

    pub fn column(self) -> &'static str {
        match self {
            Field::Decision => "decision",
            Field::LaunchStatus => "launch_status",
            Field::CampaignName => "campaign_name",
            Field::Objective => "objective",
            Field::Budget => "budget",
            Field::Utm => "utm",
            Field::Creative => "creative",
            Field::Notes => "notes",
            Field::Jtbd => "jtbd_key",
            Field::Geography => "geography",
            Field::Age => "age",
            Field::Gender => "gender",
            Field::SearchQueries => "search_queries",
            Field::Interests => "interests",
            Field::Communities => "communities",
            Field::CustomerBases => "customer_bases",
            Field::SiteVisitors => "site_visitors",
            Field::Lookalikes => "lookalikes",
        }
    }
}

/// Longest stored text.
pub const TEXT_MAX: usize = 10_000;

/// A value after its rule: the selects take their options or empty, texts up to 10 000 characters.
pub fn normalize(field: Field, value: &str) -> Option<String> {
    match field {
        Field::Decision => {
            (value.is_empty() || Decision::parse(value).is_some()).then(|| value.to_owned())
        }
        Field::LaunchStatus => {
            (value.is_empty() || LaunchStatus::parse(value).is_some()).then(|| value.to_owned())
        }
        Field::Jtbd => (value.chars().count() <= 64).then(|| value.to_owned()),
        _ => (value.chars().count() <= TEXT_MAX).then(|| value.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_status_rules() {
        // docs «Статус кампании».
        let mut c = Campaign::default();
        assert_eq!(status(&c, ""), BlockStatus::NotStarted);
        // A landing alone makes the card «В работе».
        assert_eq!(status(&c, "https://p.ru/"), BlockStatus::InProgress);
        // So does the creative alone (not required for «Готово»).
        let creative = Campaign {
            creative: "баннер".into(),
            ..Campaign::default()
        };
        assert_eq!(status(&creative, ""), BlockStatus::InProgress);
        c.decision = Some(Decision::Hold);
        assert_eq!(status(&c, ""), BlockStatus::NotRequired);
        assert_eq!(label(&c), Label::NotLaunching);
        c = Campaign {
            decision: Some(Decision::Prepare),
            launch_status: Some(LaunchStatus::Ready),
            name: "Мастер".into(),
            objective: "Заявки".into(),
            budget: "10 000".into(),
            utm: "utm_source=yandex".into(),
            creative: String::new(),
        };
        assert_eq!(status(&c, "https://p.ru/"), BlockStatus::Ready);
        assert_eq!(status(&c, ""), BlockStatus::InProgress);
        c.launch_status = Some(LaunchStatus::Draft);
        assert_eq!(status(&c, "https://p.ru/"), BlockStatus::InProgress);
        let launched = Campaign {
            launch_status: Some(LaunchStatus::Launched),
            ..Campaign::default()
        };
        assert_eq!(status(&launched, "https://p.ru/"), BlockStatus::Ready);
        assert_eq!(label(&launched), Label::Launched);
    }

    #[test]
    fn campaign_defaults() {
        // docs «Яндекс Директ / Мастер кампаний»: placeholders.
        assert_eq!(
            default_name("Яндекс Директ", "Мастер кампаний", "Маргарита"),
            "Media · Яндекс Директ · Мастер кампаний · Маргарита"
        );
        assert_eq!(default_objective(" ", "Заказать"), Some("Заказать".into()));
        assert_eq!(default_objective("", ""), None);
        assert_eq!(Decision::parse("hold"), Some(Decision::Hold));
        assert_eq!(LaunchStatus::parse("x"), None);
        assert_eq!(normalize(Field::Decision, "maybe"), None);
        assert_eq!(
            normalize(Field::LaunchStatus, "ready").as_deref(),
            Some("ready")
        );
        assert_eq!(normalize(Field::Utm, &"x".repeat(10_001)), None);
    }
}
