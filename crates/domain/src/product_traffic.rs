//! Gate 2 «Готовность к трафику» · Продукт/Услуга: «Посадочная товара», «События VK Рекламы» and «Сквозная проверка заявки» for the
//! chosen catalog product (legacy `gate2-product-services-step4.js` with `g2wStatus`, `gate2-technical-seo.js`).
//! Rules: docs/domain/01-gates-0-2.md «Gate 2 · Product services».
//!
//! A mark is saved with the context it was made for (route, product URL, receiving system); it counts only while
//! that context is still current (legacy `checklistContext`).

use serde::{Deserialize, Serialize};

use crate::traffic_services::ServiceStatus;

pub const LANDING_ID: &str = "product-landing";
pub const LEAD_ID: &str = "product-lead";
pub const VK_ID: &str = "product-vk";
pub const EVENT_MAX_CHARS: usize = 200;
/// «Готовность выбранного продукта · N из 6 готово»: landing, Метрика / Вебмастер / Директ · Продукт, События VK
/// Рекламы and the lead test (legacy `G2S4_PRODUCT_UNITS` + the Yandex product services).
pub const READINESS_UNITS: usize = 6;

/// «Куда ведёт трафик» (legacy `g2wRoute`, default «Сайт»).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    #[default]
    Website,
    Messenger,
    LeadForm,
}

impl Route {
    pub fn key(self) -> &'static str {
        match self {
            Route::Website => "website",
            Route::Messenger => "messenger",
            Route::LeadForm => "lead_form",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [Route::Website, Route::Messenger, Route::LeadForm]
            .into_iter()
            .find(|r| r.key() == k)
    }
}

/// «Работает» / «Не работает» of «Проверка результата».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
}

impl Outcome {
    pub fn key(self) -> &'static str {
        match self {
            Outcome::Passed => "passed",
            Outcome::Failed => "failed",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [Outcome::Passed, Outcome::Failed]
            .into_iter()
            .find(|o| o.key() == k)
    }
}

/// What a step needs to count, besides its mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    Nothing,
    /// An https product URL from Gate 0 «Платформа».
    Url,
    /// The receiving system named in Gate 0 (the «CRM» row comment).
    Crm,
    /// The saved «Событие VK».
    Event,
}

/// What the step shows beside its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Extra {
    None,
    /// The «Куда ведёт трафик» select.
    Route,
    /// «Адрес продукта из Gate 0».
    Url,
    /// «Сервис заявок из Gate 0».
    Crm,
    /// «ID пикселя компании» from the «VK» group.
    Pixel,
    /// The «Событие VK» field.
    Event,
}

/// A link of a technical step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepLink {
    pub label: &'static str,
    /// Empty = the product URL.
    pub href: &'static str,
}

/// A technical check («Подтвердить вручную»; legacy `G2_SEO_LANDING_GUIDES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Technical {
    pub purpose: &'static str,
    /// «Где нажать / Как проверить» with `{url}`; the text without a URL is [`MISSING_URL`].
    pub where_url: &'static str,
    pub reconciliation: &'static str,
    pub action: Option<StepLink>,
    pub reference: StepLink,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    /// The step heading on live («Сверьте пиксель компании»); empty = none.
    pub title: &'static str,
    pub what: &'static str,
    pub where_: &'static str,
    pub how: &'static str,
    /// «Справка ↗».
    pub source_url: &'static str,
    pub needs: Needs,
    pub extra: Extra,
    pub technical: Option<Technical>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    pub id: &'static str,
    pub title: &'static str,
    pub groups: &'static [(&'static str, &'static [&'static str])],
    pub steps: &'static [Step],
    /// «Проверка результата» with «Работает» / «Не работает».
    pub outcome: bool,
    /// Ready only with «Работает» for the current inputs and the company block ready (legacy `g2wStatus` for the
    /// wizard units without a checklist); otherwise the finished checklist is enough.
    pub verified: bool,
}

pub const MISSING_URL: &str =
    "Адрес не указан. Сначала добавьте URL выбранного продукта в «Платформе» Gate 0.";

const fn check(
    id: &'static str,
    what: &'static str,
    where_: &'static str,
    how: &'static str,
) -> Step {
    Step {
        id,
        title: "",
        what,
        where_,
        how,
        source_url: "",
        needs: Needs::Nothing,
        extra: Extra::None,
        technical: None,
    }
}

const fn technical(
    id: &'static str,
    what: &'static str,
    how: &'static str,
    source_url: &'static str,
    t: Technical,
) -> Step {
    Step {
        id,
        title: "",
        what,
        where_: "",
        how,
        source_url,
        needs: Needs::Url,
        extra: Extra::None,
        technical: Some(t),
    }
}

const INDEXING: &str = "https://webmaster.yandex.ru/site/tools/page-indexing-analysis/";
const SPEED: &str = "https://pagespeed.web.dev/?hl=ru";
const IMAGES_HELP: &str = "https://help-ru.tilda.cc/image-editor";

pub const LANDING: Service = Service {
    id: LANDING_ID,
    title: "Посадочная товара",
    groups: &[
        ("Маршрут", &["route", "url", "open"]),
        ("Действие клиента", &["mobile", "cta", "action"]),
        ("Техническая проверка", &["meta", "images", "cwv"]),
    ],
    steps: &[
        Step {
            extra: Extra::Route,
            ..check(
                "route",
                "Выберите маршрут трафика: сайт, мессенджер или нативная лид-форма.",
                "Список ниже.",
                "Маршрут выбран.",
            )
        },
        Step {
            needs: Needs::Url,
            extra: Extra::Url,
            ..check(
                "url",
                "Адрес маршрута берётся из «Платформы» Gate 0.",
                "Gate 0 → Платформа.",
                "Адрес показан, иначе «URL не указан».",
            )
        },
        Step {
            extra: Extra::Url,
            ..check(
                "open",
                "Откройте адрес в браузере.",
                "Перейдите по ссылке на адрес продукта из Gate 0.",
                "Отметьте шаг, если маршрут открывается.",
            )
        },
        check(
            "mobile",
            "Откройте страницу на телефоне или в режиме эмуляции браузера.",
            "Телефон или инструменты разработчика браузера.",
            "Текст и кнопки читаются без горизонтальной прокрутки.",
        ),
        check(
            "cta",
            "Проверьте основной призыв к действию.",
            "Страница продукта.",
            "Кнопка или форма заметна и ведёт к целевому действию.",
        ),
        check(
            "action",
            "Выполните действие клиента: отправьте форму или нажмите кнопку.",
            "Страница продукта.",
            "Действие проходит без ошибки.",
        ),
        technical(
            "meta",
            "Проверьте, разрешена ли индексация страницы",
            "Сообщение «Страница доступна для поисковых роботов» подтверждает доступность для индексирования. Если инструмент обнаружил запрет в метатеге, а страницу нужно индексировать, откройте её в Tilda → Настройки страницы → SEO → Отображение в поисковой выдаче → Настроить отображение в поисковой выдаче. Снимите отметку «Запретить поисковикам индексировать эту страницу», сохраните, опубликуйте страницу и повторите тест.",
            INDEXING,
            Technical {
                purpose: "Узнать, закрыта ли опубликованная посадочная для поисковых роботов Яндекса.",
                where_url: "Откройте «Анализ индексации страницы», вставьте {url} и нажмите «Проверить».",
                reconciliation: "В карточке страницы этого шага выберите фактический результат в поле «Meta Robots». В поле «Доказательство технического аудита» сохраните ссылку или результат проверки. Если инструмент не смог выполнить проверку, оставьте «Не проверено» и укажите причину в том же поле для доказательства.",
                action: Some(StepLink {
                    label: "Открыть инструмент Яндекс Вебмастера",
                    href: INDEXING,
                }),
                reference: StepLink {
                    label: "Справка Яндекс Вебмастера",
                    href: "https://yandex.ru/support/webmaster/ru/site-indexing/page-indexing-analysis",
                },
            },
        ),
        technical(
            "images",
            "Проверьте фотографии товара на телефоне",
            "Все предусмотренные фотографии загрузились, показывают нужный товар и не перекрывают текст или кнопку. Если фото отсутствует или отображается неверно, откройте соответствующий блок в Tilda, исправьте изображение, нажмите «Опубликовать» и повторите проверку на телефоне. Для обычного блока изображение меняется через «Контент».",
            IMAGES_HELP,
            Technical {
                purpose: "Убедиться, что покупатель видит главное фото и остальные фотографии товара.",
                where_url: "Откройте опубликованную страницу {url} на телефоне в приватной вкладке. Посмотрите главное фото, прокрутите страницу до формы заявки и пролистайте галерею, если она есть.",
                reconciliation: "В карточке страницы этого шага отметьте фактический результат в поле «Изображения». Если страницу не удалось проверить, оставьте «Не проверено».",
                action: Some(StepLink {
                    label: "Открыть посадочную выбранного продукта",
                    href: "",
                }),
                reference: StepLink {
                    label: "Справка Tilda по изображениям",
                    href: IMAGES_HELP,
                },
            },
        ),
        technical(
            "cwv",
            "Измерьте скорость загрузки на телефоне",
            "Зафиксируйте ссылку на отчёт и результат Core Web Vitals для этой страницы. Если инструмент показывает данные только по домену или данных посетителей нет, так и запишите. Лабораторный балл укажите отдельно. Если результат требует улучшения, зафиксируйте проблемный показатель и конкретную рекомендацию из отчёта. После исправления повторите тест для того же URL.",
            SPEED,
            Technical {
                purpose: "Получить отчёт по мобильной версии конкретной посадочной.",
                where_url: "Откройте PageSpeed Insights, вставьте {url}, нажмите «Анализировать» и откройте мобильный отчёт.",
                reconciliation: "В карточке страницы откройте «CWV / PageSpeed Insights». Ссылку сохраните в поле «Доказательство». В строке «Мобильная» внесите показатели страницы в LCP, INP и CLS, лабораторный балл - в Performance. Отсутствие данных по странице или рекомендацию запишите в «Главная проблема», результат отметьте в поле «Статус». Данные домена не переносите в поля показателей страницы.",
                action: Some(StepLink {
                    label: "Открыть PageSpeed Insights",
                    href: SPEED,
                }),
                reference: StepLink {
                    label: "Справка PageSpeed Insights",
                    href: "https://developers.google.com/speed/docs/insights/v5/about",
                },
            },
        ),
    ],
    outcome: false,
    verified: false,
};

pub const LEAD: Service = Service {
    id: LEAD_ID,
    title: "Сквозная проверка заявки",
    groups: &[
        ("Действие клиента", &["open", "action", "receive"]),
        ("Сверка заявки", &["source", "compare"]),
    ],
    steps: &[
        Step {
            needs: Needs::Url,
            extra: Extra::Url,
            ..check(
                "open",
                "Откройте страницу продукта.",
                "Адрес из «Платформы».",
                "Страница открыта.",
            )
        },
        check(
            "action",
            "Отправьте форму или совершите действие клиента.",
            "Страница продукта.",
            "Отправлено.",
        ),
        Step {
            source_url: "https://help-ru.tilda.cc/forms",
            needs: Needs::Crm,
            extra: Extra::Crm,
            ..check(
                "receive",
                "Проверьте получение обращения в сервисе из блока «Приём заявок».",
                "Сервис заявок; в Tilda раздел «Заявки».",
                "Обращение получено.",
            )
        },
        check(
            "source",
            "Проверьте, что в обращении указаны источник и выбранный продукт.",
            "Заявка в сервисе.",
            "Поля заполнены.",
        ),
        Step {
            source_url: "https://yandex.ru/support/metrica/ru/general/check-goal.html",
            ..check(
                "compare",
                "Сверьте событие в Метрике с фактическим обращением.",
                "Метрика → отчёты по целям.",
                "Количество совпадает.",
            )
        },
    ],
    outcome: true,
    verified: false,
};

const VK_GUIDE: &str = "https://object2-ac.vk-apps.com/vk-education-0554ff56-27eb-4093-a702-685722cef6d9/media/ad/79ad8eafc5324d46a3c153cd5e9a2a32.pdf";
const VK_COUNTER: &str = "https://help-ru.tilda.cc/statistics/mail-ru";

/// «События VK Рекламы» (legacy `g2ServiceBlockRegister({ id: "product-vk" })`, wizard unit `productVk`).
pub const VK: Service = Service {
    id: VK_ID,
    title: "События VK Рекламы",
    groups: &[
        ("1. Общий пиксель компании", &["inherit"]),
        ("2. Событие продукта", &["event", "install"]),
        ("3. Контрольное действие", &["test"]),
        ("4. Подтверждение конверсии", &["report"]),
    ],
    steps: &[
        Step {
            title: "Сверьте пиксель компании",
            source_url: VK_GUIDE,
            extra: Extra::Pixel,
            ..check(
                "inherit",
                "Сверьте пиксель с блоком «VK Реклама и пиксель».",
                "Gate 2 → Компания → «VK Реклама и пиксель» → шаг «ID пикселя»; VK Реклама → «Конверсии» → «Пиксели» → выбранный пиксель.",
                "ID в карточке продукта совпадает с ID пикселя компании и выбранного пикселя в VK.",
            )
        },
        Step {
            title: "Выберите целевое событие",
            source_url: VK_GUIDE,
            needs: Needs::Event,
            extra: Extra::Event,
            ..check(
                "event",
                "Выберите целевое событие продукта: отправка формы, покупка или другое действие.",
                "VK Реклама → «Конверсии» → «Пиксели» → выбранный пиксель → «События»; название сохраните в поле ниже.",
                "Событие есть в списке выбранного пикселя и соответствует действию продукта.",
            )
        },
        Step {
            title: "Настройте передачу события",
            source_url: VK_COUNTER,
            ..check(
                "install",
                "Настройте передачу события. Для форм и корзины на Tilda используйте события установленного счётчика; для другого действия настройте событие в пикселе VK.",
                "Tilda → «Настройки сайта» → «Аналитика» → «MAIL.RU COUNTER ID (VK PIXEL)»; затем VK Реклама → «Конверсии» → «Пиксели» → выбранный пиксель → «События».",
                "Счётчик установлен на опубликованной странице продукта, условие события соответствует действию.",
            )
        },
        Step {
            title: "Выполните контрольное действие",
            source_url: VK_COUNTER,
            extra: Extra::Url,
            ..check(
                "test",
                "На опубликованной странице продукта выполните целевое действие.",
                "Gate 0 → Платформа → ссылка продукта → форма, корзина или нужная кнопка.",
                "Действие завершилось успешно; зафиксируйте время теста.",
            )
        },
        Step {
            title: "Проверьте регистрацию события",
            source_url: VK_COUNTER,
            ..check(
                "report",
                "Проверьте регистрацию события в кабинете VK.",
                "VK Реклама → «Конверсии» → «Пиксели» → выбранный пиксель → «События»; для данных счётчика: top.mail.ru → «Мои счётчики» → Real-Time → «Обзор».",
                "После теста есть срабатывание нужного события; одно лишь введённое название или отметка шага не подтверждает передачу.",
            )
        },
    ],
    outcome: true,
    verified: true,
};

pub const SERVICES: [&Service; 3] = [&LANDING, &VK, &LEAD];

pub fn service(id: &str) -> Option<&'static Service> {
    SERVICES.into_iter().find(|s| s.id == id)
}

/// What the product's checks depend on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Inputs<'a> {
    pub route: Route,
    /// The product URL from Gate 0 «Платформа» (trimmed; empty = «URL не указан»).
    pub url: &'a str,
    pub crm: &'a str,
    /// The saved «Событие VK» (trimmed).
    pub vk_event: &'a str,
    /// «ID пикселя / Top.Mail.ru» of the «VK» group.
    pub pixel_id: &'a str,
}

/// An absolute https URL (legacy `g2wFieldValid` for `productUrl`).
pub fn is_https(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| u.scheme() == "https" && u.host_str().is_some())
}

fn json(parts: &[&str]) -> String {
    serde_json::to_string(parts).expect("strings serialize")
}

/// The context a mark of this step is made for. Technical checks: `""` without a URL (they cannot be confirmed).
pub fn context(service: &Service, step: &Step, i: &Inputs) -> String {
    if step.technical.is_some() {
        // Legacy keys the manual confirmation by the URL and the audit status, which stays «not_started» until the
        // page audit editor is ported.
        return if i.url.is_empty() {
            String::new()
        } else {
            json(&[i.url, "not_started"])
        };
    }
    if service.id == VK_ID {
        // The VK steps are plain marks (no `checklistContext` in legacy).
        return json(&[]);
    }
    if service.id == LEAD_ID {
        // Legacy also carries the chosen Metrika goal (reference and ID), empty until product goals are ported.
        json(&[i.route.key(), i.url, i.crm, "", ""])
    } else {
        json(&[i.route.key(), i.url])
    }
}

/// Whether the step can be marked now.
pub fn can_mark(service: &Service, step: &Step, i: &Inputs) -> bool {
    !context(service, step, i).is_empty()
}

/// What the step's inputs require (legacy `g2wStepChecks` `valid`).
pub fn step_valid(step: &Step, i: &Inputs) -> bool {
    match step.needs {
        Needs::Nothing => true,
        Needs::Url => is_https(i.url),
        Needs::Crm => !i.crm.is_empty(),
        Needs::Event => !i.vk_event.is_empty(),
    }
}

/// A saved mark counts while its context is current.
pub fn step_done(service: &Service, step: &Step, saved_context: Option<&str>, i: &Inputs) -> bool {
    let current = context(service, step, i);
    !current.is_empty() && saved_context == Some(current.as_str())
}

/// Saved state of one product service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saved<'a> {
    /// The route was chosen by hand (counts as a started block).
    pub route_saved: bool,
    /// `(step_id, context)` of every saved mark.
    pub marks: &'a [(&'a str, &'a str)],
    pub outcome: Option<(Outcome, &'a str)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub status: ServiceStatus,
    /// Per step in order: counts (done and valid).
    pub ready: Vec<bool>,
    /// Every step done and valid, and the service's own fields valid: «Работает» can be chosen.
    pub complete: bool,
    /// The saved outcome is for the current context.
    pub outcome_current: bool,
}

/// Status of a product service (legacy `g2wStatus` for checklist services). `needed` — Gate 0 asks for it (the
/// lead test: the «CRM» row); `upstream_problem` — the lead test's sources show a problem (the «Приём заявок» block
/// or the Gate 0 «CRM» row «Не работает» / «Отсутствует»).
pub fn evaluate(
    service: &Service,
    i: &Inputs,
    saved: &Saved,
    needed: bool,
    upstream_problem: bool,
) -> Evaluation {
    let mark = |id: &str| saved.marks.iter().find(|(s, _)| *s == id).map(|(_, c)| *c);
    let ready: Vec<bool> = service
        .steps
        .iter()
        .map(|st| step_done(service, st, mark(st.id), i) && step_valid(st, i))
        .collect();
    let fields_valid = is_https(i.url) && (service.id != LEAD_ID || !i.crm.is_empty());
    let complete = ready.iter().all(|r| *r) && fields_valid;
    let outcome_current = saved
        .outcome
        .is_some_and(|(_, c)| c == outcome_context(service, i));
    let status = if !needed {
        ServiceStatus::NotNeeded
    } else if service.outcome
        && (upstream_problem
            || (outcome_current && saved.outcome.is_some_and(|(o, _)| o == Outcome::Failed)))
    {
        ServiceStatus::Problem
    } else if complete {
        ServiceStatus::Ready
    } else {
        let done = service
            .steps
            .iter()
            .any(|st| step_done(service, st, mark(st.id), i));
        // The lead test also counts stale marks as started (legacy `previouslyMarked`).
        let marked = service.outcome && !saved.marks.is_empty();
        if done || marked || saved.route_saved {
            ServiceStatus::InProgress
        } else {
            ServiceStatus::NotStarted
        }
    };
    Evaluation {
        status,
        ready,
        complete,
        outcome_current,
    }
}

/// What «Работает» / «Не работает» is saved for: the lead test — its first step's context; «События VK Рекламы» —
/// the event, the company pixel, the product URL and the route (legacy `g2wInputs`).
pub fn outcome_context(service: &Service, i: &Inputs) -> String {
    if service.id == VK_ID {
        json(&[i.vk_event, i.pixel_id, i.url, i.route.key()])
    } else {
        context(service, &service.steps[0], i)
    }
}

/// Status of a verified product service (legacy `g2wStatus` without a checklist; «События VK Рекламы»): ready with
/// every step done and valid, «Работает» for the current inputs and the company block ready (`upstream_ready`);
/// «Не работает» for the current inputs → «Проблема»; any mark, outcome or value → «В работе».
pub fn evaluate_verified(
    service: &Service,
    i: &Inputs,
    saved: &Saved,
    needed: bool,
    upstream_ready: bool,
) -> Evaluation {
    let mark = |id: &str| saved.marks.iter().find(|(s, _)| *s == id).map(|(_, c)| *c);
    let ready: Vec<bool> = service
        .steps
        .iter()
        .map(|st| step_done(service, st, mark(st.id), i) && step_valid(st, i))
        .collect();
    let complete = ready.iter().all(|r| *r) && upstream_ready;
    let outcome_current = saved
        .outcome
        .is_some_and(|(_, c)| c == outcome_context(service, i));
    let current = |o: Outcome| outcome_current && saved.outcome.is_some_and(|(x, _)| x == o);
    let status = if !needed {
        ServiceStatus::NotNeeded
    } else if complete && current(Outcome::Passed) {
        ServiceStatus::Ready
    } else if current(Outcome::Failed) {
        ServiceStatus::Problem
    } else if !saved.marks.is_empty() || saved.outcome.is_some() || !i.vk_event.is_empty() {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    };
    Evaluation {
        status,
        ready,
        complete,
        outcome_current,
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum OutcomeError {
    #[error("the service has no outcome")]
    NoOutcome,
    /// «Работает» before every step is done.
    #[error("the checklist is not complete")]
    Incomplete,
}

/// Whether the outcome may be saved now (legacy `g2wCanConfirm`: «Работает» needs the finished checklist).
pub fn check_outcome(
    service: &Service,
    outcome: Outcome,
    e: &Evaluation,
) -> Result<(), OutcomeError> {
    if !service.outcome {
        return Err(OutcomeError::NoOutcome);
    }
    if outcome == Outcome::Passed && !e.complete {
        return Err(OutcomeError::Incomplete);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://shop.example/pizza";

    fn inputs<'a>(url: &'a str, crm: &'a str) -> Inputs<'a> {
        Inputs {
            route: Route::Website,
            url,
            crm,
            vk_event: "",
            pixel_id: "",
        }
    }

    fn all_marks(service: &Service, i: &Inputs) -> Vec<(&'static str, String)> {
        service
            .steps
            .iter()
            .map(|s| (s.id, context(service, s, i)))
            .collect()
    }

    #[test]
    fn product_services_checklist_context() {
        let i = inputs(URL, "Tilda");
        let marks = all_marks(&LANDING, &i);
        let refs: Vec<(&str, &str)> = marks.iter().map(|(a, b)| (*a, b.as_str())).collect();
        let saved = Saved {
            route_saved: false,
            marks: &refs,
            outcome: None,
        };
        let e = evaluate(&LANDING, &i, &saved, true, false);
        assert_eq!(e.status, ServiceStatus::Ready);
        // Another URL: every mark is stale, nothing counts.
        let other = inputs("https://shop.example/other", "Tilda");
        let e = evaluate(&LANDING, &other, &saved, true, false);
        assert_eq!(e.status, ServiceStatus::NotStarted);
        assert!(e.ready.iter().all(|r| !r));
        // Another route keeps the technical checks (they depend on the URL only).
        let messenger = Inputs {
            route: Route::Messenger,
            ..i
        };
        let e = evaluate(&LANDING, &messenger, &saved, true, false);
        assert_eq!(
            e.ready,
            [false, false, false, false, false, false, true, true, true]
        );
        assert_eq!(e.status, ServiceStatus::InProgress);
    }

    #[test]
    fn product_services_need_https_url() {
        let i = inputs("", "");
        let tech = LANDING.steps.iter().find(|s| s.id == "meta").unwrap();
        assert!(!can_mark(&LANDING, tech, &i));
        assert!(can_mark(&LANDING, &LANDING.steps[0], &i));
        let http = inputs("http://shop.example/", "");
        let url = &LANDING.steps[1];
        assert!(!step_valid(url, &http));
        assert!(step_valid(url, &inputs(URL, "")));
        assert!(is_https(URL) && !is_https("shop.example") && !is_https(""));
        // A chosen route alone starts the block.
        let saved = Saved {
            route_saved: true,
            marks: &[],
            outcome: None,
        };
        assert_eq!(
            evaluate(&LANDING, &i, &saved, true, false).status,
            ServiceStatus::InProgress
        );
    }

    #[test]
    fn product_services_lead_outcome() {
        let i = inputs(URL, "amoCRM");
        let marks = all_marks(&LEAD, &i);
        let refs: Vec<(&str, &str)> = marks.iter().map(|(a, b)| (*a, b.as_str())).collect();
        let ctx = context(&LEAD, &LEAD.steps[0], &i);
        let mut saved = Saved {
            route_saved: false,
            marks: &refs[..2],
            outcome: None,
        };
        let e = evaluate(&LEAD, &i, &saved, true, false);
        assert_eq!(e.status, ServiceStatus::InProgress);
        assert_eq!(
            check_outcome(&LEAD, Outcome::Passed, &e),
            Err(OutcomeError::Incomplete)
        );
        assert_eq!(check_outcome(&LEAD, Outcome::Failed, &e), Ok(()));
        assert_eq!(
            check_outcome(&LANDING, Outcome::Failed, &e),
            Err(OutcomeError::NoOutcome)
        );
        saved.outcome = Some((Outcome::Failed, &ctx));
        assert_eq!(
            evaluate(&LEAD, &i, &saved, true, false).status,
            ServiceStatus::Problem
        );
        // A failure for another receiving system no longer counts; stale marks still show the test as started.
        let other = inputs(URL, "Bitrix24");
        assert_eq!(
            evaluate(&LEAD, &other, &saved, true, false).status,
            ServiceStatus::InProgress
        );
        saved.marks = &refs;
        saved.outcome = None;
        let e = evaluate(&LEAD, &i, &saved, true, false);
        assert_eq!(e.status, ServiceStatus::Ready);
        assert!(e.complete);
        // Without the receiving system step 1.3 does not count.
        let none = inputs(URL, "");
        assert_eq!(
            evaluate(&LEAD, &none, &saved, true, false).status,
            ServiceStatus::InProgress
        );
        // Upstream problems and Gate 0 «Не требуется».
        assert_eq!(
            evaluate(&LEAD, &i, &saved, true, true).status,
            ServiceStatus::Problem
        );
        assert_eq!(
            evaluate(&LEAD, &i, &saved, false, true).status,
            ServiceStatus::NotNeeded
        );
    }

    /// docs/domain/01-gates-0-2.md «Gate 2 · Product services» — «События VK Рекламы».
    #[test]
    fn product_services_vk_events() {
        let i = Inputs {
            vk_event: "Lead",
            pixel_id: "123",
            ..inputs(URL, "")
        };
        let marks = all_marks(&VK, &i);
        let refs: Vec<(&str, &str)> = marks.iter().map(|(a, b)| (*a, b.as_str())).collect();
        let ctx = outcome_context(&VK, &i);
        let with = |o: Option<Outcome>| Saved {
            route_saved: false,
            marks: &refs,
            outcome: o.map(|o| (o, ctx.as_str())),
        };
        // The checklist alone is not enough: «Работает» and the company block are.
        let e = evaluate_verified(&VK, &i, &with(None), true, true);
        assert_eq!((e.status, e.complete), (ServiceStatus::InProgress, true));
        let e = evaluate_verified(&VK, &i, &with(Some(Outcome::Passed)), true, true);
        assert_eq!(e.status, ServiceStatus::Ready);
        let e = evaluate_verified(&VK, &i, &with(Some(Outcome::Passed)), true, false);
        assert_eq!((e.status, e.complete), (ServiceStatus::InProgress, false));
        assert_eq!(
            check_outcome(&VK, Outcome::Passed, &e),
            Err(OutcomeError::Incomplete)
        );
        // Another event: the result belongs to the old one.
        let other = Inputs {
            vk_event: "Purchase",
            ..i
        };
        let e = evaluate_verified(&VK, &other, &with(Some(Outcome::Failed)), true, true);
        assert_eq!(
            (e.status, e.outcome_current),
            (ServiceStatus::InProgress, false)
        );
        assert_eq!(
            evaluate_verified(&VK, &i, &with(Some(Outcome::Failed)), true, true).status,
            ServiceStatus::Problem
        );
        // Without the event the event step does not count.
        let none = Inputs { vk_event: "", ..i };
        assert!(!evaluate_verified(&VK, &none, &with(None), true, true).ready[1]);
        assert_eq!(
            evaluate_verified(&VK, &i, &with(None), false, true).status,
            ServiceStatus::NotNeeded
        );
    }
}
