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
            "Добавьте тестовые UTM-параметры и повторно откройте страницу; проверьте отсутствие ошибки или неверного перенаправления.",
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

/// What the product's Yandex checks read (legacy `g2ypSource`). The goal registry, e-commerce settings and the
/// company Webmaster checks are not ported: the goal is always missing and the company index «not_started».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source<'a> {
    pub product_id: &'a str,
    pub route: Route,
    pub url: &'a str,
    pub counter_id: &'a str,
    /// `found` / `not_found` / empty.
    pub counter_check: &'a str,
    pub main_action: &'a str,
    /// «Сквозная проверка заявки» is ready.
    pub lead_passed: bool,
    pub indexed: Option<Indexed>,
    pub checked_note: &'a str,
    /// Gate 0 asks for Яндекс Директ / Вебмастер.
    pub direct_applicable: bool,
    pub webmaster_applicable: bool,
    /// The company «Яндекс Директ · кабинет» 1.1 status key (legacy `g2directStepStatus("account")`).
    pub direct_account: &'a str,
}

const COMPANY_INDEX: &str = "not_started";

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
                // goalRefId, goal ID, name, type, condition (no goal registry yet), main action.
                base.extend([
                    json!(""),
                    json!(""),
                    json!(""),
                    json!(""),
                    json!(""),
                    json!(s.main_action),
                ]);
            }
            if step == "conversion" {
                base.extend([json!(s.lead_passed), json!("")]);
            }
        }
        WEBMASTER_ID => base.extend([
            json!(s.indexed.map_or("", Indexed::key)),
            json!(s.checked_note),
            json!(COMPANY_INDEX),
        ]),
        _ => base.extend([
            json!(s.counter_id),
            json!(""),
            json!(""),
            json!(s.direct_applicable),
            json!(s.direct_account),
        ]),
    }
    serde_json::to_string(&base).expect("values serialize")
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

/// «Подтвердить сверку» is possible (legacy `g2ypPrerequisites`); the steps that need a company goal cannot be
/// confirmed until the goal registry is ported.
pub fn prerequisites(service: &str, step: &str, s: &Source) -> bool {
    let goal = false;
    match (service, step) {
        (METRIKA_ID, "counter") => {
            !s.url.is_empty() && digits(s.counter_id) && s.counter_check == "found"
        }
        (METRIKA_ID, "goal") => goal && !s.main_action.is_empty(),
        (METRIKA_ID, _) => goal && !s.url.is_empty() && s.lead_passed,
        (WEBMASTER_ID, _) => s.indexed == Some(Indexed::Yes) && !s.url.is_empty(),
        _ => !s.url.is_empty() && digits(s.counter_id) && goal,
    }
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
    if service == WEBMASTER_ID && s.indexed == Some(Indexed::No) {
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
        _ if review.is_some() || ready || (service == WEBMASTER_ID && s.indexed.is_some()) => {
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
            lead_passed: false,
            indexed: None,
            checked_note: "",
            direct_applicable: true,
            webmaster_applicable: true,
            direct_account: "not_started",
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
            r#"["p1","website","https://shop.example/p","123","found","","","","","","",false,""]"#
        );
        assert_eq!(
            fingerprint(WEBMASTER_ID, "indexing", &s),
            r#"["p1","website","https://shop.example/p","","","not_started"]"#
        );
        assert_eq!(
            fingerprint(DIRECT_ID, "readiness", &s),
            r#"["p1","website","https://shop.example/p","123","","",true,"not_started"]"#
        );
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
        // Webmaster: «Нет» is a problem, «Да» with a URL can be confirmed.
        s.indexed = Some(Indexed::No);
        assert_eq!(
            step_status(WEBMASTER_ID, "indexing", &s, None),
            Status::Problem
        );
        s.indexed = Some(Indexed::Yes);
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
