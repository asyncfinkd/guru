//! Page-visit goals of the existing bound Metrika counter. Only evidence is stored locally;
//! the goal inventory and IDs are always read from Metrika.
use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};
use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};
use guru_domain::yandex::{self as provider, Source};
use guru_integrations::yandex::metrika::{ControlPageview, MetrikaGoal};
use serde::{Deserialize, Serialize};
use sqlx::{Postgres, Transaction};
use url::Url;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    metrika_goal::bound_counter,
    starting_point::require_project,
    yandex::{account, fresh_access, yerr},
};
use crate::{
    AppState,
    error::{ApiError, ApiResult, ErrorBody},
    extract::CurrentUser,
};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PageGoalDraft {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PageGoalTest {
    pub id: Uuid,
    pub url: String,
    pub positive: bool,
    pub started_at: DateTime<Utc>,
    pub checked_at: Option<DateTime<Utc>>,
    pub hit_at: Option<NaiveDateTime>,
    #[serde(default)]
    pub first_seen_at: Option<DateTime<Utc>>,
    pub reaches: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PageGoalEvidence {
    pub draft: PageGoalDraft,
    pub expression: String,
    pub counter: String,
    pub target: String,
    pub grant_id: Uuid,
    pub goal_id: Option<String>,
    /// A successful POST ID awaiting inventory confirmation. Never submit twice.
    #[serde(default)]
    pub pending_goal_id: Option<String>,
    #[serde(default)]
    pub goal_name: Option<String>,
    #[serde(default)]
    pub condition_type: Option<String>,
    #[serde(default)]
    pub condition_url: Option<String>,
    pub checked_at: DateTime<Utc>,
    pub status: String,
    pub error: Option<String>,
    pub positive: Option<PageGoalTest>,
    pub negative: Option<PageGoalTest>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PageGoalView {
    pub counter: String,
    pub target: String,
    pub read: bool,
    pub write_scope: bool,
    pub write_permission: bool,
    pub goals: Vec<super::metrika_goal::MetrikaGoalOption>,
    pub evidence: Vec<PageGoalEvidence>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum PageGoalAction {
    Preview {
        draft: PageGoalDraft,
    },
    Create {
        draft: PageGoalDraft,
        counter: String,
        expression: String,
    },
    StartTest {
        goal_id: String,
        positive: bool,
        path: String,
    },
    CheckTest {
        goal_id: String,
        test_id: Uuid,
    },
}

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/projects/{id}/traffic-readiness/metrika/page-goals",
        get(get_page_goals).post(act_page_goal),
    )
}

struct Binding {
    counter: String,
    target: String,
    grant_id: Uuid,
    token: String,
    write_scope: bool,
    write_permission: bool,
    visit_timeout: i64,
}

impl Binding {
    fn matches(&self, evidence: &PageGoalEvidence) -> bool {
        evidence.counter == self.counter
            && evidence.target == self.target
            && evidence.grant_id == self.grant_id
    }

    fn url(&self, path: &str) -> ApiResult<Url> {
        if !path.starts_with('/')
            || path.starts_with("//")
            || path.len() > 1000
            || path.contains(['?', '#', '\\'])
            || path.chars().any(char::is_control)
        {
            return Err(ApiError::validation(
                "path",
                "Укажите точный путь страницы, без параметров и фрагмента.",
            ));
        }
        let base = Url::parse(&self.target)
            .map_err(|_| ApiError::validation("path", "Некорректный домен."))?;
        let url = base
            .join(path)
            .map_err(|_| ApiError::validation("path", "Некорректный путь."))?;
        if url.origin() != base.origin() || url.path() != path {
            return Err(ApiError::validation(
                "path",
                "Путь должен быть каноническим и принадлежать домену проекта.",
            ));
        }
        Ok(url)
    }
}

async fn binding(state: &AppState, user: &CurrentUser, project: Uuid) -> ApiResult<Binding> {
    require_project(state, user, project).await?;
    let counter = bound_counter(state, user, project).await?;
    let acc = account(state, user, project, Source::Metrika).await?;
    let target = acc
        .resource_target
        .clone()
        .ok_or(ApiError::Conflict(serde_json::Value::Null))?;
    let grant_id = acc.id;
    let token = fresh_access(state, &acc, false).await?;
    let (write_permission, visit_timeout) = state
        .integrations
        .yandex
        .metrika_counter_goal_access(&token, &counter, &target)
        .await
        .map_err(yerr)?;
    // Refresh may have changed the granted scopes.
    let acc = account(state, user, project, Source::Metrika).await?;
    if acc.id != grant_id
        || acc.resource_id.as_deref() != Some(&counter)
        || acc.resource_target.as_deref() != Some(&target)
    {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    Ok(Binding {
        counter,
        target,
        token,
        grant_id,
        write_scope: provider::scope_covers(&acc.scopes, "metrika:write"),
        write_permission,
        visit_timeout,
    })
}

fn escape_regex(raw: &str) -> String {
    let mut escaped = String::new();
    for ch in raw.chars() {
        if ".^$*+?()[]{}|\\".contains(ch) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

fn expression(url: &Url) -> String {
    format!(
        "^https?://{}{}(?:\\?.*)?$",
        escape_regex(url.host_str().unwrap_or_default()),
        escape_regex(url.path())
    )
}

fn draft_evidence(binding: &Binding, draft: PageGoalDraft) -> ApiResult<PageGoalEvidence> {
    let name = draft.name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(ApiError::validation(
            "name",
            "Укажите название цели (до 200 символов).",
        ));
    }
    let url = binding.url(&draft.path)?;
    Ok(PageGoalEvidence {
        draft: PageGoalDraft {
            name,
            path: draft.path,
        },
        expression: expression(&url),
        counter: binding.counter.clone(),
        target: binding.target.clone(),
        grant_id: binding.grant_id,
        goal_id: None,
        pending_goal_id: None,
        goal_name: None,
        condition_type: None,
        condition_url: None,
        checked_at: Utc::now(),
        status: "preview".into(),
        error: None,
        positive: None,
        negative: None,
    })
}

fn single_condition(goal: &MetrikaGoal) -> Option<(&str, &str)> {
    let conditions = goal.criteria.get("conditions")?.as_array()?;
    if goal.kind != "url" || conditions.len() != 1 {
        return None;
    }
    Some((
        conditions[0]["type"].as_str()?,
        conditions[0]["url"].as_str()?,
    ))
}

fn exact_condition(goal: &MetrikaGoal, evidence: &PageGoalEvidence) -> bool {
    match single_condition(goal) {
        Some(("regexp", url)) => url == evidence.expression,
        // Existing native exact-path goals include UTM visits by Metrika's documented matching
        // rules. The counter itself has already been checked against the project domain.
        Some(("exact", url)) => {
            url == evidence.draft.path
                || Url::parse(&evidence.target)
                    .ok()
                    .and_then(|base| base.join(&evidence.draft.path).ok())
                    .is_some_and(|page| url == page.as_str())
        }
        _ => false,
    }
}

fn reconcile(evidence: &mut PageGoalEvidence, goals: &[MetrikaGoal]) {
    let matching: Vec<_> = goals
        .iter()
        .filter(|goal| exact_condition(goal, evidence))
        .collect();
    let conflict = matching.len() > 1
        || goals
            .iter()
            .any(|goal| goal.name == evidence.draft.name && !exact_condition(goal, evidence));
    if conflict {
        evidence.status = "error".into();
        evidence.error = Some("goal_conflict".into());
        evidence.goal_id = None;
        evidence.goal_name = None;
        evidence.condition_type = None;
        evidence.condition_url = None;
    } else if evidence
        .pending_goal_id
        .as_deref()
        .is_some_and(|id| !matching.iter().any(|goal| goal.id == id))
    {
        evidence.status = "error".into();
        evidence.error = Some("confirmation_pending".into());
    } else if let Some(goal) = matching.first() {
        evidence.pending_goal_id = None;
        let (kind, url) = single_condition(goal).expect("matched exact condition");
        if evidence.goal_id.as_deref() != Some(goal.id.as_str())
            || evidence.condition_type.as_deref() != Some(kind)
            || evidence.condition_url.as_deref() != Some(url)
        {
            evidence.positive = None;
            evidence.negative = None;
        }
        evidence.goal_id = Some(goal.id.clone());
        evidence.goal_name = Some(goal.name.clone());
        evidence.condition_type = Some(kind.to_owned());
        evidence.condition_url = Some(url.to_owned());
        evidence.error = None;
        evidence.status = status(evidence).into();
    } else if evidence.goal_id.take().is_some() {
        evidence.goal_name = None;
        evidence.condition_type = None;
        evidence.condition_url = None;
        evidence.error = Some("goal_missing".into());
        evidence.status = "error".into();
        evidence.positive = None;
        evidence.negative = None;
    }
}

fn status(e: &PageGoalEvidence) -> &'static str {
    match (&e.positive, &e.negative) {
        (Some(p), Some(n)) if p.reaches.is_some_and(|r| r > 0) && n.reaches == Some(0) => "working",
        (Some(p), _) if p.reaches == Some(0) => "error",
        (_, Some(n)) if n.reaches.is_some_and(|r| r > 0) => "error",
        (Some(p), _) if p.error.is_some() => "error",
        (_, Some(n)) if n.error.is_some() => "error",
        (None, None) => "created",
        _ => "waiting",
    }
}

async fn inventory(state: &AppState, b: &Binding) -> ApiResult<Vec<MetrikaGoal>> {
    state
        .integrations
        .yandex
        .metrika_goals(&b.token, &b.counter)
        .await
        .map_err(yerr)
}

async fn evidence(pool: &sqlx::PgPool, project: Uuid) -> ApiResult<Vec<PageGoalEvidence>> {
    let saved: Option<sqlx::types::Json<Vec<PageGoalEvidence>>> =
        sqlx::query_scalar("select page_goal_evidence from metrika_company where project_id = $1")
            .bind(project)
            .fetch_optional(pool)
            .await?;
    Ok(saved.map_or_else(Vec::new, |value| value.0))
}

async fn save(
    tx: &mut Transaction<'_, Postgres>,
    project: Uuid,
    rows: &[PageGoalEvidence],
) -> ApiResult<()> {
    sqlx::query(
        "insert into metrika_company (project_id, page_goal_evidence) values ($1,$2)
        on conflict (project_id) do update set page_goal_evidence = excluded.page_goal_evidence",
    )
    .bind(project)
    .bind(sqlx::types::Json(rows))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness/metrika/page-goals", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), responses((status = 200, body = PageGoalView), (status = 401, body = ErrorBody), (status = 409, body = ErrorBody)))]
pub async fn get_page_goals(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
) -> ApiResult<Json<PageGoalView>> {
    let b = binding(&state, &user, project).await?;
    let goals = inventory(&state, &b).await?;
    let mut evidence = evidence(&state.pool, project).await?;
    evidence.retain(|e| b.matches(e));
    for e in &mut evidence {
        reconcile(e, &goals);
    }
    Ok(Json(PageGoalView {
        counter: b.counter,
        target: b.target,
        read: true,
        write_scope: b.write_scope,
        write_permission: b.write_permission,
        evidence,
        goals: goals
            .into_iter()
            .map(|g| super::metrika_goal::MetrikaGoalOption {
                id: g.id,
                name: g.name,
                kind: g.kind,
                criteria: g.criteria,
            })
            .collect(),
    }))
}

async fn check_page(b: &Binding, path: &str) -> ApiResult<()> {
    let url = b.url(path)?;
    let result = guru_integrations::legal_pages::read_public_page(&b.target, url.as_str())
        .await
        .map_err(|_| ApiError::validation("path", "Не удалось открыть публичную страницу."))?;
    if result.code != Some(200)
        || Url::parse(&result.url)
            .ok()
            .is_none_or(|u| u.origin() != url.origin() || u.path() != path)
        || !result.content_type.contains("text/html")
    {
        return Err(ApiError::validation(
            "path",
            "Страница не открывается по указанному точному адресу.",
        ));
    }
    Ok(())
}

#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/metrika/page-goals", tag = "traffic-readiness",
    params(("id" = Uuid, Path)), request_body = PageGoalAction,
    responses((status = 200, body = PageGoalEvidence), (status = 401, body = ErrorBody), (status = 409, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn act_page_goal(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project): Path<Uuid>,
    Json(action): Json<PageGoalAction>,
) -> ApiResult<Json<PageGoalEvidence>> {
    let b = binding(&state, &user, project).await?;
    let mut tx = state.pool.begin().await?;
    // Serialize by counter (including across projects) and by project, without queuing a long provider request.
    let locked: bool =
        sqlx::query_scalar("select pg_try_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("metrika-page-goals:{}", b.counter))
            .fetch_one(&mut *tx)
            .await?;
    if !locked {
        return Err(ApiError::Busy(
            "Счётчик уже проверяется. Повторите попытку.",
        ));
    }
    let locked: bool =
        sqlx::query_scalar("select pg_try_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("metrika-page-goals:{project}"))
            .fetch_one(&mut *tx)
            .await?;
    if !locked {
        return Err(ApiError::Busy(
            "Цели проекта уже проверяются. Повторите попытку.",
        ));
    }
    let bound: Option<Uuid> = sqlx::query_scalar("select id from oauth_accounts where id = $1 and resource_id = $2 and resource_target = $3 for share")
        .bind(b.grant_id).bind(&b.counter).bind(&b.target).fetch_optional(&mut *tx).await?;
    if bound.is_none() {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    let goals = inventory(&state, &b).await?;
    let mut rows = evidence(&state.pool, project).await?;
    let mut result = match action {
        PageGoalAction::Preview { draft } => {
            let mut e = draft_evidence(&b, draft)?;
            check_page(&b, &e.draft.path).await?;
            reconcile(&mut e, &goals);
            return Ok(Json(e));
        }
        PageGoalAction::Create {
            draft,
            counter,
            expression,
        } => {
            let mut e = draft_evidence(&b, draft)?;
            if counter != b.counter || expression != e.expression {
                return Err(ApiError::Conflict(serde_json::Value::Null));
            }
            if let Some(previous) = rows
                .iter()
                .find(|r| b.matches(r) && r.expression == e.expression)
            {
                let draft = e.draft;
                e = previous.clone();
                e.draft = draft;
            }
            check_page(&b, &e.draft.path).await?;
            ensure_goal(&state.integrations.yandex, &b, &mut e, &goals).await?;
            e
        }
        PageGoalAction::StartTest {
            goal_id,
            positive,
            path,
        } => {
            let mut e = current_evidence(&rows, &goals, &b, &goal_id)?;
            if positive != (e.draft.path == path) {
                return Err(ApiError::validation(
                    "path",
                    "Для отрицательной проверки укажите другой путь.",
                ));
            }
            check_page(&b, &path).await?;
            let mut url = b.url(&path)?;
            let id = Uuid::new_v4();
            url.query_pairs_mut()
                .append_pair("guru_control_view", &id.to_string())
                .append_pair("utm_source", "guru-test");
            let test = PageGoalTest {
                id,
                url: url.into(),
                positive,
                started_at: Utc::now(),
                checked_at: None,
                hit_at: None,
                first_seen_at: None,
                reaches: None,
                error: None,
            };
            if positive {
                e.positive = Some(test);
            } else {
                e.negative = Some(test);
            }
            e.status = status(&e).into();
            e
        }
        PageGoalAction::CheckTest { goal_id, test_id } => {
            let mut e = current_evidence(&rows, &goals, &b, &goal_id)?;
            let test = e
                .positive
                .as_mut()
                .filter(|t| t.id == test_id)
                .or_else(|| e.negative.as_mut().filter(|t| t.id == test_id))
                .ok_or(ApiError::Conflict(serde_json::Value::Null))?;
            if test.reaches.is_none() {
                verify_test(&state, &b, &goal_id, test).await;
            }
            e.status = status(&e).into();
            e
        }
    };
    result.checked_at = Utc::now();
    rows.retain(|row| !(b.matches(row) && row.expression == result.expression));
    rows.push(result.clone());
    save(&mut tx, project, &rows).await?;
    tx.commit().await?;
    Ok(Json(result))
}

async fn ensure_goal(
    yandex: &guru_integrations::yandex::Yandex,
    b: &Binding,
    e: &mut PageGoalEvidence,
    goals: &[MetrikaGoal],
) -> ApiResult<()> {
    reconcile(e, goals);
    if e.goal_id.is_some()
        || e.pending_goal_id.is_some()
        || e.error.as_deref() == Some("goal_conflict")
    {
        return Ok(());
    }
    if !b.write_scope || !b.write_permission {
        return Err(yerr(
            guru_integrations::yandex::YandexError::PermissionMissing,
        ));
    }
    let create = yandex
        .metrika_create_page_goal(&b.token, &b.counter, &e.draft.name, &e.expression)
        .await;
    if let Ok(id) = &create {
        e.pending_goal_id = Some(id.clone());
    }
    // Always read back even following an ambiguous failure. A retry will reconcile before writing.
    match yandex.metrika_goals(&b.token, &b.counter).await {
        Ok(goals) => {
            reconcile(e, &goals);
            if e.goal_id.is_none()
                && e.pending_goal_id.is_none()
                && e.error.as_deref() != Some("goal_conflict")
            {
                e.status = "error".into();
                e.error = Some(
                    create
                        .err()
                        .map_or("goal_missing", |error| error.code())
                        .into(),
                );
            }
        }
        Err(error) => {
            e.status = "error".into();
            e.error = Some(error.code().into());
        }
    }
    Ok(())
}

fn current_evidence(
    rows: &[PageGoalEvidence],
    goals: &[MetrikaGoal],
    b: &Binding,
    goal_id: &str,
) -> ApiResult<PageGoalEvidence> {
    let mut e = rows
        .iter()
        .find(|r| b.matches(r) && r.goal_id.as_deref() == Some(goal_id))
        .cloned()
        .ok_or(ApiError::NotFound)?;
    reconcile(&mut e, goals);
    if e.goal_id.as_deref() != Some(goal_id) {
        return Err(ApiError::Conflict(serde_json::Value::Null));
    }
    Ok(e)
}

async fn verify_test(state: &AppState, b: &Binding, goal: &str, test: &mut PageGoalTest) {
    test.checked_at = Some(Utc::now());
    let earliest = test
        .started_at
        .date_naive()
        .pred_opt()
        .unwrap_or(test.started_at.date_naive());
    if Utc::now() - test.started_at >= TimeDelta::days(2) {
        test.error = Some("expired".into());
        return;
    }
    let y = &state.integrations.yandex;
    match y
        .metrika_control_pageview(&b.token, &b.counter, &test.url, earliest)
        .await
    {
        Ok(ControlPageview::Confirmed(hit)) => {
            test.hit_at = Some(hit);
            let first_seen_at = *test.first_seen_at.get_or_insert_with(Utc::now);
            match y
                .metrika_control_goal(
                    &b.token,
                    &b.counter,
                    goal,
                    &test.url,
                    test.started_at,
                    (first_seen_at, b.visit_timeout),
                )
                .await
            {
                Ok(reaches) => {
                    test.reaches = reaches;
                    test.error = None;
                }
                Err(error) => test.error = Some(error.code().into()),
            }
        }
        Ok(_) => test.error = None,
        Err(error) => test.error = Some(error.code().into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_binding() -> Binding {
        Binding {
            counter: "123".into(),
            target: "https://example.com/".into(),
            grant_id: Uuid::nil(),
            token: String::new(),
            write_scope: true,
            write_permission: true,
            visit_timeout: 1800,
        }
    }

    fn example_evidence() -> PageGoalEvidence {
        draft_evidence(
            &example_binding(),
            PageGoalDraft {
                name: "Shoes".into(),
                path: "/category".into(),
            },
        )
        .unwrap()
    }

    #[test]
    fn exact_path_and_bound_host_are_required() {
        let binding = example_binding();
        for path in [
            "//other.example/category",
            "/x/../category",
            "/category?q=1",
            "/category#x",
            "/x\\y",
        ] {
            assert!(binding.url(path).is_err(), "{path}");
        }
        let e = example_evidence();
        assert_eq!(e.expression, r"^https?://example\.com/category(?:\?.*)?$");
    }

    #[test]
    fn provider_condition_is_reused_and_conflict_is_reported() {
        let mut e = example_evidence();
        let same = MetrikaGoal {
            id: "10".into(),
            name: "Existing Shoes".into(),
            kind: "url".into(),
            criteria: serde_json::json!({"conditions": [{"type":"regexp","url": e.expression}]})
                .as_object()
                .unwrap()
                .clone(),
        };
        reconcile(&mut e, &[same.clone()]);
        assert_eq!(e.goal_id.as_deref(), Some("10"));
        assert_eq!(e.goal_name.as_deref(), Some("Existing Shoes"));
        assert_eq!(e.status, "created");
        let conflict = MetrikaGoal {
            id: "11".into(),
            name: "Shoes".into(),
            kind: "url".into(),
            criteria: Default::default(),
        };
        reconcile(&mut e, &[same, conflict]);
        assert!(e.goal_id.is_none());
        assert_eq!(e.error.as_deref(), Some("goal_conflict"));
    }

    #[test]
    fn native_exact_path_is_reused_and_broad_conditions_are_not() {
        let mut e = example_evidence();
        let same = MetrikaGoal {
            id: "20".into(),
            name: "Shoes".into(),
            kind: "url".into(),
            criteria: serde_json::json!({"conditions":[{"type":"exact","url":"/category"}]})
                .as_object()
                .unwrap()
                .clone(),
        };
        reconcile(&mut e, &[same]);
        assert_eq!(e.goal_id.as_deref(), Some("20"));
        assert_eq!(e.condition_type.as_deref(), Some("exact"));
        let broad = MetrikaGoal {
            id: "20".into(),
            name: "Shoes".into(),
            kind: "url".into(),
            criteria: serde_json::json!({"conditions":[{"type":"contain","url":"/category"}]})
                .as_object()
                .unwrap()
                .clone(),
        };
        reconcile(&mut e, &[broad]);
        assert_eq!(e.error.as_deref(), Some("goal_conflict"));
        assert!(e.goal_id.is_none());
    }

    #[test]
    fn api_existence_is_not_working_without_both_control_tests() {
        let mut e = example_evidence();
        assert_eq!(status(&e), "created");
        let mut p = PageGoalTest {
            id: Uuid::new_v4(),
            url: "https://example.com/category".into(),
            positive: true,
            started_at: Utc::now(),
            checked_at: None,
            hit_at: None,
            first_seen_at: None,
            reaches: Some(1),
            error: None,
        };
        e.positive = Some(p.clone());
        assert_eq!(status(&e), "waiting");
        p.positive = false;
        p.reaches = Some(0);
        e.negative = Some(p.clone());
        assert_eq!(status(&e), "working");
        p.reaches = Some(1);
        e.negative = Some(p);
        assert_eq!(status(&e), "error");
    }
    #[tokio::test]
    async fn create_reads_back_and_retry_reuses_confirmed_goal() {
        use guru_integrations::yandex::{Endpoints, OAuthApp, Yandex, YandexConfig};
        use wiremock::{
            Mock, MockServer, ResponseTemplate,
            matchers::{body_json, method, path},
        };
        let stub = MockServer::start().await;
        let y = Yandex::new(YandexConfig {
            app: Some(OAuthApp {
                client_id: "id".into(),
                client_secret: "secret".into(),
            }),
            direct_app: None,
            redirect_uri: "https://example.com/callback".into(),
            cloud: None,
            endpoints: Endpoints::all_at(&stub.uri()),
        });
        let mut b = example_binding();
        let mut e = example_evidence();
        let criterion = serde_json::json!({"type": "regexp", "url": e.expression});
        Mock::given(method("POST"))
            .and(path("/management/v1/counter/123/goals"))
            .and(body_json(
                serde_json::json!({"goal":{"name":"Shoes","type":"url","conditions":[criterion]}}),
            ))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"goal":{"id":55}})),
            )
            .expect(1)
            .mount(&stub)
            .await;
        Mock::given(method("GET"))
            .and(path("/management/v1/counter/123/goals"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "goals":[{"id":55,"name":"Shoes","type":"url","conditions":[criterion]}]
            })))
            .mount(&stub)
            .await;
        ensure_goal(&y, &b, &mut e, &[]).await.unwrap();
        assert_eq!(e.goal_id.as_deref(), Some("55"));
        assert_eq!(e.status, "created");
        let goals = y.metrika_goals(&b.token, &b.counter).await.unwrap();
        b.write_scope = false;
        ensure_goal(&y, &b, &mut e, &goals).await.unwrap();
        assert_eq!(e.goal_id.as_deref(), Some("55"));
        let mut other = draft_evidence(
            &b,
            PageGoalDraft {
                name: "Other".into(),
                path: "/other".into(),
            },
        )
        .unwrap();
        assert!(ensure_goal(&y, &b, &mut other, &goals).await.is_err());
    }
}
