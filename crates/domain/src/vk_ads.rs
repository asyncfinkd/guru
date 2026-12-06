//! Gate 3 «Реализация» → «Платные инструменты продукта» → the «VK Реклама | Лента, клипы | Карусель, баннер, видео»
//! row: the paid-social workspace «VK Реклама · Аудитория → размещения → креатив → запуск» (nine stages, formats and
//! plan, creative cards, plan / fact) and the campaign card «Таргет · VK Реклама · Продукт/Услуга».
//! docs/domain/02-gates-3-5.md «Таргет · VK Реклама · Продукт/Услуга (live 2.3.526)».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::gate0::BlockStatus;
use crate::master_campaign::{self as master, Decision, LaunchStatus};

/// Longest stored text.
pub const TEXT_MAX: usize = 10_000;
/// Most creative cards per product.
pub const CREATIVES_MAX: usize = 100;
/// Largest «План» of a format.
pub const PLAN_MAX: u32 = 10_000;

/// A stage of the workspace, live order.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsStage)]
pub enum Stage {
    /// «Цель и объект продвижения».
    Goal,
    /// «Аудитория и таргетинг».
    Audience,
    /// «Размещения».
    Placements,
    /// «Рекламный формат».
    Format,
    /// «Креатив и оффер».
    Creative,
    /// «Бюджет и стратегия».
    Budget,
    /// «Проверка и модерация».
    Review,
    /// «Запуск».
    Launch,
    /// «Аналитика и оптимизация».
    Analytics,
}

impl Stage {
    pub const ALL: [Stage; 9] = [
        Stage::Goal,
        Stage::Audience,
        Stage::Placements,
        Stage::Format,
        Stage::Creative,
        Stage::Budget,
        Stage::Review,
        Stage::Launch,
        Stage::Analytics,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Stage::Goal => "goal",
            Stage::Audience => "audience",
            Stage::Placements => "placements",
            Stage::Format => "format",
            Stage::Creative => "creative",
            Stage::Budget => "budget",
            Stage::Review => "review",
            Stage::Launch => "launch",
            Stage::Analytics => "analytics",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        Stage::ALL.into_iter().find(|s| s.key() == v)
    }

    /// The stage's fields, live order.
    pub fn fields(self) -> &'static [FieldDef] {
        match self {
            Stage::Goal => &GOAL,
            Stage::Audience => &AUDIENCE,
            Stage::Placements => &PLACEMENTS,
            Stage::Format => &FORMAT,
            Stage::Creative => &CREATIVE,
            Stage::Budget => &BUDGET,
            Stage::Review => &REVIEW,
            Stage::Launch => &LAUNCH_FIELDS,
            Stage::Analytics => &ANALYTICS,
        }
    }
}

/// A value of the workspace.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsField)]
pub enum Field {
    CampaignGoal,
    PromotionObject,
    TargetAction,
    LandingUrl,
    SegmentRef,
    Geography,
    Age,
    Gender,
    Interests,
    KeyPhrases,
    Communities,
    Retargeting,
    PlacementMode,
    Placements,
    AdFormat,
    FormatNotes,
    CreativeCardId,
    JtbdRef,
    PositioningRef,
    UspRef,
    OfferRef,
    CtaRef,
    Budget,
    PeriodStart,
    PeriodEnd,
    BiddingStrategy,
    Optimization,
    BidCap,
    Labeling,
    PolicyChecked,
    RequiredChecked,
    ModerationStatus,
    LaunchStatus,
    LaunchDate,
    Impressions,
    Clicks,
    Leads,
    Spend,
    Conclusion,
    NextAdjustment,
}

impl Field {
    pub fn key(self) -> &'static str {
        match self {
            Field::CampaignGoal => "campaign_goal",
            Field::PromotionObject => "promotion_object",
            Field::TargetAction => "target_action",
            Field::LandingUrl => "landing_url",
            Field::SegmentRef => "segment_ref",
            Field::Geography => "geography",
            Field::Age => "age",
            Field::Gender => "gender",
            Field::Interests => "interests",
            Field::KeyPhrases => "key_phrases",
            Field::Communities => "communities",
            Field::Retargeting => "retargeting",
            Field::PlacementMode => "placement_mode",
            Field::Placements => "placements",
            Field::AdFormat => "ad_format",
            Field::FormatNotes => "format_notes",
            Field::CreativeCardId => "creative_card_id",
            Field::JtbdRef => "jtbd_ref",
            Field::PositioningRef => "positioning_ref",
            Field::UspRef => "usp_ref",
            Field::OfferRef => "offer_ref",
            Field::CtaRef => "cta_ref",
            Field::Budget => "budget",
            Field::PeriodStart => "period_start",
            Field::PeriodEnd => "period_end",
            Field::BiddingStrategy => "bidding_strategy",
            Field::Optimization => "optimization",
            Field::BidCap => "bid_cap",
            Field::Labeling => "labeling",
            Field::PolicyChecked => "policy_checked",
            Field::RequiredChecked => "required_checked",
            Field::ModerationStatus => "moderation_status",
            Field::LaunchStatus => "launch_status",
            Field::LaunchDate => "launch_date",
            Field::Impressions => "impressions",
            Field::Clicks => "clicks",
            Field::Leads => "leads",
            Field::Spend => "spend",
            Field::Conclusion => "conclusion",
            Field::NextAdjustment => "next_adjustment",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        Stage::ALL
            .iter()
            .flat_map(|s| s.fields())
            .map(|d| d.field)
            .find(|f| f.key() == v)
    }

    pub fn def(self) -> &'static FieldDef {
        Stage::ALL
            .iter()
            .flat_map(|s| s.fields())
            .find(|d| d.field == self)
            .expect("every field belongs to a stage")
    }
}

/// How a field is edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsFieldKind)]
pub enum Kind {
    Text,
    Url,
    Number,
    Date,
    Textarea,
    Checkbox,
    /// A fixed list (`choices`), empty = «Выбрать».
    Select,
    /// A Gate 0 record, empty = «Выбрать из Gate 0».
    Source,
    /// A creative card of the workspace, empty = «Выбрать карточку».
    Creative,
    /// One of [`FORMATS`], empty = «Выбрать формат».
    Format,
    /// «Статус запуска»: `ready`, `launched`, `paused`, empty = «Не начато».
    Launch,
}

/// The Gate 0 records a source field picks from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsSource)]
pub enum Source {
    Segments,
    Jtbd,
    Positioning,
    Usp,
    Offers,
    Cta,
}

#[derive(Debug)]
pub struct FieldDef {
    pub field: Field,
    pub kind: Kind,
    /// Marked «*»: the stage needs it for «Готово».
    pub required: bool,
    pub source: Option<Source>,
    /// The options of a select (keys).
    pub choices: &'static [&'static str],
}

const fn def(field: Field, kind: Kind, required: bool) -> FieldDef {
    FieldDef {
        field,
        kind,
        required,
        source: None,
        choices: &[],
    }
}

const fn source(field: Field, source: Source, required: bool) -> FieldDef {
    FieldDef {
        field,
        kind: Kind::Source,
        required,
        source: Some(source),
        choices: &[],
    }
}

const fn select(field: Field, choices: &'static [&'static str], required: bool) -> FieldDef {
    FieldDef {
        field,
        kind: Kind::Select,
        required,
        source: None,
        choices,
    }
}

/// «Пол»: Любой / Женский / Мужской.
pub const GENDERS: [&str; 3] = ["any", "female", "male"];
/// «Выбор размещений»: Автоматический / Ручной.
pub const PLACEMENT_MODES: [&str; 2] = ["auto", "manual"];
/// «Модерация»: Не отправлено / На модерации / Одобрено / Отклонено.
pub const MODERATION: [&str; 4] = ["not_sent", "on_moderation", "approved", "rejected"];
/// «Статус запуска»: Готово к запуску / Запущено / Пауза.
pub const LAUNCH_STATUSES: [&str; 3] = ["ready", "launched", "paused"];
/// «Формат»: Короткое видео / Изображение / Карусель / Универсальная запись / Другой формат.
pub const FORMATS: [&str; 5] = [
    "short_video",
    "image",
    "carousel",
    "universal_post",
    "other",
];

const GOAL: [FieldDef; 4] = [
    def(Field::CampaignGoal, Kind::Text, true),
    def(Field::PromotionObject, Kind::Text, true),
    def(Field::TargetAction, Kind::Text, true),
    def(Field::LandingUrl, Kind::Url, true),
];
const AUDIENCE: [FieldDef; 8] = [
    source(Field::SegmentRef, Source::Segments, true),
    def(Field::Geography, Kind::Text, true),
    def(Field::Age, Kind::Text, true),
    select(Field::Gender, &GENDERS, true),
    def(Field::Interests, Kind::Text, false),
    def(Field::KeyPhrases, Kind::Text, false),
    def(Field::Communities, Kind::Text, false),
    def(Field::Retargeting, Kind::Text, false),
];
const PLACEMENTS: [FieldDef; 2] = [
    select(Field::PlacementMode, &PLACEMENT_MODES, true),
    def(Field::Placements, Kind::Textarea, true),
];
const FORMAT: [FieldDef; 2] = [
    def(Field::AdFormat, Kind::Format, true),
    def(Field::FormatNotes, Kind::Text, false),
];
const CREATIVE: [FieldDef; 6] = [
    def(Field::CreativeCardId, Kind::Creative, true),
    source(Field::JtbdRef, Source::Jtbd, false),
    source(Field::PositioningRef, Source::Positioning, false),
    source(Field::UspRef, Source::Usp, false),
    source(Field::OfferRef, Source::Offers, true),
    source(Field::CtaRef, Source::Cta, true),
];
const BUDGET: [FieldDef; 6] = [
    def(Field::Budget, Kind::Number, true),
    def(Field::PeriodStart, Kind::Date, true),
    def(Field::PeriodEnd, Kind::Date, true),
    def(Field::BiddingStrategy, Kind::Text, true),
    def(Field::Optimization, Kind::Text, true),
    def(Field::BidCap, Kind::Number, false),
];
const REVIEW: [FieldDef; 4] = [
    def(Field::Labeling, Kind::Text, true),
    def(Field::PolicyChecked, Kind::Checkbox, true),
    def(Field::RequiredChecked, Kind::Checkbox, true),
    select(Field::ModerationStatus, &MODERATION, true),
];
const LAUNCH_FIELDS: [FieldDef; 2] = [
    def(Field::LaunchStatus, Kind::Launch, false),
    def(Field::LaunchDate, Kind::Date, false),
];
const ANALYTICS: [FieldDef; 6] = [
    def(Field::Impressions, Kind::Number, false),
    def(Field::Clicks, Kind::Number, false),
    def(Field::Leads, Kind::Number, false),
    def(Field::Spend, Kind::Number, false),
    def(Field::Conclusion, Kind::Textarea, false),
    def(Field::NextAdjustment, Kind::Textarea, false),
];

/// A stage or creative status (the live Russian labels).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsStatus)]
pub enum Status {
    /// «Не начато».
    #[default]
    NotStarted,
    /// «В работе».
    InProgress,
    /// «Готово».
    Ready,
    /// «Требует внимания».
    NeedsAttention,
    /// «Проблема».
    Problem,
    /// «Не требуется».
    NotRequired,
    /// «На модерации».
    OnModeration,
    /// «Отклонено».
    Rejected,
    /// «Запущено».
    Launched,
}

impl Status {
    /// The creative card «Статус» options, live order.
    pub const CARD: [Status; 9] = [
        Status::NotStarted,
        Status::InProgress,
        Status::Ready,
        Status::NeedsAttention,
        Status::Problem,
        Status::NotRequired,
        Status::OnModeration,
        Status::Rejected,
        Status::Launched,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Status::NotStarted => "not_started",
            Status::InProgress => "in_progress",
            Status::Ready => "ready",
            Status::NeedsAttention => "needs_attention",
            Status::Problem => "problem",
            Status::NotRequired => "not_required",
            Status::OnModeration => "on_moderation",
            Status::Rejected => "rejected",
            Status::Launched => "launched",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        Status::CARD.into_iter().find(|s| s.key() == v)
    }
}

/// «Статус этапа» (every stage but «Запуск»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsOverride)]
pub enum Override {
    /// «Авто».
    #[default]
    Auto,
    /// «Требует внимания».
    NeedsAttention,
    /// «Проблема».
    Problem,
    /// «Не требуется».
    NotRequired,
}

impl Override {
    pub fn key(self) -> &'static str {
        match self {
            Override::Auto => "auto",
            Override::NeedsAttention => "needs_attention",
            Override::Problem => "problem",
            Override::NotRequired => "not_required",
        }
    }

    pub fn parse(v: &str) -> Option<Self> {
        [
            Override::Auto,
            Override::NeedsAttention,
            Override::Problem,
            Override::NotRequired,
        ]
        .into_iter()
        .find(|o| o.key() == v)
    }

    fn status(self) -> Option<Status> {
        match self {
            Override::Auto => None,
            Override::NeedsAttention => Some(Status::NeedsAttention),
            Override::Problem => Some(Status::Problem),
            Override::NotRequired => Some(Status::NotRequired),
        }
    }
}

/// A creative card («Карточки рекламных креативов»).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Creative {
    pub id: String,
    /// A key of [`FORMATS`] or empty.
    pub format: String,
    pub campaign_goal: String,
    pub creative_angle: String,
    pub offer_ref: String,
    pub cta_ref: String,
    pub asset: String,
    pub text: String,
    pub headline: String,
    pub destination: String,
    pub budget: String,
    pub spend: String,
    pub result: String,
    pub status: Status,
}

/// A value of a creative card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsCreativeField)]
pub enum CreativeField {
    /// «Цель кампании».
    CampaignGoal,
    /// «Формат».
    Format,
    /// «Креативный угол».
    CreativeAngle,
    /// «Оффер из Gate 0».
    OfferRef,
    /// «CTA из Gate 0».
    CtaRef,
    /// «Визуал / ссылка на файл».
    Asset,
    /// «Текст».
    Text,
    /// «Заголовок».
    Headline,
    /// «Destination URL».
    Destination,
    /// «Бюджет».
    Budget,
    /// «Потрачено».
    Spend,
    /// «Результат».
    Result,
    /// «Статус».
    Status,
}

impl CreativeField {
    pub fn column(self) -> &'static str {
        match self {
            CreativeField::CampaignGoal => "campaign_goal",
            CreativeField::Format => "format",
            CreativeField::CreativeAngle => "creative_angle",
            CreativeField::OfferRef => "offer_ref",
            CreativeField::CtaRef => "cta_ref",
            CreativeField::Asset => "asset",
            CreativeField::Text => "text",
            CreativeField::Headline => "headline",
            CreativeField::Destination => "destination",
            CreativeField::Budget => "budget",
            CreativeField::Spend => "spend",
            CreativeField::Result => "result",
            CreativeField::Status => "status",
        }
    }
}

/// The stored workspace of one product.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Workspace {
    /// Values as typed; a checkbox is `true` or empty.
    pub fields: BTreeMap<Field, String>,
    pub overrides: BTreeMap<Stage, Override>,
    /// «План» per format key.
    pub plans: BTreeMap<String, u32>,
    pub creatives: Vec<Creative>,
}

impl Workspace {
    pub fn stored(&self, field: Field) -> &str {
        self.fields.get(&field).map_or("", String::as_str)
    }
}

/// Where a Gate 0 record comes from (the «↳ Gate 0 · продукт / проект» note).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsSourceScope)]
pub enum SourceScope {
    Product,
    Project,
}

/// A CTA role: «Основной», «Вторичный», «Альтернативный».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsCtaRole)]
pub enum CtaRole {
    Primary,
    Secondary,
    Alternative,
}

/// One Gate 0 record offered by a source select.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceOption {
    pub id: String,
    pub value: String,
    /// For CTA: the label shown before the value.
    pub role: Option<CtaRole>,
}

/// The Gate 0 records of the product, each list with its scope.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Sources {
    pub segments: Vec<SourceOption>,
    pub jtbd: Vec<SourceOption>,
    pub positioning: Vec<SourceOption>,
    /// The company's positioning (the product has none of its own).
    pub positioning_inherited: bool,
    pub usp: Vec<SourceOption>,
    pub offers: Vec<SourceOption>,
    pub cta: Vec<SourceOption>,
}

impl Sources {
    pub fn of(&self, source: Source) -> &[SourceOption] {
        match source {
            Source::Segments => &self.segments,
            Source::Jtbd => &self.jtbd,
            Source::Positioning => &self.positioning,
            Source::Usp => &self.usp,
            Source::Offers => &self.offers,
            Source::Cta => &self.cta,
        }
    }

    pub fn scope(&self, source: Source) -> SourceScope {
        if source == Source::Positioning && self.positioning_inherited {
            SourceScope::Project
        } else {
            SourceScope::Product
        }
    }

    pub fn has(&self, source: Source, id: &str) -> bool {
        self.of(source).iter().any(|o| o.id == id)
    }
}

/// Why a value shows without being typed (the «↳ …» note).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsOrigin)]
pub enum Origin {
    /// «Выбранный продукт».
    Product,
    /// «Gate 0 · URL продукта».
    ProductUrl,
    /// «Gate 0 · CTA продукта».
    ProductCta,
    /// «Gate 4 · кампания выбранного продукта» (the «Таргет · VK Реклама» card).
    Campaign,
    /// «Gate 0 · продукт».
    SourceProduct,
    /// «Gate 0 · проект».
    SourceProject,
    /// «Единственный креатив этой платформы».
    OnlyCreative,
    /// «Выбранный рекламный креатив».
    SelectedCreative,
}

/// What the «Таргет · VK Реклама» card passes down (docs «Наследование значений»).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TargetValues {
    pub objective: String,
    pub geography: String,
    pub age: String,
    pub gender: String,
    pub interests: String,
    pub search_queries: String,
    pub communities: String,
    pub site_visitors: String,
    pub budget: String,
}

/// Values the workspace inherits, first source wins.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Upstream {
    pub values: BTreeMap<Field, String>,
    pub origins: BTreeMap<Field, Origin>,
}

impl Upstream {
    fn add(&mut self, field: Field, value: &str, origin: Origin) {
        let v = value.trim();
        if !v.is_empty() && !self.values.contains_key(&field) {
            self.values.insert(field, v.to_owned());
            self.origins.insert(field, origin);
        }
    }
}

/// The gender of the card's targeting text, when it names one of the three choices.
fn gender_choice(text: &str) -> Option<&'static str> {
    let t = text.trim();
    match t.to_lowercase().as_str() {
        "all" | "any" => Some("any"),
        "female" => Some("female"),
        "male" => Some("male"),
        _ => match t {
            "Любой" => Some("any"),
            "Женский" => Some("female"),
            "Мужской" => Some("male"),
            _ => None,
        },
    }
}

/// A plain decimal (`12`, `1.5`, `1,5`).
fn plain_number(text: &str) -> bool {
    let t = text.trim();
    let mut parts = t.splitn(2, ['.', ',']);
    let int = parts.next().unwrap_or("");
    let frac = parts.next();
    !int.is_empty()
        && int.chars().all(|c| c.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
}

/// docs «Наследование значений» (`g4PaidSmmUpstreamV1`): the product name, its Gate 0 URL and first CTA, then the
/// «Таргет · VK Реклама» card (goal, targeting, a plain-number budget).
pub fn upstream(product: &str, url: &str, cta: &str, card: &TargetValues) -> Upstream {
    let mut u = Upstream::default();
    u.add(Field::PromotionObject, product, Origin::Product);
    u.add(Field::LandingUrl, url, Origin::ProductUrl);
    u.add(Field::TargetAction, cta, Origin::ProductCta);
    u.add(Field::CampaignGoal, &card.objective, Origin::Campaign);
    u.add(Field::Geography, &card.geography, Origin::Campaign);
    u.add(Field::Age, &card.age, Origin::Campaign);
    if let Some(g) = gender_choice(&card.gender) {
        u.add(Field::Gender, g, Origin::Campaign);
    }
    u.add(Field::Interests, &card.interests, Origin::Campaign);
    u.add(Field::KeyPhrases, &card.search_queries, Origin::Campaign);
    u.add(Field::Communities, &card.communities, Origin::Campaign);
    u.add(Field::Retargeting, &card.site_visitors, Origin::Campaign);
    if plain_number(&card.budget) {
        u.add(Field::Budget, &card.budget, Origin::Campaign);
    }
    u
}

/// The values the stages read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Effective {
    pub values: BTreeMap<Field, String>,
    pub origins: BTreeMap<Field, Origin>,
}

impl Effective {
    pub fn get(&self, field: Field) -> &str {
        self.values.get(&field).map_or("", String::as_str)
    }
}

/// docs «Действующие значения» (`g4PaidSmmEffectiveFieldsV1`): typed values over inherited ones, the first Gate 0
/// record of an empty source field, the only creative card, the format of the chosen card; with their «↳» notes.
pub fn effective(w: &Workspace, sources: &Sources, up: &Upstream) -> Effective {
    let mut values = up.values.clone();
    for (f, v) in &w.fields {
        if !v.is_empty() {
            values.insert(*f, v.clone());
        }
    }
    for stage in Stage::ALL {
        for d in stage.fields() {
            if let Some(s) = d.source
                && values.get(&d.field).is_none_or(String::is_empty)
                && let Some(first) = sources.of(s).first()
            {
                values.insert(d.field, first.id.clone());
            }
        }
    }
    if values
        .get(&Field::CreativeCardId)
        .is_none_or(String::is_empty)
        && w.creatives.len() == 1
    {
        values.insert(Field::CreativeCardId, w.creatives[0].id.clone());
    }
    if values.get(&Field::AdFormat).is_none_or(String::is_empty) {
        let chosen = values
            .get(&Field::CreativeCardId)
            .cloned()
            .unwrap_or_default();
        if let Some(c) = w
            .creatives
            .iter()
            .find(|c| !chosen.is_empty() && c.id == chosen && !c.format.is_empty())
        {
            values.insert(Field::AdFormat, c.format.clone());
        }
    }
    let mut origins = BTreeMap::new();
    for (f, v) in &values {
        if v.is_empty() || !w.stored(*f).is_empty() {
            continue;
        }
        let origin = if let Some(s) = f.def().source {
            sources.has(s, v).then(|| match sources.scope(s) {
                SourceScope::Product => Origin::SourceProduct,
                SourceScope::Project => Origin::SourceProject,
            })
        } else if *f == Field::CreativeCardId {
            Some(Origin::OnlyCreative)
        } else if *f == Field::AdFormat && !up.values.contains_key(f) {
            Some(Origin::SelectedCreative)
        } else {
            up.origins.get(f).copied()
        };
        if let Some(o) = origin {
            origins.insert(*f, o);
        }
    }
    Effective { values, origins }
}

/// A number as the page reads it; none for text that is not one.
pub fn number(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// An http(s) address with a dot after the scheme (`^https?://\S+\.\S+`).
pub fn url_valid(text: &str) -> bool {
    let lower = text.to_lowercase();
    let rest = if lower.starts_with("https://") {
        &text[8..]
    } else if lower.starts_with("http://") {
        &text[7..]
    } else {
        return false;
    };
    let head: &str = rest.split(char::is_whitespace).next().unwrap_or("");
    // `\S+\.\S+`: some text, a dot, some text — the last dot that has text on both sides.
    head.char_indices()
        .any(|(i, c)| c == '.' && i > 0 && i + 1 < head.len())
}

/// docs «Проверка значения» (`g4PaidSmmFieldValidV1`): filled; a budget above zero; a landing that is a web
/// address; a period end not before its start.
pub fn value_valid(field: Field, value: &str, eff: &Effective) -> bool {
    if field.def().kind == Kind::Checkbox {
        return value == "true";
    }
    let text = value.trim();
    if text.is_empty() {
        return false;
    }
    match field {
        Field::Budget => number(text).is_some_and(|v| v > 0.0),
        Field::LandingUrl => url_valid(text),
        Field::PeriodEnd => {
            let start = eff.get(Field::PeriodStart).trim();
            start.is_empty() || text >= start
        }
        _ => true,
    }
}

/// docs «Готовность креатива» (`g4PaidSmmCreativeValidV1`): «Готово» or «Запущено» with a VK format, a text, a
/// budget above zero, a visual, a heading and a web address (its own, else the stage landing).
pub fn creative_valid(card: &Creative, eff: &Effective) -> bool {
    if !matches!(card.status, Status::Ready | Status::Launched)
        || !FORMATS.contains(&card.format.as_str())
        || card.text.trim().is_empty()
        || !number(&card.budget).is_some_and(|v| v > 0.0)
    {
        return false;
    }
    let destination = if card.destination.is_empty() {
        eff.get(Field::LandingUrl)
    } else {
        card.destination.as_str()
    };
    !card.asset.trim().is_empty() && !card.headline.trim().is_empty() && url_valid(destination)
}

/// Everything a stage status reads.
pub struct Model<'a> {
    pub workspace: &'a Workspace,
    pub sources: &'a Sources,
    pub effective: Effective,
}

impl<'a> Model<'a> {
    pub fn new(workspace: &'a Workspace, sources: &'a Sources, up: &Upstream) -> Self {
        Model {
            workspace,
            sources,
            effective: effective(workspace, sources, up),
        }
    }

    fn valid(&self, field: Field) -> bool {
        value_valid(field, self.effective.get(field), &self.effective)
    }

    /// A required field counted as filled: valid, a Gate 0 record that exists, a ready creative card.
    fn filled(&self, d: &FieldDef) -> bool {
        let v = self.effective.get(d.field);
        self.valid(d.field)
            && d.source.is_none_or(|s| self.sources.has(s, v))
            && (d.field != Field::CreativeCardId
                || self
                    .workspace
                    .creatives
                    .iter()
                    .any(|c| c.id == v && creative_valid(c, &self.effective)))
    }

    /// A required value shown with an error mark: typed or inherited but not acceptable.
    pub fn invalid(&self, d: &FieldDef) -> bool {
        let v = self.effective.get(d.field);
        d.required
            && !v.is_empty()
            && (!self.valid(d.field) || d.source.is_some_and(|s| !self.sources.has(s, v)))
    }

    /// docs «Статус этапа» (`g4PaidSmmStageStatusV1`).
    pub fn stage_status(&self, stage: Stage) -> Status {
        if stage != Stage::Launch
            && let Some(s) = self
                .workspace
                .overrides
                .get(&stage)
                .and_then(|o| o.status())
        {
            return s;
        }
        let e = &self.effective;
        match stage {
            Stage::Launch => {
                let launch = e.get(Field::LaunchStatus);
                if !launch.is_empty() && !self.can_ready() {
                    Status::NeedsAttention
                } else if launch == "launched" && !e.get(Field::LaunchDate).is_empty() {
                    Status::Launched
                } else if launch == "ready" {
                    Status::Ready
                } else {
                    Status::NotStarted
                }
            }
            Stage::Analytics => {
                if [Field::Impressions, Field::Spend, Field::Conclusion]
                    .iter()
                    .all(|f| self.valid(*f))
                {
                    Status::Ready
                } else {
                    self.touched(stage)
                }
            }
            _ => {
                let moderation = e.get(Field::ModerationStatus);
                if stage == Stage::Review && moderation == "rejected" {
                    return Status::Rejected;
                }
                if stage == Stage::Review && moderation == "on_moderation" {
                    return Status::OnModeration;
                }
                let required: Vec<&FieldDef> =
                    stage.fields().iter().filter(|d| d.required).collect();
                if !required.is_empty()
                    && required.iter().all(|d| self.filled(d))
                    && (stage != Stage::Review || moderation == "approved")
                {
                    Status::Ready
                } else {
                    self.touched(stage)
                }
            }
        }
    }

    fn touched(&self, stage: Stage) -> Status {
        if stage.fields().iter().any(|d| self.valid(d.field)) {
            Status::InProgress
        } else {
            Status::NotStarted
        }
    }

    /// docs «Готово к запуску» (`g4PaidSmmCanReadyV1`): every stage before «Запуск» is «Готово».
    pub fn can_ready(&self) -> bool {
        Stage::ALL
            .iter()
            .filter(|s| !matches!(s, Stage::Launch | Stage::Analytics))
            .all(|s| self.stage_status(*s) == Status::Ready)
    }

    /// «Готово N из 9»: stages «Готово», «Запущено» or «Не требуется».
    pub fn ready_stages(&self) -> u32 {
        Stage::ALL
            .iter()
            .filter(|s| {
                matches!(
                    self.stage_status(**s),
                    Status::Ready | Status::Launched | Status::NotRequired
                )
            })
            .count() as u32
    }

    pub fn ready_cards(&self) -> impl Iterator<Item = &Creative> {
        self.workspace
            .creatives
            .iter()
            .filter(|c| creative_valid(c, &self.effective))
    }

    /// «Форматы и план»: per format the plan, the ready cards and the row status.
    pub fn format_rows(&self) -> Vec<FormatRow> {
        FORMATS
            .iter()
            .map(|f| {
                let matching: Vec<&Creative> = self
                    .workspace
                    .creatives
                    .iter()
                    .filter(|c| c.format == *f)
                    .collect();
                let plan = self.workspace.plans.get(*f).copied().unwrap_or(0);
                let completed = matching
                    .iter()
                    .filter(|c| creative_valid(c, &self.effective))
                    .count() as u32;
                FormatRow {
                    format: (*f).to_owned(),
                    plan,
                    completed,
                    status: format_status(plan, matching.len(), completed),
                    angles: matching
                        .iter()
                        .map(|c| c.creative_angle.trim())
                        .filter(|a| !a.is_empty())
                        .collect::<Vec<_>>()
                        .join(" · "),
                }
            })
            .collect()
    }

    /// «План / факт».
    pub fn facts(&self) -> Facts {
        let cards = &self.workspace.creatives;
        Facts {
            planned: self.workspace.plans.values().sum(),
            ready: self.ready_cards().count() as u32,
            launched: self
                .ready_cards()
                .filter(|c| c.status == Status::Launched)
                .count() as u32,
            spent: cards
                .iter()
                .filter_map(|c| number(&c.spend))
                .fold(0.0, |a, b| a + b),
            result: cards
                .iter()
                .map(|c| c.result.trim())
                .filter(|r| !r.is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        }
    }

    /// docs «Статус строки VK Реклама» (`g4FivePaidPlatformStatusV545`).
    pub fn platform_status(&self) -> PlatformStatus {
        if self.can_ready() {
            PlatformStatus::Ready
        } else if self.workspace.fields.values().any(|v| !v.is_empty())
            || !self.workspace.creatives.is_empty()
        {
            PlatformStatus::Active
        } else {
            PlatformStatus::Idle
        }
    }
}

/// docs «Форматы и план»: no plan and no card → «Не начато»; the plan met → «Готово»; else «В работе».
pub fn format_status(plan: u32, cards: usize, completed: u32) -> Status {
    if plan == 0 && cards == 0 {
        Status::NotStarted
    } else if plan > 0 && completed >= plan {
        Status::Ready
    } else {
        Status::InProgress
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormatRow {
    pub format: String,
    pub plan: u32,
    pub completed: u32,
    pub status: Status,
    /// The cards' «Креативный угол», « · »-joined.
    pub angles: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Facts {
    /// «План креативов».
    pub planned: u32,
    /// «Готово».
    pub ready: u32,
    /// «Запущено».
    pub launched: u32,
    /// «Потрачено», ₽.
    pub spent: f64,
    /// «Результат»; empty = «—».
    pub result: String,
}

/// docs «Аналитика и оптимизация»: CTR = clicks ÷ impressions × 100 (typed values, both non-zero).
pub fn ctr(w: &Workspace) -> Option<f64> {
    let clicks = number(w.stored(Field::Clicks)).filter(|v| *v != 0.0)?;
    let impressions = number(w.stored(Field::Impressions)).filter(|v| *v != 0.0)?;
    Some(100.0 * clicks / impressions)
}

/// docs «Аналитика и оптимизация»: CPL / CPA = spend ÷ leads (typed values, both non-zero).
pub fn cpl(w: &Workspace) -> Option<f64> {
    let leads = number(w.stored(Field::Leads)).filter(|v| *v != 0.0)?;
    let spend = number(w.stored(Field::Spend)).filter(|v| *v != 0.0)?;
    Some(spend / leads)
}

/// The workspace part of the row pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformStatus {
    Idle,
    Active,
    Ready,
}

/// docs «Статус строки VK Реклама» (`g4FivePaidRowStatusV545`): the workspace ready → «Готово»; the workspace or
/// the campaign card started → «В работе»; else «Не начато».
pub fn row_status(platform: PlatformStatus, card: BlockStatus) -> BlockStatus {
    match platform {
        PlatformStatus::Ready => BlockStatus::Ready,
        PlatformStatus::Active => BlockStatus::InProgress,
        PlatformStatus::Idle if matches!(card, BlockStatus::Ready | BlockStatus::InProgress) => {
            BlockStatus::InProgress
        }
        PlatformStatus::Idle => BlockStatus::NotStarted,
    }
}

/// A refused edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EditError {
    #[error("text too long")]
    TooLong,
    #[error("value not allowed")]
    Invalid,
    #[error("the Gate 0 record is gone")]
    UnknownSource,
    #[error("no such creative card")]
    UnknownCreative,
    /// «Заполните обязательные этапы и подтвердите проверку.»
    #[error("stages not ready")]
    NotReady,
    /// «Запущено» needs «Дата фактического запуска».
    #[error("no launch date")]
    NoLaunchDate,
    /// A card «Готово» / «Запущено» needs the card complete (and the launch recorded).
    #[error("creative not ready")]
    CreativeNotReady,
    #[error("too many creative cards")]
    Limit,
}

fn date_valid(v: &str) -> bool {
    chrono::NaiveDate::parse_from_str(v, "%Y-%m-%d").is_ok()
}

/// docs «Изменение значения»: the value a field stores, or why it is refused. «Готово к запуску» / «Запущено» need
/// every stage before «Запуск» ready, «Запущено» also the launch date.
pub fn normalize(model: &Model, field: Field, value: &str) -> Result<String, EditError> {
    if value.chars().count() > TEXT_MAX {
        return Err(EditError::TooLong);
    }
    if value.is_empty() {
        return Ok(String::new());
    }
    let d = field.def();
    let ok = |cond: bool, e: EditError| cond.then(|| value.to_owned()).ok_or(e);
    match d.kind {
        Kind::Checkbox => ok(value == "true", EditError::Invalid),
        Kind::Select => ok(d.choices.contains(&value), EditError::Invalid),
        Kind::Format => ok(FORMATS.contains(&value), EditError::Invalid),
        Kind::Number => number(value)
            .map(|_| value.trim().to_owned())
            .ok_or(EditError::Invalid),
        Kind::Date => ok(date_valid(value), EditError::Invalid),
        Kind::Source => {
            let s = d.source.expect("a source field names its source");
            ok(model.sources.has(s, value), EditError::UnknownSource)
        }
        Kind::Creative => ok(
            model.workspace.creatives.iter().any(|c| c.id == value),
            EditError::UnknownCreative,
        ),
        Kind::Launch => {
            if !LAUNCH_STATUSES.contains(&value) {
                return Err(EditError::Invalid);
            }
            if matches!(value, "ready" | "launched") && !model.can_ready() {
                return Err(EditError::NotReady);
            }
            if value == "launched" && model.workspace.stored(Field::LaunchDate).is_empty() {
                return Err(EditError::NoLaunchDate);
            }
            Ok(value.to_owned())
        }
        Kind::Text | Kind::Url | Kind::Textarea => Ok(value.to_owned()),
    }
}

/// docs «Карточка креатива»: the value a card field stores. «Готово» / «Запущено» need the card complete; «Запущено»
/// also the workspace launch recorded.
pub fn normalize_creative(
    model: &Model,
    card: &Creative,
    field: CreativeField,
    value: &str,
) -> Result<String, EditError> {
    if value.chars().count() > TEXT_MAX {
        return Err(EditError::TooLong);
    }
    let ok = |cond: bool, e: EditError| cond.then(|| value.to_owned()).ok_or(e);
    match field {
        CreativeField::Format => ok(
            value.is_empty() || FORMATS.contains(&value),
            EditError::Invalid,
        ),
        CreativeField::Budget | CreativeField::Spend => (value.trim().is_empty()
            || number(value).is_some())
        .then(|| value.trim().to_owned())
        .ok_or(EditError::Invalid),
        CreativeField::OfferRef => ok(
            value.is_empty() || model.sources.has(Source::Offers, value),
            EditError::UnknownSource,
        ),
        CreativeField::CtaRef => ok(
            value.is_empty() || model.sources.has(Source::Cta, value),
            EditError::UnknownSource,
        ),
        CreativeField::Status => {
            let status = Status::parse(value).ok_or(EditError::Invalid)?;
            if matches!(status, Status::Ready | Status::Launched) {
                let next = Creative {
                    status,
                    ..card.clone()
                };
                if !creative_valid(&next, &model.effective)
                    || (status == Status::Launched
                        && model.workspace.stored(Field::LaunchStatus) != "launched")
                {
                    return Err(EditError::CreativeNotReady);
                }
            }
            Ok(value.to_owned())
        }
        _ => Ok(value.to_owned()),
    }
}

/// «+ Креатив»: a new card «Не начато» with the typed «Цель кампании».
pub fn new_creative(w: &Workspace, id: String) -> Result<Creative, EditError> {
    if w.creatives.len() >= CREATIVES_MAX {
        return Err(EditError::Limit);
    }
    Ok(Creative {
        id,
        campaign_goal: w.stored(Field::CampaignGoal).to_owned(),
        ..Creative::default()
    })
}

// ---------- «Таргет · VK Реклама · Продукт/Услуга» ----------

/// A value of the campaign card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkAdsTargetField)]
pub enum TargetField {
    /// «Решение»: `prepare`, `hold`, `launched` or empty.
    Decision,
    /// «Статус запуска»: `draft`, `ready`, `launched`, `paused` or empty.
    LaunchStatus,
    CampaignName,
    Objective,
    Budget,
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

impl TargetField {
    /// «Настройки поиска аудитории в канале», live order.
    pub const TARGETING: [TargetField; 9] = [
        TargetField::Geography,
        TargetField::Age,
        TargetField::Gender,
        TargetField::SearchQueries,
        TargetField::Interests,
        TargetField::Communities,
        TargetField::CustomerBases,
        TargetField::SiteVisitors,
        TargetField::Lookalikes,
    ];

    pub fn column(self) -> &'static str {
        match self {
            TargetField::Decision => "decision",
            TargetField::LaunchStatus => "launch_status",
            TargetField::CampaignName => "campaign_name",
            TargetField::Objective => "objective",
            TargetField::Budget => "budget",
            TargetField::Utm => "utm",
            TargetField::Creative => "creative",
            TargetField::Notes => "notes",
            TargetField::Jtbd => "jtbd_key",
            TargetField::Geography => "geography",
            TargetField::Age => "age",
            TargetField::Gender => "gender",
            TargetField::SearchQueries => "search_queries",
            TargetField::Interests => "interests",
            TargetField::Communities => "communities",
            TargetField::CustomerBases => "customer_bases",
            TargetField::SiteVisitors => "site_visitors",
            TargetField::Lookalikes => "lookalikes",
        }
    }

    /// The value it stores: the selects take their options or empty, texts up to 10 000 characters.
    pub fn normalize(self, value: &str) -> Option<String> {
        let ok = match self {
            TargetField::Decision => value.is_empty() || Decision::parse(value).is_some(),
            TargetField::LaunchStatus => value.is_empty() || LaunchStatus::parse(value).is_some(),
            TargetField::Jtbd => value.chars().count() <= 64,
            _ => value.chars().count() <= TEXT_MAX,
        };
        ok.then(|| value.to_owned())
    }
}

/// «Оффер / цель» placeholder: the offer, else its CTA, else «Дать охват и привести аудиторию к офферу» (none).
pub fn default_objective(offer: &str, cta: &str) -> Option<String> {
    master::default_objective(offer, cta)
}

/// docs «Статус кампании» (`g4CampaignStatus`) for the VK card: the Мастер кампаний rule, where «Креатив /
/// объявление» also makes the card operational.
pub fn target_status(c: &master::Campaign, landing: &str, creative: &str) -> BlockStatus {
    let s = master::status(c, landing);
    if s == BlockStatus::NotStarted && !creative.trim().is_empty() {
        BlockStatus::InProgress
    } else {
        s
    }
}

#[cfg(test)]
#[path = "vk_ads_tests.rs"]
mod tests;
