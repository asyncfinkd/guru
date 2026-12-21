//! Gate 3 «Что мы доносим до клиента» → «Логика формирования + Проверка и источники» (docs/domain/02-gates-3-5.md
//! «Логика формирования · факты сообщения»): the message facts read from the ported Gate 0–2 blocks, «Стратегическая
//! основа», «Исходные данные и источники» and «Сверка с 10 вопросами маркетинга», for the company and per product.

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use guru_domain::GateSlug;
use guru_domain::implementation_message::{Scope, excerpt};
use guru_domain::implementation_message_logic::{
    self as domain, Check, CommonInput, CompanyInput, CompetitorInput, DemandInput, Fact, FactId,
    FactStatus, Facts, Gate2Input, GoalInput, OfferInput, ProductInput, SegmentInput, Verdict,
};
use guru_domain::product_yandex::Status as YandexStatus;
use guru_domain::traffic_services::ServiceStatus;
use rust_decimal::Decimal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::implementation::require_scope;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/message/logic",
            get(get_company_message_logic),
        )
        .route(
            "/projects/{id}/products/{product_id}/implementation/message/logic",
            get(get_product_message_logic),
        )
}

/// A fact of the message as a source row shows it.
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageFact {
    pub id: FactId,
    pub label: String,
    /// The gate whose field the name opens; `None` = no field to open (no gate label either).
    pub gate: Option<GateSlug>,
    /// «Gate N».
    pub gate_number: Option<u8>,
    pub status: FactStatus,
    /// «Факт · Подтверждено», «Исследование · Нет данных», «Гипотеза · Требует пересмотра» …
    pub status_label: String,
    pub value: String,
    /// The text of the row (180 characters at a word; «Нет данных» when empty).
    pub preview: String,
    /// «Полный текст» is offered (a value longer than its preview).
    pub full_text: bool,
    /// A list fact: every entry («Полный список · N»).
    pub items: Vec<String>,
}

/// One question of «Сверка с 10 вопросами маркетинга».
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageReview {
    pub label: String,
    pub verdict: Verdict,
    /// «Ответ» (one source per line).
    pub answer: String,
    /// «Почему — …».
    pub reason: String,
    /// «Чтобы получить статус «Готово»».
    pub needed: String,
    /// «Где исправить»: facts with a field to open.
    pub fields: Vec<MessageFact>,
    /// «Основание»: facts with a value.
    pub sources: Vec<MessageFact>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct MessageLogic {
    /// «Стратегическая основа» rows (a product shows its foundation summary above them).
    pub strategy: Vec<MessageFact>,
    /// «Исходные данные и источники» with data («N фрагментов»).
    pub sources: Vec<MessageFact>,
    /// «Источники без данных · N».
    pub missing: Vec<MessageFact>,
    /// «Сверка с 10 вопросами маркетинга»: the preliminary GURU assessment.
    pub review: Vec<MessageReview>,
    /// «Смысловая основа и согласование»: the question rail «Кому? … Что должен сделать клиент?».
    pub formulation: Vec<MessageStep>,
    /// «Смысловая основа и согласование»: the summary rows «Кому и в какой ситуации» … «Предлагаемое действие клиента».
    pub summary: Vec<MessageSummaryRow>,
    /// Product: «Основной поисковый интент · … · гипотеза» (shown after the first summary row).
    pub intent_line: Option<String>,
}

/// One answer of a rail question: a fact's value (160 characters) and its certainty.
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageStepEntry {
    pub text: String,
    pub status: String,
}

/// One question of the rail of «Смысловая основа и согласование».
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageStep {
    pub label: String,
    /// «Чего хотим добиться?»: the three stages instead of facts.
    pub stages: bool,
    pub entries: Vec<MessageStepEntry>,
    /// «Недостаточно данных.» …, when there is no entry.
    pub note: Option<String>,
    /// Source buttons (facts with a field).
    pub links: Vec<MessageFact>,
}

/// What a part of a summary row is.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MessageSummaryPartKind)]
pub enum MessageSummaryPartKind {
    /// A fact's text (the whole value in `full_text` when cut).
    Text,
    /// A plain sentence.
    Plain,
    /// A muted note.
    Muted,
    /// A source button for `fact` (`text` is its short label when set).
    Link,
}

/// A part of a summary row, in reading order.
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageSummaryPart {
    pub kind: MessageSummaryPartKind,
    pub text: String,
    /// The whole value when  is cut («Полный текст»).
    pub full_text: Option<String>,
    pub fact: Option<MessageFact>,
}

/// A summary row of «Смысловая основа и согласование».
#[derive(Debug, Serialize, ToSchema)]
pub struct MessageSummaryRow {
    pub title: String,
    pub parts: Vec<MessageSummaryPart>,
}

fn fact_view(f: &Fact) -> MessageFact {
    let collapsed = f.value.split_whitespace().collect::<Vec<_>>().join(" ");
    let preview = match (f.id, f.gate, f.status) {
        (FactId::Price, Some(GateSlug::Analytics), FactStatus::Missing) => {
            "Заполните поле «Цена» в блоке «Герой товара».".to_owned()
        }
        (FactId::ProductCardDescription, _, FactStatus::Missing) => {
            "Заполните «Краткое описание» в блоке «Герой товара».".to_owned()
        }
        (FactId::Result, Some(GateSlug::Analytics), FactStatus::Missing) => {
            "Опишите результат в блоке «Смысл товара».".to_owned()
        }
        (FactId::Proof, Some(GateSlug::Analytics), FactStatus::Missing) => {
            "Добавьте условия в блоке «Доставка / оплата / гарантия».".to_owned()
        }
        _ => f.preview(),
    };
    MessageFact {
        id: f.id,
        label: f.label.clone(),
        gate: f.gate,
        gate_number: f.gate.map(|g| g.definition().display_number),
        status: f.status,
        status_label: f.row_status(),
        full_text: f.items.is_none()
            && f.filled()
            && (preview != collapsed
                || f.id == FactId::ProductCardDescription && f.value != collapsed),
        preview,
        value: f.value.clone(),
        items: f.items.clone().unwrap_or_default(),
    }
}

fn logic(facts: &Facts, product: bool) -> MessageLogic {
    let (sources, missing) = domain::sources(facts);
    let (summary, intent_line) = domain::summary(facts, product);
    let by_ids = |ids: &[FactId]| -> Vec<MessageFact> {
        ids.iter()
            .filter_map(|id| facts.get(*id))
            .map(fact_view)
            .collect()
    };
    MessageLogic {
        strategy: domain::strategy(facts, product)
            .into_iter()
            .map(fact_view)
            .collect(),
        sources: sources.into_iter().map(fact_view).collect(),
        missing: missing.into_iter().map(fact_view).collect(),
        review: domain::review(facts, product)
            .into_iter()
            .map(|r| MessageReview {
                label: r.label.to_owned(),
                verdict: r.verdict,
                answer: r.answer,
                reason: r.reason,
                needed: r.needed.to_owned(),
                fields: by_ids(&r.fields),
                sources: by_ids(&r.sources),
            })
            .collect(),
        formulation: domain::formulation(facts)
            .into_iter()
            .map(|step| step_view(facts, step))
            .collect(),
        summary: summary
            .into_iter()
            .map(|row| summary_view(facts, row))
            .collect(),
        intent_line,
    }
}

fn linked(facts: &Facts, id: FactId) -> Option<MessageFact> {
    facts.get(id).filter(|f| f.gate.is_some()).map(fact_view)
}

fn step_view(facts: &Facts, step: domain::Step) -> MessageStep {
    let (stages, entries, note) = match step.body {
        domain::StepBody::Stages => (true, Vec::new(), None),
        domain::StepBody::Facts(ids) => (
            false,
            ids.iter()
                .filter_map(|id| facts.get(*id))
                .map(|f| MessageStepEntry {
                    text: excerpt(&f.value, domain::CONCLUSION_MAX),
                    status: f.status_label().to_owned(),
                })
                .collect(),
            None,
        ),
        domain::StepBody::Note(note) => (false, Vec::new(), Some(note.to_owned())),
    };
    MessageStep {
        label: step.label.to_owned(),
        stages,
        entries,
        note,
        links: step
            .links
            .iter()
            .filter_map(|id| linked(facts, *id))
            .collect(),
    }
}

fn summary_view(facts: &Facts, row: domain::SummaryRow) -> MessageSummaryRow {
    let part = |kind, text: &str| MessageSummaryPart {
        kind,
        text: text.to_owned(),
        full_text: None,
        fact: None,
    };
    MessageSummaryRow {
        title: row.title.to_owned(),
        parts: row
            .parts
            .into_iter()
            .filter_map(|p| match p {
                domain::SummaryPart::Text { fact, limit } => facts.get(fact).map(|f| {
                    let text = excerpt(&f.value, limit);
                    let whole = f.value.split_whitespace().collect::<Vec<_>>().join(" ");
                    MessageSummaryPart {
                        full_text: (text != whole).then(|| f.value.clone()),
                        ..part(MessageSummaryPartKind::Text, &text)
                    }
                }),
                domain::SummaryPart::Plain(t) => Some(part(MessageSummaryPartKind::Plain, t)),
                domain::SummaryPart::Muted(t) => Some(part(MessageSummaryPartKind::Muted, t)),
                domain::SummaryPart::Link { fact, short } => {
                    linked(facts, fact).map(|f| MessageSummaryPart {
                        fact: Some(f),
                        ..part(MessageSummaryPartKind::Link, short.unwrap_or(""))
                    })
                }
            })
            .collect(),
    }
}

fn text(v: &Option<String>) -> String {
    v.as_deref().map(str::trim).unwrap_or_default().to_owned()
}

fn number(v: Option<Decimal>) -> String {
    v.map(|d| d.normalize().to_string()).unwrap_or_default()
}

/// Goal selection alone says nothing about the current product's conversion test.
fn conversion_check<'a>(mut steps: impl Iterator<Item = (&'a str, YandexStatus)>) -> Option<Check> {
    let (_, status) = steps.find(|(id, _)| *id == "conversion")?;
    match status {
        YandexStatus::NotNeeded => None,
        YandexStatus::Ready => Some(Check::Passed),
        YandexStatus::Problem => Some(Check::Failed),
        _ => Some(Check::Unconfirmed),
    }
}

/// Gate 2 service status → the check the message reads (`None`: «Не требуется»).
fn service_check(s: ServiceStatus) -> Option<Check> {
    match s {
        ServiceStatus::NotNeeded => None,
        ServiceStatus::Ready => Some(Check::Passed),
        ServiceStatus::Problem => Some(Check::Failed),
        ServiceStatus::Recheck => Some(Check::Changed),
        ServiceStatus::NotStarted | ServiceStatus::InProgress => Some(Check::Unconfirmed),
    }
}

/// The company goals, the brand purpose and the comparison: shared by both scopes.
fn common(
    foundation: &crate::routes::foundation::CompanyFoundation,
    competitors: Vec<CompetitorInput>,
    gate2: Gate2Input,
) -> CommonInput {
    CommonInput {
        brand: foundation.brand_purpose.value.clone(),
        goals: foundation
            .goals
            .iter()
            .map(|g| GoalInput {
                primary: g.primary,
                value: g.value.clone(),
                metric: g
                    .metric
                    .and_then(|m| serde_json::to_value(m).ok())
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default(),
                target_value: number(g.target_value),
                deadline: g.deadline.map(|d| d.to_string()).unwrap_or_default(),
                budget: number(g.budget),
                allowed_cost: number(g.allowed_cost),
            })
            .collect(),
        competitors,
        gate2,
    }
}

async fn company(state: &AppState, user: &CurrentUser, pid: Uuid) -> ApiResult<Facts> {
    let pool = &state.pool;
    let foundation = crate::routes::foundation::build(state, user, pid).await?;
    let brand = guru_db::brand::get(pool, user.id, pid).await?;
    let segments = guru_db::segments::list(pool, user.id, pid).await?;
    let offers = guru_db::offers::list(pool, user.id, pid).await?;
    let profile = guru_db::profiles::get(pool, user.id, pid).await?;
    let competitors = guru_db::comparison::competitors(pool, user.id, pid)
        .await?
        .into_iter()
        .map(|c| CompetitorInput {
            domain: [&c.site_domain, &c.domain]
                .into_iter()
                .find(|d| !d.trim().is_empty())
                .cloned()
                .unwrap_or_default(),
            positioning: c.positioning,
            strengths: c.strengths,
            weaknesses: c.weaknesses,
        })
        .collect();
    let demand = crate::routes::demand::lines_with_values(state, user, pid)
        .await?
        .into_iter()
        .map(|(line, values)| (line.phrase, values[1].clone()))
        .collect();

    let traffic = crate::routes::traffic_readiness::build(state, user, pid).await?;
    let units = crate::routes::gates::traffic_units(&traffic);
    let unit = |id: &str| units.iter().find(|(u, _)| u == id).map(|(_, s)| *s);
    let url = crate::routes::traffic_readiness::company_site(pool, user, pid).await?;
    let gate2 = Gate2Input {
        url,
        route: service_check(traffic.domain.status),
        lead: unit("company-leads").and_then(service_check),
        metric: unit(guru_domain::metrika_company::GOAL_UNIT)
            .and_then(service_check)
            .map(|c| (String::new(), c)),
        metric_evidence: None,
    };

    let active_segments: Vec<_> = foundation
        .segments
        .iter()
        .filter_map(|f| segments.iter().find(|s| s.id == f.id))
        .collect();
    let input = CompanyInput {
        common: common(&foundation, competitors, gate2),
        profile: match &profile {
            Some(p) => [text(&p.niche), text(&p.description), text(&p.geography)],
            None => Default::default(),
        },
        segments: active_segments
            .iter()
            .map(|s| SegmentInput {
                id: s.id,
                value: text(&s.unified),
                need: text(&s.need_response),
            })
            .collect(),
        offers: foundation
            .offers
            .iter()
            .filter_map(|f| offers.iter().find(|o| o.id == f.id).map(|o| (f, o)))
            .map(|(f, o)| OfferInput {
                id: o.id,
                segment: o.segment_id,
                segment_active: o
                    .segment_id
                    .is_some_and(|id| active_segments.iter().any(|s| s.id == id)),
                segment_label: f.segment_label.clone(),
                value: text(&o.unified),
                rational: text(&o.rational),
                irrational: text(&o.irrational),
                social: text(&o.social),
                cta: text(&o.cta_primary),
            })
            .collect(),
        brand_functional: brand
            .as_ref()
            .map(|b| text(&b.functional))
            .unwrap_or_default(),
        positioning: foundation.positioning.value.clone(),
        usp: foundation.usp.value.clone(),
        usp_complete: matches!(
            foundation.usp.status,
            crate::routes::starting_point::BlockStatus::Ready
        ),
        keywords: foundation.keywords.clone(),
        demand,
    };
    Ok(domain::company_facts(&input))
}

async fn product(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    product_id: Uuid,
) -> ApiResult<Facts> {
    let pool = &state.pool;
    let company = crate::routes::foundation::build(state, user, pid).await?;
    let foundation = crate::routes::product_foundation::build(state, user, pid, product_id).await?;
    let offers = guru_db::product_offers::list_for_project(pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|o| o.product_id == product_id)
        .map(|o| OfferInput {
            id: o.id,
            value: text(&o.unified),
            rational: text(&o.rational),
            irrational: text(&o.irrational),
            social: text(&o.social),
            cta: text(&o.cta_primary),
            ..Default::default()
        })
        .collect();
    let field = |fields: &serde_json::Value, key: &str| {
        fields
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned()
    };
    let competitors = guru_db::product_comparison::competitors(pool, user.id, pid)
        .await?
        .into_iter()
        .filter(|c| c.product_id == product_id)
        .map(|c| CompetitorInput {
            domain: [&c.site_domain, &c.domain]
                .into_iter()
                .find(|d| !d.trim().is_empty())
                .cloned()
                .unwrap_or_default(),
            positioning: field(&c.fields, "positioning"),
            strengths: field(&c.fields, "strengths"),
            weaknesses: field(&c.fields, "weaknesses"),
        })
        .collect();
    let demand = crate::routes::product_demand::build(state, user, pid, product_id)
        .await?
        .phrases
        .into_iter()
        .map(|p| DemandInput {
            vol: p.values.first().cloned().unwrap_or_default(),
            phrase: p.phrase,
            bucket: p.bucket,
        })
        .collect();
    let (rows, owners) = crate::routes::keywords::product_keywords(state, user.id, pid).await?;
    let keywords = crate::routes::keywords::product_phrases(product_id, &rows, &owners)
        .into_iter()
        .filter(|p| p.confirmed && !p.owned_elsewhere && !p.value.trim().is_empty())
        .map(|p| p.value.trim().to_owned())
        .collect();

    let traffic = crate::routes::product_traffic::respond(state, user, pid, product_id)
        .await?
        .0;
    let service = |id: &str| traffic.services.iter().find(|s| s.id == id);
    let landing = service(guru_domain::product_traffic::LANDING_ID);
    let lead = service(guru_domain::product_traffic::LEAD_ID)
        .filter(|s| s.status != ServiceStatus::NotNeeded)
        .map(|s| match &s.outcome {
            Some(o) if o.current => match o.outcome {
                guru_domain::product_traffic::Outcome::Passed => Check::Passed,
                guru_domain::product_traffic::Outcome::Failed => Check::Failed,
            },
            Some(_) => Check::Changed,
            None => Check::Unconfirmed,
        });
    let metric = traffic
        .yandex
        .services
        .iter()
        .find(|s| s.id == guru_domain::product_yandex::METRIKA_ID)
        .and_then(|service| {
            conversion_check(
                service
                    .steps
                    .iter()
                    .map(|step| (step.id.as_str(), step.status)),
            )
        })
        .map(|check| (traffic.yandex.main_action.trim().to_owned(), check));
    let gate2 = Gate2Input {
        url: traffic.url.trim().to_owned(),
        route: match landing {
            Some(s) => service_check(s.status),
            None => Some(Check::Unconfirmed),
        },
        lead,
        metric,
        metric_evidence: traffic.conversion_evidence(product_id),
    };

    let card = guru_db::site_product_pages::get(pool, user.id, pid, product_id).await?;
    let card_field = |key| card.as_ref().map_or("", |row| row.field(key)).to_owned();
    let mut card_conditions = vec![card_field("delivery_description")];
    if let Some(card) = &card {
        let conditions: Vec<guru_domain::site_product_page::Condition> =
            serde_json::from_value(card.conditions.clone()).unwrap_or_default();
        card_conditions.extend(
            conditions
                .into_iter()
                .filter(|row| row.filled())
                .map(|row| {
                    [row.title.trim(), row.description.trim()]
                        .into_iter()
                        .filter(|text| !text.is_empty())
                        .collect::<Vec<_>>()
                        .join(": ")
                }),
        );
    }

    let allowed_cost = super::unit_economics::economic_source(state, user, pid, product_id)
        .await?
        .and_then(|source| {
            source.limits.allowed_cpa.map(|limit| {
                format!(
                    "Допустимая стоимость оплаченного заказа · {limit:.2} ₽ · версия расчёта {}",
                    source.model_version
                )
            })
        })
        .unwrap_or_default();
    let lifecycle = super::customer_lifecycle::entries(state, user, pid, Some(product_id)).await?;
    let mut lifecycle_ltv = Vec::new();
    let mut lifecycle_repeat = Vec::new();
    for entry in &lifecycle {
        for measurement in &entry.measurements {
            let scope = format!(
                "Сегмент {}, JTBD {}, {:?}, {} — {}, {} дней, N={}, {}",
                entry.research.segment_id,
                entry
                    .research
                    .jtbd_id
                    .map_or_else(|| "—".to_owned(), |id| id.to_string()),
                measurement.channel,
                measurement.cohort_start,
                measurement.cohort_end,
                measurement.horizon_days,
                measurement.observed_customers,
                measurement.source_labels.join(" · ")
            );
            if let Some(value) = measurement.historical_revenue_ltv {
                lifecycle_ltv.push(format!(
                    "{scope}: LTV выручки {value} {}",
                    measurement.currency.as_deref().unwrap_or("—")
                ));
            }
            if let Some(value) = measurement.repeat_rate {
                lifecycle_repeat.push(format!(
                    "{scope}: повторные покупатели {}%",
                    value * rust_decimal::Decimal::from(100)
                ));
            }
        }
    }
    let lifecycle_ltv_confirmed = !lifecycle_ltv.is_empty();
    let lifecycle_repeat_confirmed = !lifecycle_repeat.is_empty();
    if !lifecycle_ltv_confirmed {
        lifecycle_ltv.extend(lifecycle.iter().filter_map(|entry| {
            entry.forecast.as_ref().map(|forecast| {
                format!(
                    "Гипотеза: {} за {} дней · {}",
                    forecast.expected_revenue, forecast.horizon_days, entry.research.source
                )
            })
        }));
    }
    if !lifecycle_repeat_confirmed {
        lifecycle_repeat.extend(lifecycle.iter().flat_map(|entry| {
            entry
                .research
                .actions
                .iter()
                .map(|action| format!("{} · {} · {}", action.trigger, action.offer, action.channel))
        }));
    }
    let input = ProductInput {
        lifecycle_ltv,
        lifecycle_repeat,
        lifecycle_ltv_confirmed,
        lifecycle_repeat_confirmed,
        common: common(&company, competitors, gate2),
        offers,
        jobs: foundation
            .jtbd
            .iter()
            .map(|j| (j.id, j.text.clone()))
            .collect(),
        segments: foundation
            .segments
            .iter()
            .map(|s| (s.id, s.value.clone()))
            .collect(),
        positioning: if foundation.positioning.inherited {
            String::new()
        } else {
            foundation.positioning.value.clone()
        },
        usp: foundation.usp.value.clone(),
        description: foundation.description.value.clone(),
        description_ready: matches!(
            foundation.description.status,
            crate::routes::starting_point::BlockStatus::Ready
        ),
        intent: foundation.intent.value.clone(),
        keywords,
        demand,
        card_price: card.as_ref().map_or("", |row| row.price()).to_owned(),
        card_description: card_field("short_description"),
        card_result: card_field("meaning_text"),
        card_conditions,
        allowed_cost,
    };
    Ok(domain::product_facts(&input))
}

pub(super) async fn view(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    scope: Scope,
) -> ApiResult<MessageLogic> {
    require_scope(state, user, pid, scope).await?;
    Ok(match scope {
        Scope::Company => logic(&company(state, user, pid).await?, false),
        Scope::Product(product_id) => logic(&product(state, user, pid, product_id).await?, true),
    })
}

/// «Логика формирования + Проверка и источники» of the company message.
#[utoipa::path(get, path = "/api/projects/{id}/implementation/message/logic", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = MessageLogic), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_message_logic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<MessageLogic>> {
    Ok(Json(view(&state, &user, id, Scope::Company).await?))
}

/// «Логика формирования + Проверка и источники» of the product message.
#[utoipa::path(get, path = "/api/projects/{id}/products/{product_id}/implementation/message/logic", tag = "implementation",
    params(("id" = Uuid, Path), ("product_id" = Uuid, Path)),
    responses((status = 200, body = MessageLogic), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_product_message_logic(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, product_id)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<MessageLogic>> {
    Ok(Json(
        view(&state, &user, id, Scope::Product(product_id)).await?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_facts_require_current_conversion() {
        use YandexStatus::*;
        assert_eq!(conversion_check([("goal", Ready)].into_iter()), None);
        for (status, expected) in [
            (NotStarted, Some(Check::Unconfirmed)),
            (InProgress, Some(Check::Unconfirmed)),
            (Ready, Some(Check::Passed)),
            (Problem, Some(Check::Failed)),
            (Recheck, Some(Check::Unconfirmed)),
            (NotNeeded, None),
        ] {
            assert_eq!(
                conversion_check([("goal", Ready), ("conversion", status)].into_iter()),
                expected
            );
        }
    }
}
