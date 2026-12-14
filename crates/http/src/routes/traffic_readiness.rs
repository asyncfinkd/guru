//! Gate 2 «Готовность к трафику»: the step-by-step company services and their «Готово» marks.
//! Rules: docs/domain/01-gates-0-2.md «Gate 2 · Готовность к трафику»; catalogue: `guru_domain::traffic_services`.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{Path, State};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use chrono::Utc;
use guru_domain::marketing::{channel_rows, infra_rows};
use guru_domain::metrika_company as metrika;
use guru_domain::platform::Platform;
use guru_domain::site_check::{self as site_check, Observation, Verdict};
use guru_domain::traffic_layout::{self as layout, Layout};
use guru_domain::traffic_related::{self as related, RelatedRow};
use guru_domain::traffic_services::{
    self as domain, Review, ServiceStatus, StepResult, StepState, Target,
};
use guru_domain::vk_company as vk;
use guru_domain::webmaster_audit::{self as audit, ApiAudit, PageObservation};
use guru_domain::webmaster_company as webmaster;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::AppState;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::extract::CurrentUser;
use crate::routes::company_webmaster_recrawl::{self as recrawl, CompanyRecrawlView};
use crate::routes::legal_protection::{self, Inputs, LegalService, legal_service};
use crate::routes::marketing::entries;
use crate::routes::metrika_control;
use crate::routes::starting_point::require_project;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/projects/{id}/traffic-readiness",
            get(get_traffic_readiness),
        )
        .route(
            "/projects/{id}/traffic-readiness/company-direct-pages",
            get(super::company_page_traffic::get_company_page_traffic)
                .post(super::company_page_traffic::check_company_page_traffic),
        )
        .route(
            "/projects/{id}/traffic-readiness/company-direct-pages/tracking",
            get(super::company_page_traffic::get_company_page_tracking),
        )
        .route(
            "/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}",
            put(set_service_step),
        )
        .route(
            "/projects/{id}/traffic-readiness/services/{service_id}/layout",
            put(set_service_layout),
        )
        .route(
            "/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}/fields/{field_id}",
            put(set_step_field),
        )
        .route(
            "/projects/{id}/traffic-readiness/metrika",
            put(set_metrika_fields),
        )
        .route(
            "/projects/{id}/traffic-readiness/metrika/control-view",
            get(metrika_control::get_metrika_control_view)
                .post(metrika_control::act_on_metrika_control_view),
        )
        .route("/projects/{id}/traffic-readiness/vk", put(set_vk_fields))
        .route(
            "/projects/{id}/traffic-readiness/webmaster/steps/{step_id}",
            put(set_webmaster_step),
        )
        .route(
            "/projects/{id}/traffic-readiness/webmaster/audit",
            post(run_webmaster_audit),
        )
        .route(
            "/projects/{id}/traffic-readiness/webmaster/pages",
            post(run_webmaster_pages),
        )
        .route(
            "/projects/{id}/traffic-readiness/webmaster/recrawl",
            post(recrawl::act_on_company_webmaster_recrawl),
        )
        .route(
            "/projects/{id}/traffic-readiness/site-check",
            post(run_site_check),
        )
        .route(
            "/traffic-readiness/guides/{service_id}/{step_id}",
            get(get_step_guide),
        )
}

/// A step's Markdown «Как сделать» (large, so not part of the Gate 2 state; the same for every project).
#[utoipa::path(get, path = "/api/traffic-readiness/guides/{service_id}/{step_id}", tag = "traffic-readiness",
    params(("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = StepGuide), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_step_guide(
    _user: CurrentUser,
    Path((service_id, step_id)): Path<(String, String)>,
) -> ApiResult<Json<StepGuide>> {
    let step = domain::service(&service_id)
        .and_then(|s| s.steps.iter().find(|st| st.id == step_id))
        .filter(|st| !st.markdown.is_empty())
        .ok_or(ApiError::NotFound)?;
    Ok(Json(StepGuide {
        markdown: step.markdown.to_owned(),
    }))
}

/// A link of «Как сделать». Exactly one of `href`, `step` (with `service` for another service) or `passport`.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceLink {
    pub label: String,
    pub href: Option<String>,
    pub service: Option<String>,
    pub step: Option<String>,
    /// The «Сайт» field of the project passport.
    pub passport: bool,
    /// Gate 0 «Текущее состояние маркетинговой системы» (the «CRM» row).
    pub gate0_marketing: bool,
    /// Gate 0 «Платформа» («Юридически обязательные страницы»).
    pub gate0_platform: bool,
    /// «Проверить сайт» of «Домен и HTTPS».
    pub site_check: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceGuidePart {
    pub text: String,
    pub links: Vec<ServiceLink>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceStep {
    pub id: String,
    /// Empty: titled by `what`.
    pub title: String,
    pub what: String,
    /// «Где нажать».
    #[serde(rename = "where")]
    pub place: String,
    /// «Как проверить».
    pub check: String,
    pub source_url: String,
    pub troubleshooting: String,
    pub reconciliation: String,
    pub guide: Vec<ServiceGuidePart>,
    /// Shows «Адрес сайта из Gate 0».
    pub site_context: bool,
    /// Ready counts as done; «Требует проверки» keeps a saved mark that does not count yet.
    pub state: StepState,
    pub result: Option<StepResult>,
    /// A result step: «Заявка получена» / «Не получена» instead of «Готово» (both empty otherwise).
    pub ok_label: String,
    pub fail_label: String,
    /// Relies on the receiving system named in Gate 0 («CRM из Gate 0»).
    pub needs_crm: bool,
    /// «Как сделать» is Markdown, served by `GET /api/traffic-readiness/guides/{service_id}/{step_id}`.
    pub markdown: bool,
    pub review: Review,
    /// Shown number («3.1.1»); empty → section and position.
    pub number: String,
    /// Offers «Не требуется».
    pub optional: bool,
    /// The «Яндекс Метрика» value this step edits.
    pub field: Option<metrika::Field>,
    /// The «VK» value this step edits.
    pub vk_field: Option<vk::Field>,
    /// Why «Готово» is not possible yet («Сначала отметьте шаг 5.1.»).
    pub hint: Option<String>,
    /// «Готово» is possible: the values and earlier steps it needs are there (legacy `g2VkCanPass`).
    pub can_pass: bool,
    /// Links of the written guide kept next to «Справка ↗» after «Где нажать» / «Как проверить» were rewritten.
    pub links: Vec<ServiceLink>,
    /// The fields the user gave the step in «Изменить», with their values.
    pub fields: Vec<TrafficStepField>,
    /// «Поля шага заданы системой: …» (no own fields then).
    pub system_fields: Vec<String>,
    /// The step was added by the project («+ Добавить шаг»).
    pub custom: bool,
}

/// A field the user gave a step, with its value.
#[derive(Debug, Serialize, ToSchema)]
pub struct TrafficStepField {
    pub id: String,
    pub label: String,
    pub kind: layout::FieldKind,
    pub value: String,
}

/// A numbered section of a service; a service without sections has one untitled.
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceSection {
    pub title: String,
    /// The line under the title («Найти счётчик, установить его…»); may be empty.
    pub purpose: String,
    /// «N из M шагов» (legacy `g2muSectionHtml`): ready steps of those not marked «Не требуется».
    pub done: usize,
    pub total: usize,
    pub status: ServiceStatus,
    /// Titled sub-groups («3.1. Основные конверсии»), each starting at `first_step`.
    pub subsections: Vec<ServiceSubsection>,
    pub steps: Vec<ServiceStep>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceSubsection {
    pub title: String,
    pub first_step: String,
}

/// A step's «Как сделать» written as Markdown on live; a line «[[project]] note» is the «Данные выбранного проекта» box.
#[derive(Debug, Serialize, ToSchema)]
pub struct StepGuide {
    pub markdown: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrafficService {
    pub id: String,
    pub title: String,
    pub service_url: String,
    pub notice: String,
    pub status: ServiceStatus,
    /// The «Не требуется» label when Gate 0 says so.
    pub not_needed_reason: String,
    pub done: usize,
    pub total: usize,
    /// «Проверено N из M шагов»: the service has checked steps (a Gate 0 input or a result).
    pub verified: bool,
    /// Numbered sections («1. …», steps «1.1») rather than one list.
    pub sectioned: bool,
    /// The header reads «N из M разделов готово · K не требуется» (legacy `g2muRefreshDom`).
    pub count_sections: bool,
    /// Ready sections.
    pub sections_ready: usize,
    /// Sections not marked «Не требуется».
    pub sections_total: usize,
    pub sections_not_needed: usize,
    /// The service link label; empty → «Открыть сервис ↗».
    pub open_label: String,
    pub sections: Vec<ServiceSection>,
    /// The header shows «Изменить» (the step editor).
    pub editable: bool,
    /// The project's layout (the template's when none is saved); sent for an editable service.
    pub layout: Option<Layout>,
}

/// «Google»: «Готово N из M сервисов».
#[derive(Debug, Serialize, ToSchema)]
pub struct ServiceGroup {
    pub status: ServiceStatus,
    pub ready: usize,
    pub applicable: usize,
    pub total: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TrafficReadiness {
    /// «Адрес сайта из Gate 0» (the passport website); empty → «URL не указан».
    pub website: String,
    /// «CRM из Gate 0»: the receiving system (empty → «Не указана в Gate 0»).
    pub crm: String,
    /// Company services (`guru_domain::traffic_services::COMPANY` order).
    pub services: Vec<TrafficService>,
    pub google: ServiceGroup,
    /// «Домен и HTTPS · Компания».
    pub domain: DomainService,
    /// «Юридическая защита · Компания».
    pub legal: LegalService,
    /// The values of «Яндекс Метрика · Компания».
    pub metrika: metrika::Fields,
    /// The values of the «VK» group.
    pub vk: vk::Fields,
    /// «Яндекс Вебмастер · Компания».
    pub webmaster: WebmasterService,
    /// Proof from the project's Passport for Direct steps 1.1 and 1.2.
    pub direct_passport: crate::routes::yandex::DirectPassport,
    /// «Связанные настройки» by block id (`company-telegram-ads`, `company-domain`, `company-safety`, …).
    pub related: BTreeMap<String, Vec<RelatedRow>>,
}

/// A step of «Яндекс Вебмастер · Компания».
#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterStep {
    /// `s11`, `s12`, `s21`, `s22`, `s34`.
    pub id: String,
    /// «1.1».
    pub number: String,
    /// Checked by the user in the service when the Webmaster API gives no answer (1.1, 1.2); otherwise an
    /// automatic check of the published pages and Sitemap.
    pub manual: bool,
    pub state: StepState,
    /// The saved mark: `done` «Подтвердить успешную проверку в сервисе», `failed` «В сервисе обнаружена ошибка»,
    /// `review` «Данных пока нет».
    pub result: Option<StepResult>,
    /// What the mark was made for (main address, platform).
    pub made_for: Option<String>,
    /// 2.1 / 2.2 / 3.4: the verdict of the current public crawl; none without one.
    pub crawl: Option<Verdict>,
    /// 1.1 / 1.2 / 2.2 / 3.4: what the current Webmaster API read decides; none when it decides nothing.
    pub api: Option<StepState>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterSection {
    /// «1».
    pub number: String,
    /// «N из M шагов».
    pub done: usize,
    pub total: usize,
    pub status: ServiceStatus,
    pub steps: Vec<WebmasterStep>,
}

/// A Gate 0 «Платформа» page without a published URL.
#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterPage {
    /// `fixed:<id>`, `category:<id>`, `product:<id>` or `custom:<id>`.
    pub key: String,
    pub name: String,
}

/// «Яндекс Вебмастер · Компания» (legacy `gate2-webmaster-unified.js`).
#[derive(Debug, Serialize, ToSchema)]
pub struct WebmasterService {
    pub status: ServiceStatus,
    /// «N из 5 шагов».
    pub done: usize,
    pub total: usize,
    /// The main address: the Gate 0 «Платформа» home page, else the passport website.
    pub address: String,
    /// A usable passport website exists: 1.1 / 1.2 can be confirmed.
    pub site_target: bool,
    /// «Домен и HTTPS» passed: 1.1 adds «HTTPS уже подтверждён общей проверкой домена.».
    pub https_confirmed: bool,
    pub sections: Vec<WebmasterSection>,
    /// «Страницы без опубликованного URL».
    pub unpublished: Vec<WebmasterPage>,
    /// The passport Webmaster source («Подключение Яндекс Вебмастера»: Яндекс ID, данные сайта).
    pub connection: crate::routes::yandex::SourceView,
    /// The current Webmaster API read («Диагностика и Sitemap из API Яндекса»); none when missing, stale or made
    /// for another site.
    pub api: Option<ApiAudit>,
    /// The latest public crawl (2.1 «Доступно N из M», problems, Sitemap files).
    pub pages: Option<PageObservation>,
    /// The crawl still describes the project (same site and pages, under 24 hours).
    pub pages_current: bool,
    pub recrawl: CompanyRecrawlView,
    /// The Sitemap problem the API read reports: `errors` or `undiscovered`.
    pub api_sitemap: Option<String>,
}

/// One stored check («История»).
#[derive(Debug, Serialize, ToSchema)]
pub struct SiteCheckEntry {
    pub id: Uuid,
    pub observation: Observation,
}

/// «Домен и HTTPS · Компания»: the automatic check of the passport website.
#[derive(Debug, Serialize, ToSchema)]
pub struct DomainService {
    pub status: ServiceStatus,
    /// «Адрес»: the host checked; empty → «Не указан в Паспорте проекта» and no check.
    pub address: String,
    /// The latest check («Общий результат»).
    pub latest: Option<Observation>,
    /// The latest check still describes the site (same address, under 24 hours, no certificate expired since).
    pub current: bool,
    /// «История: N».
    pub history_count: usize,
    /// The newest checks first, at most [`HISTORY`].
    pub history: Vec<SiteCheckEntry>,
}

/// How many checks the history shows.
pub const HISTORY: usize = 50;

#[derive(Debug, Deserialize, ToSchema)]
pub struct ServiceStepInput {
    /// `done` («Готово», «Заявка получена»), `failed` («Не получена» of a result step, «Проблема» of a review step),
    /// `review` («Требует проверки», review steps only) or null to clear.
    pub result: Option<StepResult>,
}

pub(crate) fn link(l: &domain::Link) -> ServiceLink {
    let (href, service, step) = match l.target {
        Target::Href(u) => (Some(u.to_owned()), None, None),
        Target::Step(s) => (None, None, Some(s.to_owned())),
        Target::ServiceStep(sv, "") => (None, Some(sv.to_owned()), None),
        Target::ServiceStep(sv, s) => (None, Some(sv.to_owned()), Some(s.to_owned())),
        Target::Passport | Target::Gate0Marketing | Target::Gate0Platform | Target::SiteCheck => {
            (None, None, None)
        }
    };
    ServiceLink {
        label: l.label.to_owned(),
        href,
        service,
        step,
        passport: l.target == Target::Passport,
        gate0_marketing: l.target == Target::Gate0Marketing,
        gate0_platform: l.target == Target::Gate0Platform,
        site_check: l.target == Target::SiteCheck,
    }
}

fn step_view(s: &domain::Step, state: StepState, result: Option<StepResult>) -> ServiceStep {
    ServiceStep {
        id: s.id.to_owned(),
        title: s.title.to_owned(),
        what: s.what.to_owned(),
        place: s.place.to_owned(),
        check: s.check.to_owned(),
        source_url: s.source_url.to_owned(),
        troubleshooting: s.troubleshooting.to_owned(),
        reconciliation: s.reconciliation.to_owned(),
        guide: s
            .guide
            .iter()
            .map(|p| ServiceGuidePart {
                text: p.text.to_owned(),
                links: p.links.iter().map(link).collect(),
            })
            .collect(),
        site_context: s.site_context,
        state,
        result,
        ok_label: s.result.map(|r| r.0).unwrap_or_default().to_owned(),
        fail_label: s.result.map(|r| r.1).unwrap_or_default().to_owned(),
        needs_crm: s.needs_crm,
        markdown: !s.markdown.is_empty(),
        review: s.review,
        number: s.number.to_owned(),
        optional: s.optional,
        field: None,
        vk_field: None,
        hint: None,
        can_pass: true,
        links: Vec::new(),
        fields: Vec::new(),
        system_fields: Vec::new(),
        custom: false,
    }
}

/// A step of the project's layout: the catalogue step with the texts and fields of «Изменить».
fn resolved_view(
    r: &layout::Resolved,
    state: StepState,
    result: Option<StepResult>,
    values: &serde_json::Value,
) -> ServiceStep {
    let mut v = step_view(r.base(), state, result);
    v.id = r.id.clone();
    v.title = r.title.clone();
    v.what = r.what.clone();
    v.place = r.place.clone();
    v.check = r.check.clone();
    v.troubleshooting = r.troubleshooting.clone();
    v.reconciliation = r.reconciliation.clone();
    v.source_url = r.source_url.clone();
    if r.custom_instructions {
        v.guide.clear();
        v.markdown = false;
        v.links = r.retained_links().into_iter().map(link).collect();
    }
    v.fields = r
        .fields
        .iter()
        .map(|f| TrafficStepField {
            id: f.id.clone(),
            label: f.label.clone(),
            kind: f.kind,
            value: values[&r.id][&f.id].as_str().unwrap_or_default().to_owned(),
        })
        .collect();
    v.system_fields = r
        .template
        .map(layout::system_fields)
        .unwrap_or_default()
        .into_iter()
        .map(str::to_owned)
        .collect();
    v.custom = r.template.is_none();
    v
}

/// The project's saved layouts (layout, field values) by service id.
pub(crate) async fn layouts(
    pool: &sqlx::PgPool,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<HashMap<String, (Layout, serde_json::Value)>> {
    Ok(guru_db::traffic_layouts::list(pool, user.id, pid)
        .await?
        .into_iter()
        .filter_map(|l| {
            serde_json::from_value::<Layout>(l.layout.0)
                .ok()
                .map(|x| (l.service_id, (x, l.field_values.0)))
        })
        .collect())
}

pub(crate) async fn build(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<TrafficReadiness> {
    let pool = &state.pool;
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let (infra, channels, _) = entries(marketing.as_ref());
    let platform: Platform = marketing
        .as_ref()
        .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
        .unwrap_or_default();
    let (infra, channels) = (infra_rows(&infra), channel_rows(&channels));
    let saved = guru_db::traffic_services::list(pool, user.id, pid).await?;
    let layouts = layouts(pool, user, pid).await?;
    let no_values = serde_json::Value::Null;
    let crm = domain::crm_name(&infra);
    let website = guru_db::profiles::get(pool, user.id, pid)
        .await?
        .and_then(|p| p.website)
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    use crate::routes::yandex::DirectPassportStatus;

    let metrika_fields = metrika_fields(pool, user, pid).await?;
    let metrika_site = metrika::site(
        platform.fixed.get("home").map_or("", String::as_str),
        &website,
    )
    .to_owned();
    let direct_passport =
        crate::routes::yandex::direct_passport(state, user, pid, &metrika_site).await?;
    let vk_inputs = vk_inputs(pool, user, pid, &metrika_site).await?;
    let vk_ctx = vk_inputs.ctx();
    let vk_states = vk::states(&vk_ctx, |id| {
        saved
            .iter()
            .find(|m| {
                (m.service_id == vk::COMMUNITY_ID || m.service_id == vk::ADS_ID) && m.step_id == id
            })
            .and_then(|m| StepResult::from_key(&m.result).map(|r| (r, m.value.as_str())))
    });
    let services: Vec<TrafficService> = domain::COMPANY
        .iter()
        .map(|s| {
            let row = |step: &str| {
                saved
                    .iter()
                    .find(|m| m.service_id == s.id && m.step_id == step)
            };
            let result = |step: &str| row(step).and_then(|m| StepResult::from_key(&m.result));
            let is_metrika = s.id == metrika::SERVICE_ID;
            let is_vk = s.id == vk::COMMUNITY_ID || s.id == vk::ADS_ID;
            let is_direct = s.id == domain::YANDEX_DIRECT.id;
            let needed = domain::needed(s, &infra, &channels);
            let editable = layout::editable(s.id);
            let saved_layout = layouts.get(s.id).filter(|_| editable);
            let values = saved_layout.map_or(&no_values, |(_, v)| v);
            let groups = layout::resolve(s, saved_layout.map(|(l, _)| l));
            let state = |id: &str, st: &domain::Step| {
                if !needed {
                    StepState::NotNeeded
                } else if is_direct
                    && id == "s11"
                    && direct_passport.cabinet == DirectPassportStatus::Confirmed
                {
                    StepState::Ready
                } else if is_direct && id == "s12" {
                    match direct_passport.personal {
                        DirectPassportStatus::Confirmed => StepState::Ready,
                        DirectPassportStatus::Denied => StepState::Problem,
                        _ => StepState::NeedsCheck,
                    }
                } else if is_metrika {
                    metrika::step_state(
                        st.id,
                        st.optional,
                        result(st.id),
                        row(st.id).map_or("", |m| m.value.as_str()),
                        &metrika::fingerprint(st.id, &metrika_site, &metrika_fields),
                        &metrika_fields,
                    )
                } else if is_vk {
                    vk_states
                        .get(st.id)
                        .copied()
                        .unwrap_or(StepState::NotStarted)
                } else {
                    domain::step_state(st, result(id), &crm)
                }
            };
            let all: Vec<&layout::Resolved> = groups.iter().flat_map(|g| &g.steps).collect();
            let required = |r: &layout::Resolved| domain::readiness_step(s.id, r.base().id);
            let states: Vec<StepState> = all
                .iter()
                .filter(|r| required(r))
                .map(|r| state(&r.id, r.base()))
                .collect();
            let done = states.iter().filter(|x| **x == StepState::Ready).count();
            let view = |r: &layout::Resolved| {
                let st = r.base();
                let mut v = resolved_view(r, state(&r.id, st), result(&r.id), values);
                if is_metrika {
                    v.field = metrika::field(st.id);
                }
                if is_vk {
                    v.vk_field = vk::field(st.id);
                    v.can_pass = needed && vk::can_pass(st.id, &vk_ctx, &vk_states);
                    if st.id.starts_with("sync_") {
                        v.hint = vk::catalog_hint(st.id, &vk_ctx, &vk_states);
                    }
                }
                v
            };
            let section = |title: &str, purpose: &str, items: &[layout::Resolved]| {
                let steps: Vec<ServiceStep> = items.iter().map(view).collect();
                let st: Vec<StepState> = items
                    .iter()
                    .zip(&steps)
                    .filter(|(r, _)| required(r))
                    .map(|(_, step)| step.state)
                    .collect();
                ServiceSection {
                    title: title.to_owned(),
                    purpose: purpose.to_owned(),
                    done: st.iter().filter(|x| **x == StepState::Ready).count(),
                    total: st.iter().filter(|x| **x != StepState::NotNeeded).count(),
                    status: if needed {
                        domain::section_status(s.rechecks, &st)
                    } else {
                        ServiceStatus::NotNeeded
                    },
                    subsections: s
                        .subsections
                        .iter()
                        .filter(|(_, sub)| {
                            sub.first()
                                .is_some_and(|f| items.iter().any(|r| r.id == *f))
                        })
                        .map(|(t, sub)| ServiceSubsection {
                            title: (*t).to_owned(),
                            first_step: sub[0].to_owned(),
                        })
                        .collect(),
                    steps,
                }
            };
            // A numbered section without steps is not shown (legacy `g2UnifiedBlockHtml`).
            let sections: Vec<ServiceSection> = groups
                .iter()
                .enumerate()
                .filter(|(_, g)| !(s.sectioned && g.steps.is_empty()))
                .map(|(i, g)| {
                    let purpose = if saved_layout.is_some() {
                        ""
                    } else {
                        s.purposes.get(i).copied().unwrap_or_default()
                    };
                    section(&g.title, purpose, &g.steps)
                })
                .collect();
            TrafficService {
                id: s.id.to_owned(),
                title: s.title.to_owned(),
                service_url: s.service_url.to_owned(),
                notice: s.notice.to_owned(),
                status: if needed {
                    domain::aggregate(s.rechecks, &states)
                } else {
                    ServiceStatus::NotNeeded
                },
                not_needed_reason: s.not_needed_reason.to_owned(),
                done,
                total: if needed { states.len() } else { 0 },
                verified: all
                    .iter()
                    .any(|x| x.base().needs_crm || x.base().result.is_some()),
                sectioned: s.sectioned,
                count_sections: s.count_sections,
                sections_ready: sections
                    .iter()
                    .filter(|x| x.status == ServiceStatus::Ready)
                    .count(),
                sections_total: sections
                    .iter()
                    .filter(|x| x.status != ServiceStatus::NotNeeded)
                    .count(),
                sections_not_needed: sections
                    .iter()
                    .filter(|x| x.status == ServiceStatus::NotNeeded)
                    .count(),
                open_label: s.open_label.to_owned(),
                sections,
                editable,
                layout: editable
                    .then(|| saved_layout.map_or_else(|| layout::initial(s), |(l, _)| l.clone())),
            }
        })
        .collect();
    let google: Vec<ServiceStatus> = services
        .iter()
        .filter(|s| domain::GOOGLE_GROUP.contains(&s.id.as_str()))
        .map(|s| s.status)
        .collect();
    let g = domain::group(&google);
    let domain = domain_service(state, user, pid, &website).await?;
    let https_done = domain.current
        && domain
            .latest
            .as_ref()
            .is_some_and(|o| o.https == Verdict::Passed);
    let legal = legal_service(&Inputs {
        platform: &platform,
        website: &website,
        https_done,
        saved: saved
            .iter()
            .filter(|m| m.service_id == legal_protection::SERVICE_ID)
            .filter_map(|m| {
                StepResult::from_key(&m.result).map(|r| (m.step_id.clone(), r, m.value.clone()))
            })
            .collect(),
        checks: guru_db::legal_page_checks::list(pool, user.id, pid)
            .await?
            .into_iter()
            .filter_map(|c| {
                serde_json::from_value::<guru_domain::legal_check::PageCheck>(c.result.0)
                    .ok()
                    .map(|p| (c.url_key, p))
            })
            .collect(),
    });
    let webmaster = webmaster_service(
        state,
        user,
        pid,
        &WebmasterInputs {
            platform: &platform,
            needed: webmaster::needed(&infra, &channels),
            address: &metrika_site,
            website: &website,
            https_confirmed: domain.status == ServiceStatus::Ready,
            saved: &saved,
        },
    )
    .await?;
    let disabled = guru_domain::marketing_view::disabled_tools(&infra, &channels);
    Ok(TrafficReadiness {
        website,
        crm,
        services,
        google: ServiceGroup {
            status: g.status,
            ready: g.ready,
            applicable: g.applicable,
            total: g.total,
        },
        domain,
        legal,
        metrika: metrika_fields,
        vk: vk_inputs.fields.clone(),
        webmaster,
        direct_passport,
        related: layout::EDITABLE
            .iter()
            .chain(&["company-domain", "company-safety"])
            .map(|id| ((*id).to_owned(), related::rows(id, &infra, &disabled)))
            .collect(),
    })
}

struct WebmasterInputs<'a> {
    platform: &'a Platform,
    needed: bool,
    address: &'a str,
    website: &'a str,
    https_confirmed: bool,
    saved: &'a [guru_db::traffic_services::SavedStep],
}

/// «Яндекс Вебмастер · Компания»: the step states from the saved marks and the pages without a published URL.
async fn webmaster_service(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    i: &WebmasterInputs<'_>,
) -> ApiResult<WebmasterService> {
    let ctx = webmaster::Context {
        needed: i.needed,
        address: i.address,
        site_target: !site_check::passport_target(i.website).is_empty(),
    };
    let site_pages = site_pages(state, user, pid, i.platform, i.address).await?;
    let known = webmaster::known_pages(&site_pages);
    let crawl_target = site_check::passport_target(i.website);
    let api_target = guru_domain::yandex::target(i.website).unwrap_or_default();
    let settings = audit::settings(&crawl_target, &known);
    let (mut api, mut pages) = (None, None);
    for c in guru_db::webmaster_checks::list(&state.pool, user.id, pid).await? {
        match c.kind.as_str() {
            "api" => api = serde_json::from_value::<ApiAudit>(c.result.0).ok(),
            _ => pages = serde_json::from_value::<PageObservation>(c.result.0).ok(),
        }
    }
    if let Some(observation) = &mut pages {
        observation.restore_pending_from_settings();
    }
    let now = Utc::now();
    let api = audit::api_current(api.as_ref(), &api_target, now).cloned();
    let pages_current = pages
        .as_ref()
        .is_some_and(|o| audit::crawl_current(o, &crawl_target, &settings, now));
    let automatic = |id: &str| {
        audit::automatic(
            audit::crawl_state(id, pages.as_ref(), &crawl_target, &settings, now),
            audit::api_state(id, api.as_ref(), i.address),
        )
    };
    let crawl = |id: &str| {
        pages
            .as_ref()
            .filter(|_| pages_current && ["s21", "s22", "s34"].contains(&id))
            .map(|o| audit::step_verdict(id, o))
    };
    let saved = |id: &str| {
        i.saved
            .iter()
            .find(|m| m.service_id == webmaster::SERVICE_ID && m.step_id == id)
            .and_then(|m| StepResult::from_key(&m.result).map(|r| (r, m.value.as_str())))
    };
    let sections: Vec<WebmasterSection> = webmaster::SECTIONS
        .iter()
        .map(|sec| {
            let steps: Vec<WebmasterStep> = sec
                .steps
                .iter()
                .map(|st| {
                    let mark = saved(st.id);
                    WebmasterStep {
                        id: st.id.to_owned(),
                        number: st.number.to_owned(),
                        manual: st.manual,
                        state: webmaster::step_state(st, &ctx, mark, automatic(st.id)),
                        result: mark.map(|m| m.0),
                        made_for: mark.map(|m| m.1.to_owned()),
                        crawl: crawl(st.id),
                        api: audit::api_state(st.id, api.as_ref(), i.address),
                    }
                })
                .collect();
            let states: Vec<StepState> = steps.iter().map(|s| s.state).collect();
            WebmasterSection {
                number: sec.number.to_owned(),
                done: states.iter().filter(|s| **s == StepState::Ready).count(),
                total: states.len(),
                status: webmaster::aggregate(&states),
                steps,
            }
        })
        .collect();
    let states: Vec<StepState> = sections
        .iter()
        .flat_map(|s| s.steps.iter().map(|x| x.state))
        .collect();
    let connection = crate::routes::yandex::reload_view(
        state,
        user,
        pid,
        guru_domain::yandex::Source::Webmaster,
    )
    .await?;
    let checked = pages
        .as_ref()
        .filter(|_| pages_current)
        .map_or(&[][..], |o| o.pages.as_slice());
    let (recrawl_pages, unchecked) =
        webmaster::recrawl_pages(&site_pages, i.platform, &api_target, checked);
    let recrawl = recrawl::view(&state.pool, pid, &connection, recrawl_pages, unchecked).await?;
    Ok(WebmasterService {
        status: webmaster::aggregate(&states),
        done: states.iter().filter(|s| **s == StepState::Ready).count(),
        total: states.len(),
        address: i.address.to_owned(),
        site_target: ctx.site_target,
        https_confirmed: i.https_confirmed,
        sections,
        unpublished: webmaster::unpublished(&site_pages)
            .into_iter()
            .map(|p| WebmasterPage {
                key: p.key.clone(),
                name: p.name.clone(),
            })
            .collect(),
        connection,
        api_sitemap: api.as_ref().and_then(audit::sitemap_issue).map(|x| {
            match x {
                audit::SitemapIssue::Errors => "errors",
                audit::SitemapIssue::Undiscovered => "undiscovered",
            }
            .to_owned()
        }),
        api,
        pages,
        pages_current,
        recrawl,
    })
}

/// The Gate 0 «Платформа» pages with their published URL (the home page is the main address).
async fn site_pages(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    p: &Platform,
    address: &str,
) -> ApiResult<Vec<webmaster::SitePage>> {
    let (categories, products) =
        crate::routes::marketing::catalog_names(state, user.id, pid).await?;
    let hub = p
        .hub_name
        .as_deref()
        .unwrap_or(guru_domain::platform::DEFAULT_HUB_NAME);
    Ok(
        guru_domain::intent::pages(hub, &categories, &products, &p.pages)
            .into_iter()
            .map(|(key, _, name)| {
                let (kind, id) = key.split_once(':').unwrap_or_default();
                let uuid = Uuid::parse_str(id).ok();
                let url = match kind {
                    "fixed" if id == "home" => Some(address.to_owned()),
                    "fixed" => p.fixed.get(id).cloned(),
                    "category" => uuid.and_then(|u| p.categories.get(&u).cloned()),
                    "product" => uuid.and_then(|u| p.products.get(&u).cloned()),
                    _ => p
                        .pages
                        .iter()
                        .find(|c| Some(c.id) == uuid)
                        .map(|c| c.url.clone()),
                };
                let name = match kind {
                    "fixed" => webmaster::fixed_name(id).unwrap_or(name),
                    _ => name,
                };
                webmaster::SitePage {
                    name: name.to_owned(),
                    url: url.unwrap_or_default(),
                    key,
                }
            })
            .collect(),
    )
}

/// «Проверить Вебмастер» / «Проверить Яндекс» (legacy `g2wmSetupAuditRun`): the Webmaster API read of the stored
/// grant and the public crawl of the site, together; both are stored and the whole Gate 2 company state is
/// answered. A connection failure is the read's code, not an error of the call.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/webmaster/audit", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn run_webmaster_audit(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    run_webmaster(&state, &user, project_id, true).await
}

/// «Проверить» of 2.1 / 2.2 / 3.4 (legacy `g2wmDiagnosticRun`): the public crawl only.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/webmaster/pages", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn run_webmaster_pages(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    run_webmaster(&state, &user, project_id, false).await
}

async fn run_webmaster(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    with_api: bool,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(state, user, pid).await?;
    let current = build(state, user, pid).await?;
    if current.webmaster.status == ServiceStatus::NotNeeded {
        return Err(ApiError::validation("webmaster", "the block is not needed"));
    }
    let website = current.website.clone();
    let api_target = guru_domain::yandex::target(&website);
    let crawl_target = site_check::passport_target(&website);
    if api_target.is_none() || !with_api && crawl_target.is_empty() {
        return Err(ApiError::validation(
            "website",
            "Укажите сайт в Паспорте проекта.",
        ));
    }
    let marketing = guru_db::marketing::get(&state.pool, user.id, pid).await?;
    let platform: Platform = marketing
        .as_ref()
        .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
        .unwrap_or_default();
    let pages = site_pages(state, user, pid, &platform, &current.webmaster.address).await?;
    let known = webmaster::known_pages(&pages);
    let crawl = async {
        if crawl_target.is_empty() {
            return Ok(());
        }
        let previous = current.webmaster.pages.as_ref();
        use guru_integrations::webmaster_pages::{CrawlError, crawl};
        match crawl(&crawl_target, &known, previous, |o| async move {
            let at = o.checked_at;
            let json = serde_json::to_value(o).map_err(|e| ApiError::Internal(e.to_string()))?;
            guru_db::webmaster_checks::upsert(&state.pool, pid, "pages", at, &json).await?;
            Ok::<_, ApiError>(())
        })
        .await
        {
            Ok(()) | Err(CrawlError::Target(_)) => Ok(()),
            Err(CrawlError::Checkpoint(e)) => Err(e),
        }
    };
    let api = async {
        match (&api_target, with_api) {
            (Some(t), true) => {
                Some(crate::routes::yandex::webmaster_api_audit(state, user, pid, t).await)
            }
            _ => None,
        }
    };
    let (crawled, read) = tokio::join!(crawl, api);
    crawled?;
    if let Some(a) = read {
        let a = a?;
        let json = serde_json::to_value(&a).map_err(|e| ApiError::Internal(e.to_string()))?;
        guru_db::webmaster_checks::upsert(&state.pool, pid, "api", a.checked_at, &json).await?;
    }
    Ok(Json(build(state, user, pid).await?))
}

/// Saves a mark of «Яндекс Вебмастер · Компания» 1.1 / 1.2 with what it was made for, or clears a confirmation
/// («Снять подтверждение»); answers the whole Gate 2 company state.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/webmaster/steps/{step_id}", tag = "traffic-readiness",
    request_body = ServiceStepInput,
    params(("id" = Uuid, Path), ("step_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_webmaster_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, step_id)): Path<(Uuid, String)>,
    Json(input): Json<ServiceStepInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let step = webmaster::step_by_id(&step_id).ok_or(ApiError::NotFound)?;
    if !step.manual {
        return Err(ApiError::validation(
            "step",
            "the step is checked automatically",
        ));
    }
    let current = build(&state, &user, project_id).await?;
    let wm = &current.webmaster;
    let shown = wm
        .sections
        .iter()
        .flat_map(|s| s.steps.iter())
        .find(|s| s.id == step.id)
        .map_or(StepState::NotStarted, |s| s.state);
    match input.result {
        _ if shown == StepState::NotNeeded => {
            return Err(ApiError::validation("result", "the step is not needed"));
        }
        Some(StepResult::NotNeeded) => {
            return Err(ApiError::validation(
                "result",
                "the step cannot be not needed",
            ));
        }
        Some(StepResult::Done) if !wm.site_target => {
            return Err(ApiError::validation(
                "result",
                "Укажите сайт в Паспорте проекта.",
            ));
        }
        None if shown != StepState::Ready => {
            return Err(ApiError::validation(
                "result",
                "only a confirmed step can be cleared",
            ));
        }
        _ => {}
    }
    let value = webmaster::fingerprint(step.id, &wm.address);
    guru_db::traffic_services::set(
        &state.pool,
        project_id,
        webmaster::SERVICE_ID,
        step.id,
        input.result.map(|r| (r.key(), value.as_str())),
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// What the «VK» group's checks depend on (legacy `g2VkFingerprint`).
pub(crate) struct VkInputs {
    pub fields: vk::Fields,
    pub routes: Vec<(String, String)>,
    pub project_id: String,
    pub project_name: String,
    pub site: String,
}

impl VkInputs {
    pub fn ctx(&self) -> vk::Context<'_> {
        vk::Context {
            project_id: &self.project_id,
            project_name: &self.project_name,
            site: &self.site,
            fields: &self.fields,
            routes: &self.routes,
        }
    }
}

pub(crate) async fn vk_inputs(
    pool: &sqlx::PgPool,
    user: &CurrentUser,
    pid: Uuid,
    site: &str,
) -> ApiResult<VkInputs> {
    let v = guru_db::vk_company::get(pool, user.id, pid)
        .await?
        .unwrap_or_default();
    let project = guru_db::projects::get_for_user(pool, user.id, pid).await?;
    Ok(VkInputs {
        fields: vk::Fields {
            vk_account: v.vk_account,
            pixel_id: v.pixel_id,
            catalog_use: v.catalog_use.as_deref().and_then(vk::CatalogUse::from_key),
            catalog_reason: v.catalog_reason,
            catalog_evidence: v.catalog_evidence,
        },
        routes: guru_db::product_services::routes(pool, user.id, pid)
            .await?
            .into_iter()
            .map(|(p, r)| (p.to_string(), r))
            .collect(),
        project_id: pid.to_string(),
        project_name: project.map(|p| p.name).unwrap_or_default(),
        site: site.to_owned(),
    })
}

fn vk_values(f: &vk::Fields) -> guru_db::vk_company::Values {
    guru_db::vk_company::Values {
        vk_account: f.vk_account.clone(),
        pixel_id: f.pixel_id.clone(),
        catalog_use: f.catalog_use.map(|c| c.key().to_owned()),
        catalog_reason: f.catalog_reason.clone(),
        catalog_evidence: f.catalog_evidence.clone(),
    }
}

/// The site of the company checks: the Gate 0 «Платформа» home page, else the passport website.
pub(crate) async fn company_site(
    pool: &sqlx::PgPool,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<String> {
    let marketing = guru_db::marketing::get(pool, user.id, pid).await?;
    let platform: Platform = marketing
        .as_ref()
        .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
        .unwrap_or_default();
    let website = guru_db::profiles::get(pool, user.id, pid)
        .await?
        .and_then(|p| p.website)
        .unwrap_or_default();
    Ok(metrika::site(
        platform.fixed.get("home").map_or("", String::as_str),
        &website,
    )
    .to_owned())
}

/// Saves the «VK» values; confirmations made for other values become «Требует повторной проверки».
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/vk", tag = "traffic-readiness",
    request_body = guru_domain::vk_company::Fields,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_vk_fields(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<vk::Fields>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let f = vk::normalize(input).map_err(|e| ApiError::validation("vk", e.to_string()))?;
    guru_db::vk_company::save(&state.pool, project_id, &vk_values(&f)).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// The saved «Яндекс Метрика · Компания» values (unknown stored keys read as unset).
pub(crate) async fn metrika_fields(
    pool: &sqlx::PgPool,
    user: &CurrentUser,
    pid: Uuid,
) -> ApiResult<metrika::Fields> {
    let v = guru_db::metrika_company::get(pool, user.id, pid)
        .await?
        .unwrap_or_default();
    Ok(metrika::Fields {
        counter_id: v.counter_id,
        automatic_goals: v
            .automatic_goals
            .as_deref()
            .and_then(metrika::YesNo::from_key),
        webvisor: v.webvisor.as_deref().and_then(metrika::YesNo::from_key),
        filter_mode: v
            .filter_mode
            .as_deref()
            .and_then(metrika::FilterMode::from_key),
        counter_check: v
            .counter_check
            .as_deref()
            .and_then(metrika::CounterCheck::from_key),
        primary_goal: match (v.primary_goal_id, v.primary_goal_counter) {
            (Some(id), Some(counter)) => Some(metrika::PrimaryGoal {
                id,
                name: v.primary_goal_name.unwrap_or_default(),
                counter,
                state: v
                    .primary_goal_state
                    .as_deref()
                    .and_then(metrika::GoalState::from_key),
            }),
            _ => None,
        },
    })
}

pub(crate) fn metrika_values(f: &metrika::Fields) -> guru_db::metrika_company::Values {
    guru_db::metrika_company::Values {
        counter_id: f.counter_id.clone(),
        automatic_goals: f.automatic_goals.map(|v| v.key().to_owned()),
        webvisor: f.webvisor.map(|v| v.key().to_owned()),
        filter_mode: f.filter_mode.map(|v| v.key().to_owned()),
        counter_check: f.counter_check.map(|v| v.key().to_owned()),
        primary_goal_id: f.primary_goal.as_ref().map(|g| g.id.clone()),
        primary_goal_name: f.primary_goal.as_ref().map(|g| g.name.clone()),
        primary_goal_counter: f.primary_goal.as_ref().map(|g| g.counter.clone()),
        primary_goal_state: f
            .primary_goal
            .as_ref()
            .and_then(|g| g.state)
            .map(|v| v.key().to_owned()),
    }
}

/// Saves the «Яндекс Метрика · Компания» values; confirmations made for other values become «Требует повторной
/// проверки».
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/metrika", tag = "traffic-readiness",
    request_body = guru_domain::metrika_company::Fields,
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody), (status = 422, body = ErrorBody)))]
pub async fn set_metrika_fields(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
    Json(input): Json<metrika::Fields>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let mut f =
        metrika::normalize(input).map_err(|e| ApiError::validation("counter_id", e.to_string()))?;
    // The counter check is set by 1.4 only; another counter ID clears it (legacy `g2wSetValue`).
    let saved = metrika_fields(&state.pool, &user, project_id).await?;
    f.counter_check = if saved.counter_id == f.counter_id {
        saved.counter_check
    } else {
        None
    };
    // The main goal is set by its own route only.
    f.primary_goal = saved.primary_goal;
    guru_db::metrika_company::save(&state.pool, project_id, &metrika_values(&f)).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

async fn domain_service(
    state: &AppState,
    user: &CurrentUser,
    pid: Uuid,
    website: &str,
) -> ApiResult<DomainService> {
    let rows = guru_db::site_checks::list(&state.pool, user.id, pid).await?;
    let history: Vec<SiteCheckEntry> = rows
        .iter()
        .take(HISTORY)
        .filter_map(|r| {
            serde_json::from_value(r.observation.0.clone())
                .ok()
                .map(|observation| SiteCheckEntry {
                    id: r.id,
                    observation,
                })
        })
        .collect();
    let latest = history.first().map(|h| h.observation.clone());
    let target = site_check::passport_target(website);
    let now = Utc::now();
    Ok(DomainService {
        status: site_check::status(latest.as_ref(), &target, now),
        address: site_check::target(website)
            .map(|t| t.host)
            .unwrap_or_default(),
        current: latest
            .as_ref()
            .is_some_and(|o| site_check::current(o, &target, now)),
        latest,
        history_count: rows.len(),
        history,
    })
}

/// One check at a time per project, and not more often than every 1.5 s (legacy budget).
fn checks() -> &'static Mutex<HashMap<Uuid, (bool, Instant)>> {
    static CHECKS: OnceLock<Mutex<HashMap<Uuid, (bool, Instant)>>> = OnceLock::new();
    CHECKS.get_or_init(Default::default)
}

/// Holds the project's check slot; frees it even when the request is dropped.
pub(crate) struct Slot(Uuid);

impl Slot {
    pub(crate) fn take(project: Uuid) -> ApiResult<Slot> {
        let mut map = checks().lock().unwrap_or_else(|p| p.into_inner());
        let busy = map
            .get(&project)
            .is_some_and(|(busy, last)| *busy || last.elapsed() < Duration::from_millis(1500));
        if busy {
            return Err(ApiError::Busy(
                "Проверка уже выполняется. Подождите и повторите.",
            ));
        }
        map.insert(project, (true, Instant::now()));
        Ok(Slot(project))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut map = checks().lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = map.get_mut(&self.0) {
            entry.0 = false;
        }
    }
}

/// «Проверить сайт»: checks the passport website over the network (up to 20 s) and keeps the result in the
/// history, an inconclusive one included; answers the whole Gate 2 company state.
#[utoipa::path(post, path = "/api/projects/{id}/traffic-readiness/site-check", tag = "traffic-readiness",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody), (status = 429, body = ErrorBody)))]
pub async fn run_site_check(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let website = guru_db::profiles::get(&state.pool, user.id, project_id)
        .await?
        .and_then(|p| p.website)
        .map(|w| w.trim().to_owned())
        .unwrap_or_default();
    if website.is_empty() {
        return Err(ApiError::validation(
            "website",
            "Укажите сайт в Паспорте проекта.",
        ));
    }
    let slot = Slot::take(project_id)?;
    let observation = match guru_integrations::site_check::probe(&website).await {
        Ok(o) => o,
        Err(code) => {
            let target: String = website.chars().take(300).collect();
            site_check::inconclusive(&target, code, Utc::now())
        }
    };
    drop(slot);
    let result = match observation.result {
        Verdict::Passed => "passed",
        Verdict::Failed => "failed",
        Verdict::Unknown => "unknown",
    };
    let json = serde_json::to_value(&observation).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::site_checks::insert(
        &state.pool,
        project_id,
        &observation.target,
        result,
        observation.checked_at,
        &json,
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

#[utoipa::path(get, path = "/api/projects/{id}/traffic-readiness", tag = "traffic-readiness", params(("id" = Uuid, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn get_traffic_readiness(
    State(state): State<AppState>,
    user: CurrentUser,
    Path(project_id): Path<Uuid>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// Saves a step's result («Готово», «Заявка получена» / «Не получена») or clears it; answers the whole Gate 2 company state.
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}", tag = "traffic-readiness",
    request_body = ServiceStepInput,
    params(("id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody)))]
pub async fn set_service_step(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, service_id, step_id)): Path<(Uuid, String, String)>,
    Json(input): Json<ServiceStepInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let service = domain::service(&service_id).ok_or(ApiError::NotFound)?;
    let saved = layouts(&state.pool, &user, project_id).await?;
    let saved = saved
        .get(service.id)
        .filter(|_| layout::editable(service.id));
    let step = layout::resolve(service, saved.map(|(l, _)| l))
        .into_iter()
        .flat_map(|g| g.steps)
        .find(|s| s.id == step_id)
        .ok_or(ApiError::NotFound)?
        .base();
    match input.result {
        Some(StepResult::NotNeeded) if !step.optional => {
            return Err(ApiError::validation(
                "result",
                "only an optional step can be not needed",
            ));
        }
        Some(StepResult::Failed) if step.result.is_none() && step.review == Review::None => {
            return Err(ApiError::validation(
                "result",
                "only a result or review step can fail",
            ));
        }
        Some(StepResult::Review) if step.review != Review::Three => {
            return Err(ApiError::validation(
                "result",
                "only a review step can need a check",
            ));
        }
        _ => {}
    }
    // A Metrika confirmation keeps what it was made for (legacy `g2muFingerprint`).
    let value = if service.id == metrika::SERVICE_ID {
        let marketing = guru_db::marketing::get(&state.pool, user.id, project_id).await?;
        let platform: Platform = marketing
            .as_ref()
            .and_then(|m| serde_json::from_value(m.platform.clone()).ok())
            .unwrap_or_default();
        let website = guru_db::profiles::get(&state.pool, user.id, project_id)
            .await?
            .and_then(|p| p.website)
            .unwrap_or_default();
        let site = metrika::site(
            platform.fixed.get("home").map_or("", String::as_str),
            &website,
        )
        .to_owned();
        let mut fields = metrika_fields(&state.pool, &user, project_id).await?;
        // «Подтвердить сверку» needs the step's value (legacy `g2muRequiredValues`).
        if input.result == Some(StepResult::Done) && !metrika::required_values(step.id, &fields) {
            return Err(ApiError::validation(
                "result",
                "fill in the step value first",
            ));
        }
        // 1.4 records the counter check before the fingerprint is taken.
        if step.id == "s14"
            && let Some(check) = input.result.and_then(metrika::CounterCheck::from_result)
        {
            fields.counter_check = Some(check);
            guru_db::metrika_company::save(&state.pool, project_id, &metrika_values(&fields))
                .await?;
        }
        metrika::fingerprint(step.id, &site, &fields)
    } else if service.id == vk::COMMUNITY_ID || service.id == vk::ADS_ID {
        // A «VK» confirmation keeps what it was made for and needs the steps before it (legacy `g2VkCanPass`).
        let site = company_site(&state.pool, &user, project_id).await?;
        let mut inputs = vk_inputs(&state.pool, &user, project_id, &site).await?;
        // «Готово» on 5.1 or 5.4 without a decision means the catalog is needed.
        let catalog_yes = input.result == Some(StepResult::Done)
            && matches!(step.id, "sync_admin" | "sync_ready")
            && inputs.fields.catalog_use.is_none();
        if catalog_yes {
            inputs.fields.catalog_use = Some(vk::CatalogUse::Yes);
        }
        let saved = guru_db::traffic_services::list(&state.pool, user.id, project_id).await?;
        let ctx = inputs.ctx();
        let states = vk::states(&ctx, |id| {
            saved
                .iter()
                .find(|m| {
                    (m.service_id == vk::COMMUNITY_ID || m.service_id == vk::ADS_ID)
                        && m.step_id == id
                })
                .and_then(|m| StepResult::from_key(&m.result).map(|r| (r, m.value.as_str())))
        });
        if input.result == Some(StepResult::Done) && !vk::can_pass(step.id, &ctx, &states) {
            return Err(ApiError::validation(
                "result",
                "confirm the earlier steps and values first",
            ));
        }
        if catalog_yes {
            guru_db::vk_company::save(&state.pool, project_id, &vk_values(&inputs.fields)).await?;
        }
        vk::fingerprint(step.id, &ctx)
    } else {
        String::new()
    };
    guru_db::traffic_services::set(
        &state.pool,
        project_id,
        service.id,
        &step_id,
        input.result.map(|r| (r.key(), value.as_str())),
    )
    .await?;
    Ok(Json(build(&state, &user, project_id).await?))
}

/// One step to bring back with a layout («Шаг удалён · Отменить»).
#[derive(Debug, Deserialize, ToSchema)]
pub struct TrafficStepRestore {
    pub step_id: String,
    pub result: Option<StepResult>,
    /// Field id → value.
    pub values: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TrafficLayoutInput {
    pub layout: Layout,
    pub restore: Option<TrafficStepRestore>,
}

fn layout_error(e: layout::LayoutError) -> ApiError {
    let message = match e {
        layout::LayoutError::EmptyWhat => "Укажите, что нужно сделать.",
        layout::LayoutError::BadUrl => "Справка должна быть ссылкой http(s).",
        layout::LayoutError::TooLong => "Слишком длинный текст.",
        _ => "Некорректные шаги блока.",
    };
    ApiError::validation("layout", message)
}

/// «Изменить» → «Готово» of a step form, «Удалить», «+ Добавить шаг»: saves the project's layout of a company
/// service. Marks and field values of steps that are gone are deleted (legacy `g2StepRemove`).
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/services/{service_id}/layout", tag = "traffic-readiness",
    request_body = TrafficLayoutInput,
    params(("id" = Uuid, Path), ("service_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_service_layout(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, service_id)): Path<(Uuid, String)>,
    Json(input): Json<TrafficLayoutInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let service = domain::service(&service_id)
        .filter(|s| layout::editable(s.id))
        .ok_or(ApiError::NotFound)?;
    let next = layout::validate(service, input.layout).map_err(layout_error)?;
    let previous = layouts(&state.pool, &user, project_id).await?;
    let mut values = previous
        .get(service.id)
        .map(|(_, v)| v.clone())
        .unwrap_or_default();
    let groups = layout::resolve(service, Some(&next));
    let keep: Vec<String> = groups
        .iter()
        .flat_map(|g| g.steps.iter().map(|s| s.id.clone()))
        .collect();
    // Keep only the values of fields that still exist.
    let mut pruned = serde_json::Map::new();
    for r in groups.iter().flat_map(|g| &g.steps) {
        let mut fields = serde_json::Map::new();
        for f in &r.fields {
            let v = values[&r.id][&f.id].clone();
            if v.is_string() {
                fields.insert(f.id.clone(), v);
            }
        }
        if let Some(restore) = input.restore.as_ref().filter(|x| x.step_id == r.id) {
            for f in &r.fields {
                if let Some(v) = restore.values.get(&f.id) {
                    fields.insert(f.id.clone(), serde_json::Value::String(v.clone()));
                }
            }
        }
        if !fields.is_empty() {
            pruned.insert(r.id.clone(), serde_json::Value::Object(fields));
        }
    }
    values = serde_json::Value::Object(pruned);
    let json = serde_json::to_value(&next).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::traffic_layouts::save(&state.pool, project_id, service.id, &json, &values).await?;
    guru_db::traffic_services::retain(&state.pool, project_id, service.id, &keep).await?;
    if let Some(restore) = input.restore.filter(|x| keep.contains(&x.step_id))
        && let Some(result) = restore.result
    {
        let step = groups
            .iter()
            .flat_map(|g| &g.steps)
            .find(|s| s.id == restore.step_id)
            .map(|s| s.base());
        // Only a result the step accepts comes back (as `set_service_step` checks).
        let ok = step.is_some_and(|st| match result {
            StepResult::Done => true,
            StepResult::Failed => st.result.is_some() || st.review != Review::None,
            StepResult::Review => st.review == Review::Three,
            StepResult::NotNeeded => st.optional,
        });
        if ok {
            guru_db::traffic_services::set(
                &state.pool,
                project_id,
                service.id,
                &restore.step_id,
                Some((result.key(), "")),
            )
            .await?;
        }
    }
    Ok(Json(build(&state, &user, project_id).await?))
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct TrafficFieldInput {
    pub value: String,
}

/// The value of a field the user gave a step (saved on change; legacy `g2StepCustomFieldControl`).
#[utoipa::path(put, path = "/api/projects/{id}/traffic-readiness/services/{service_id}/steps/{step_id}/fields/{field_id}",
    tag = "traffic-readiness", request_body = TrafficFieldInput,
    params(("id" = Uuid, Path), ("service_id" = String, Path), ("step_id" = String, Path), ("field_id" = String, Path)),
    responses((status = 200, body = TrafficReadiness), (status = 401, body = ErrorBody), (status = 404, body = ErrorBody),
        (status = 422, body = ErrorBody)))]
pub async fn set_step_field(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((project_id, service_id, step_id, field_id)): Path<(Uuid, String, String, String)>,
    Json(input): Json<TrafficFieldInput>,
) -> ApiResult<Json<TrafficReadiness>> {
    require_project(&state, &user, project_id).await?;
    let service = domain::service(&service_id)
        .filter(|s| layout::editable(s.id))
        .ok_or(ApiError::NotFound)?;
    let saved = layouts(&state.pool, &user, project_id).await?;
    let (l, values) = saved.get(service.id).ok_or(ApiError::NotFound)?;
    let exists = layout::resolve(service, Some(l))
        .iter()
        .flat_map(|g| &g.steps)
        .any(|s| s.id == step_id && s.fields.iter().any(|f| f.id == field_id));
    if !exists {
        return Err(ApiError::NotFound);
    }
    if input.value.chars().count() > layout::VALUE_MAX_CHARS {
        return Err(ApiError::validation("value", "Слишком длинный текст."));
    }
    let mut values = values.clone();
    if !values.is_object() {
        values = serde_json::json!({});
    }
    let step = values
        .as_object_mut()
        .expect("object")
        .entry(step_id)
        .or_insert_with(|| serde_json::json!({}));
    if !step.is_object() {
        *step = serde_json::json!({});
    }
    step.as_object_mut()
        .expect("object")
        .insert(field_id, serde_json::Value::String(input.value));
    let json = serde_json::to_value(l).map_err(|e| ApiError::Internal(e.to_string()))?;
    guru_db::traffic_layouts::save(&state.pool, project_id, service.id, &json, &values).await?;
    Ok(Json(build(&state, &user, project_id).await?))
}
