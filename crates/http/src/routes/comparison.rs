//! Gate 1 «Сравнение проектов · Компания»: competitors found by the company search phrases.
//! Rules: docs/domain/01-gates-0-2.md «Сравнение проектов · Компания».

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, State};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use guru_db::comparison::NewCompetitor;
use guru_domain::comparison::{self as domain, Counts, Field, Kind, Relevance};
use guru_domain::demand::{Metric, query_number};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::{BlockStatus, require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/company-comparison",
            get(get_company_comparison),
        )
        .route(
            "/projects/{id}/company-comparison/competitors",
            post(add_company_competitor),
        )
        .route(
            "/projects/{id}/company-comparison/competitors/{competitor_id}",
            patch(update_company_competitor),
        )
        .route(
            "/projects/{id}/company-comparison/competitors/{competitor_id}/remove",
            post(remove_company_competitor),
        )
        .route(
            "/projects/{id}/company-comparison/found",
            put(set_company_competitor_found),
        )
        .route(
            "/projects/{id}/company-comparison/phrase",
            put(set_company_search_phrase),
        )
        .route(
            "/projects/{id}/company-comparison/finish",
            post(finish_company_search),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ComparisonPhrase {
    /// Normalized phrase; the same key as the «Спрос · Компания» row.
    pub key: String,
    pub value: String,
    /// «Примерное количество запросов» as a number; none → «Частотность не указана».
    pub frequency: Option<f64>,
    pub relevance: Option<Relevance>,
    /// «Поиск завершён».
    pub finished: bool,
    /// Shown in the comparison («Показать у конкурентов»).
    pub selected: bool,
    /// Rated and finished.
    pub processed: bool,
    /// Shown competitors found by this phrase, per type.
    pub counts: Counts,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ComparisonCompetitor {
    pub id: Uuid,
    /// Name → site domain → domain → «Конкурент N».
    pub title: String,
    pub name: String,
    /// As typed.
    pub domain: String,
    /// Normalized; empty when not a site address.
    pub site_domain: String,
    pub kind: Option<Kind>,
    /// Keys of the current phrases it was found by, in phrase order.
    pub found: Vec<String>,
    pub serp_title: String,
    pub serp_description: String,
    pub positioning: String,
    pub strengths: String,
    pub weaknesses: String,
    pub takeaway: String,
    pub differentiate: String,
}

/// «Наша компания (авто)».
#[derive(Debug, Serialize, ToSchema)]
pub struct ComparisonOwn {
    pub name: String,
    /// Gate 0 passport geography; empty → «Не заполнено в Gate 0».
    pub geography: String,
    /// Home page URL (passport website).
    pub landing: String,
    /// Gate 0 company positioning.
    pub positioning: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanyComparison {
    pub status: BlockStatus,
    /// Answers of close and far competitors that are filled.
    pub filled: u32,
    /// Answers needed; 0 → no status in the header and not counted in Gate 1.
    pub total: u32,
    pub phrases: Vec<ComparisonPhrase>,
    /// Shown competitors, oldest first («N колонок»).
    pub competitors: Vec<ComparisonCompetitor>,
    pub own: ComparisonOwn,
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<CompanyComparison> {
    let pool = &state.pool;
    let project = guru_db::projects::get_for_user(pool, user.id, pid)
        .await?
        .ok_or(ApiError::NotFound)?;
    let demand = crate::routes::demand::lines_with_values(state, user, pid).await?;
    let active: HashSet<String> = demand.iter().map(|(l, _)| l.key.clone()).collect();
    let order: HashMap<&str, usize> = demand
        .iter()
        .enumerate()
        .map(|(i, (l, _))| (l.key.as_str(), i))
        .collect();

    let rows = guru_db::comparison::competitors(pool, user.id, pid).await?;
    let competitors: Vec<ComparisonCompetitor> = rows
        .into_iter()
        .filter(|c| domain::visible(c.found.iter().map(String::as_str), &c.domain, &active))
        .enumerate()
        .map(|(i, c)| {
            let mut found: Vec<String> =
                c.found.into_iter().filter(|k| active.contains(k)).collect();
            found.sort_by_key(|k| order.get(k.as_str()).copied());
            ComparisonCompetitor {
                id: c.id,
                title: domain::title(&c.name, &c.site_domain, &c.domain, i),
                kind: c.kind.as_deref().and_then(Kind::parse),
                found,
                name: c.name,
                domain: c.domain,
                site_domain: c.site_domain,
                serp_title: c.serp_title,
                serp_description: c.serp_description,
                positioning: c.positioning,
                strengths: c.strengths,
                weaknesses: c.weaknesses,
                takeaway: c.takeaway,
                differentiate: c.differentiate,
            }
        })
        .collect();

    let stored: HashMap<String, guru_db::comparison::PhraseRow> =
        guru_db::comparison::phrases(pool, user.id, pid)
            .await?
            .into_iter()
            .map(|p| (p.key.clone(), p))
            .collect();
    let phrases = demand
        .iter()
        .map(|(line, values)| {
            let saved = stored.get(&line.key);
            let relevance = saved
                .and_then(|p| p.relevance.as_deref())
                .and_then(Relevance::parse);
            let finished = saved.is_some_and(|p| p.finished);
            let mut counts = Counts::default();
            competitors
                .iter()
                .filter(|c| c.found.contains(&line.key))
                .for_each(|c| counts.add(c.kind));
            ComparisonPhrase {
                key: line.key.clone(),
                value: line.phrase.clone(),
                frequency: query_number(&values[Metric::QueryCount.index()]),
                relevance,
                finished,
                selected: saved.is_some_and(|p| p.selected),
                processed: finished && relevance.is_some(),
                counts,
            }
        })
        .collect();

    let answers: Vec<domain::Answer> = competitors
        .iter()
        .map(|c| domain::Answer {
            kind: c.kind,
            serp: !c.serp_title.trim().is_empty() || !c.serp_description.trim().is_empty(),
        })
        .collect();
    let (status, filled, total) = domain::status(&answers);

    let profile = guru_db::profiles::get(pool, user.id, pid).await?;
    let positioning = guru_db::positioning::get(pool, user.id, pid).await?;
    let positioning = crate::routes::positioning::domain_of(positioning.as_ref());
    let text = |v: Option<&str>| v.map(str::trim).unwrap_or_default().to_string();
    Ok(CompanyComparison {
        status: status.into(),
        filled,
        total,
        phrases,
        competitors,
        own: ComparisonOwn {
            name: project.name,
            geography: text(profile.as_ref().and_then(|p| p.geography.as_deref())),
            landing: text(profile.as_ref().and_then(|p| p.website.as_deref())),
            positioning: text(positioning.unified.as_deref()),
        },
    })
}

/// The phrase must be one of the current company demand phrases.
async fn require_phrase(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    key: &str,
) -> ApiResult<()> {
    let lines = crate::routes::demand::lines_with_values(state, user, pid).await?;
    if lines.iter().any(|(l, _)| l.key == key) {
        Ok(())
    } else {
        Err(ApiError::validation("key", "Этого запроса нет в списке."))
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/company-comparison", tag = "analytics", params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanyComparison), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_comparison(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
) -> ApiResult<Json<CompanyComparison>> {
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompetitorAddInput {
    /// The current search phrase.
    pub key: String,
    pub domain: String,
    #[serde(default)]
    pub name: String,
    /// «Заголовок в выдаче».
    #[serde(default)]
    pub title: String,
    pub kind: Option<Kind>,
}

/// What «Добавить конкурента» did.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AddOutcome {
    /// A new competitor, found by the phrase.
    Added,
    /// A competitor with this domain is now found by the phrase.
    Marked,
    /// It was already found by the phrase.
    Already,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompetitorAdded {
    pub outcome: AddOutcome,
    pub competitor_id: Uuid,
    pub comparison: CompanyComparison,
}

#[utoipa::path(post, path = "/api/projects/{id}/company-comparison/competitors", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = CompetitorAddInput,
    responses((status = 200, body = CompetitorAdded), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn add_company_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<CompetitorAddInput>,
) -> ApiResult<Json<CompetitorAdded>> {
    require_project(&state, &user, id).await?;
    require_phrase(&state, &user, id, &input.key).await?;
    let site = domain::normalize_domain(&input.domain).ok_or_else(|| {
        ApiError::validation("domain", "Введите корректный домен или адрес сайта")
    })?;
    let existing = guru_db::comparison::competitors(&state.pool, user.id, id)
        .await?
        .into_iter()
        .find(|c| {
            domain::normalize_domain(if c.domain.trim().is_empty() {
                &c.site_domain
            } else {
                &c.domain
            })
            .as_deref()
                == Some(&site)
        });
    let (outcome, competitor_id) = if let Some(c) = existing {
        let changed =
            guru_db::comparison::set_found(&state.pool, user.id, id, c.id, &input.key, true)
                .await?
                .ok_or(ApiError::NotFound)?;
        (
            if changed {
                AddOutcome::Marked
            } else {
                AddOutcome::Already
            },
            c.id,
        )
    } else {
        let name = input.name.trim();
        let title = input.title.trim();
        if name.is_empty() {
            return Err(ApiError::validation("name", "Введите название конкурента"));
        }
        if title.is_empty() {
            return Err(ApiError::validation("title", "Введите заголовок из выдачи"));
        }
        let kind = input
            .kind
            .ok_or_else(|| ApiError::validation("kind", "Выберите тип конкурента"))?;
        for (field, v) in [
            ("name", name),
            ("title", title),
            ("domain", input.domain.trim()),
        ] {
            if v.chars().count() > domain::MAX_TEXT {
                return Err(ApiError::validation(field, "Слишком длинный текст."));
            }
        }
        let new = NewCompetitor {
            name,
            domain: input.domain.trim(),
            site_domain: &site,
            kind: kind.key(),
            serp_title: title,
            key: &input.key,
        };
        let cid = guru_db::comparison::add(&state.pool, user.id, id, new)
            .await?
            .ok_or(ApiError::NotFound)?;
        (AddOutcome::Added, cid)
    };
    Ok(Json(CompetitorAdded {
        outcome,
        competitor_id,
        comparison: build(&state, &user, id).await?,
    }))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompetitorUpdateInput {
    /// A text field; with `value`.
    pub field: Option<Field>,
    #[serde(default)]
    pub value: String,
    /// Change the type instead (null = «Не классифицирован» is not offered; omit `field`).
    pub kind: Option<Kind>,
}

#[utoipa::path(patch, path = "/api/projects/{id}/company-comparison/competitors/{competitor_id}", tag = "analytics",
    params(("id" = Uuid, Path), ("competitor_id" = Uuid, Path)), request_body = CompetitorUpdateInput,
    responses((status = 200, body = CompanyComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn update_company_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, cid)): Path<(Uuid, Uuid)>,
    Json(input): Json<CompetitorUpdateInput>,
) -> ApiResult<Json<CompanyComparison>> {
    require_project(&state, &user, id).await?;
    let found = match (input.field, input.kind) {
        (Some(Field::Domain), _) => {
            let raw = input.value.trim();
            let site = domain::normalize_domain(raw);
            if !raw.is_empty() && site.is_none() {
                return Err(ApiError::validation(
                    "domain",
                    "Введите домен или URL сайта либо магазина.",
                ));
            }
            guru_db::comparison::set_domain(
                &state.pool,
                user.id,
                id,
                cid,
                raw,
                &site.unwrap_or_default(),
            )
            .await?
        }
        (Some(field), _) => {
            if input.value.chars().count() > domain::MAX_TEXT {
                return Err(ApiError::validation(
                    field.column(),
                    "Слишком длинный текст.",
                ));
            }
            guru_db::comparison::set_column(
                &state.pool,
                user.id,
                id,
                cid,
                field.column(),
                Some(&input.value),
            )
            .await?
        }
        (None, Some(kind)) => {
            guru_db::comparison::set_column(&state.pool, user.id, id, cid, "kind", Some(kind.key()))
                .await?
        }
        (None, None) => return Err(ApiError::validation("field", "Укажите поле.")),
    };
    if !found {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[utoipa::path(post, path = "/api/projects/{id}/company-comparison/competitors/{competitor_id}/remove", tag = "analytics",
    params(("id" = Uuid, Path), ("competitor_id" = Uuid, Path)),
    responses((status = 200, body = CompanyComparison), (status = 404, body = ErrorBody)))]
pub async fn remove_company_competitor(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, cid)): Path<(Uuid, Uuid)>,
) -> ApiResult<Json<CompanyComparison>> {
    require_project(&state, &user, id).await?;
    if !guru_db::comparison::delete(&state.pool, user.id, id, cid).await? {
        return Err(ApiError::NotFound);
    }
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FoundInput {
    pub competitor_id: Uuid,
    pub key: String,
    pub found: bool,
}

#[utoipa::path(put, path = "/api/projects/{id}/company-comparison/found", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = FoundInput,
    responses((status = 200, body = CompanyComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_competitor_found(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<FoundInput>,
) -> ApiResult<Json<CompanyComparison>> {
    require_project(&state, &user, id).await?;
    require_phrase(&state, &user, id, &input.key).await?;
    guru_db::comparison::set_found(
        &state.pool,
        user.id,
        id,
        input.competitor_id,
        &input.key,
        input.found,
    )
    .await?
    .ok_or(ApiError::NotFound)?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct PhraseInput {
    pub key: String,
    /// Set the relevance; `""` = «Не оценено». Omit to keep.
    pub relevance: Option<String>,
    /// Show / hide in the comparison. Omit to keep.
    pub selected: Option<bool>,
}

#[utoipa::path(put, path = "/api/projects/{id}/company-comparison/phrase", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = PhraseInput,
    responses((status = 200, body = CompanyComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_company_search_phrase(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<PhraseInput>,
) -> ApiResult<Json<CompanyComparison>> {
    require_project(&state, &user, id).await?;
    require_phrase(&state, &user, id, &input.key).await?;
    let relevance = match input.relevance.as_deref() {
        None => None,
        Some("") => Some(None),
        Some(v) => Some(Some(
            Relevance::parse(v)
                .ok_or_else(|| ApiError::validation("relevance", "Неизвестная релевантность."))?
                .key(),
        )),
    };
    guru_db::comparison::set_phrase(
        &state.pool,
        user.id,
        id,
        &input.key,
        relevance,
        None,
        input.selected,
    )
    .await?;
    Ok(Json(build(&state, &user, id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct FinishInput {
    pub key: String,
}

/// «Завершить поиск по выбранному запросу»: finished; selected too when some competitor was found by it.
#[utoipa::path(post, path = "/api/projects/{id}/company-comparison/finish", tag = "analytics",
    params(("id" = Uuid, Path)), request_body = FinishInput,
    responses((status = 200, body = CompanyComparison), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn finish_company_search(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(id): Path<Uuid>,
    Json(input): Json<FinishInput>,
) -> ApiResult<Json<CompanyComparison>> {
    require_project(&state, &user, id).await?;
    let before = build(&state, &user, id).await?;
    let phrase = before
        .phrases
        .iter()
        .find(|p| p.key == input.key)
        .ok_or_else(|| ApiError::validation("key", "Этого запроса нет в списке."))?;
    let select = (phrase.counts.total > 0 && !phrase.selected).then_some(true);
    guru_db::comparison::set_phrase(
        &state.pool,
        user.id,
        id,
        &input.key,
        None,
        Some(true),
        select,
    )
    .await?;
    Ok(Json(build(&state, &user, id).await?))
}
