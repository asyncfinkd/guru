//! Gate 3 «Реализация» · «Что мы доносим до клиента» → «Логика формирования + Проверка и источники»
//! (docs/domain/02-gates-3-5.md «Логика формирования · факты сообщения»): the facts of the message taken from
//! Gate 0–2, «Стратегическая основа», «Исходные данные и источники» and «Сверка с 10 вопросами маркетинга» (the
//! preliminary GURU assessment; the AI check is dropped).
//!
//! The http layer reads the ported Gate 0–2 blocks and hands plain values to [`company_facts`] /
//! [`product_facts`]; everything after that is decided here.

use serde::Serialize;
use uuid::Uuid;

use crate::gate::GateSlug;
use crate::implementation_message::excerpt;
use crate::intent::Intent;
use crate::keyword::normalize;

/// A fact of the message. Declaration order is the reading order of «Исходные данные и источники».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageFactId)]
pub enum FactId {
    Problem,
    Audience,
    AudienceRefinement,
    Result,
    Benefit,
    Emotion,
    Difference,
    Positioning,
    Usp,
    Offer,
    Action,
    Brand,
    Proof,
    Description,
    CompanyProfile,
    CompanySegments,
    CompanyOffers,
    Goal,
    Forecast,
    Metric,
    Intent,
    Demand,
    Observations,
    SiteOffer,
    Price,
    ProductCardDescription,
    Competitors,
    MarketNotes,
    CustomerEvidence,
    Ltv,
    Repeat,
    Route,
    RouteCheck,
    LeadCheck,
    MetricCheck,
}

/// «Стратегическая основа» (legacy `G4_MESSAGE_STRATEGY`): these facts are never listed under «Исходные данные».
pub const STRATEGY: [FactId; 11] = [
    FactId::Brand,
    FactId::Goal,
    FactId::Audience,
    FactId::CompanySegments,
    FactId::AudienceRefinement,
    FactId::Positioning,
    FactId::Difference,
    FactId::Usp,
    FactId::Offer,
    FactId::CompanyOffers,
    FactId::Action,
];

/// The certainty of a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageFactStatus)]
pub enum FactStatus {
    Confirmed,
    Hypothesis,
    Missing,
    Conflict,
}

impl FactStatus {
    pub fn label(self) -> &'static str {
        match self {
            FactStatus::Confirmed => "Подтверждено",
            FactStatus::Hypothesis => "Гипотеза",
            FactStatus::Missing => "Нет данных",
            FactStatus::Conflict => "Противоречие",
        }
    }
}

/// One fact: what it is, its value (parts joined by « · ») or list, its certainty and the gate it comes from
/// (`None` when there is no field to open).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fact {
    pub id: FactId,
    pub label: String,
    pub value: String,
    /// A list fact (phrases, competitors …): every entry; `value` holds the first ones.
    pub items: Option<Vec<String>>,
    pub status: FactStatus,
    /// «Требует пересмотра»: an approved description whose block is not ready.
    pub requires_review: bool,
    pub gate: Option<GateSlug>,
}

impl Fact {
    /// `g4MessageFact`: trimmed non-empty parts joined by « · »; no text → «Нет данных».
    pub fn new(
        id: FactId,
        label: &str,
        parts: &[&str],
        gate: Option<GateSlug>,
        status: FactStatus,
    ) -> Fact {
        let value = parts
            .iter()
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        Fact {
            id,
            label: label.to_owned(),
            status: if value.is_empty() {
                FactStatus::Missing
            } else {
                status
            },
            value,
            items: None,
            requires_review: false,
            gate,
        }
    }

    /// `g4MessageListFact`: the value is the first `limit` entries (all when `None`).
    pub fn list(
        id: FactId,
        label: &str,
        items: Vec<String>,
        gate: Option<GateSlug>,
        status: FactStatus,
        limit: Option<usize>,
    ) -> Fact {
        let shown: Vec<&str> = items
            .iter()
            .take(limit.unwrap_or(items.len()))
            .map(String::as_str)
            .collect();
        Fact {
            items: Some(items.clone()),
            ..Fact::new(id, label, &shown, gate, status)
        }
    }

    pub fn filled(&self) -> bool {
        !self.value.is_empty()
    }

    /// The status text: «Требует пересмотра» or the certainty.
    pub fn status_label(&self) -> &'static str {
        if self.requires_review {
            "Требует пересмотра"
        } else {
            self.status.label()
        }
    }

    /// The kind shown before the status in a source row (none for strategy facts).
    pub fn kind(&self) -> Option<&'static str> {
        use FactId::*;
        if STRATEGY.contains(&self.id) {
            return None;
        }
        match self.id {
            Demand | Observations | Competitors | MarketNotes => Some("Исследование"),
            Ltv | Repeat | Forecast | Metric | Intent => Some("Аналитический вывод"),
            _ => match self.status {
                FactStatus::Confirmed => Some("Факт"),
                FactStatus::Hypothesis => Some("Гипотеза"),
                _ => None,
            },
        }
    }

    /// «Факт · Подтверждено», «Исследование · Нет данных», «Гипотеза · Гипотеза» …
    pub fn row_status(&self) -> String {
        match self.kind() {
            Some(kind) => format!("{kind} · {}", self.status_label()),
            None => self.status_label().to_owned(),
        }
    }

    /// The preview of a source row: the first three entries of a list, else the value (or «Нет данных»), cut to
    /// 180 characters at a word.
    pub fn preview(&self) -> String {
        match &self.items {
            Some(items) if !items.is_empty() => excerpt(
                &items
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" · "),
                PREVIEW_MAX,
            ),
            _ if self.value.is_empty() => FactStatus::Missing.label().to_owned(),
            _ => excerpt(&self.value, PREVIEW_MAX),
        }
    }
}

/// A source row's text is cut to this many characters («Полный текст» shows the rest).
pub const PREVIEW_MAX: usize = 180;
/// The answer of a review question quotes each source cut to this many characters.
pub const ANSWER_MAX: usize = 105;

/// The facts of one scope, in [`FactId`] order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    facts: Vec<Fact>,
    /// Bindings exist but none is chosen (more than one; legacy lets the AI pick one at generation).
    pub pending_binding: bool,
}

impl Facts {
    pub fn new(mut facts: Vec<Fact>) -> Facts {
        facts.sort_by_key(|f| f.id);
        Facts {
            facts,
            pending_binding: false,
        }
    }

    /// Marks the binding as pending when `bindings` exist and none is bound.
    fn pending(mut self, bindings: &[Binding]) -> Facts {
        self.pending_binding = single(bindings).is_none() && !bindings.is_empty();
        self
    }

    pub fn get(&self, id: FactId) -> Option<&Fact> {
        self.facts.iter().find(|f| f.id == id)
    }

    pub fn all(&self) -> &[Fact] {
        &self.facts
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Bindings (offer × JTBD × segment)
// ---------------------------------------------------------------------------------------------------------------

/// The offer, JTBD and segment the message is built on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub offer: Uuid,
    pub jtbd: Option<Uuid>,
    pub segment: Option<Uuid>,
}

/// A company offer for the bindings: its id, whether it has its unified wording, its segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfferRef {
    pub id: Uuid,
    pub has_text: bool,
    pub segment: Option<Uuid>,
}

/// Company bindings (legacy `g4MessageBindingOptions`): every offer with text × the described active segments —
/// only its own segment when it names one (none when that segment is not described or not active).
pub fn company_bindings(offers: &[OfferRef], described_segments: &[Uuid]) -> Vec<Binding> {
    offers
        .iter()
        .filter(|o| o.has_text)
        .flat_map(|o| {
            let owned: Vec<Uuid> = match o.segment {
                Some(id) if described_segments.contains(&id) => vec![id],
                Some(_) => return Vec::new(),
                None => described_segments.to_vec(),
            };
            if owned.is_empty() {
                vec![Binding {
                    offer: o.id,
                    jtbd: None,
                    segment: None,
                }]
            } else {
                owned
                    .into_iter()
                    .map(|s| Binding {
                        offer: o.id,
                        jtbd: None,
                        segment: Some(s),
                    })
                    .collect()
            }
        })
        .collect()
}

/// Product bindings: offers with text × JTBD with text × the product's segments. Product offers and JTBD name no
/// segment and JTBD name no offer in the rewrite, so every combination is a binding.
pub fn product_bindings(offers: &[Uuid], jobs: &[Uuid], segments: &[Uuid]) -> Vec<Binding> {
    let jobs: Vec<Option<Uuid>> = if jobs.is_empty() {
        vec![None]
    } else {
        jobs.iter().copied().map(Some).collect()
    };
    let segments: Vec<Option<Uuid>> = if segments.is_empty() {
        vec![None]
    } else {
        segments.iter().copied().map(Some).collect()
    };
    offers
        .iter()
        .flat_map(|&offer| {
            jobs.iter().flat_map({
                let segments = segments.clone();
                move |&jtbd| {
                    segments.clone().into_iter().map(move |segment| Binding {
                        offer,
                        jtbd,
                        segment,
                    })
                }
            })
        })
        .collect()
}

/// Without AI generation the message is bound only when exactly one binding exists.
pub fn single(bindings: &[Binding]) -> Option<Binding> {
    match bindings {
        [only] => Some(*only),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Search intents of phrases
// ---------------------------------------------------------------------------------------------------------------

/// The search intent of a query by its marker words (legacy `megaPlatformQueryIntentV1`); `None` without one.
pub fn query_intent(raw: &str) -> Option<Intent> {
    let query: String = raw
        .to_lowercase()
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect();
    let padded = format!(" {query} ");
    let word = |words: &[&str]| words.iter().any(|w| padded.contains(&format!(" {w} ")));
    if word(&[
        "как",
        "что",
        "почему",
        "зачем",
        "когда",
        "инструкция",
        "советы",
        "объяснение",
        "обзор",
    ]) || query.contains("что такое")
    {
        return Some(Intent::Informational);
    }
    if word(&[
        "заказать",
        "купить",
        "записаться",
        "вызвать",
        "оформить",
        "оставить заявку",
        "заказ",
    ]) {
        return Some(Intent::Transactional);
    }
    if word(&["своими руками", "самостоятельно"]) {
        return Some(Intent::Informational);
    }
    if word(&[
        "дёшево",
        "дешево",
        "недорого",
        "цены",
        "цена",
        "стоимость",
        "прайс",
        "лучший",
        "лучшая",
        "лучшее",
        "лучшие",
        "лучших",
        "сравнить",
        "сравнение",
        "отзывы",
        "условия",
    ]) || query.contains("сколько стоит")
    {
        return Some(Intent::Commercial);
    }
    if word(&[
        "контакты",
        "адрес",
        "телефон",
        "официальный сайт",
        "режим работы",
    ]) {
        return Some(Intent::Navigational);
    }
    None
}

/// «Поисковые намерения аудитории компании» (legacy `g4MessageCompanyIntentFact`): the phrases (case-insensitive
/// repeats dropped) grouped by intent, the largest group first (ties in intent order), unmarked last; each entry
/// «<intent> · <count> · <first three>». Confirmed when at least one phrase has an intent.
pub fn company_intent_fact(phrases: &[String]) -> Fact {
    let mut seen = std::collections::HashSet::new();
    let mut groups: Vec<(Option<Intent>, Vec<String>)> = Vec::new();
    for phrase in phrases {
        let text = phrase.trim();
        let key = text
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if text.is_empty() || !seen.insert(key) {
            continue;
        }
        let intent = query_intent(text);
        match groups.iter_mut().find(|(i, _)| *i == intent) {
            Some((_, list)) => list.push(text.to_owned()),
            None => groups.push((intent, vec![text.to_owned()])),
        }
    }
    let mut marked: Vec<&(Option<Intent>, Vec<String>)> = Intent::ALL
        .iter()
        .filter_map(|i| groups.iter().find(|(g, _)| *g == Some(*i)))
        .collect();
    marked.sort_by_key(|(_, list)| std::cmp::Reverse(list.len()));
    let unmarked = groups.iter().find(|(g, _)| g.is_none());
    let any_marked = !marked.is_empty();
    let items = marked
        .into_iter()
        .chain(unmarked)
        .map(|(intent, list)| {
            let label = intent.map_or("Без явного маркера намерения", Intent::label);
            let first = list.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            format!("{label} · {} · {first}", list.len())
        })
        .collect();
    Fact::list(
        FactId::Intent,
        "Поисковые намерения аудитории компании",
        items,
        Some(GateSlug::StartingPoint),
        if any_marked {
            FactStatus::Confirmed
        } else {
            FactStatus::Hypothesis
        },
        None,
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Inputs
// ---------------------------------------------------------------------------------------------------------------

/// An active company segment (primary first).
#[derive(Debug, Clone, Default)]
pub struct SegmentInput {
    pub id: Uuid,
    pub value: String,
    pub need: String,
}

/// A company or product offer (company: the «Стратегическая основа · Компания» order).
#[derive(Debug, Clone, Default)]
pub struct OfferInput {
    pub id: Uuid,
    pub segment: Option<Uuid>,
    /// The linked segment exists and is active.
    pub segment_active: bool,
    /// «Основной сегмент», a segment name …
    pub segment_label: String,
    pub value: String,
    pub rational: String,
    pub irrational: String,
    pub social: String,
    pub cta: String,
}

/// An active company goal (primary first).
#[derive(Debug, Clone, Default)]
pub struct GoalInput {
    pub primary: bool,
    pub value: String,
    pub metric: String,
    pub target_value: String,
    pub deadline: String,
    pub budget: String,
    pub allowed_cost: String,
}

/// A competitor of «Сравнение проектов»: its domain and the notes about its offer.
#[derive(Debug, Clone, Default)]
pub struct CompetitorInput {
    pub domain: String,
    pub positioning: String,
    pub strengths: String,
    pub weaknesses: String,
}

/// A Gate 2 check as the message reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Check {
    Passed,
    Failed,
    /// Checked, but the settings changed since.
    Changed,
    #[default]
    Unconfirmed,
}

/// The Gate 2 facts: the route (site or product page) and its check, the lead and target-action checks (`None` =
/// «Не требуется»).
#[derive(Debug, Clone, Default)]
pub struct Gate2Input {
    pub url: String,
    /// `None`: the route service is not needed.
    pub route: Option<Check>,
    pub lead: Option<Check>,
    /// The target action (product: «Основное действие»; company: not ported, empty) and its check.
    pub metric: Option<(String, Check)>,
    pub metric_evidence: Option<String>,
}

/// Facts shared by both scopes.
#[derive(Debug, Clone, Default)]
pub struct CommonInput {
    /// «Цель бренда · Компания» (unified wording).
    pub brand: String,
    pub goals: Vec<GoalInput>,
    pub competitors: Vec<CompetitorInput>,
    pub gate2: Gate2Input,
}

#[derive(Debug, Clone, Default)]
pub struct CompanyInput {
    pub common: CommonInput,
    /// Passport: niche, description, geography.
    pub profile: [String; 3],
    pub segments: Vec<SegmentInput>,
    pub offers: Vec<OfferInput>,
    /// «Практическая польза» of the brand purpose.
    pub brand_functional: String,
    pub positioning: String,
    pub usp: String,
    /// «УТП · Компания» is complete.
    pub usp_complete: bool,
    /// Confirmed company phrases.
    pub keywords: Vec<String>,
    /// Company demand rows: phrase and «Запросы» as entered.
    pub demand: Vec<(String, String)>,
}

/// A phrase of «Анализ спроса · Продукт/Услуга»: its text, «Показы» and JTBD bucket (`primary`,
/// `additional:<jtbd id>` …).
#[derive(Debug, Clone, Default)]
pub struct DemandInput {
    pub phrase: String,
    pub vol: String,
    pub bucket: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProductInput {
    pub common: CommonInput,
    pub lifecycle_ltv: Vec<String>,
    pub lifecycle_repeat: Vec<String>,
    pub lifecycle_ltv_confirmed: bool,
    pub lifecycle_repeat_confirmed: bool,
    pub offers: Vec<OfferInput>,
    /// JTBD with text (the first is the main one).
    pub jobs: Vec<(Uuid, String)>,
    /// The product's segments: id and unified wording.
    pub segments: Vec<(Uuid, String)>,
    /// The product's own positioning and USP (no inheritance).
    pub positioning: String,
    pub usp: String,
    pub description: String,
    /// «Описание позиции» is ready.
    pub description_ready: bool,
    /// «Основной поисковый интент» from «Стратегическая основа · Продукт/Услуга».
    pub intent: String,
    /// Confirmed phrases of the product not pinned to another product.
    pub keywords: Vec<String>,
    pub demand: Vec<DemandInput>,
    pub card_price: String,
    pub card_description: String,
    pub card_result: String,
    pub card_conditions: Vec<String>,
    pub allowed_cost: String,
}

// ---------------------------------------------------------------------------------------------------------------
// Facts
// ---------------------------------------------------------------------------------------------------------------

const G0: Option<GateSlug> = Some(GateSlug::StartingPoint);
const G1: Option<GateSlug> = Some(GateSlug::Analytics);
const G2: Option<GateSlug> = Some(GateSlug::TrafficReadiness);
const HYP: FactStatus = FactStatus::Hypothesis;
const CONFIRMED: FactStatus = FactStatus::Confirmed;

fn primary_goal(goals: &[GoalInput]) -> Option<&GoalInput> {
    goals.iter().find(|g| g.primary).or_else(|| goals.first())
}

/// The facts both scopes take from the company goals, the comparison and Gate 2.
fn common_facts(c: &CommonInput, product: bool) -> Vec<Fact> {
    use FactId::*;
    let goal_items = c
        .goals
        .iter()
        .filter(|g| !g.value.trim().is_empty())
        .map(|g| {
            [
                &g.value,
                &g.metric,
                &g.target_value,
                &g.deadline,
                &g.allowed_cost,
            ]
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
        })
        .collect();
    let domains: Vec<String> = c
        .competitors
        .iter()
        .map(|r| r.domain.trim().to_owned())
        .filter(|d| !d.is_empty())
        .collect();
    let notes: Vec<String> = c
        .competitors
        .iter()
        .filter(|r| {
            [&r.positioning, &r.strengths, &r.weaknesses]
                .iter()
                .any(|s| !s.trim().is_empty())
        })
        .map(|r| {
            [&r.domain, &r.positioning, &r.strengths, &r.weaknesses]
                .iter()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .collect();
    let mut facts = vec![
        Fact::new(Brand, "Цель бренда · Компания", &[&c.brand], G0, HYP),
        Fact::list(Goal, "Цели компании", goal_items, G0, HYP, None),
        Fact::list(
            Competitors,
            "Альтернативы в сравнении",
            domains,
            G1,
            HYP,
            None,
        ),
        Fact::list(
            MarketNotes,
            "Наблюдения о предложениях конкурентов",
            notes,
            G1,
            HYP,
            None,
        ),
    ];
    let g2 = &c.gate2;
    let passed = g2.route == Some(Check::Passed);
    facts.push(Fact::new(
        Route,
        if product {
            "Маршрут продукта"
        } else {
            "Сайт компании"
        },
        &[&g2.url],
        G2,
        if passed { CONFIRMED } else { HYP },
    ));
    if let Some(check) = g2.route.filter(|_| !g2.url.trim().is_empty()) {
        let (text, status) = match check {
            Check::Passed => ("Маршрут проверен.", CONFIRMED),
            Check::Failed => ("Проверка выявила проблему маршрута.", FactStatus::Conflict),
            _ if product => ("Проверка текущего маршрута не завершена.", HYP),
            _ => ("Доступность текущего маршрута не подтверждена.", HYP),
        };
        facts.push(Fact::new(
            RouteCheck,
            "Проверка маршрута клиента",
            &[text],
            G2,
            status,
        ));
    }
    if let Some(check) = g2.lead {
        let (text, status) = match check {
            Check::Passed => (
                "Последняя проверка на текущих настройках пройдена.",
                CONFIRMED,
            ),
            Check::Failed => (
                "На текущих настройках проверка не пройдена.",
                FactStatus::Conflict,
            ),
            Check::Changed => ("После последней проверки настройки изменились.", HYP),
            Check::Unconfirmed => ("Тест пока не подтверждён.", HYP),
        };
        facts.push(Fact::new(
            LeadCheck,
            "Проверка получения заявки",
            &[text],
            G2,
            status,
        ));
    }
    if let Some((action, check)) = &g2.metric {
        let (text, status) = match check {
            Check::Passed => ("Целевое действие проверено.", CONFIRMED),
            Check::Failed => ("Проверка выявила проблему цели.", FactStatus::Conflict),
            _ => ("Работа целевого действия не подтверждена.", HYP),
        };
        facts.push(Fact::new(
            MetricCheck,
            "Проверка целевого действия в аналитике",
            &[
                action,
                text,
                g2.metric_evidence.as_deref().unwrap_or_default(),
            ],
            G2,
            status,
        ));
    }
    facts
}

/// The company facts (legacy `g4MessageCompanyFacts` + `g4MessageFacts`). Without a single binding the offer and
/// segment facts stay empty («Связка определяется при генерации итогового сообщения.»).
pub fn company_facts(input: &CompanyInput) -> Facts {
    use FactId::*;
    let described: Vec<Uuid> = input
        .segments
        .iter()
        .filter(|s| !s.value.trim().is_empty())
        .map(|s| s.id)
        .collect();
    let refs: Vec<OfferRef> = input
        .offers
        .iter()
        .map(|o| OfferRef {
            id: o.id,
            has_text: !o.value.trim().is_empty(),
            segment: o.segment,
        })
        .collect();
    let bindings = company_bindings(&refs, &described);
    let binding = single(&bindings);
    let offer = binding.and_then(|b| input.offers.iter().find(|o| o.id == b.offer));
    let segment = binding
        .and_then(|b| b.segment)
        .and_then(|id| input.segments.iter().find(|s| s.id == id));
    let empty = OfferInput::default();
    let o = offer.unwrap_or(&empty);
    let goal = primary_goal(&input.common.goals);
    let [niche, description, geography] = &input.profile;
    let profile_filled = input.profile.iter().any(|p| !p.trim().is_empty());

    let mut facts = common_facts(&input.common, false);
    facts.extend([
        Fact::new(
            CompanyProfile,
            "Профиль компании",
            &[niche, description, geography],
            profile_filled.then_some(GateSlug::StartingPoint),
            HYP,
        ),
        Fact::list(
            Observations,
            "Наблюдения по спросу · Gate 1",
            demand_rows(&input.demand)
                .map(|(p, q)| format!("{p} · {q}"))
                .collect(),
            G1,
            CONFIRMED,
            None,
        ),
        Fact::new(
            SiteOffer,
            "Оффер и действие на главной странице",
            &[],
            G1,
            HYP,
        ),
        Fact::new(
            Audience,
            "Сегмент компании",
            &[segment.map_or("", |s| s.value.as_str())],
            G0,
            HYP,
        ),
        Fact::new(
            Problem,
            "Потребность аудитории компании",
            &[segment.map_or("", |s| s.need.as_str())],
            G0,
            HYP,
        ),
        Fact::new(
            Result,
            "Практическая польза бренда",
            &[&input.brand_functional],
            G0,
            HYP,
        ),
        Fact::new(
            Benefit,
            "Рациональный аргумент бренда",
            &[&o.rational],
            G0,
            HYP,
        ),
        Fact::new(
            Emotion,
            "Эмоциональный мотив · гипотеза",
            &[&o.irrational],
            G0,
            HYP,
        ),
        Fact::new(
            Proof,
            "Социальное подтверждение · проверить",
            &[&o.social],
            G0,
            HYP,
        ),
        Fact::new(
            Difference,
            "Позиционирование компании",
            &[&input.positioning],
            G0,
            HYP,
        ),
        Fact::new(Offer, "Оффер компании", &[&o.value], G0, HYP),
        Fact::new(Action, "Действие клиента", &[&o.cta], G0, HYP),
        Fact::list(
            Demand,
            "Подтверждённые поисковые фразы компании",
            input.keywords.clone(),
            G0,
            CONFIRMED,
            None,
        ),
        company_intent_fact(
            &input
                .keywords
                .iter()
                .cloned()
                .chain(demand_rows(&input.demand).map(|(p, _)| p.to_owned()))
                .collect::<Vec<_>>(),
        ),
        Fact::new(
            Metric,
            "Показатель и целевое значение",
            &goal
                .filter(|g| !g.metric.trim().is_empty() && !g.target_value.trim().is_empty())
                .map_or(vec![], |g| vec![g.metric.as_str(), g.target_value.as_str()]),
            G0,
            HYP,
        ),
        Fact::new(
            Forecast,
            "Цель, срок и бюджет · допущения",
            &goal
                .filter(|g| !g.budget.trim().is_empty() && !g.deadline.trim().is_empty())
                .map_or(vec![], |g| {
                    vec![g.value.as_str(), g.deadline.as_str(), g.budget.as_str()]
                }),
            G0,
            HYP,
        ),
    ]);
    if input.segments.len() > 1 {
        facts.push(Fact::list(
            CompanySegments,
            "Сегменты компании",
            input
                .segments
                .iter()
                .map(|s| s.value.trim().to_owned())
                .filter(|v| !v.is_empty())
                .collect(),
            G0,
            HYP,
            None,
        ));
    }
    if input.offers.len() > 1 {
        facts.push(Fact::list(
            CompanyOffers,
            "Офферы и действия по сегментам",
            input
                .offers
                .iter()
                .filter(|o| !o.value.trim().is_empty() && (o.segment.is_none() || o.segment_active))
                .map(|o| {
                    let label = if o.segment.is_some() {
                        o.segment_label.as_str()
                    } else {
                        ""
                    };
                    [label, o.value.trim(), o.cta.trim()]
                        .iter()
                        .filter(|s| !s.is_empty())
                        .copied()
                        .collect::<Vec<_>>()
                        .join(" · ")
                })
                .collect(),
            G0,
            HYP,
            None,
        ));
    }
    if !input.usp.trim().is_empty() {
        facts.push(Fact::new(
            Usp,
            "УТП компании",
            &[&input.usp],
            G0,
            if input.usp_complete { CONFIRMED } else { HYP },
        ));
    }
    Facts::new(facts).pending(&bindings)
}

/// Company demand rows with «Запросы» above zero.
fn demand_rows(rows: &[(String, String)]) -> impl Iterator<Item = (&str, &str)> {
    rows.iter()
        .filter(|(p, q)| {
            !p.trim().is_empty() && crate::demand::query_number(q).is_some_and(|n| n > 0.0)
        })
        .map(|(p, q)| (p.trim(), q.trim()))
}

/// Observations shown in the value of «Наблюдения по спросу» (all are in the list).
pub const PRODUCT_OBSERVATIONS_SHOWN: usize = 8;

/// The product facts (legacy `g4MessageProductFacts` + `g4MessageFacts`). Facts of blocks that are not ported (Gate 1
/// product page: result, terms, price; unit LTV and ad limits) stay empty.
pub fn product_facts(input: &ProductInput) -> Facts {
    use FactId::*;
    let offers: Vec<Uuid> = input
        .offers
        .iter()
        .filter(|o| !o.value.trim().is_empty())
        .map(|o| o.id)
        .collect();
    let jobs: Vec<Uuid> = input.jobs.iter().map(|(id, _)| *id).collect();
    let segments: Vec<Uuid> = input.segments.iter().map(|(id, _)| *id).collect();
    let bindings = product_bindings(&offers, &jobs, &segments);
    let binding = single(&bindings);
    let offer = binding.and_then(|b| input.offers.iter().find(|o| o.id == b.offer));
    let empty = OfferInput::default();
    let o = offer.unwrap_or(&empty);
    let job = binding
        .and_then(|b| b.jtbd)
        .and_then(|id| input.jobs.iter().find(|(j, _)| *j == id));
    let segment = binding
        .and_then(|b| b.segment)
        .and_then(|id| input.segments.iter().find(|(s, _)| *s == id));
    // With a bound JTBD only the phrases of its bucket are in context.
    let bucket = job.map(|(id, _)| {
        if input.jobs.first().map(|(j, _)| j) == Some(id) {
            "primary".to_owned()
        } else {
            format!("additional:{id}")
        }
    });
    let in_context = |phrase: &str| match &bucket {
        None => true,
        Some(b) => input
            .demand
            .iter()
            .any(|d| &d.bucket == b && normalize(&d.phrase) == normalize(phrase)),
    };
    let observed: Vec<String> = input
        .demand
        .iter()
        .filter(|d| {
            crate::demand::query_number(&d.vol).is_some_and(|n| n > 0.0)
                && !d.phrase.trim().is_empty()
                && in_context(&d.phrase)
        })
        .map(|d| format!("{} · {}", d.phrase.trim(), d.vol.trim()))
        .collect();
    let difference = if input.usp.trim().is_empty() {
        &input.positioning
    } else {
        &input.usp
    };

    let card_claim = |id, label, parts: &[&str]| {
        let mut fact = Fact::new(id, label, parts, G1, HYP);
        fact.requires_review = fact.filled();
        fact
    };

    let mut facts = common_facts(&input.common, true);
    facts.extend([
        Fact::new(
            Audience,
            "Сегмент выбранной позиции",
            &[segment.map_or("", |(_, v)| v.as_str())],
            G0,
            HYP,
        ),
        Fact::new(
            Problem,
            "Задача клиента · JTBD",
            &[job.map_or("", |(_, v)| v.as_str())],
            G0,
            HYP,
        ),
        card_claim(Result, "Результат для клиента", &[&input.card_result]),
        Fact::new(
            Benefit,
            "Рациональный аргумент продукта",
            &[&o.rational],
            G0,
            HYP,
        ),
        Fact::new(
            Emotion,
            "Эмоциональный мотив · гипотеза",
            &[&o.irrational],
            G0,
            HYP,
        ),
        card_claim(
            Proof,
            "Условия, доставка и гарантии",
            &input
                .card_conditions
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
        ),
        Fact {
            requires_review: !input.description.trim().is_empty() && !input.description_ready,
            ..Fact::new(
                Description,
                "Описание позиции",
                &[&input.description],
                G0,
                if input.description_ready {
                    CONFIRMED
                } else {
                    HYP
                },
            )
        },
        Fact::new(Difference, "Отличие продукта", &[difference], G0, HYP),
        Fact::new(
            Positioning,
            "Позиционирование продукта",
            &[&input.positioning],
            G0,
            HYP,
        ),
        Fact::new(Offer, "Оффер продукта", &[&o.value], G0, HYP),
        Fact::new(Action, "Действие клиента", &[&o.cta], G0, HYP),
        Fact::new(
            Price,
            "Цена для клиента",
            &[&input.card_price],
            G1,
            CONFIRMED,
        ),
        card_claim(
            ProductCardDescription,
            "Краткое описание товара · варианты и условия",
            &[&input.card_description],
        ),
        Fact::list(
            Demand,
            "Подтверждённые поисковые фразы позиции",
            input
                .keywords
                .iter()
                .filter(|k| in_context(k))
                .cloned()
                .collect(),
            G0,
            CONFIRMED,
            None,
        ),
        Fact::list(
            Observations,
            "Наблюдения по спросу · Gate 1",
            observed,
            G1,
            CONFIRMED,
            Some(PRODUCT_OBSERVATIONS_SHOWN),
        ),
        Fact::list(
            Ltv,
            "LTV · модель продукта",
            input.lifecycle_ltv.clone(),
            G1,
            if input.lifecycle_ltv_confirmed {
                CONFIRMED
            } else {
                HYP
            },
            None,
        ),
        Fact::list(
            Repeat,
            "Сценарий повторной покупки",
            input.lifecycle_repeat.clone(),
            G1,
            if input.lifecycle_repeat_confirmed {
                CONFIRMED
            } else {
                HYP
            },
            None,
        ),
        Fact::new(
            Metric,
            "Целевой ориентир по стоимости действия",
            &[&input.allowed_cost],
            G1,
            HYP,
        ),
        Fact::new(
            Forecast,
            "Конверсия заявки в продажу · вход прогноза",
            &[],
            G1,
            HYP,
        ),
    ]);
    if !input.usp.trim().is_empty() {
        facts.push(Fact::new(Usp, "УТП продукта", &[&input.usp], G0, HYP));
    }
    if !input.intent.trim().is_empty() {
        facts.push(Fact::new(
            Intent,
            "Основной поисковый интент",
            &[&input.intent],
            G0,
            HYP,
        ));
    }
    Facts::new(facts).pending(&bindings)
}

// ---------------------------------------------------------------------------------------------------------------
// «Стратегическая основа» and «Исходные данные и источники»
// ---------------------------------------------------------------------------------------------------------------

/// «Стратегическая основа»: the strategy facts in order; the optional ones (segments, offers, refinement, USP)
/// only with a value. A product shows only «Цель бренда» and «Цели компании» under its own foundation summary.
pub fn strategy(facts: &Facts, product: bool) -> Vec<&Fact> {
    let ids: &[FactId] = if product {
        &[FactId::Brand, FactId::Goal]
    } else {
        &STRATEGY
    };
    let optional = [
        FactId::CompanySegments,
        FactId::CompanyOffers,
        FactId::AudienceRefinement,
        FactId::Usp,
    ];
    ids.iter()
        .filter_map(|id| facts.get(*id))
        .filter(|f| f.filled() || !optional.contains(&f.id))
        .collect()
}

/// «Исходные данные и источники»: the other facts with data, and those without («Источники без данных · N»).
pub fn sources(facts: &Facts) -> (Vec<&Fact>, Vec<&Fact>) {
    facts
        .all()
        .iter()
        .filter(|f| !STRATEGY.contains(&f.id))
        .partition(|f| f.filled())
}

// ---------------------------------------------------------------------------------------------------------------
// «Сверка с 10 вопросами маркетинга»
// ---------------------------------------------------------------------------------------------------------------

/// The verdict of a question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageReviewVerdict)]
pub enum Verdict {
    /// «Готово».
    Ready,
    /// «Частично».
    Partial,
    /// «Не подтверждён».
    Unconfirmed,
    /// «Противоречие».
    Conflict,
}

struct Question {
    label: &'static str,
    ids: &'static [FactId],
    next: &'static str,
    company: &'static [FactId],
}

const QUESTIONS: [Question; 10] = {
    use FactId::*;
    [
        Question {
            label: "Проблема клиента",
            ids: &[Problem],
            next: "Потребность сформулирована как допущение. Сверьте её с наблюдаемой ситуацией клиента.",
            company: &[],
        },
        Question {
            label: "Идеальный клиент и ситуация выбора",
            ids: &[Audience, Problem, Demand],
            next: "Сегмент или ситуация выбора пока не подтверждены. Сопоставьте их с фактическими запросами.",
            company: &[Intent],
        },
        Question {
            label: "Конечный результат для клиента",
            ids: &[Result],
            next: "Конечный результат заявлен. Уточните, что клиент получает после покупки.",
            company: &[],
        },
        Question {
            label: "Выгода клиента",
            ids: &[Benefit],
            next: "Выгода заявлена. Подкрепите её проверяемым примером.",
            company: &[],
        },
        Question {
            label: "Ценность с учётом издержек клиента",
            ids: &[Benefit, Price],
            next: "Связь выгоды с издержками пока предположительная. Сверьте цену и условия покупки.",
            company: &[],
        },
        Question {
            label: "Конкурентное позиционирование",
            ids: &[Difference, Competitors],
            next: "Отличие сформулировано. Проверьте его на предложениях из сравнения.",
            company: &[],
        },
        Question {
            label: "LTV",
            ids: &[Ltv],
            next: "Модель LTV опирается на допущения. Сверьте чек, маржу, частоту и горизонт расчёта.",
            company: &[],
        },
        Question {
            label: "Маркетинговая гипотеза и измеримый результат",
            ids: &[Audience, Problem, Offer, Action, Metric],
            next: "Связь сообщения с измеримым результатом пока гипотетическая. Проверьте целевое действие и показатель.",
            company: &[],
        },
        Question {
            label: "Повторные продажи",
            ids: &[Repeat],
            next: "Период повторной покупки пока оценочный. Подтвердите причину и срок возврата клиента.",
            company: &[],
        },
        Question {
            label: "Прогнозируемые факторы",
            ids: &[Forecast],
            next: "Прогноз опирается на допущения. Сопоставьте их с фактическими данными.",
            company: &[],
        },
    ]
};

/// Labels of facts a scope may lack (legacy `G4_MESSAGE_MISSING`).
fn missing_label(id: FactId) -> Option<&'static str> {
    match id {
        FactId::Intent => Some("Поисковые намерения аудитории"),
        FactId::Price => Some("Цена или издержки клиента"),
        FactId::Ltv => Some("Данные для модели LTV"),
        FactId::Repeat => Some("Сценарий повторной покупки"),
        _ => None,
    }
}

/// One question of «Сверка с 10 вопросами маркетинга».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewRow {
    pub label: &'static str,
    pub verdict: Verdict,
    /// «Ответ»: up to two sources «<label> · <value>» (one per line), else «В источниках этого контекста нет ответа.»
    pub answer: String,
    /// «Почему — <verdict>».
    pub reason: String,
    /// «Чтобы получить статус «Готово»».
    pub needed: &'static str,
    /// «Основание»: the question's facts with a value.
    pub sources: Vec<FactId>,
    /// «Где исправить»: the question's facts with a field to open.
    pub fields: Vec<FactId>,
}

/// The preliminary GURU assessment (legacy `g4MessageReview` + `g4MessageAuditRows` without a saved AI check):
/// conflict if any source conflicts; unconfirmed if a source is absent or empty; ready if all are confirmed;
/// partial otherwise.
pub fn review(facts: &Facts, product: bool) -> Vec<ReviewRow> {
    QUESTIONS
        .iter()
        .map(|q| {
            let ids: Vec<FactId> = q
                .ids
                .iter()
                .chain(if product { [].iter() } else { q.company.iter() })
                .copied()
                .collect();
            let present: Vec<&Fact> = ids.iter().filter_map(|id| facts.get(*id)).collect();
            let statuses: Vec<FactStatus> = present.iter().map(|f| f.status).collect();
            let verdict = if statuses.contains(&FactStatus::Conflict) {
                Verdict::Conflict
            } else if present.len() != ids.len() || statuses.contains(&FactStatus::Missing) {
                Verdict::Unconfirmed
            } else if statuses.iter().all(|s| *s == FactStatus::Confirmed) {
                Verdict::Ready
            } else {
                Verdict::Partial
            };
            let reason = match verdict {
                Verdict::Unconfirmed => {
                    let gaps: Vec<&str> = ids
                        .iter()
                        .filter(|id| facts.get(**id).is_none_or(|f| f.status == FactStatus::Missing))
                        .map(|id| {
                            facts
                                .get(*id)
                                .map(|f| f.label.as_str())
                                .or(missing_label(*id))
                                .unwrap_or(q.label)
                        })
                        .collect();
                    format!("Нет исходных данных — {}.", gaps.join(", "))
                }
                Verdict::Conflict => {
                    "Выбранный оффер связан с неактуальным сегментом. Сверьте сегмент в исходном оффере."
                        .to_owned()
                }
                Verdict::Ready => "Все источники, необходимые для вопроса, подтверждены.".to_owned(),
                Verdict::Partial => q.next.to_owned(),
            };
            let filled: Vec<&Fact> = present.iter().copied().filter(|f| f.filled()).collect();
            let answer = filled
                .iter()
                .take(2)
                .map(|f| format!("{} · {}", f.label, excerpt(&f.value, ANSWER_MAX)))
                .collect::<Vec<_>>()
                .join("\n");
            ReviewRow {
                label: q.label,
                verdict,
                answer: if answer.is_empty() {
                    "В источниках этого контекста нет ответа.".to_owned()
                } else {
                    answer
                },
                reason,
                needed: if verdict == Verdict::Ready {
                    "Сохраните актуальные подтверждения источников."
                } else {
                    q.next
                },
                sources: filled.iter().map(|f| f.id).collect(),
                fields: present
                    .iter()
                    .filter(|f| f.gate.is_some())
                    .map(|f| f.id)
                    .collect(),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------------------------
// «Смысловая основа и согласование» (read-only part: the question rail and the summary)
// ---------------------------------------------------------------------------------------------------------------

/// A rail answer is cut to this many characters (legacy `G4_MESSAGE_CONCLUSION_MAX`).
pub const CONCLUSION_MAX: usize = 160;

/// The body of one rail question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepBody {
    /// «Чего хотим добиться?»: the three stages «<title> · <purpose>».
    Stages,
    /// The facts with a value, each cut to [`CONCLUSION_MAX`] with its certainty.
    Facts(Vec<FactId>),
    /// No fact: «Недостаточно данных.», «Подтверждённых доказательств пока нет.» or «Связка определяется …».
    Note(&'static str),
}

/// One question of the rail «Кому? … Что должен сделать клиент?».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub label: &'static str,
    pub body: StepBody,
    /// Source buttons: the facts with a value (only those with a field are shown as buttons).
    pub links: Vec<FactId>,
}

/// The rail of «Смысловая основа и согласование» before any draft or generation (legacy
/// `g4MessageLogicChainHtml` with `G4_MESSAGE_FORMULATION`): per question the facts of its keys that have a value
/// («Почему поверят?» only confirmed ones).
pub fn formulation(facts: &Facts) -> Vec<Step> {
    use FactId::*;
    let rail: [(&str, &str, &[FactId]); 8] = [
        ("audience", "Кому?", &[Audience, AudienceRefinement]),
        (
            "need",
            "Зачем клиенту?",
            &[Problem, Emotion, CustomerEvidence],
        ),
        ("demand", "Что ищет?", &[Intent, Demand, Observations]),
        ("objective", "Чего хотим добиться?", &[Goal, Brand]),
        (
            "offer",
            "Что предлагаем?",
            &[Offer, Benefit, Usp, Difference, Positioning],
        ),
        ("trust", "Почему поверят?", &[Proof, RouteCheck, LeadCheck]),
        ("expression", "Как сказать?", &[]),
        ("action", "Что должен сделать клиент?", &[Action]),
    ];
    rail.iter()
        .map(|(id, label, keys)| {
            let available: Vec<FactId> = keys
                .iter()
                .filter_map(|k| facts.get(*k))
                .filter(|f| f.filled() && (*id != "trust" || f.status == FactStatus::Confirmed))
                .map(|f| f.id)
                .collect();
            let body = if *id == "objective" {
                StepBody::Stages
            } else if !available.is_empty() {
                StepBody::Facts(available.clone())
            } else if facts.pending_binding && ["audience", "need", "offer", "action"].contains(id)
            {
                StepBody::Note("Связка определяется при генерации итогового сообщения.")
            } else if *id == "trust" {
                StepBody::Note("Подтверждённых доказательств пока нет.")
            } else {
                StepBody::Note("Недостаточно данных.")
            };
            Step {
                label,
                body,
                links: available,
            }
        })
        .collect()
}

/// A piece of a summary row, in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SummaryPart {
    /// A fact's value cut to `limit` characters («Полный текст» shows the rest).
    Text { fact: FactId, limit: usize },
    /// A plain sentence («Уточните сегмент и задачу клиента.»).
    Plain(&'static str),
    /// A muted note («Ситуация выбора не описана.», «Исходная формулировка»).
    Muted(&'static str),
    /// A source button «Gate N · <label> ↗», or `short` ↗ when given (shown only for a fact with a field).
    Link {
        fact: FactId,
        short: Option<&'static str>,
    },
}

/// One row of the summary («Кому и в какой ситуации» …).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryRow {
    pub title: &'static str,
    pub parts: Vec<SummaryPart>,
}

/// The summary of «Смысловая основа и согласование» without a draft (legacy `g4MessageSummaryHtml` with no
/// visible version): the audience, the main message (the bound offer as «Исходная формулировка»), the arguments,
/// the confirmed proof and the customer action. A product also gets the line «Основной поисковый интент · … ·
/// гипотеза» (returned separately; shown after the first row).
pub fn summary(facts: &Facts, product: bool) -> (Vec<SummaryRow>, Option<String>) {
    use SummaryPart::*;
    let filled = |id: FactId| facts.get(id).filter(|f| f.filled());
    let audience: Vec<FactId> = [FactId::Audience, FactId::Problem]
        .into_iter()
        .filter(|id| filled(*id).is_some())
        .collect();
    let mut who: Vec<SummaryPart> = audience
        .iter()
        .map(|id| Text {
            fact: *id,
            limit: 150,
        })
        .collect();
    match audience.as_slice() {
        [] => who.extend([
            Plain("Уточните сегмент и задачу клиента."),
            Link {
                fact: FactId::Audience,
                short: None,
            },
        ]),
        [FactId::Audience] => who.extend([
            Muted("Ситуация выбора не описана."),
            Link {
                fact: FactId::Problem,
                short: None,
            },
        ]),
        [_] => who.extend([
            Muted("Сегмент не указан."),
            Link {
                fact: FactId::Audience,
                short: None,
            },
        ]),
        _ => {}
    }
    let thesis = match filled(FactId::Offer) {
        Some(_) => vec![
            Text {
                fact: FactId::Offer,
                limit: 260,
            },
            Muted("Исходная формулировка"),
        ],
        None => vec![
            Plain("Добавьте исходный оффер или соберите черновик."),
            Link {
                fact: FactId::Offer,
                short: None,
            },
        ],
    };
    let proof = match filled(FactId::Proof)
        .filter(|f| f.status == FactStatus::Confirmed && !f.requires_review)
    {
        Some(_) => vec![
            Text {
                fact: FactId::Proof,
                limit: 135,
            },
            Link {
                fact: FactId::Proof,
                short: Some("Доказательство"),
            },
        ],
        None => vec![
            Plain("Пока не подтверждено."),
            Link {
                fact: FactId::Proof,
                short: Some("Уточнить доказательство"),
            },
        ],
    };
    let action = match filled(FactId::Action) {
        Some(_) => vec![
            Text {
                fact: FactId::Action,
                limit: 100,
            },
            Link {
                fact: FactId::Action,
                short: Some("Источник действия"),
            },
        ],
        None => vec![
            Plain("Целевое действие не указано."),
            Link {
                fact: FactId::Action,
                short: None,
            },
        ],
    };
    let rows = vec![
        SummaryRow {
            title: "Кому и в какой ситуации",
            parts: who,
        },
        SummaryRow {
            title: "Главное сообщение",
            parts: thesis,
        },
        SummaryRow {
            title: "Почему это важно",
            parts: vec![Plain("Добавьте опорные сообщения в черновик.")],
        },
        SummaryRow {
            title: "Почему нам можно верить",
            parts: proof,
        },
        SummaryRow {
            title: "Предлагаемое действие клиента",
            parts: action,
        },
    ];
    let intent = product
        .then(|| filled(FactId::Intent))
        .flatten()
        .map(|f| format!("Основной поисковый интент · {} · гипотеза", f.value));
    (rows, intent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn segment(n: u128, value: &str) -> SegmentInput {
        SegmentInput {
            id: id(n),
            value: value.into(),
            need: format!("нужда {n}"),
        }
    }

    fn offer(n: u128, segment: Option<u128>, value: &str) -> OfferInput {
        OfferInput {
            id: id(n),
            segment: segment.map(id),
            segment_active: true,
            segment_label: "Основной сегмент".into(),
            value: value.into(),
            rational: "Быстро".into(),
            irrational: "Тепло".into(),
            social: "1000 отзывов".into(),
            cta: "Заказать".into(),
        }
    }

    #[test]
    fn message_logic_fact_joins_parts_and_marks_missing() {
        let f = Fact::new(
            FactId::Brand,
            "Цель бренда · Компания",
            &[" a ", "", "b"],
            G0,
            HYP,
        );
        assert_eq!(f.value, "a · b");
        assert_eq!(f.status, HYP);
        let empty = Fact::new(FactId::Brand, "x", &["  "], G0, CONFIRMED);
        assert_eq!(empty.status, FactStatus::Missing);
        let list = Fact::list(
            FactId::Observations,
            "x",
            (1..=10).map(|n| n.to_string()).collect(),
            G1,
            CONFIRMED,
            Some(8),
        );
        assert_eq!(list.value, "1 · 2 · 3 · 4 · 5 · 6 · 7 · 8");
        assert_eq!(list.items.as_ref().map(Vec::len), Some(10));
        assert_eq!(list.preview(), "1 · 2 · 3");
    }

    #[test]
    fn message_logic_source_row_status_has_kind() {
        let f = |id, status| Fact::new(id, "x", &["v"], G0, status);
        assert_eq!(
            f(FactId::Problem, CONFIRMED).row_status(),
            "Факт · Подтверждено"
        );
        assert_eq!(f(FactId::Problem, HYP).row_status(), "Гипотеза · Гипотеза");
        assert_eq!(
            f(FactId::Demand, CONFIRMED).row_status(),
            "Исследование · Подтверждено"
        );
        assert_eq!(
            f(FactId::Ltv, HYP).row_status(),
            "Аналитический вывод · Гипотеза"
        );
        assert_eq!(f(FactId::Brand, HYP).row_status(), "Гипотеза");
        let missing = Fact::new(FactId::Result, "x", &[], None, HYP);
        assert_eq!(missing.row_status(), "Нет данных");
        assert_eq!(missing.preview(), "Нет данных");
        let review = Fact {
            requires_review: true,
            ..f(FactId::Description, HYP)
        };
        assert_eq!(review.row_status(), "Гипотеза · Требует пересмотра");
    }

    #[test]
    fn message_logic_company_bindings() {
        let segs = [id(1), id(2)];
        let o = |n, s: Option<u128>, text| OfferRef {
            id: id(n),
            has_text: text,
            segment: s.map(id),
        };
        // Own segment only; a missing segment drops the offer; no segment → every segment.
        assert_eq!(company_bindings(&[o(10, Some(1), true)], &segs).len(), 1);
        assert!(company_bindings(&[o(10, Some(9), true)], &segs).is_empty());
        assert_eq!(company_bindings(&[o(10, None, true)], &segs).len(), 2);
        assert!(company_bindings(&[o(10, None, false)], &segs).is_empty());
        assert_eq!(
            company_bindings(&[o(10, None, true)], &[]),
            vec![Binding {
                offer: id(10),
                jtbd: None,
                segment: None
            }]
        );
        assert_eq!(
            product_bindings(&[id(1)], &[id(2), id(3)], &[id(4)]).len(),
            2
        );
        assert_eq!(product_bindings(&[id(1)], &[], &[]).len(), 1);
        assert!(product_bindings(&[], &[id(2)], &[id(4)]).is_empty());
    }

    #[test]
    fn message_logic_query_intent() {
        assert_eq!(
            query_intent("как выбрать пиццу"),
            Some(Intent::Informational)
        );
        assert_eq!(query_intent("что такое пицца"), Some(Intent::Informational));
        assert_eq!(query_intent("заказать пиццу"), Some(Intent::Transactional));
        assert_eq!(
            query_intent("пицца оставить заявку"),
            Some(Intent::Transactional)
        );
        assert_eq!(query_intent("пицца цена"), Some(Intent::Commercial));
        assert_eq!(query_intent("химчистка недорого"), Some(Intent::Commercial));
        assert_eq!(
            query_intent("чистка пальто своими руками"),
            Some(Intent::Informational)
        );
        assert_eq!(
            query_intent("купить набор для чистки своими руками"),
            Some(Intent::Transactional)
        );
        assert_eq!(
            query_intent("сколько стоит пицца"),
            Some(Intent::Commercial)
        );
        assert_eq!(query_intent("пиццерия адрес"), Some(Intent::Navigational));
        assert_eq!(query_intent("пицца"), None);
        // A marker inside a word does not count.
        assert_eq!(query_intent("заказы пиццы"), None);
    }

    #[test]
    fn message_logic_company_intent_groups() {
        let phrases: Vec<String> = [
            "купить пиццу",
            "Купить пиццу",
            "заказать пиццу",
            "пицца цена",
            "пицца",
        ]
        .map(String::from)
        .to_vec();
        let f = company_intent_fact(&phrases);
        assert_eq!(
            f.items.unwrap(),
            vec![
                "Транзакционное · 2 · купить пиццу, заказать пиццу",
                "Коммерческое · 1 · пицца цена",
                "Без явного маркера намерения · 1 · пицца",
            ]
        );
        assert_eq!(f.status, CONFIRMED);
        let none = company_intent_fact(&["пицца".to_owned()]);
        assert_eq!(none.status, HYP);
        assert_eq!(company_intent_fact(&[]).status, FactStatus::Missing);
    }

    fn company() -> CompanyInput {
        CompanyInput {
            common: CommonInput {
                brand: "Кормить вкусно".into(),
                goals: vec![GoalInput {
                    primary: true,
                    value: "Рост заказов".into(),
                    metric: "leads".into(),
                    target_value: "100".into(),
                    deadline: "2027-01-31".into(),
                    budget: "50000".into(),
                    allowed_cost: String::new(),
                }],
                competitors: vec![CompetitorInput {
                    domain: "a.ru".into(),
                    positioning: "Дёшево".into(),
                    ..Default::default()
                }],
                gate2: Gate2Input {
                    url: "https://pizza.ru".into(),
                    route: Some(Check::Passed),
                    lead: None,
                    metric: Some((String::new(), Check::Unconfirmed)),
                    metric_evidence: None,
                },
            },
            profile: ["Пиццерия".into(), String::new(), "Москва".into()],
            segments: vec![segment(1, "Семьи")],
            offers: vec![offer(10, Some(1), "Пицца за 30 минут")],
            brand_functional: "Сытно".into(),
            positioning: "Самая быстрая".into(),
            usp: String::new(),
            usp_complete: false,
            keywords: vec!["купить пиццу".into()],
            demand: vec![
                ("пицца москва".into(), "120".into()),
                ("пицца даром".into(), "0".into()),
            ],
        }
    }

    #[test]
    fn message_logic_company_facts_follow_the_single_binding() {
        let facts = company_facts(&company());
        let v = |id| facts.get(id).map(|f| f.value.clone()).unwrap_or_default();
        assert_eq!(v(FactId::Audience), "Семьи");
        assert_eq!(v(FactId::Problem), "нужда 1");
        assert_eq!(v(FactId::Offer), "Пицца за 30 минут");
        assert_eq!(v(FactId::Action), "Заказать");
        assert_eq!(v(FactId::Goal), "Рост заказов · leads · 100 · 2027-01-31");
        assert_eq!(v(FactId::Metric), "leads · 100");
        assert_eq!(v(FactId::Forecast), "Рост заказов · 2027-01-31 · 50000");
        assert_eq!(v(FactId::Observations), "пицца москва · 120");
        assert_eq!(v(FactId::CompanyProfile), "Пиццерия · Москва");
        assert_eq!(v(FactId::MarketNotes), "a.ru · Дёшево");
        assert_eq!(v(FactId::RouteCheck), "Маршрут проверен.");
        assert_eq!(facts.get(FactId::Route).unwrap().status, CONFIRMED);
        assert_eq!(
            v(FactId::MetricCheck),
            "Работа целевого действия не подтверждена."
        );
        assert!(facts.get(FactId::LeadCheck).is_none());
        assert!(facts.get(FactId::Usp).is_none());
        assert!(facts.get(FactId::CompanySegments).is_none());

        // Two segments for an offer without one: no binding, the offer facts stay empty.
        let mut two = company();
        two.segments.push(segment(2, "Студенты"));
        two.offers[0].segment = None;
        let facts = company_facts(&two);
        assert_eq!(
            facts.get(FactId::Offer).unwrap().status,
            FactStatus::Missing
        );
        assert_eq!(facts.get(FactId::Audience).unwrap().value, "");
        assert_eq!(
            facts.get(FactId::CompanySegments).unwrap().value,
            "Семьи · Студенты"
        );
    }

    #[test]
    fn message_logic_strategy_and_sources() {
        let facts = company_facts(&company());
        let shown: Vec<FactId> = strategy(&facts, false).iter().map(|f| f.id).collect();
        assert_eq!(
            shown,
            vec![
                FactId::Brand,
                FactId::Goal,
                FactId::Audience,
                FactId::Difference,
                FactId::Offer,
                FactId::Action
            ]
        );
        let (available, missing) = sources(&facts);
        assert_eq!(
            available.iter().map(|f| f.id).collect::<Vec<_>>(),
            vec![
                FactId::Problem,
                FactId::Result,
                FactId::Benefit,
                FactId::Emotion,
                FactId::Proof,
                FactId::CompanyProfile,
                FactId::Forecast,
                FactId::Metric,
                FactId::Intent,
                FactId::Demand,
                FactId::Observations,
                FactId::Competitors,
                FactId::MarketNotes,
                FactId::Route,
                FactId::RouteCheck,
                FactId::MetricCheck,
            ]
        );
        assert_eq!(
            missing.iter().map(|f| f.id).collect::<Vec<_>>(),
            vec![FactId::SiteOffer]
        );
        let product = product_facts(&ProductInput::default());
        assert_eq!(
            strategy(&product, true)
                .iter()
                .map(|f| f.id)
                .collect::<Vec<_>>(),
            vec![FactId::Brand, FactId::Goal]
        );
    }

    #[test]
    fn message_logic_product_facts() {
        let input = ProductInput {
            offers: vec![offer(10, None, "Маргарита за 499 ₽")],
            jobs: vec![
                (id(20), "Когда голоден…".into()),
                (id(21), "Когда гости…".into()),
            ],
            segments: vec![(id(1), "Семьи".into())],
            positioning: "Классика".into(),
            usp: String::new(),
            description: "Тонкое тесто".into(),
            description_ready: false,
            intent: "Транзакционное".into(),
            keywords: vec!["пицца маргарита".into()],
            demand: vec![DemandInput {
                phrase: "пицца маргарита".into(),
                vol: "300".into(),
                bucket: "primary".into(),
            }],
            ..Default::default()
        };
        let facts = product_facts(&input);
        let v = |id| facts.get(id).map(|f| f.value.clone()).unwrap_or_default();
        // Two JTBD → two bindings → nothing bound.
        assert_eq!(v(FactId::Offer), "");
        assert_eq!(v(FactId::Problem), "");
        assert_eq!(v(FactId::Difference), "Классика");
        assert_eq!(v(FactId::Observations), "пицца маргарита · 300");
        assert_eq!(v(FactId::Intent), "Транзакционное");
        assert!(facts.get(FactId::Description).unwrap().requires_review);

        let one = ProductInput {
            jobs: vec![(id(21), "Когда гости…".into())],
            ..input
        };
        let facts = product_facts(&one);
        let v = |id| facts.get(id).map(|f| f.value.clone()).unwrap_or_default();
        assert_eq!(v(FactId::Offer), "Маргарита за 499 ₽");
        assert_eq!(v(FactId::Problem), "Когда гости…");
        assert_eq!(v(FactId::Audience), "Семьи");
        // The bound JTBD is the main one: its «primary» phrases stay in context.
        assert_eq!(v(FactId::Demand), "пицца маргарита");
    }

    #[test]
    fn message_logic_review_verdicts() {
        let facts = company_facts(&company());
        let rows = review(&facts, false);
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0].label, "Проблема клиента");
        assert_eq!(rows[0].verdict, Verdict::Partial);
        assert_eq!(rows[0].answer, "Потребность аудитории компании · нужда 1");
        // LTV is not a company fact.
        assert_eq!(rows[6].verdict, Verdict::Unconfirmed);
        assert_eq!(
            rows[6].reason,
            "Нет исходных данных — Данные для модели LTV."
        );
        assert_eq!(rows[6].answer, "В источниках этого контекста нет ответа.");
        // Price is missing for the company too.
        assert_eq!(
            rows[4].reason,
            "Нет исходных данных — Цена или издержки клиента."
        );
        let product = review(&product_facts(&ProductInput::default()), true);
        assert_eq!(
            product[1].reason,
            "Нет исходных данных — Сегмент выбранной позиции, Задача клиента · JTBD, Подтверждённые поисковые фразы позиции."
        );
        assert_eq!(product[0].fields, vec![FactId::Problem]);
        assert!(product[0].sources.is_empty());
        let all_confirmed =
            Facts::new(vec![Fact::new(FactId::Problem, "x", &["v"], G0, CONFIRMED)]);
        let row = &review(&all_confirmed, true)[0];
        assert_eq!(row.verdict, Verdict::Ready);
        assert_eq!(row.needed, "Сохраните актуальные подтверждения источников.");
    }

    /// docs «Логика формирования · факты сообщения» → «Смысловая основа и согласование»: the rail.
    #[test]
    fn message_logic_formulation_rail() {
        let facts = company_facts(&company());
        let rail = formulation(&facts);
        assert_eq!(rail.len(), 8);
        assert_eq!(rail[0].label, "Кому?");
        assert_eq!(rail[0].body, StepBody::Facts(vec![FactId::Audience]));
        assert_eq!(rail[3].body, StepBody::Stages);
        assert_eq!(rail[5].label, "Почему поверят?");
        // Only confirmed facts answer «Почему поверят?»: the passed route check.
        assert_eq!(rail[5].body, StepBody::Facts(vec![FactId::RouteCheck]));
        assert_eq!(rail[6].body, StepBody::Note("Недостаточно данных."));
        let empty = formulation(&product_facts(&ProductInput::default()));
        assert_eq!(empty[0].body, StepBody::Note("Недостаточно данных."));
        assert_eq!(
            empty[5].body,
            StepBody::Note("Подтверждённых доказательств пока нет.")
        );
        assert!(empty[0].links.is_empty());
        // Two offers with text and no segment for one described segment → two bindings, none chosen.
        let mut two = company();
        two.offers.push(offer(11, None, "Вторая пицца"));
        two.offers[0].segment = None;
        let pending = company_facts(&two);
        assert!(pending.pending_binding);
        assert_eq!(
            formulation(&pending)[0].body,
            StepBody::Note("Связка определяется при генерации итогового сообщения.")
        );
    }

    /// docs «Логика формирования · факты сообщения» → «Смысловая основа и согласование»: the summary.
    #[test]
    fn message_logic_summary_without_draft() {
        use SummaryPart::*;
        let (rows, intent) = summary(&company_facts(&company()), false);
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[1].title, "Главное сообщение");
        assert_eq!(
            rows[1].parts,
            vec![
                Text {
                    fact: FactId::Offer,
                    limit: 260
                },
                Muted("Исходная формулировка")
            ]
        );
        assert_eq!(rows[3].parts[0], Plain("Пока не подтверждено."));
        assert!(intent.is_none());
        let (rows, intent) = summary(&product_facts(&ProductInput::default()), true);
        assert_eq!(
            rows[0].parts,
            vec![
                Plain("Уточните сегмент и задачу клиента."),
                Link {
                    fact: FactId::Audience,
                    short: None
                }
            ]
        );
        assert!(intent.is_none());
        let with_intent = ProductInput {
            intent: "Транзакционное".into(),
            ..Default::default()
        };
        let (_, intent) = summary(&product_facts(&with_intent), true);
        assert_eq!(
            intent.as_deref(),
            Some("Основной поисковый интент · Транзакционное · гипотеза")
        );
    }
}
