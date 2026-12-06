//! Gate 2 «Юридическая защита · Компания»: the checklist state, the chosen jurisdictions and the step marks.
//! Rules: docs/domain/01-gates-0-2.md «Юридическая защита»; catalogue: `guru_domain::legal_protection`.

use axum::extract::{Path, State};
use axum::routing::{post, put};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use guru_domain::legal_check::PageCheck;
use guru_domain::legal_protection::{
    self as legal, ItemKind, Jurisdiction, Marker, PageState, Requirement,
};
use guru_domain::platform::{
    self, LegalAnswers, LegalLabel, LegalPage, LegalRow, Platform, Question,
};
use guru_domain::traffic_services::{self as services, ServiceStatus, StepResult, StepState};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::starting_point::require_project;
use crate::routes::traffic_readiness::{
    ServiceGuidePart, ServiceLink, Slot, TrafficReadiness, build, link,
};

/// The service id its marks are saved under (legacy `company-safety`).
pub const SERVICE_ID: &str = "company-safety";

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/traffic-readiness/legal/scope",
            put(set_legal_scope),
        )
        .route(
            "/projects/{id}/traffic-readiness/legal/steps/{step_id}",
            put(set_legal_step),
        )
        .route(
            "/projects/{id}/traffic-readiness/legal/check",
            post(run_legal_check),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum LegalStepKind {
    /// «Выберите применимое законодательство»: ready once chosen and Gate 0 answered.
    Scope,
    /// From «Домен и HTTPS».
    Https,
    /// «Готово»; «Требует проверки» without the policy URL.
    Policy,
    /// «Готово».
    Check,
    /// «Работает» / «Не работает».
    Result,
    /// A document from Gate 0 «Платформа».
    Page,
    /// The cookie banner of Gate 1.
    Cookie,
    /// A duty checked outside the site: «Готово».
    Manual,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalRequirement {
    pub jurisdiction: Jurisdiction,
    pub law: String,
    /// «Источник ↗»; may be empty.
    pub source: String,
    /// What the page must contain («Проверка страницы»).
    pub markers: Vec<Marker>,
}

/// A document item: its Gate 0 URL and verdict.
#[derive(Debug, Serialize, ToSchema)]
pub struct LegalPageView {
    pub page: LegalPage,
    pub name: String,
    pub url: String,
    pub state: PageState,
    /// Confirmed by hand for the current URL / contract.
    pub manual: bool,
    /// Returns for services only: «Право на отказ указано в договоре».
    pub service_contract: bool,
    /// «Сведения есть, подтвердить вручную» is offered.
    pub can_confirm: bool,
    /// On the site of the passport website: «Повторить проверку» is offered.
    pub same_host: bool,
    /// What the page must carry, in order.
    pub markers: Vec<Marker>,
    /// The required markers the last check found.
    pub found: Vec<Marker>,
    /// The required markers it did not find.
    pub missing: Vec<Marker>,
    /// The last check of the current URL.
    pub check: Option<LegalPageCheckView>,
}

/// «Проверка: <время>, ответ получен / не получен (HTTP N)».
#[derive(Debug, Serialize, ToSchema)]
pub struct LegalPageCheckView {
    pub checked_at: DateTime<Utc>,
    pub available: bool,
    pub code: Option<u16>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalStep {
    pub id: String,
    pub kind: LegalStepKind,
    pub title: String,
    pub what: String,
    pub state: StepState,
    pub result: Option<StepResult>,
    pub guide: Vec<ServiceGuidePart>,
    pub source_url: String,
    pub requirements: Vec<LegalRequirement>,
    pub page: Option<LegalPageView>,
    /// «Что проверить» of a manual duty.
    pub check: String,
    pub action: Option<ServiceLink>,
    /// «Страница в GURU: «<card>» в Gate 1».
    pub gate1_card: Option<guru_domain::site_audit::AuditCard>,
    /// Shows «Адрес сайта из Gate 0».
    pub site_context: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct LegalSection {
    pub title: String,
    pub done: usize,
    pub total: usize,
    pub status: ServiceStatus,
    /// «Проверено N из M шагов» (the section relies on the policy URL).
    pub verified: bool,
    pub steps: Vec<LegalStep>,
}

/// «Юридическая защита · Компания».
#[derive(Debug, Serialize, ToSchema)]
pub struct LegalService {
    pub status: ServiceStatus,
    pub done: usize,
    pub total: usize,
    /// «Открыть политику ↗»; empty → «URL политики не указан».
    pub privacy_url: String,
    /// The policy is needed but has no URL («Открыть поле URL политики в Gate 0»).
    pub policy_missing: bool,
    /// The jurisdictions in force (Russia until a choice is confirmed).
    pub jurisdictions: Vec<Jurisdiction>,
    /// The choice was confirmed («Подтвердить» is gone).
    pub explicit: bool,
    /// «Уточните условия проекта. <question>».
    pub pending_question: Option<Question>,
    /// «Пользовательское соглашение · <label>» when Russia applies.
    pub agreement_label: Option<LegalLabel>,
    /// «Не требуется по ответам в Платформе Gate 0: …» (document names).
    pub hidden: Vec<String>,
    /// «Проверить страницы» can run: the passport website is a usable address.
    pub can_check: bool,
    /// When the documents were last checked.
    pub checked_at: Option<DateTime<Utc>>,
    pub sections: Vec<LegalSection>,
    /// «Проверка сайта и документов»: the passport website is an https address (else «Укажите HTTPS-адрес сайта
    /// в Паспорте проекта.»).
    pub site_https: bool,
    /// «Что проверяет ИИ»: the shown documents, lower-cased.
    pub ai_documents: Vec<String>,
    /// «Вне сайта GURU не видит, отметьте вручную: …».
    pub ai_duties: Vec<String>,
}

/// Everything the checklist reads.
pub struct Inputs<'a> {
    pub platform: &'a Platform,
    pub website: &'a str,
    pub https_done: bool,
    /// Saved marks of [`SERVICE_ID`]: step id → (result, value).
    pub saved: Vec<(String, StepResult, String)>,
    /// The stored page checks: URL key → answer.
    pub checks: Vec<(String, PageCheck)>,
}

impl Inputs<'_> {
    fn saved(&self, id: &str) -> Option<(StepResult, &str)> {
        self.saved
            .iter()
            .find(|(s, _, _)| s == id)
            .map(|(_, r, v)| (*r, v.as_str()))
    }

    fn explicit(&self) -> Option<Vec<Jurisdiction>> {
        self.saved(legal::SCOPE.id)
            .filter(|(r, _)| *r == StepResult::Done)
            .map(|(_, v)| legal::parse_selection(v))
            .filter(|v| !v.is_empty())
    }

    fn check(&self, key: &str) -> Option<&PageCheck> {
        self.checks
            .iter()
            .find(|(k, _)| !key.is_empty() && k == key)
            .map(|(_, c)| c)
    }

    /// The site's home: the passport website (the Platform keeps no URL of its own for «Главная»).
    fn home(&self) -> String {
        self.website.trim().to_owned()
    }
}

fn guide(parts: &[services::Part]) -> Vec<ServiceGuidePart> {
    parts
        .iter()
        .map(|p| ServiceGuidePart {
            text: p.text.to_owned(),
            links: p.links.iter().map(link).collect(),
        })
        .collect()
}

fn base_step(
    s: &services::Step,
    kind: LegalStepKind,
    state: StepState,
    result: Option<StepResult>,
) -> LegalStep {
    LegalStep {
        id: s.id.to_owned(),
        kind,
        title: s.title.to_owned(),
        what: s.what.to_owned(),
        state,
        result,
        guide: guide(s.guide),
        source_url: s.source_url.to_owned(),
        requirements: vec![],
        page: None,
        check: String::new(),
        action: None,
        gate1_card: None,
        site_context: s.site_context,
    }
}

fn requirement(r: &Requirement) -> LegalRequirement {
    LegalRequirement {
        jurisdiction: r.jurisdiction,
        law: r.law.clone(),
        source: r.source.to_owned(),
        markers: r.markers.clone(),
    }
}

struct Ctx<'a> {
    inputs: &'a Inputs<'a>,
    answers: &'a LegalAnswers,
    rows: Vec<LegalRow>,
    selected: Vec<Jurisdiction>,
    home: String,
}

impl Ctx<'_> {
    fn item_step(&self, item: &legal::Item, reqs: Vec<Requirement>) -> LegalStep {
        let saved = self.inputs.saved(item.id);
        let (kind, state, page, result) = match item.kind {
            ItemKind::Page(p) => {
                let url = legal::page_url(item, &self.rows);
                let contract =
                    legal::service_contract(item, &self.selected, self.answers) && url.is_empty();
                let value = legal::manual_value(item, &url, contract, &self.rows);
                let manual = !value.is_empty()
                    && saved.is_some_and(|(r, v)| r == StepResult::Done && v == value);
                let markers = required(&reqs);
                let check = self.inputs.check(&legal::url_key(&url));
                let state = legal::checked_state(
                    legal::page_state(item, &url, &self.home, manual, contract, &self.rows),
                    item,
                    check,
                    &markers,
                );
                let (found, missing) = guru_domain::legal_check::split(check, &markers);
                let same_host = !url.is_empty()
                    && !legal::host(&self.home).is_empty()
                    && legal::host(&url) == legal::host(&self.home);
                let can_confirm =
                    contract || (!legal::url_key(&url).is_empty() && url.starts_with("https://"));
                let view = LegalPageView {
                    page: p,
                    name: item.name.to_owned(),
                    url,
                    state,
                    manual,
                    service_contract: contract,
                    can_confirm,
                    same_host,
                    markers,
                    found,
                    missing,
                    check: check.map(|c| LegalPageCheckView {
                        checked_at: c.checked_at,
                        available: c.available,
                        code: c.code,
                    }),
                };
                let st = if state == PageState::Ready {
                    StepState::Ready
                } else {
                    StepState::NotStarted
                };
                (
                    LegalStepKind::Page,
                    st,
                    Some(view),
                    manual.then_some(StepResult::Done),
                )
            }
            // The banner's agreement and audit live in Gate 1 and are not ported yet.
            ItemKind::Cookie => (LegalStepKind::Cookie, StepState::NotStarted, None, None),
            ItemKind::Manual => {
                let done = saved.is_some_and(|(r, _)| r == StepResult::Done);
                (
                    LegalStepKind::Manual,
                    if done {
                        StepState::Ready
                    } else {
                        StepState::NotStarted
                    },
                    None,
                    done.then_some(StepResult::Done),
                )
            }
        };
        LegalStep {
            id: item.id.to_owned(),
            kind,
            title: item.title.to_owned(),
            what: legal::what(&reqs, legal::label),
            state,
            result,
            guide: legal::item_guide(item)
                .into_iter()
                .map(|(text, links)| ServiceGuidePart {
                    text,
                    links: links.iter().map(link).collect(),
                })
                .collect(),
            source_url: reqs
                .iter()
                .find(|r| !r.source.is_empty())
                .map(|r| r.source.to_owned())
                .unwrap_or_default(),
            requirements: reqs.iter().map(requirement).collect(),
            page,
            check: item.check.to_owned(),
            action: item.action.as_ref().map(link),
            gate1_card: legal::gate1_card(item, &self.rows),
            site_context: false,
        }
    }
}

/// The unique markers of the requirements, in order.
fn required(reqs: &[Requirement]) -> Vec<Marker> {
    let mut out: Vec<Marker> = Vec::new();
    for m in reqs.iter().flat_map(|r| r.markers.iter()) {
        if !out.contains(m) {
            out.push(*m);
        }
    }
    out
}

/// The checklist (legacy `g2LegalRegister` with `g2LegalVisibleSteps`).
pub fn legal_service(inputs: &Inputs) -> LegalService {
    let answers = &inputs.platform.legal;
    let rows = platform::legal_rows(answers, &inputs.platform.fixed);
    let explicit = inputs.explicit();
    let selected = legal::effective(explicit.as_deref());
    let ctx = Ctx {
        inputs,
        answers,
        rows,
        selected,
        home: inputs.home(),
    };
    let pending = legal::pending_question(answers, &ctx.selected);
    let has_policy = legal::has_policy(&ctx.rows, &ctx.selected);
    let privacy_url = ctx
        .rows
        .iter()
        .find(|r| r.page == LegalPage::Privacy)
        .map(|r| r.url.trim().to_owned())
        .unwrap_or_default();
    let mark = |id: &str| inputs.saved(id).map(|(r, _)| r);

    let scope_ready = explicit.is_some() && pending.is_none();
    let scope = base_step(
        &legal::SCOPE,
        LegalStepKind::Scope,
        if scope_ready {
            StepState::Ready
        } else {
            StepState::NotStarted
        },
        None,
    );
    let mut protection = vec![base_step(
        &legal::HTTPS,
        LegalStepKind::Https,
        if inputs.https_done {
            StepState::Ready
        } else {
            StepState::NotStarted
        },
        None,
    )];
    if has_policy {
        let done = mark("policy") == Some(StepResult::Done);
        let state = if privacy_url.is_empty() {
            StepState::NeedsCheck
        } else if done {
            StepState::Ready
        } else {
            StepState::NotStarted
        };
        protection.push(base_step(
            &legal::POLICY,
            LegalStepKind::Policy,
            state,
            mark("policy"),
        ));
        protection.push(check_step(&legal::CONSENT, mark("consent")));
    }
    let mut documents = vec![];
    let mut duties = vec![];
    let mut hidden = vec![];
    let mut shown = vec![];
    for item in legal::items() {
        let reqs = legal::requirements(item, &ctx.selected, answers, &ctx.rows);
        if reqs.is_empty() {
            let applies = ctx
                .selected
                .iter()
                .any(|j| item.jur.iter().any(|(k, _)| k == j));
            if applies
                && item.kind != ItemKind::Page(LegalPage::UserAgreement)
                && item.kind != ItemKind::Manual
            {
                hidden.push(item.name.to_owned());
            }
            continue;
        }
        shown.push(item);
        let step = ctx.item_step(item, reqs);
        if item.kind == ItemKind::Manual {
            duties.push(step);
        } else {
            documents.push(step);
        }
    }
    let test_state = match mark("test") {
        Some(StepResult::Done) => StepState::Ready,
        Some(StepResult::Failed) => StepState::Problem,
        _ => StepState::NotStarted,
    };
    let form = vec![
        check_step(&legal::SPAM, mark("spam")),
        base_step(
            &legal::TEST,
            LegalStepKind::Result,
            test_state,
            mark("test"),
        ),
    ];

    let sections: Vec<LegalSection> = [vec![scope], protection, documents, duties, form]
        .into_iter()
        .zip(legal::GROUPS)
        .filter(|(steps, _)| !steps.is_empty())
        .map(|(steps, title)| {
            let states: Vec<StepState> = steps.iter().map(|s| s.state).collect();
            LegalSection {
                title: title.to_owned(),
                done: states.iter().filter(|s| **s == StepState::Ready).count(),
                total: states.len(),
                status: services::section_status(false, &states),
                verified: steps.iter().any(|s| s.kind == LegalStepKind::Policy),
                steps,
            }
        })
        .collect();
    let states: Vec<StepState> = sections
        .iter()
        .flat_map(|s| s.steps.iter().map(|x| x.state))
        .collect();
    let (ai_documents, ai_duties) = legal::ai_scope(shown);
    LegalService {
        site_https: ctx.home.trim().to_ascii_lowercase().starts_with("https://")
            && guru_domain::site_check::target(&ctx.home).is_ok(),
        ai_documents,
        ai_duties,
        status: services::aggregate(false, &states),
        done: states.iter().filter(|s| **s == StepState::Ready).count(),
        total: states.len(),
        policy_missing: has_policy && privacy_url.is_empty(),
        privacy_url,
        explicit: explicit.is_some(),
        jurisdictions: ctx.selected.clone(),
        pending_question: pending,
        agreement_label: ctx
            .selected
            .contains(&Jurisdiction::Ru)
            .then(|| {
                ctx.rows
                    .iter()
                    .find(|r| r.page == LegalPage::UserAgreement)
                    .map(|r| r.label)
            })
            .flatten(),
        hidden,
        can_check: guru_domain::site_check::target(&ctx.home).is_ok(),
        checked_at: inputs.checks.iter().map(|(_, c)| c.checked_at).max(),
        sections,
    }
}

fn check_step(s: &services::Step, result: Option<StepResult>) -> LegalStep {
    let state = if result == Some(StepResult::Done) {
        StepState::Ready
    } else {
        StepState::NotStarted
    };
    base_step(s, LegalStepKind::Check, state, result)
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LegalScopeInput {
    /// At least one.
    pub jurisdictions: Vec<Jurisdiction>,
}

/// «Подтвердить» / a changed chip: saves the applicable jurisdictions; answers the whole Gate 2 company state.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/legal/scope", tag = "traffic-readiness",
    request_body = LegalScopeInput, params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_legal_scope(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<LegalScopeInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    if input.jurisdictions.is_empty() {
        return Err(ApiError::validation("jurisdictions", "choose at least one"));
    }
    let value = legal::selection_value(&input.jurisdictions);
    guru_db::traffic_services::set(
        &state.pool,
        project_id,
        SERVICE_ID,
        legal::SCOPE.id,
        Some(("done", &value)),
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct LegalStepInput {
    /// `done` («Готово», «Работает», a manual confirmation), `failed` («Не работает») or null to clear.
    pub result: Option<StepResult>,
}

/// Marks a step of the checklist. A document's confirmation is saved for its current URL (or the contract), so it
/// lapses when the URL changes.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/legal/steps/{step_id}", tag = "traffic-readiness",
    request_body = LegalStepInput, params(("id" = Uuid, Path), ("step_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_legal_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, step_id)): Path<(Uuid, String)>,
    Json(input): Json<LegalStepInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let current = build(&state, &user, project_id).await?;
    let step = current
        .legal
        .sections
        .iter()
        .flat_map(|s| &s.steps)
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?;
    let allowed = match (step.kind, input.result) {
        (_, None) => true,
        (LegalStepKind::Result, Some(StepResult::Done | StepResult::Failed)) => true,
        (
            LegalStepKind::Policy | LegalStepKind::Check | LegalStepKind::Manual,
            Some(StepResult::Done),
        ) => true,
        (LegalStepKind::Page, Some(StepResult::Done)) => {
            step.page.as_ref().is_some_and(|p| p.can_confirm)
        }
        _ => false,
    };
    if !allowed {
        return Err(ApiError::validation(
            "result",
            "this step cannot take that result",
        ));
    }
    let value = match (&step.page, input.result) {
        (Some(p), Some(_)) => {
            let item = legal::item(&step_id).ok_or(ApiError::NotFound)?;
            let marketing = guru_db::marketing::get(&state.pool, user.id, project_id).await?;
            let platform: Platform = marketing
                .and_then(|m| serde_json::from_value(m.platform).ok())
                .unwrap_or_default();
            let rows = platform::legal_rows(&platform.legal, &platform.fixed);
            legal::manual_value(item, &p.url, p.service_contract, &rows)
        }
        _ => String::new(),
    };
    guru_db::traffic_services::set(
        &state.pool,
        project_id,
        SERVICE_ID,
        &step_id,
        input.result.map(|r| (r.key(), value.as_str())),
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// The document addresses «Проверить страницы» fetches: HTTPS, on the site of the passport website, ≤ 40.
pub fn targets(service: &LegalService) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in service
        .sections
        .iter()
        .flat_map(|s| &s.steps)
        .filter_map(|s| s.page.as_ref())
    {
        let key = legal::url_key(&p.url);
        if p.same_host && key.starts_with("https://") && !out.contains(&key) {
            out.push(key);
        }
    }
    out.truncate(guru_domain::legal_check::MAX_PAGES);
    out
}

/// «Проверить страницы»: fetches the published document pages (up to 30 s) and keeps each answer; answers the
/// whole Gate 2 company state.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/legal/check", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn run_legal_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let current = build(&state, &user, project_id).await?;
    let urls = targets(&current.legal);
    if !current.legal.can_check || urls.is_empty() {
        return Err(ApiError::validation(
            "urls",
            "Нет адресов для проверки: укажите https-адрес сайта в Паспорте и URL страниц в Gate 0.",
        ));
    }
    let slot = Slot::take(project_id)?;
    let checked = guru_integrations::legal_pages::check(&current.website, &urls)
        .await
        .map_err(|e| ApiError::validation("website", e.message()))?;
    drop(slot);
    for (key, check) in checked {
        let json = serde_json::to_value(&check).map_err(|e| ApiError::Internal(e.to_string()))?;
        guru_db::legal_page_checks::upsert(&state.pool, project_id, &key, check.checked_at, &json)
            .await?;
    }
    Ok(Json(build(&state, &user, project_id).await?))
}
