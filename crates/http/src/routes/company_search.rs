//! Gate 3 company Search drafts use the same confirmed phrases and intent rules as the existing sources.

use std::collections::{HashMap, HashSet};

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use guru_db::company_search::{self as db, Group};
use guru_domain::comparison::Relevance;
use guru_domain::demand::Line;
use guru_domain::implementation_message_logic::query_intent;
use guru_domain::intent::Intent;
use guru_domain::{demand::Metric, search_build};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::{demand, starting_point::require_project};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/implementation/company-search",
            get(get_company_search),
        )
        .route(
            "/projects/{id}/implementation/company-search/groups",
            post(create_company_search_group),
        )
        .route(
            "/projects/{id}/implementation/company-search/groups/{group}",
            put(update_company_search_group),
        )
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySearchPhrase {
    pub key: String,
    pub text: String,
    pub relevance: Option<Relevance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<guru_domain::wordstat_semantics::FrequencyClassification>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySearchGroup {
    pub id: Uuid,
    pub version: i64,
    pub phrases: Vec<CompanySearchPhrase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forecast: Option<search_build::Assessment>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CompanySearchUnavailable {
    NeedsRelevance,
    AlreadyAssigned,
    LowRelevance,
    NoConfirmedPhrases,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySearchIntent {
    pub intent: Intent,
    pub candidates: Vec<CompanySearchPhrase>,
    pub groups: Vec<CompanySearchGroup>,
    pub unavailable: Option<CompanySearchUnavailable>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CompanySearch {
    pub intents: Vec<CompanySearchIntent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forecast: Option<search_build::Assessment>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanySearchMove {
    pub group: Uuid,
    pub version: i64,
    pub phrase_keys: Vec<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanySearchCreate {
    pub intent: Intent,
    pub phrase_keys: Vec<String>,
    #[serde(default)]
    pub moves: Vec<CompanySearchMove>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CompanySearchUpdate {
    pub version: i64,
    pub phrase_keys: Vec<String>,
    #[serde(default)]
    pub moves: Vec<CompanySearchMove>,
}

struct Phrase {
    line: Line,
    intent: Option<Intent>,
    relevance: Option<Relevance>,
    frequency: Option<guru_domain::wordstat_semantics::FrequencyClassification>,
    forecast: search_build::Phrase,
}

impl Phrase {
    fn eligible(&self) -> bool {
        matches!(self.relevance, Some(Relevance::High | Relevance::Medium))
    }

    fn view(&self) -> CompanySearchPhrase {
        CompanySearchPhrase {
            key: self.line.key.clone(),
            text: self.line.phrase.clone(),
            relevance: self.relevance,
            frequency: self.frequency.clone(),
        }
    }
}

struct Workspace {
    groups: Vec<Group>,
    phrases: Vec<Phrase>,
}

fn intent_key(intent: Intent) -> &'static str {
    match intent {
        Intent::Informational => "informational",
        Intent::Commercial => "commercial",
        Intent::Transactional => "transactional",
        Intent::Navigational => "navigational",
    }
}

fn forecast_phrase(phrases: &HashMap<&str, &Phrase>, key: &str) -> search_build::Phrase {
    phrases
        .get(key)
        .map(|phrase| phrase.forecast.clone())
        .unwrap_or_else(|| search_build::Phrase {
            key: key.to_owned(),
            text: key.to_owned(),
            impressions: None,
            clicks: None,
            budget: None,
        })
}

impl Workspace {
    async fn load(state: &AppState, user: &CurrentUser, project: Uuid) -> ApiResult<Self> {
        let ((lines, _, _), marks, groups) = tokio::try_join!(
            demand::company_lines(state, user, project),
            async {
                Ok::<_, ApiError>(
                    guru_db::comparison::phrases(&state.pool, user.id, project).await?,
                )
            },
            async { Ok::<_, ApiError>(db::groups(&state.pool, user.id, project).await?) },
        )?;
        let marks: HashMap<_, _> = marks
            .into_iter()
            .filter_map(|mark| Some((mark.key, Relevance::parse(mark.relevance.as_deref()?)?)))
            .collect();
        let stored: HashMap<_, _> = guru_db::demand::list(&state.pool, user.id, project)
            .await?
            .into_iter()
            .map(|row| (row.key.clone(), row))
            .collect();
        let frequencies = demand::frequency_by_key(lines.iter().filter_map(|line| {
            stored
                .get(&line.key)
                .map(|row| (line.key.as_str(), &row.wordstat))
        }));
        let phrases = lines
            .into_iter()
            .map(|line| {
                let values = stored
                    .get(&line.key)
                    .map(|row| row.values())
                    .unwrap_or_default();
                let forecast = search_build::Phrase {
                    key: line.key.clone(),
                    text: line.phrase.clone(),
                    impressions: search_build::metric(&values[Metric::Vol.index()]),
                    clicks: search_build::metric(&values[Metric::ForecastClicks.index()]),
                    budget: search_build::metric(&values[Metric::ForecastBudget.index()]),
                };
                Phrase {
                    frequency: frequencies.get(&line.key).cloned(),
                    forecast,
                    intent: query_intent(&line.phrase),
                    relevance: marks.get(&line.key).copied(),
                    line,
                }
            })
            .collect();
        Ok(Self { groups, phrases })
    }

    fn assigned(&self) -> HashSet<&str> {
        self.groups
            .iter()
            .flat_map(|group| group.phrase_keys.iter().map(String::as_str))
            .collect()
    }

    fn view(&self) -> CompanySearch {
        let phrases: HashMap<_, _> = self
            .phrases
            .iter()
            .map(|phrase| (phrase.line.key.as_str(), phrase))
            .collect();
        let assigned = self.assigned();
        let intents = Intent::ALL
            .into_iter()
            .filter_map(|intent| {
                let current: Vec<_> = self
                    .phrases
                    .iter()
                    .filter(|phrase| phrase.intent == Some(intent))
                    .collect();
                let groups: Vec<_> = self
                    .groups
                    .iter()
                    .filter(|group| group.intent == intent_key(intent))
                    .map(|group| CompanySearchGroup {
                        id: group.id,
                        version: group.version,
                        forecast: Some(search_build::assess(
                            &group
                                .phrase_keys
                                .iter()
                                .map(|key| forecast_phrase(&phrases, key))
                                .collect::<Vec<_>>(),
                            search_build::AssessInput::default(),
                        )),
                        phrases: group
                            .phrase_keys
                            .iter()
                            .map(|key| {
                                phrases.get(key.as_str()).map_or_else(
                                    || CompanySearchPhrase {
                                        key: key.clone(),
                                        text: key.clone(),
                                        relevance: None,
                                        frequency: None,
                                    },
                                    |phrase| phrase.view(),
                                )
                            })
                            .collect(),
                    })
                    .collect();
                if current.is_empty() && groups.is_empty() {
                    return None;
                }
                let candidates: Vec<_> = current
                    .iter()
                    .filter(|phrase| {
                        phrase.eligible() && !assigned.contains(phrase.line.key.as_str())
                    })
                    .map(|phrase| phrase.view())
                    .collect();
                let unavailable = if !candidates.is_empty() {
                    None
                } else if current.is_empty() {
                    Some(CompanySearchUnavailable::NoConfirmedPhrases)
                } else if current.iter().any(|phrase| phrase.relevance.is_none()) {
                    Some(CompanySearchUnavailable::NeedsRelevance)
                } else if current.iter().any(|phrase| phrase.eligible()) {
                    Some(CompanySearchUnavailable::AlreadyAssigned)
                } else {
                    Some(CompanySearchUnavailable::LowRelevance)
                };
                Some(CompanySearchIntent {
                    intent,
                    candidates,
                    groups,
                    unavailable,
                })
            })
            .collect();
        let forecast = (!assigned.is_empty()).then(|| {
            search_build::assess(
                &self
                    .groups
                    .iter()
                    .flat_map(|group| &group.phrase_keys)
                    .map(|key| forecast_phrase(&phrases, key))
                    .collect::<Vec<_>>(),
                search_build::AssessInput::default(),
            )
        });
        CompanySearch { intents, forecast }
    }

    fn validate(
        &self,
        intent: &str,
        keys: &[String],
        current: Option<&Group>,
        moves: &[CompanySearchMove],
    ) -> ApiResult<()> {
        let requested: HashSet<_> = keys.iter().map(String::as_str).collect();
        if requested.is_empty() || requested.len() != keys.len() {
            return Err(ApiError::validation(
                "phrase_keys",
                "Выберите хотя бы одну фразу без повторов.",
            ));
        }
        let assigned = self.assigned();
        let eligible: HashSet<_> = self
            .phrases
            .iter()
            .filter(|phrase| {
                phrase
                    .intent
                    .is_some_and(|value| intent_key(value) == intent)
                    && phrase.eligible()
            })
            .map(|phrase| phrase.line.key.as_str())
            .collect();
        let retained: HashSet<_> = current
            .into_iter()
            .flat_map(|group| group.phrase_keys.iter().map(String::as_str))
            .collect();
        let mut moved = HashSet::new();
        let mut sources = HashSet::new();
        for movement in moves {
            let source = self
                .groups
                .iter()
                .find(|group| {
                    group.id == movement.group
                        && group.intent == intent
                        && group.version == movement.version
                        && current.is_none_or(|current| current.id != group.id)
                })
                .ok_or(ApiError::Conflict(serde_json::Value::Null))?;
            if !sources.insert(source.id)
                || movement.phrase_keys.is_empty()
                || movement.phrase_keys.iter().any(|key| {
                    !source.phrase_keys.contains(key)
                        || !requested.contains(key.as_str())
                        || !moved.insert(key.as_str())
                })
            {
                return Err(ApiError::validation(
                    "moves",
                    "Проверьте фразы и группы переноса.",
                ));
            }
        }
        for key in requested.difference(&retained) {
            if assigned.contains(key) && !moved.contains(key) {
                return Err(ApiError::Conflict(serde_json::Value::Null));
            }
            if !eligible.contains(key) {
                return Err(ApiError::validation(
                    "phrase_keys",
                    "Выберите подтверждённые фразы этого намерения с высокой или средней релевантностью.",
                ));
            }
        }
        Ok(())
    }
}

#[utoipa::path(get, path = "/api/projects/{id}/implementation/company-search", tag = "implementation",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CompanySearch), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_company_search(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
) -> ApiResult<Json<CompanySearch>> {
    require_project(&state, &user, project).await?;
    Ok(Json(Workspace::load(&state, &user, project).await?.view()))
}

#[utoipa::path(post, path = "/api/projects/{id}/implementation/company-search/groups", tag = "implementation",
    params(("id" = Uuid, Path)), request_body = CompanySearchCreate,
    responses((status = 200, body = CompanySearch), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn create_company_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(input): Json<CompanySearchCreate>,
) -> ApiResult<Json<CompanySearch>> {
    require_project(&state, &user, project).await?;
    let workspace = Workspace::load(&state, &user, project).await?;
    let intent = intent_key(input.intent);
    workspace.validate(intent, &input.phrase_keys, None, &input.moves)?;
    save(
        &state,
        &user,
        project,
        intent,
        &input.phrase_keys,
        None,
        input.moves,
    )
    .await
}

#[utoipa::path(put, path = "/api/projects/{id}/implementation/company-search/groups/{group}", tag = "implementation",
    params(("id" = Uuid, Path), ("group" = Uuid, Path)), request_body = CompanySearchUpdate,
    responses((status = 200, body = CompanySearch), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn update_company_search_group(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project, group)): Path<(Uuid, Uuid)>,
    Json(input): Json<CompanySearchUpdate>,
) -> ApiResult<Json<CompanySearch>> {
    require_project(&state, &user, project).await?;
    let workspace = Workspace::load(&state, &user, project).await?;
    let current = workspace
        .groups
        .iter()
        .find(|row| row.id == group)
        .ok_or(ApiError::NotFound)?;
    if current.version != input.version {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    workspace.validate(
        &current.intent,
        &input.phrase_keys,
        Some(current),
        &input.moves,
    )?;
    save(
        &state,
        &user,
        project,
        &current.intent,
        &input.phrase_keys,
        Some((group, input.version)),
        input.moves,
    )
    .await
}

async fn save(
    state: &AppState,
    user: &CurrentUser,
    project: Uuid,
    intent: &str,
    phrases: &[String],
    current: Option<(Uuid, i64)>,
    moves: Vec<CompanySearchMove>,
) -> ApiResult<Json<CompanySearch>> {
    let moves: Vec<_> = moves
        .into_iter()
        .map(|movement| db::PhraseMove {
            group: movement.group,
            version: movement.version,
            phrase_keys: movement.phrase_keys,
        })
        .collect();
    match db::save(&state.pool, project, intent, phrases, current, &moves).await {
        Ok(true) => Ok(Json(Workspace::load(state, user, project).await?.view())),
        Ok(false) => Err(ApiError::Conflict(serde_json::Value::Null)),
        Err(error) if guru_db::is_unique_violation(&error, "company_search_group_phrases_pkey") => {
            Err(ApiError::Conflict(serde_json::Value::Null))
        }
        Err(error) => Err(error.into()),
    }
}
