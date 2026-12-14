//! Gate 2 · Продукт/Услуга: the «Яндекс · Продукт/Услуга» group — Метрика, Вебмастер and Директ for the chosen
//! product (legacy `gate2-yandex-product.js`: `G2YP_DEFS`, `g2ypFingerprint`, `g2ypPrerequisites`,
//! `g2ypStepStatus`, `g2ypStatus`). Rules: docs/domain/01-gates-0-2.md «Gate 2 · Product services».

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::product_traffic::Route;

pub const METRIKA_ID: &str = "product-yandex-metrika";
pub const WEBMASTER_ID: &str = "product-yandex-webmaster";
pub const DIRECT_ID: &str = "product-yandex-direct";
pub const MAIN_ACTION_MAX_CHARS: usize = 500;
pub const CHECKED_NOTE_MAX_CHARS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    pub what: &'static str,
    /// «Где нажать / Как проверить», one line each.
    pub place: &'static [&'static str],
    /// «Сверка», one line each.
    pub compare: &'static [&'static str],
    /// «Официальная справка Яндекса ↗».
    pub doc: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    pub id: &'static str,
    pub title: &'static str,
    pub purpose: &'static str,
    pub service_url: &'static str,
    /// A second link after the help («Параметры URL ↗»).
    pub extra_doc: Option<(&'static str, &'static str)>,
    pub steps: &'static [Step],
}

const GOAL_DOC: &str = "https://yandex.ru/support/metrica/ru/general/check-goal";

pub const METRIKA: Service = Service {
    id: METRIKA_ID,
    title: "Яндекс Метрика · Продукт/Услуга",
    purpose: "Работа общего счётчика, выбранная цель и конверсия продукта.",
    service_url: "https://metrika.yandex.ru/",
    extra_doc: None,
    steps: &[
        Step {
            id: "counter",
            title: "Проверить счётчик на странице продукта",
            what: "Убедитесь, что общий счётчик компании обнаружен на странице выбранного продукта и передаёт просмотр.",
            place: &[
                "Откройте Яндекс Метрику и выберите счётчик компании.",
                "Откройте «Настройка» → «Проверка счётчика», введите URL продукта и запустите проверку.",
                "Откройте страницу с параметром _ym_debug=2; в панели отладки сверьте номер на вкладке Counters и событие PageView на вкладке Console.",
            ],
            compare: &[
                "Номер обнаруженного счётчика совпадает с ID компании.",
                "Проверен URL именно выбранного продукта, событие просмотра передаётся.",
            ],
            doc: "https://yandex.ru/support/metrica/ru/general/check-counter",
        },
        Step {
            id: "goal",
            title: "Проверить соответствие конверсионной цели продукту",
            what: "Выберите существующую цель компании, условие которой соответствует действию клиента с этим продуктом.",
            place: &[
                "Откройте Яндекс Метрику, выберите счётчик компании и перейдите в «Цели».",
                "Откройте существующую цель и проверьте её название, тип и условие достижения.",
                "Сопоставьте условие с фактическим действием клиента; для общей страницы благодарности не считайте цель подтверждением покупки конкретного товара.",
            ],
            compare: &[
                "ID выбранной цели есть в реестре компании.",
                "Тип и условие соответствуют действию; товарная атрибуция подтверждается только при наличии данных электронной коммерции.",
            ],
            doc: GOAL_DOC,
        },
        Step {
            id: "conversion",
            title: "Подтвердить конверсию выбранного продукта",
            what: "Сверьте уже выполненное целевое действие с достижением цели в Метрике; повторная заявка для этой проверки не нужна.",
            place: &[
                "Если тест ещё не выполнялся, откройте страницу продукта с _ym_debug=2 и выполните целевое действие один раз.",
                "В панели отладки Метрики проверьте достижение цели на вкладках Events или Console.",
                "В Метрике откройте «Конверсии» и проверьте достижение выбранной цели после обработки данных.",
                "При передаче электронной коммерции проверьте нужный товар в тестовом заказе.",
            ],
            compare: &[
                "Фактическое действие успешно завершилось и цель достигнута.",
                "Идентификатор товара совпадает с выбранным продуктом, если товарные данные передаются; общая цель сама по себе не доказывает товарную конверсию.",
            ],
            doc: GOAL_DOC,
        },
    ],
};

pub const WEBMASTER: Service = Service {
    id: WEBMASTER_ID,
    title: "Яндекс Вебмастер · Продукт/Услуга",
    purpose: "Фактическое состояние страницы в поиске Яндекса.",
    service_url: "https://webmaster.yandex.ru/",
    extra_doc: None,
    steps: &[Step {
        id: "indexing",
        title: "Проверить состояние страницы в поиске Яндекса",
        what: "Проверьте доступность страницы для индексирования и её присутствие в поиске.",
        place: &[
            "Откройте Яндекс Вебмастер и выберите сайт компании.",
            "Перейдите в «Индексирование» → «Проверка страницы», вставьте URL продукта и запустите проверку.",
            "После проверки откройте подробный результат, проверьте состояние в поиске и причину исключения, если она указана.",
            "При необходимости добавьте URL в «Мониторинг важных страниц».",
        ],
        compare: &[
            "Проверен URL выбранного продукта.",
            "Отдельно известны доступность для индексирования и присутствие в поиске; причина исключения сохранена, если сервис её указал.",
        ],
        doc: "https://yandex.ru/support/webmaster/ru/service/check-url",
    }],
};

pub const DIRECT: Service = Service {
    id: DIRECT_ID,
    title: "Яндекс Директ · Продукт/Услуга",
    purpose: "Рекламный URL и аналитика для выбранного продукта.",
    service_url: "https://direct.yandex.ru/",
    extra_doc: Some((
        "Параметры URL",
        "https://yandex.ru/support/direct/ru/statistics/url-tags",
    )),
    steps: &[Step {
        id: "readiness",
        title: "Проверить готовность продукта к рекламному продвижению",
        what: "Убедитесь, что URL ведёт к нужному продукту, работает с тестовыми метками, а счётчик и цель подходят для рекламы.",
        place: &[
            "Откройте опубликованный URL продукта и проверьте, что показан нужный товар.",
            "Нажмите «Проверить URL с тестовыми UTM». Сверьте конечный адрес, код HTTP и сохранение параметров.",
            "Если кампания уже есть, откройте её настройки в Яндекс Директе и проверьте ссылку на продвигаемую страницу, счётчик Метрики и целевые действия.",
            "Если кампании ещё нет, проверьте только URL и аналитику; создавать кампанию для этого шага не требуется.",
        ],
        compare: &[
            "Ссылка открывает выбранный продукт и не ломается с параметрами.",
            "Счётчик совпадает с компанией, цель подходит продукту; существующая кампания использует те же значения.",
            "Тестовые параметры не доказывают реальный рекламный клик или атрибуцию.",
        ],
        doc: "https://www.yandex.ru/support/direct/ru/campaigns/campaign-settings",
    }],
};

pub const SERVICES: [&Service; 3] = [&METRIKA, &WEBMASTER, &DIRECT];

pub fn service(id: &str) -> Option<&'static Service> {
    SERVICES.into_iter().find(|s| s.id == id)
}

/// «Страница в индексе».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductIndexed)]
pub enum Indexed {
    Yes,
    No,
}

impl Indexed {
    pub fn key(self) -> &'static str {
        match self {
            Indexed::Yes => "yes",
            Indexed::No => "no",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [Indexed::Yes, Indexed::No]
            .into_iter()
            .find(|v| v.key() == k)
    }
}

/// «Подтвердить сверку» / «Проблема».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductReviewResult)]
pub enum Review {
    Passed,
    Failed,
}

impl Review {
    pub fn key(self) -> &'static str {
        match self {
            Review::Passed => "passed",
            Review::Failed => "failed",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [Review::Passed, Review::Failed]
            .into_iter()
            .find(|v| v.key() == k)
    }
}

/// Current inputs and technical evidence for the selected product.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Source<'a> {
    pub product_id: &'a str,
    pub route: Route,
    pub url: &'a str,
    pub counter_id: &'a str,
    /// `found` / `not_found` / empty.
    pub counter_check: &'a str,
    pub main_action: &'a str,
    /// The product's Metrika goal picked in step 2 (empty = none) and its name as Metrika returned it.
    pub goal_id: &'a str,
    pub goal_name: &'a str,
    /// Counter the picked goal belongs to (empty = no saved binding).
    pub goal_counter: &'a str,
    /// «Сквозная проверка заявки» is ready.
    pub lead_passed: bool,
    pub webmaster_technical: Option<crate::site_check::Verdict>,
    /// Gate 0 asks for Яндекс Директ / Вебмастер.
    pub direct_applicable: bool,
    pub webmaster_applicable: bool,
    /// The company «Яндекс Директ · кабинет» 1.1 status key (legacy `g2directStepStatus("account")`).
    pub direct_account: &'a str,
    /// The Direct cabinet linked in the Passport. Older reviews recorded only the step status.
    pub direct_cabinet_id: Option<&'a str>,
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// What a review was made for (legacy `g2ypFingerprint`).
pub fn fingerprint(service: &str, step: &str, s: &Source) -> String {
    let mut base = vec![json!(s.product_id), json!(s.route.key()), json!(s.url)];
    match service {
        METRIKA_ID => {
            base.extend([json!(s.counter_id), json!(s.counter_check)]);
            if step != "counter" {
                // goalRefId, goal ID, name, type, condition (no registry entry: the ref is the goal ID; type and
                // condition are not read), main action.
                base.extend([
                    json!(s.goal_id),
                    json!(s.goal_id),
                    json!(s.goal_name),
                    json!(""),
                    json!(""),
                    json!(s.main_action),
                ]);
            }
            if step == "conversion" {
                base.extend([json!(s.goal_counter), json!(s.lead_passed)]);
            }
        }
        WEBMASTER_ID => base.push(json!("technical-v1")),
        // goalRefId (no registry entry: the goal ID), goal ID.
        _ => base.extend([
            json!(s.counter_id),
            json!(s.goal_id),
            json!(s.goal_id),
            json!(s.direct_applicable),
            s.direct_cabinet_id
                .map_or_else(|| json!(s.direct_account), |id| json!(["client", id])),
        ]),
    }
    serde_json::to_string(&base).expect("values serialize")
}

/// What the operator observed in the same lead test, for exactly these configured sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = ProductLeadMetrikaProof)]
pub struct LeadMetrikaProof {
    pub binding: String,
    pub goal_reached: bool,
    pub pageview: bool,
}

/// A binding never depends on the lead outcome that is being saved.
pub fn lead_test_binding(mut source: Source<'_>) -> Option<String> {
    source.lead_passed = true;
    (applicable(METRIKA_ID, &source)
        && prerequisites(METRIKA_ID, "counter", &source)
        && prerequisites(METRIKA_ID, "goal", &source)
        && prerequisites(METRIKA_ID, "conversion", &source))
    .then(|| fingerprint(METRIKA_ID, "conversion", &source))
}

/// Asked for: a website route, and Gate 0 for Вебмастер / Директ (legacy `g2ypApplicable`).
pub fn applicable(service: &str, s: &Source) -> bool {
    s.route == Route::Website
        && match service {
            WEBMASTER_ID => s.webmaster_applicable,
            DIRECT_ID => s.direct_applicable,
            _ => true,
        }
}

/// «Подтвердить сверку» is possible (legacy `g2ypPrerequisites`). Step 2 needs the picked product goal and the main
/// action (issue #4); conversion also needs a matching current counter and a completed lead check (issue #9).
/// Директ needs the URL, the counter ID and the picked product goal (issue #5).
pub fn prerequisites(service: &str, step: &str, s: &Source) -> bool {
    match (service, step) {
        (METRIKA_ID, "counter" | "goal") => missing(service, step, s).is_empty(),
        (METRIKA_ID, "conversion") => missing(service, step, s).is_empty() && s.lead_passed,
        (WEBMASTER_ID, _) => {
            s.webmaster_technical == Some(crate::site_check::Verdict::Passed) && !s.url.is_empty()
        }
        _ => missing(service, step, s).is_empty(),
    }
}

/// Why «Подтвердить сверку» of a step is not possible yet, in the order the hint lists them (issue #4: the hint
/// names the reason and where to fix it). Known for the Метрика counter, goal and conversion steps and for Директ
/// (issue #5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductYandexMissing)]
pub enum Missing {
    /// No product URL (Gate 0 «Платформа»).
    Url,
    /// No numeric counter ID in «Яндекс Метрика · Компания».
    CounterId,
    /// The company counter check is not «Найден».
    CounterCheck,
    /// «Основное действие продукта» is empty.
    MainAction,
    /// No product goal is picked.
    Goal,
    /// The picked product goal belongs to a different counter.
    GoalCounter,
    /// The product's «Сквозная проверка заявки» is not complete.
    LeadCheck,
}

pub fn missing(service: &str, step: &str, s: &Source) -> Vec<Missing> {
    let mut out = Vec::new();
    match (service, step) {
        (METRIKA_ID, "counter") => {
            if s.url.is_empty() {
                out.push(Missing::Url);
            }
            if !digits(s.counter_id) {
                out.push(Missing::CounterId);
            } else if s.counter_check != "found" {
                out.push(Missing::CounterCheck);
            }
        }
        (METRIKA_ID, "goal") => {
            if s.main_action.is_empty() {
                out.push(Missing::MainAction);
            }
            if s.goal_id.is_empty() || s.goal_name.is_empty() {
                out.push(Missing::Goal);
            }
        }
        (METRIKA_ID, "conversion") => {
            if s.url.is_empty() {
                out.push(Missing::Url);
            }
            if s.goal_id.is_empty() {
                out.push(Missing::Goal);
            } else if !digits(s.counter_id) || s.goal_counter != s.counter_id {
                out.push(Missing::GoalCounter);
            }
            if !s.lead_passed {
                out.push(Missing::LeadCheck);
            }
        }
        (DIRECT_ID, _) => {
            if s.url.is_empty() {
                out.push(Missing::Url);
            }
            if !digits(s.counter_id) {
                out.push(Missing::CounterId);
            }
            if s.goal_id.is_empty() {
                out.push(Missing::Goal);
            }
        }
        _ => {}
    }
    out
}

/// A step's status (legacy `g2ypStepStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductYandexStatus)]
pub enum Status {
    NotStarted,
    InProgress,
    Ready,
    Problem,
    NotNeeded,
    /// Step: «Повторная сверка»; block: «Требует внимания».
    Recheck,
}

/// `review`: the saved result and the fingerprint it was made for.
pub fn step_status(
    service: &str,
    step: &str,
    s: &Source,
    review: Option<(Review, &str)>,
) -> Status {
    if !applicable(service, s) {
        return Status::NotNeeded;
    }
    if service == WEBMASTER_ID && s.webmaster_technical == Some(crate::site_check::Verdict::Failed)
    {
        return Status::Problem;
    }
    if let Some((_, fp)) = review
        && fp != fingerprint(service, step, s)
    {
        return Status::Recheck;
    }
    let ready = prerequisites(service, step, s);
    match review {
        Some((Review::Failed, _)) => Status::Problem,
        Some((Review::Passed, _)) if ready => Status::Ready,
        _ if review.is_some()
            || ready
            || (service == WEBMASTER_ID && s.webmaster_technical.is_some()) =>
        {
            Status::InProgress
        }
        _ => Status::NotStarted,
    }
}

/// A block's status over its steps (legacy `g2ypStatus`).
pub fn service_status(steps: &[Status]) -> Status {
    if steps.iter().all(|s| *s == Status::NotNeeded) {
        Status::NotNeeded
    } else if steps.contains(&Status::Problem) {
        Status::Problem
    } else if steps.contains(&Status::Recheck) {
        Status::Recheck
    } else if steps
        .iter()
        .all(|s| matches!(s, Status::Ready | Status::NotNeeded))
    {
        Status::Ready
    } else if steps.iter().any(|s| *s != Status::NotStarted) {
        Status::InProgress
    } else {
        Status::NotStarted
    }
}

/// «N из M разделов готово · K не требуется» (legacy `g2ypSyncSummary`): ready, counted, not needed.
pub fn summary(statuses: &[Status]) -> (usize, usize, usize) {
    let skipped = statuses.iter().filter(|s| **s == Status::NotNeeded).count();
    let ready = statuses.iter().filter(|s| **s == Status::Ready).count();
    (ready, statuses.len() - skipped, skipped)
}

pub fn normalized_webmaster_url(input: &str) -> Option<String> {
    let mut url = url::Url::parse(input.trim()).ok()?;
    url.set_fragment(None);
    Some(url.into())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductWebmasterRecrawlStatus)]
pub enum RecrawlStatus {
    #[serde(alias = "IN_PROGRESS")]
    Queued,
    #[serde(alias = "DONE")]
    Done,
    #[serde(alias = "FAILED")]
    Failed,
    Expired,
}

impl RecrawlStatus {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "queued" => Some(Self::Queued),
            "done" => Some(Self::Done),
            "failed" => Some(Self::Failed),
            "expired" => Some(Self::Expired),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Expired => "expired",
        }
    }
}

/// Only the exact Gate 0 URL may supply evidence. Allow HTTP→HTTPS, bare/www
/// and a trailing slash, but never accept a different path or query as this product.
pub fn webmaster_page(
    mut page: crate::webmaster_audit::PageResult,
) -> crate::webmaster_audit::PageResult {
    use crate::site_check::Verdict;
    let bare_host = |u: &url::Url| {
        let host = u.host_str().unwrap_or_default();
        host.strip_prefix("www.").unwrap_or(host).to_owned()
    };
    if page.code == Some(200)
        && let (Ok(input), Ok(end)) = (url::Url::parse(&page.input), url::Url::parse(&page.url))
        && (bare_host(&input) != bare_host(&end)
            || input.path().trim_end_matches('/') != end.path().trim_end_matches('/')
            || input.query() != end.query())
    {
        page.issues.push("different_product_url".into());
        page.result = Verdict::Failed;
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> Source<'static> {
        Source {
            product_id: "p1",
            route: Route::Website,
            url: "https://shop.example/p",
            counter_id: "123",
            counter_check: "found",
            main_action: "",
            goal_id: "",
            goal_name: "",
            goal_counter: "",
            lead_passed: false,
            webmaster_technical: None,
            direct_applicable: true,
            webmaster_applicable: true,
            direct_account: "not_started",
            direct_cabinet_id: None,
        }
    }

    #[test]
    fn product_yandex_fingerprint() {
        let s = source();
        assert_eq!(
            fingerprint(METRIKA_ID, "counter", &s),
            r#"["p1","website","https://shop.example/p","123","found"]"#
        );
        assert_eq!(
            fingerprint(METRIKA_ID, "conversion", &s),
            r#"["p1","website","https://shop.example/p","123","found","","","","","","","",false]"#
        );
        assert_eq!(
            fingerprint(WEBMASTER_ID, "indexing", &s),
            r#"["p1","website","https://shop.example/p","technical-v1"]"#
        );
        assert_eq!(
            fingerprint(DIRECT_ID, "readiness", &s),
            r#"["p1","website","https://shop.example/p","123","","",true,"not_started"]"#
        );
    }

    #[test]
    fn product_direct_review_stays_current_for_the_same_cabinet() {
        let mut s = source();
        s.goal_id = "42";
        s.direct_account = "ready";
        let legacy = fingerprint(DIRECT_ID, "readiness", &s);
        s.direct_cabinet_id = Some("101");
        let cabinet = fingerprint(DIRECT_ID, "readiness", &s);
        let status = |s: &Source<'_>, fp: &str| {
            step_status(DIRECT_ID, "readiness", s, Some((Review::Passed, fp)))
        };
        assert_eq!(status(&s, &legacy), Status::Recheck);
        s.direct_account = "needs_check";
        assert_eq!(status(&s, &cabinet), Status::Ready);
        s.direct_cabinet_id = Some("202");
        assert_eq!(status(&s, &cabinet), Status::Recheck);
        s.direct_cabinet_id = Some("101");
        s.goal_id = "43";
        assert_eq!(status(&s, &cabinet), Status::Recheck);
    }

    /// 01 «Яндекс · Продукт/Услуга» step 2: the picked product goal and the main action unlock «Подтвердить сверку»;
    /// the hint names what is missing; changing the goal asks for a recheck; step 3 and Директ keep waiting.
    #[test]
    fn product_yandex_goal_step() {
        let mut s = source();
        assert_eq!(
            missing(METRIKA_ID, "goal", &s),
            vec![Missing::MainAction, Missing::Goal]
        );
        s.main_action = "Оформить заказ";
        assert_eq!(missing(METRIKA_ID, "goal", &s), vec![Missing::Goal]);
        assert!(!prerequisites(METRIKA_ID, "goal", &s));
        s.goal_id = "42";
        s.goal_name = "Заказ · форма";
        assert!(missing(METRIKA_ID, "goal", &s).is_empty());
        assert!(prerequisites(METRIKA_ID, "goal", &s));
        let fp = fingerprint(METRIKA_ID, "goal", &s);
        assert_eq!(
            fp,
            r#"["p1","website","https://shop.example/p","123","found","42","42","Заказ · форма","","","Оформить заказ"]"#
        );
        assert_eq!(
            step_status(METRIKA_ID, "goal", &s, Some((Review::Passed, &fp))),
            Status::Ready
        );
        s.goal_id = "43";
        assert_eq!(
            step_status(METRIKA_ID, "goal", &s, Some((Review::Passed, &fp))),
            Status::Recheck
        );
        // Not changed by issue #4.
        assert!(!prerequisites(METRIKA_ID, "conversion", &s));
    }

    /// 01 «Яндекс · Продукт/Услуга» Директ (issue #5): the URL, the counter ID and the product goal saved in Метрика
    /// step 2 unlock «Подтвердить сверку»; the hint names what is missing; «Готово» holds while the goal stays and
    /// another goal asks for a recheck.
    #[test]
    fn product_yandex_direct_step() {
        let mut s = source();
        assert_eq!(missing(DIRECT_ID, "readiness", &s), vec![Missing::Goal]);
        assert!(!prerequisites(DIRECT_ID, "readiness", &s));
        assert_eq!(
            step_status(DIRECT_ID, "readiness", &s, None),
            Status::NotStarted
        );
        s.goal_id = "42";
        s.goal_name = "Оформить заказ";
        assert!(missing(DIRECT_ID, "readiness", &s).is_empty());
        assert!(prerequisites(DIRECT_ID, "readiness", &s));
        assert_eq!(
            step_status(DIRECT_ID, "readiness", &s, None),
            Status::InProgress
        );
        let fp = fingerprint(DIRECT_ID, "readiness", &s);
        assert_eq!(
            fp,
            r#"["p1","website","https://shop.example/p","123","42","42",true,"not_started"]"#
        );
        assert_eq!(
            step_status(DIRECT_ID, "readiness", &s, Some((Review::Passed, &fp))),
            Status::Ready
        );
        s.goal_id = "43";
        assert_eq!(
            step_status(DIRECT_ID, "readiness", &s, Some((Review::Passed, &fp))),
            Status::Recheck
        );
        s.url = "";
        s.counter_id = "";
        s.goal_id = "";
        assert_eq!(
            missing(DIRECT_ID, "readiness", &s),
            vec![Missing::Url, Missing::CounterId, Missing::Goal]
        );
    }

    /// 01 «Яндекс · Продукт/Услуга»: the counter step names a missing URL, counter ID or counter check.
    #[test]
    fn product_yandex_counter_missing() {
        let mut s = source();
        assert!(missing(METRIKA_ID, "counter", &s).is_empty());
        s.counter_check = "";
        assert_eq!(
            missing(METRIKA_ID, "counter", &s),
            vec![Missing::CounterCheck]
        );
        s.url = "";
        s.counter_id = "";
        assert_eq!(
            missing(METRIKA_ID, "counter", &s),
            vec![Missing::Url, Missing::CounterId]
        );
        assert!(missing(WEBMASTER_ID, "indexing", &s).is_empty());
    }

    #[test]
    fn product_yandex_step_status() {
        let mut s = source();
        let fp = fingerprint(METRIKA_ID, "counter", &s);
        assert_eq!(
            step_status(METRIKA_ID, "counter", &s, None),
            Status::InProgress
        );
        assert_eq!(
            step_status(METRIKA_ID, "counter", &s, Some((Review::Passed, &fp))),
            Status::Ready
        );
        assert_eq!(
            step_status(METRIKA_ID, "counter", &s, Some((Review::Failed, &fp))),
            Status::Problem
        );
        // Without a goal the goal steps cannot be ready; a passed review stays «В работе».
        assert!(!prerequisites(METRIKA_ID, "goal", &s));
        let fpg = fingerprint(METRIKA_ID, "goal", &s);
        assert_eq!(
            step_status(METRIKA_ID, "goal", &s, Some((Review::Passed, &fpg))),
            Status::InProgress
        );
        assert_eq!(
            step_status(METRIKA_ID, "goal", &s, None),
            Status::NotStarted
        );
        // Another counter: recheck.
        s.counter_id = "999";
        assert_eq!(
            step_status(METRIKA_ID, "counter", &s, Some((Review::Passed, &fp))),
            Status::Recheck
        );
        // Not a website route: nothing applies.
        s.route = Route::Messenger;
        assert_eq!(
            step_status(METRIKA_ID, "counter", &s, None),
            Status::NotNeeded
        );
        s.route = Route::Website;
        // An indexed page is not evidence of technical readiness. A current technical check is required.
        assert!(!prerequisites(WEBMASTER_ID, "indexing", &s));
        s.webmaster_technical = Some(crate::site_check::Verdict::Failed);
        assert_eq!(
            step_status(WEBMASTER_ID, "indexing", &s, None),
            Status::Problem
        );
        s.webmaster_technical = Some(crate::site_check::Verdict::Passed);
        assert_eq!(
            step_status(WEBMASTER_ID, "indexing", &s, None),
            Status::InProgress
        );
        let fpw = fingerprint(WEBMASTER_ID, "indexing", &s);
        assert_eq!(
            step_status(WEBMASTER_ID, "indexing", &s, Some((Review::Passed, &fpw))),
            Status::Ready
        );
        s.webmaster_applicable = false;
        assert_eq!(
            step_status(WEBMASTER_ID, "indexing", &s, None),
            Status::NotNeeded
        );
        s.direct_applicable = false;
        assert_eq!(
            step_status(DIRECT_ID, "readiness", &s, None),
            Status::NotNeeded
        );
    }

    #[test]
    fn product_yandex_service_status() {
        use Status::*;
        assert_eq!(service_status(&[NotNeeded]), NotNeeded);
        assert_eq!(service_status(&[Ready, Problem, Recheck]), Problem);
        assert_eq!(service_status(&[Ready, Recheck]), Recheck);
        assert_eq!(service_status(&[Ready, NotNeeded]), Ready);
        assert_eq!(service_status(&[Ready, NotStarted]), InProgress);
        assert_eq!(service_status(&[NotStarted, NotStarted]), NotStarted);
        assert_eq!(summary(&[Ready, NotNeeded, InProgress]), (1, 2, 1));
    }
}

#[cfg(test)]
mod webmaster_url_tests {
    use super::*;
    use crate::{site_check::Verdict, webmaster_audit::PageResult};

    #[test]
    fn product_webmaster_rejects_redirect_to_another_product() {
        let page = PageResult {
            input: "https://shop.example/item".into(),
            url: "https://www.shop.example/item/".into(),
            name: String::new(),
            code: Some(200),
            available: true,
            issues: vec![],
            rule: String::new(),
            canonical: String::new(),
            result: Verdict::Passed,
            not_started: None,
        };
        assert_eq!(webmaster_page(page.clone()).result, Verdict::Passed);
        let redirected = webmaster_page(PageResult {
            url: "https://shop.example/other".into(),
            ..page
        });
        assert_eq!(redirected.result, Verdict::Failed);
        assert_eq!(redirected.issues, ["different_product_url"]);
    }
}
