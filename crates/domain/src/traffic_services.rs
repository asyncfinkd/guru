//! Gate 2 «Готовность к трафику»: the step-by-step company services (docs/domain/01-gates-0-2.md «Gate 2 ·
//! Готовность к трафику»; legacy `g2ServiceBlockRegister` configs of «Telegram Ads · кабинет», «Meta Ads ·
//! кабинет и пиксель» and the «Google» group). A step is done when the user marks it «Готово»; a service is
//! «Не требуется» when Gate 0 «Текущее состояние маркетинговой системы» says so.

use serde::{Deserialize, Serialize};

use crate::marketing::{ChannelRow, InfraRow, ToolStatus};
use crate::marketing_view::{channel_visible, disabled_tools, tool_key};

/// Where a link of a guide leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// An external page.
    Href(&'static str),
    /// Another step of the same service.
    Step(&'static str),
    /// A step of another service.
    ServiceStep(&'static str, &'static str),
    /// The «Сайт» field of the project passport.
    Passport,
    /// Gate 0 «Текущее состояние маркетинговой системы» (the «CRM» row).
    Gate0Marketing,
    /// Gate 0 «Платформа» («Юридически обязательные страницы»).
    Gate0Platform,
    /// «Проверить сайт» of the «Домен и HTTPS» block.
    SiteCheck,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub label: &'static str,
    pub target: Target,
}

/// One paragraph of «Как сделать» with its links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub text: &'static str,
    pub links: &'static [Link],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    /// Empty: the step is titled by `what`.
    pub title: &'static str,
    pub what: &'static str,
    /// «Где нажать».
    pub place: &'static str,
    /// «Как проверить».
    pub check: &'static str,
    /// «Справка ↗».
    pub source_url: &'static str,
    /// «Если не получилось».
    pub troubleshooting: &'static str,
    /// «Сверка».
    pub reconciliation: &'static str,
    /// «Как сделать» in order; empty → «Где нажать» / «Как проверить».
    pub guide: &'static [Part],
    /// Shows «Адрес сайта из Gate 0».
    pub site_context: bool,
    /// A result step: the labels of its two buttons («Заявка получена» / «Не получена») instead of «Готово».
    pub result: Option<(&'static str, &'static str)>,
    /// Needs the receiving system from Gate 0 (the «CRM» infrastructure row): «Требует проверки» without it.
    pub needs_crm: bool,
    /// «Как сделать» as Markdown (headings, lists, tables, links); a line «[[project]] note» is the
    /// «Данные выбранного проекта» box. Replaces the structured guide when not empty.
    pub markdown: &'static str,
    /// The buttons of a reviewed step (legacy `g2directStepHtml`, `g2muStepHtml`).
    pub review: Review,
    /// Shown number («3.1.1»); empty → the section and position.
    pub number: &'static str,
    /// Also offers «Не требуется» (legacy `G2MU_OPTIONAL_STEPS`).
    pub optional: bool,
}

/// How a step is marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Review {
    /// A checkbox or «Готово» (or the two result buttons of `result`).
    None,
    /// «Готово» / «Требует проверки» / «Проблема».
    Three,
    /// «Подтвердить сверку» / «Проблема».
    Confirm,
}

/// When Gate 0 makes a service «Не требуется».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// The infrastructure row is «Не требуется», or every channel of the platform is (legacy `g2s3Applicability`).
    Infra {
        name: &'static str,
        platform: Option<&'static str>,
    },
    /// Every channel of the platform is «Не требуется» (legacy `g2s3AllChannelsNotNeeded`).
    Channels(&'static str),
    /// The channel row of the platform and kind is «Не требуется» (legacy `g2c2Applicability("business")`).
    Channel {
        platform: &'static str,
        kind: &'static str,
    },
    /// Always asked for (legacy mounts the block whatever Gate 0 says).
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    pub id: &'static str,
    pub title: &'static str,
    pub service_url: &'static str,
    pub notice: &'static str,
    pub rule: Rule,
    pub not_needed_reason: &'static str,
    /// Titled groups of steps; empty → one plain list.
    pub groups: &'static [(&'static str, &'static [&'static str])],
    /// Numbered sections («1. …», steps «1.1») with a «Готово» button; otherwise steps «01»… with a checkbox.
    pub sectioned: bool,
    /// The purpose line under each section title (by index; empty → none).
    pub purposes: &'static [&'static str],
    /// Titled sub-groups inside a section («3.1. Основные конверсии»), by their steps.
    pub subsections: &'static [(&'static str, &'static [&'static str])],
    /// «Требует проверки» makes a section and the service «Требует повторной проверки» (legacy `g2muAggregate`)
    /// rather than «В работе».
    pub rechecks: bool,
    /// The header counts ready sections («N из 4 разделов готово») instead of steps.
    pub count_sections: bool,
    /// The service link label; empty → «Открыть сервис ↗».
    pub open_label: &'static str,
    pub steps: &'static [Step],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ServiceStatus {
    NotStarted,
    InProgress,
    Ready,
    Problem,
    NotNeeded,
    /// «Требует повторной проверки».
    Recheck,
}

/// The saved result of a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepResult {
    /// «Готово», or the positive result («Заявка получена»).
    Done,
    /// The negative result («Не получена»), or «Проблема» of a review step.
    Failed,
    /// «Требует проверки» of a review step.
    Review,
    /// «Не требуется» of an optional step.
    NotNeeded,
}

impl StepResult {
    pub fn key(self) -> &'static str {
        match self {
            StepResult::Done => "done",
            StepResult::Failed => "failed",
            StepResult::Review => "review",
            StepResult::NotNeeded => "not_needed",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "done" => Some(StepResult::Done),
            "failed" => Some(StepResult::Failed),
            "review" => Some(StepResult::Review),
            "not_needed" => Some(StepResult::NotNeeded),
            _ => None,
        }
    }
}

/// What a step shows (legacy `g2UnifiedStepState` / `g2SectionedStepLabel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    NotStarted,
    Ready,
    /// «Требует проверки»: the Gate 0 input it relies on is missing (a saved mark is kept).
    NeedsCheck,
    Problem,
    /// «Требует проверки» chosen on a review step.
    Review,
    /// «Не требуется» chosen on an optional step: counts as done.
    NotNeeded,
    /// «Требует повторной проверки»: the result was saved for other inputs, or a value waits for its confirmation.
    Recheck,
    /// «В работе»: confirmed, but the value the step needs is missing.
    InProgress,
}

pub(crate) const fn step(id: &'static str, title: &'static str, what: &'static str) -> Step {
    Step {
        id,
        title,
        what,
        place: "",
        check: "",
        source_url: "",
        troubleshooting: "",
        reconciliation: "",
        guide: &[],
        site_context: false,
        result: None,
        needs_crm: false,
        markdown: "",
        review: Review::None,
        number: "",
        optional: false,
    }
}

const fn part(text: &'static str) -> Part {
    Part { text, links: &[] }
}

const fn href(label: &'static str, url: &'static str) -> Link {
    Link {
        label,
        target: Target::Href(url),
    }
}

const fn to_step(label: &'static str, id: &'static str) -> Link {
    Link {
        label,
        target: Target::Step(id),
    }
}

const WEBSITE: Link = Link {
    label: "Открыть поле «Сайт» в Паспорте",
    target: Target::Passport,
};
const TAG_ASSISTANT: Link = href(
    "Открыть Google Tag Assistant",
    "https://tagassistant.google.com/",
);
const GA4_CHECK: Link = Link {
    label: "Открыть проверку визита в GA4",
    target: Target::ServiceStep("company-ga4", "check"),
};

const TELEGRAM_DOC: &str = "https://ads.telegram.org/faq";
const META_DOC: &str = "https://help-ru.tilda.cc/facebook-pixel";
const GA4_DOC: &str = "https://support.google.com/analytics/answer/9304153";
const GA4_TILDA_DOC: &str = "https://help-ru.tilda.cc/statistics/google-analytics";
const GSC_DOC: &str = "https://support.google.com/webmasters/answer/9008080";
const ADS_DOC: &str = "https://support.google.com/google-ads/answer/1722022";
const CHANNELS_NOT_NEEDED: &str = "Не требуется: все каналы отмечены «Не требуется» в Gate 0";

/// «Яндекс Директ · кабинет» (legacy `gate2-direct-unified.js`): one section, two review steps whose «Как сделать»
/// is the live Markdown guide.
pub const YANDEX_DIRECT: Service = Service {
    id: "company-yandex-direct",
    title: "Яндекс Директ · кабинет",
    service_url: "https://direct.yandex.ru/",
    notice: "",
    rule: Rule::Infra {
        name: "Яндекс Директ",
        platform: Some("Яндекс Директ"),
    },
    not_needed_reason: "Не требуется",
    groups: &[("Создание и настройка кабинета", &["s11", "s12"])],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            markdown: include_str!("../content/direct-account.md"),
            review: Review::Three,
            ..step(
                "s11",
                "Основной рекламный кабинет",
                "Проверить существующий кабинет, рабочий Яндекс ID и доступ к разделам «Кампании» и «Обзор». Создать кабинет только при его отсутствии.",
            )
        },
        Step {
            markdown: include_str!("../content/direct-representatives.md"),
            review: Review::Three,
            ..step(
                "s12",
                "Доступы и представители",
                "Проверьте свой доступ к рекламному кабинету проекта в Яндекс Директе.",
            )
        },
    ],
};

pub const TELEGRAM_ADS: Service = Service {
    id: "company-telegram-ads",
    title: "Telegram Ads · кабинет",
    service_url: "https://ads.telegram.org/auth",
    notice: "",
    rule: Rule::Infra {
        name: "Telegram Ads",
        platform: Some("Telegram Ads"),
    },
    not_needed_reason: "Не требуется по Gate 0",
    groups: &[],
    sectioned: false,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "ads.telegram.org/auth",
            check: "Кабинет открывается.",
            source_url: TELEGRAM_DOC,
            ..step(
                "auth",
                "Войдите в Telegram Ads",
                "Войдите по номеру телефона в международном формате и подтвердите вход в Telegram.",
            )
        },
        Step {
            place: "Кабинет → список каналов.",
            check: "Подходящие каналы найдены.",
            source_url: TELEGRAM_DOC,
            ..step(
                "channels",
                "Найдите подходящие каналы",
                "Убедитесь, что есть подходящие тематике публичные каналы: объявления показываются в публичных каналах от 1000 подписчиков, каналы выбираются вручную.",
            )
        },
        Step {
            place: "Кабинет → создание объявления.",
            check: "Объявление сохраняется.",
            source_url: TELEGRAM_DOC,
            ..step(
                "ad",
                "Создайте тестовое объявление",
                "Создайте тестовое объявление: текст до 160 символов, ссылка на Telegram, список каналов.",
            )
        },
        Step {
            place: "Telegram Ads → кабинет → «Бюджет» / баланс.",
            check: "Доступный баланс показан в кабинете.",
            source_url: TELEGRAM_DOC,
            ..step(
                "payment",
                "Проверьте пополнение и баланс",
                "Проверьте доступный в вашем кабинете способ пополнения и баланс перед запуском.",
            )
        },
    ],
};

pub const META_ADS: Service = Service {
    id: "company-meta-ads",
    title: "Meta Ads · кабинет и пиксель",
    service_url: "https://business.facebook.com/",
    notice: "Meta Platforms признана экстремистской организацией, деятельность запрещена в РФ (решение суда от 21.03.2022, по справке Tilda).",
    rule: Rule::Channels("Meta Ads"),
    not_needed_reason: CHANNELS_NOT_NEEDED,
    groups: &[],
    sectioned: false,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "Менеджер рекламы Facebook → Events Manager → «Пиксели» → создать, задать название.",
            check: "Пиксель виден в списке.",
            source_url: META_DOC,
            ..step("pixel", "", "Создайте пиксель.")
        },
        Step {
            place: "Страница «Обзор» (Overview).",
            check: "ID скопирован.",
            source_url: META_DOC,
            ..step("id", "", "Скопируйте ID пикселя.")
        },
        Step {
            place: "Для Tilda: Настройки сайта → Аналитика → поле Facebook Pixel.",
            check: "ID сохранён, страницы опубликованы.",
            source_url: META_DOC,
            ..step(
                "install",
                "",
                "Вставьте ID, сохраните и переопубликуйте все страницы.",
            )
        },
        Step {
            place: "Events Manager → пиксель.",
            check: "События поступают.",
            source_url: META_DOC,
            ..step(
                "events",
                "",
                "Tilda сама передаёт PageView, Lead, ViewContent, AddToCart, InitiateCheckout. Последние три зависят от настроек блоков Tilda.",
            )
        },
    ],
};

pub const GA4: Service = Service {
    id: "company-ga4",
    title: "Google Analytics 4",
    service_url: "https://analytics.google.com/",
    notice: "",
    rule: Rule::Infra {
        name: "Google Analytics 4",
        platform: None,
    },
    not_needed_reason: "Gate 0: Не требуется",
    groups: &[
        ("Ресурс и веб-поток", &["account", "property", "stream"]),
        ("Установка и проверка", &["install", "check"]),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "analytics.google.com",
            check: "Аккаунт открыт.",
            source_url: GA4_DOC,
            guide: &[
                Part {
                    text: "Войдите в Google Analytics под рабочим аккаунтом Google. Если аналитика уже настроена, выберите аккаунт компании в верхнем меню.",
                    links: &[href(
                        "Открыть Google Analytics",
                        "https://analytics.google.com/",
                    )],
                },
                part(
                    "Если аккаунта компании ещё нет и у вас есть разрешение его создать, откройте «Администратор» → «Создать» → «Аккаунт». Введите понятное название компании и проверьте настройки предоставления данных.",
                ),
                part(
                    "Проверьте, что нужный аккаунт виден и открывается. Если доступа нет, попросите администратора добавить ваш рабочий адрес. Нажмите «Готово», когда можете открыть нужный аккаунт.",
                ),
            ],
            ..step(
                "account",
                "Откройте аккаунт Google Analytics",
                "Выберите аккаунт компании, в котором будут храниться данные сайта.",
            )
        },
        Step {
            place: "«Администратор» → создать ресурс.",
            check: "Ресурс виден.",
            source_url: GA4_DOC,
            guide: &[
                Part {
                    text: "Откройте «Администратор» и проверьте, что выбран аккаунт компании. Просмотрите существующие ресурсы. Если нужный ресурс уже есть, откройте его настройки.",
                    links: &[to_step("Открыть шаг выбора аккаунта", "account")],
                },
                part(
                    "Если ресурса для сайта ещё нет, выберите «Создать» → «Ресурс». Введите название, выберите часовой пояс и валюту отчётов. Укажите сведения о компании и цели, если мастер их запрашивает.",
                ),
                part(
                    "Убедитесь, что ресурс появился в нужном аккаунте и его настройки совпадают с настройками проекта. После этого нажмите «Готово».",
                ),
            ],
            ..step(
                "property",
                "Выберите или создайте ресурс GA4",
                "Сверьте ресурс сайта, его часовой пояс и валюту отчётов.",
            )
        },
        Step {
            place: "«Администратор» → «Потоки данных» → «Добавить поток» → «Веб».",
            check: "Поток создан, виден Measurement ID с префиксом G-.",
            source_url: GA4_DOC,
            site_context: true,
            guide: &[
                Part {
                    text: "Сверьте опубликованный адрес сайта с полем «Сайт» в Паспорте проекта. Заполните или исправьте адрес там, если он пуст или устарел.",
                    links: &[WEBSITE],
                },
                part(
                    "В выбранном ресурсе откройте «Администратор» → «Сбор и редактирование данных» → «Потоки данных». Откройте поток рабочего сайта. Если его нет, выберите «Добавить поток» → «Веб», введите адрес и название, затем проверьте параметры расширенного измерения.",
                ),
                part(
                    "В сведениях о потоке проверьте домен и скопируйте идентификатор G- для установки. Нажмите «Готово», когда подтвердите, что это поток нужного сайта.",
                ),
            ],
            ..step(
                "stream",
                "Настройте веб-поток для сайта",
                "Выберите поток для рабочего домена и найдите идентификатор измерения с префиксом G-.",
            )
        },
        Step {
            place: "Tilda → «Настройки сайта» → «Аналитика» → «Google Analytics» → ID G- → «Сохранить»; список страниц → «Опубликовать все страницы».",
            check: "На опубликованной странице установлен тег с этим Measurement ID.",
            source_url: GA4_TILDA_DOC,
            guide: &[
                Part {
                    text: "Возьмите идентификатор G- из веб-потока. Выясните, как на сайте установлен тег. Если GA4 уже подключён через Google Tag Manager, проверьте существующий тег и опубликованную версию контейнера.",
                    links: &[to_step("Открыть шаг настройки веб-потока", "stream")],
                },
                part(
                    "При прямом подключении в Tilda откройте «Настройки сайта» → «Аналитика» → «Google Analytics». Вставьте G-, сохраните, откройте «Настроить» и проверьте «Включить gtag.js». Сохраните изменения и опубликуйте все страницы.",
                ),
                Part {
                    text: "Откройте опубликованный сайт через Tag Assistant. Сверьте найденный идентификатор с веб-потоком. Если тег отсутствует, проверьте публикацию и выбранный способ установки. Если тег срабатывает дважды, оставьте один способ подключения. Нажмите «Готово» после сверки.",
                    links: &[TAG_ASSISTANT],
                },
            ],
            ..step(
                "install",
                "Установите тег GA4 на сайт",
                "Подключите выбранный веб-поток и проверьте, какой идентификатор загружается на опубликованной странице.",
            )
        },
        Step {
            place: "GA4 → «Реальное время».",
            check: "Визит виден. Данные могут появиться через 30 минут.",
            source_url: "https://support.google.com/analytics/answer/9271392?hl=ru",
            guide: &[
                part(
                    "Откройте нужный ресурс GA4 и перейдите в «Отчёты» → «В реальном времени». В другой вкладке откройте рабочий сайт, перейдите на узнаваемую страницу и запишите время визита.",
                ),
                part(
                    "В отчёте найдите просмотр по заголовку страницы или событие page_view, совпадающее по времени. Если на сайте уже есть трафик, используйте отдельную тестовую страницу или Tag Assistant, чтобы отличить свой визит.",
                ),
                Part {
                    text: "Если визит не появился, проверьте выбранный ресурс, тег на опубликованной странице, настройки согласия и фильтры тестового трафика. Повторите тест. Нажмите «Готово», когда найдёте данные своего визита.",
                    links: &[to_step("Открыть шаг установки тега GA4", "install")],
                },
            ],
            ..step(
                "check",
                "Проверьте контрольный визит",
                "Убедитесь, что выбранный ресурс GA4 получает события с опубликованного сайта.",
            )
        },
    ],
};

pub const SEARCH_CONSOLE: Service = Service {
    id: "company-gsc",
    title: "Google Search Console",
    service_url: "https://search.google.com/search-console/",
    notice: "",
    rule: Rule::Infra {
        name: "Google Search Console",
        platform: None,
    },
    not_needed_reason: "Gate 0: Не требуется",
    groups: &[
        ("Ресурс сайта", &["add"]),
        ("Подтверждение владения", &["verify"]),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "Search Console → добавить ресурс.",
            check: "Ресурс в списке.",
            source_url: "https://support.google.com/webmasters/answer/34592?hl=ru",
            site_context: true,
            guide: &[
                Part {
                    text: "Откройте Search Console под рабочим аккаунтом Google. Сверьте рабочий адрес с Паспортом проекта. Если ресурс уже виден в списке, откройте его и проверьте охват.",
                    links: &[WEBSITE],
                },
                part(
                    "Если нужного ресурса нет, в меню выбора ресурсов нажмите «Добавить ресурс». Для всех протоколов и поддоменов выберите доменный ресурс и введите домен без https://. Для одного префикса выберите «Ресурс с префиксом в URL» и введите полный адрес, включая https://.",
                ),
                part(
                    "Проверьте значение в окне добавления и нажмите «Продолжить». Нажмите «Готово» в GURU, когда выбран правильный ресурс и открылась его настройка или проверка прав.",
                ),
            ],
            ..step(
                "add",
                "Добавьте сайт в Search Console",
                "Выберите ресурс, который охватывает нужный адрес, протоколы и поддомены сайта.",
            )
        },
        Step {
            place: "Страница подтверждения ресурса.",
            check: "После «Verify» статус «Подтверждено».",
            source_url: GSC_DOC,
            troubleshooting: "попросите текущего владельца выдать вам доступ.",
            reconciliation: "после подтверждения не удаляйте файл, тег или DNS-запись.",
            guide: &[
                Part {
                    text: "Откройте нужный ресурс. Если он уже подтверждён, откройте «Настройки» → «Подтверждение права собственности» и сверьте статус.",
                    links: &[to_step("Открыть шаг добавления ресурса", "add")],
                },
                part(
                    "Для доменного ресурса используйте DNS. Скопируйте запись, которую показал Google, и добавьте её у провайдера DNS. Для URL-префикса можно выбрать доступный способ, например HTML-файл, HTML-тег, Google Analytics, Tag Manager или DNS.",
                ),
                part(
                    "Нажмите «Подтвердить». Если Google не нашёл запись, сравните её имя, тип и значение с выданными, затем дождитесь обновления DNS и повторите проверку. Если доступа к сайту или DNS нет, обратитесь к владельцу.",
                ),
                part(
                    "Нажмите «Готово», когда статус владения подтверждён у этого ресурса. Оставьте используемую запись, файл или тег на месте.",
                ),
            ],
            ..step(
                "verify",
                "Подтвердите владение сайтом",
                "Проверьте, что у нужного ресурса подтверждено право собственности.",
            )
        },
    ],
};

pub const GOOGLE_ADS: Service = Service {
    id: "company-google-ads",
    title: "Google Ads · конверсии",
    service_url: "https://ads.google.com/",
    notice: "",
    rule: Rule::Channels("Google Ads"),
    not_needed_reason: CHANNELS_NOT_NEEDED,
    groups: &[
        ("Источник и действия-конверсии", &["source", "action"]),
        ("Подключение и проверка", &["install", "status"]),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "Google Ads → конверсии → «Website».",
            check: "Источник выбран.",
            source_url: ADS_DOC,
            site_context: true,
            guide: &[
                Part {
                    text: "Войдите в нужный кабинет Google Ads. Откройте «Цели» → «Конверсии» → «Сводка», начните настройку конверсий на сайте и проверьте рабочий домен.",
                    links: &[WEBSITE],
                },
                Part {
                    text: "Выберите тег Google для событий, отправляемых непосредственно в Ads. Если будете импортировать событие из GA4, выберите связанный ресурс этого сайта. Включайте два источника, если можете различить их события.",
                    links: &[GA4_CHECK],
                },
                part(
                    "Если ресурс GA4 отсутствует в списке, проверьте связь аккаунтов и свои разрешения в обоих сервисах. Нажмите «Готово», когда убедитесь, что Ads использует нужный источник.",
                ),
            ],
            ..step(
                "source",
                "Выберите источник конверсий",
                "Укажите, как Ads будет получать события сайта - через тег Google, связанный ресурс GA4 или оба источника.",
            )
        },
        Step {
            place: "Google Ads → конверсии.",
            check: "Действия созданы, Primary выбран осознанно.",
            source_url: "https://support.google.com/google-ads/answer/16560108?hl=ru",
            guide: &[
                part(
                    "Составьте список нужных действий, например отправка рабочей формы или подтверждённая покупка. В сводке конверсий найдите существующие действия, чтобы повторно их не создавать.",
                ),
                Part {
                    text: "Добавьте отсутствующие действия. Для импорта выберите ключевое событие из связанного ресурса GA4. Для тега Google настройте событие сайта для этого действия.",
                    links: &[to_step("Открыть шаг выбора источника", "source")],
                },
                part(
                    "Проверьте свойства каждого действия. Основное (Primary) используется для оптимизации ставок в применимых целях, дополнительное (Secondary) - для наблюдения. Если одно действие передаётся двумя способами, проверьте, какое из них должно участвовать в оптимизации. После сверки нажмите «Готово».",
                ),
            ],
            ..step(
                "action",
                "Настройте действия-конверсии",
                "Проверьте, какие действия используются для ставок, а какие записываются для наблюдения.",
            )
        },
        Step {
            place: "Сайт.",
            check: "Тег на странице.",
            source_url: ADS_DOC,
            guide: &[
                Part {
                    text: "Сверьте способ передачи, который выбрали для действия-конверсии. Для тега Ads откройте инструкцию установки в настройках действия и сравните указанные идентификатор и ярлык с настройкой сайта.",
                    links: &[to_step("Открыть шаг выбора источника", "source")],
                },
                part(
                    "Если используете Google Tag Manager, проверьте тег Google, триггер нужного действия и Conversion Linker (связывание конверсий), если он нужен в вашей схеме. Опубликуйте проверенную версию контейнера или изменения сайта.",
                ),
                Part {
                    text: "Если используете только импорт, проверьте, что GA4 получает событие, оно отмечено как ключевое и указано в правильном действии Ads. Для прямого тега сверяйте запуск на опубликованной странице через Tag Assistant. После сверки нажмите «Готово».",
                    links: &[GA4_CHECK, TAG_ASSISTANT],
                },
            ],
            ..step(
                "install",
                "Подключите передачу конверсий с сайта",
                "Проверьте установку тега или передачу события из связанного ресурса GA4 для выбранного маршрута.",
            )
        },
        Step {
            place: "Google Tag Assistant и Google Ads → действие-конверсия.",
            check: "Статус «Активно».",
            source_url: "https://support.google.com/google-ads/answer/10029865?hl=ru",
            troubleshooting: "Для нового тега статус может обновиться после первой зарегистрированной конверсии или успешного теста.",
            guide: &[
                Part {
                    text: "Откройте опубликованный сайт и выполните одно тестовое целевое действие. Для прямого тега запустите сеанс Tag Assistant и сравните идентификатор события с действием в Ads. Для импорта найдите то же событие в связанном ресурсе GA4.",
                    links: &[TAG_ASSISTANT, GA4_CHECK],
                },
                part(
                    "В Ads откройте «Цели» → «Конверсии» → «Сводка». Найдите именно проверяемое действие и проверьте статус. Если сводка ещё обновляется, ориентируйтесь на результат теста в Tag Assistant или событие GA4 и настройку импорта.",
                ),
                Part {
                    text: "Если ожидаемое событие отсутствует, проверьте публикацию, правильность триггера и выбранный источник. Повторите тест после исправления. Нажмите «Готово», когда подтверждена передача нужного события.",
                    links: &[to_step("Открыть шаг подключения конверсий", "install")],
                },
            ],
            ..step(
                "status",
                "Проверьте тестовую конверсию",
                "Выполните целевое действие на рабочем сайте и проверьте, что нужное событие передано по выбранному маршруту.",
            )
        },
    ],
};

const BUSINESS_HELP: &str = "https://yandex.ru/support/business-priority/ru/";

pub const YANDEX_BUSINESS: Service = Service {
    id: "company-yandex-business",
    title: "Яндекс Бизнес",
    service_url: "https://business.yandex.ru/",
    notice: "",
    rule: Rule::Channel {
        platform: "Яндекс Карты",
        kind: "Карточка организации",
    },
    not_needed_reason: "Не требуется по Gate 0",
    groups: &[
        ("Карточка организации", &["add", "rights", "info"]),
        ("Сайт и отзывы", &["site", "reviews"]),
    ],
    sectioned: false,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "Справка Яндекс Бизнеса → «Добавить компанию в Яндекс».",
            check: "Организация находится поиском по названию и городу.",
            source_url: BUSINESS_HELP,
            ..step(
                "add",
                "Найдите или добавьте организацию",
                "Найдите свою организацию в Яндекс Картах. Если нет, добавьте (бесплатно).",
            )
        },
        Step {
            place: "Яндекс Бизнес → «Организации» → найти компанию → «Получить доступ» → выбрать телефон → получить и ввести код.",
            check: "Компания доступна для редактирования с ролью «Владелец» или «Представитель».",
            source_url: "https://www.yandex.ru/support/business-priority/ru/manage/verify",
            ..step(
                "rights",
                "Подтвердите права на карточку",
                "Подтвердите права на карточку кодом из звонка или СМС.",
            )
        },
        Step {
            place: "Справка → «Заполнить информацию о компании».",
            check: "Данные в карточке соответствуют Gate 0.",
            source_url: BUSINESS_HELP,
            ..step(
                "info",
                "Заполните карточку организации",
                "Заполните сферу деятельности, услуги и товары, фотографии.",
            )
        },
        Step {
            place: "Яндекс Бизнес → «Организации» → выбрать компанию → «О компании» → «Данные» → «Сайт и социальные сети».",
            check: "Опубликованная ссылка ведёт на основной адрес сайта из Gate 0.",
            source_url: "https://www.yandex.ru/support/business-priority/ru/manage/contacts",
            site_context: true,
            ..step(
                "site",
                "Сверьте адрес сайта",
                "Проверьте, что в карточке указан адрес сайта из «Платформы».",
            )
        },
        Step {
            place: "Справка → «Отзывы и рейтинг» → «Ответить на отзыв».",
            check: "Нет неотвеченных отзывов.",
            source_url: BUSINESS_HELP,
            ..step(
                "reviews",
                "Ответьте на отзывы",
                "Откройте отзывы и ответьте на них.",
            )
        },
    ],
};

const FORMS_DOC: &str = "https://help-ru.tilda.cc/forms";
const FORM_SETTINGS_DOC: &str = "https://help-ru.tilda.cc/forms/settings";
const LEADS_DOC: &str = "https://help-ru.tilda.cc/leads";
const CRM_FIELD: Link = Link {
    label: "Открыть поле CRM в Gate 0",
    target: Target::Gate0Marketing,
};
const TILDA_PROJECTS: Link = href("Открыть список сайтов Tilda", "https://tilda.cc/projects/");
const TO_SEND: Link = to_step("Открыть шаг «Отправьте тестовую заявку»", "send");

/// The hint of «Приём заявок» while Gate 0 names no receiving system (legacy `verificationInput.hint`).
pub const CRM_HINT: &str = "Укажите систему приёма заявок в Gate 0 → «Маркетинг» → «Инфраструктура» → строка «CRM», поле «Платформа».";

pub const LEADS: Service = Service {
    id: "company-leads",
    title: "Приём заявок",
    service_url: "https://tilda.cc/",
    notice: "",
    rule: Rule::Infra {
        name: "CRM",
        platform: None,
    },
    not_needed_reason: "Не требуется по Gate 0",
    groups: &[
        ("Система заявок", &["system", "connect"]),
        ("Передача данных", &["fields", "utm"]),
        ("Проверка заявки", &["send", "receive", "storage"]),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        Step {
            place: "Tilda: Настройки сайта → нужный сервис.",
            check: "Способ выбран.",
            source_url: FORMS_DOC,
            needs_crm: true,
            guide: &[
                part(
                    "Решите, где вы будете открывать новые обращения. Если проверяете их в панели сайта, выберите «Заявки» Tilda. Если команда уже обрабатывает обращения в почте, Telegram или CRM, укажите сервис, который она использует.",
                ),
                part(
                    "Убедитесь, что у ответственного сотрудника есть доступ к выбранному месту. Для почты проверьте нужный ящик, для Telegram - нужный чат, для CRM - нужный аккаунт.",
                ),
                Part {
                    text: "Откройте поле CRM. В строке «CRM» введите в поле «Платформа» фактическое название получателя, например «Заявки Tilda» или «Битрикс24». Нажмите Tab или щёлкните за пределами поля, чтобы GURU сохранил ввод.",
                    links: &[CRM_FIELD],
                },
                part(
                    "В той же строке CRM нажмите «Gate 2 ↗» в колонке «Источник». Откройте «Система заявок» и проверьте, что в шаге 1.1 показано введённое название. Если ещё не поставили ручную отметку, нажмите «Готово».",
                ),
            ],
            ..step(
                "system",
                "Определите систему приёма заявок",
                "Выберите получателя для форм сайта: «Заявки» Tilda, Email, Telegram, amoCRM или Битрикс24. Сервисы работают при активной подписке.",
            )
        },
        Step {
            place: "Настройки сайта → сервис → заполнить поля → активировать. Затем на странице: настройки блока формы → отметить сервис → сохранить.",
            check: "Сервис отмечен в блоке формы.",
            source_url: FORMS_DOC,
            guide: &[
                Part {
                    text: "Уточните, какой приёмщик указан в GURU. В списке сайтов Tilda откройте проект с тем же доменом, что и рабочая форма.",
                    links: &[
                        to_step("Открыть шаг «Определите систему приёма заявок»", "system"),
                        TILDA_PROJECTS,
                    ],
                },
                part(
                    "Для отдельного приёмщика откройте «Настройки сайта» → «Формы». Если приёмщик уже подключён, проверьте его аккаунт или адрес. Если его нет, выберите нужный сервис и завершите настройку. Для встроенных «Заявок» Tilda проверьте в «Общих настройках форм», что сохранение заявок включено.",
                ),
                part(
                    "Если используете отдельный приёмщик, откройте редактор страницы с нужной формой. Нажмите «Контент» у блока формы, отметьте нужный приёмщик, сохраните изменения и опубликуйте страницу. Повторите для каждой рабочей формы, которая должна отправлять заявки туда же.",
                ),
                Part {
                    text: "Убедитесь, что форма сохранила нужный приёмщик или что для встроенных «Заявок» включено хранение. Отметьте шаг «Готово». Фактическую доставку проверьте тестовой отправкой.",
                    links: &[TO_SEND],
                },
            ],
            ..step(
                "connect",
                "Подключите получателя к форме",
                "Привяжите выбранный сервис к нужной форме, чтобы отправки попадали к получателю.",
            )
        },
        Step {
            place: "Tilda → ваш сайт → «Заявки» → открыть тестовую заявку; затем открыть её в подключённом сервисе.",
            check: "Контактные поля и страница отправки совпадают в заявке и сервисе.",
            source_url: FORM_SETTINGS_DOC,
            guide: &[
                Part {
                    text: "Если ещё не отправляли тестовую заявку, сделайте это и запишите имя, контакт, адрес страницы и время отправки.",
                    links: &[TO_SEND],
                },
                part(
                    "В панели нужного сайта Tilda нажмите «Заявки» в верхнем меню. Найдите строку по тестовой пометке и времени, затем откройте её. Адрес страницы можно посмотреть в «Системных данных».",
                ),
                part(
                    "Если настроен внешний приёмщик, откройте тот же тест в указанном ящике, чате или CRM. Сравните имя и контакт с тем, что ввели в форму. Проверьте страницу и источник в тех местах, куда они должны передаваться.",
                ),
                part(
                    "Если обязательное поле потерялось, проверьте настройки поля в «Контенте» формы и его соответствие полю у приёмщика. После изменения опубликуйте страницу и отправьте новый тест. Нажмите «Готово», когда нужные поля совпадают.",
                ),
            ],
            ..step(
                "fields",
                "Сверьте поля тестовой заявки",
                "Сопоставьте имя, контакт, источник и страницу обращения в форме и у получателя.",
            )
        },
        Step {
            place: "Tilda → ваш сайт → «Заявки» → открыть тестовую заявку с UTM-ссылки; затем открыть её в подключённом сервисе.",
            check: "В заявке есть ожидаемые UTM и идентификатор продукта, если они передаются формой.",
            source_url: FORM_SETTINGS_DOC,
            guide: &[
                part(
                    "UTM-метки - параметры ссылки, по которым видно, откуда пришёл посетитель. Если форма должна передавать эти метки, откройте её страницу в новой приватной вкладке по тестовой ссылке. К адресу без параметров добавьте ?utm_source=check&utm_medium=test&utm_campaign=guru, а если параметры уже есть - добавьте метки через &.",
                ),
                Part {
                    text: "Отправьте форму с отличимой пометкой, например «Тест UTM». Если форма должна передавать товар или услугу, отправьте заявку с нужной страницы или выберите нужный товар в форме.",
                    links: &[to_step("Открыть инструкцию по тестовой отправке", "send")],
                },
                part(
                    "Найдите запись по пометке и времени. В данных заявки или у настроенного приёмщика найдите значения UTM. Сравните их с тестовой ссылкой. Для привязки к продукту сравните полученный ID с ожидаемым значением.",
                ),
                Part {
                    text: "Если обязательные данные отсутствуют, проверьте параметры ссылки и настройки передачи у приёмщика. Для ID проверьте соответствующее поле формы. Повторите тест. Если маршрутом предусмотрена только передача контактов, проверьте именно её. Отметьте «Готово» после проверки ожидаемых данных.",
                    links: &[href(
                        "Справка Tilda о метках",
                        "https://help-ru.tilda.cc/statistics",
                    )],
                },
            ],
            ..step(
                "utm",
                "Проверьте UTM и привязку к продукту",
                "Убедитесь, что заявка содержит ожидаемые метки и идентификатор продукта, если форма передаёт эти данные.",
            )
        },
        Step {
            place: "Опубликуйте страницу в Tilda. На опубликованном адресе откройте форму, укажите тестовую пометку и отправьте её.",
            check: "Форма показала сообщение об успешной отправке. Запишите адрес страницы и время теста.",
            source_url: FORMS_DOC,
            site_context: true,
            guide: &[
                Part {
                    text: "В редакторе Tilda откройте страницу с рабочей формой. Если вы меняли форму, нажмите «Опубликовать». Для теста откройте именно опубликованную страницу с формой.",
                    links: &[TILDA_PROJECTS],
                },
                Part {
                    text: "Сверьте домен с адресом сайта в GURU. Если адрес отсутствует или устарел, откройте поле «Сайт» в Паспорте проекта и укажите опубликованный адрес. Если форма расположена на отдельной странице, используйте её полный адрес.",
                    links: &[WEBSITE],
                },
                part(
                    "Заполните обязательные поля формы тестовыми данными. В качестве имени или сообщения укажите заметную пометку, например «Тест GURU 14:35». Используйте контакт, доступный вам для теста. Нажмите кнопку отправки один раз.",
                ),
                Part {
                    text: "Проверьте сообщение об успешной отправке. Если форма выделила незаполненное поле, заполните его и повторите отправку. Запишите пометку, адрес страницы и точное время, отметьте шаг «Готово» и проверьте доставку.",
                    links: &[to_step(
                        "Открыть шаг «Подтвердите получение заявки»",
                        "receive",
                    )],
                },
            ],
            ..step(
                "send",
                "Отправьте тестовую заявку",
                "Опубликуйте страницу и заполните рабочую форму. Запишите пометку и время отправки для поиска заявки.",
            )
        },
        Step {
            place: "Откройте «Заявки» в проекте Tilda и подключённый сервис. Найдите отправку по тестовой пометке и времени.",
            check: "Сверьте запись в Tilda с обращением у получателя и укажите результат проверки.",
            source_url: LEADS_DOC,
            result: Some(("Заявка получена", "Не получена")),
            guide: &[
                Part {
                    text: "Отправьте тестовую заявку, если ещё этого не сделали. Возьмите пометку и время отправки.",
                    links: &[TO_SEND],
                },
                part(
                    "Откройте выбранного получателя. В панели Tilda нажмите «Заявки», в почте или Telegram найдите сообщение, в CRM - новую запись. Сверьте пометку, время и контакт.",
                ),
                Part {
                    text: "Если записи нет, проверьте «Журнал ошибок» в заявках Tilda. Для почты проверьте также «Спам».",
                    links: &[href(
                        "Справка Tilda по ошибкам отправки",
                        "https://help-ru.tilda.cc/forms/errors",
                    )],
                },
                part(
                    "Отметьте выполненную проверку круглым маркером и нажмите «Заявка получена» или «Не получена» по фактическому результату.",
                ),
            ],
            ..step(
                "receive",
                "Подтвердите получение заявки",
                "Убедитесь, что тестовая заявка дошла до выбранного получателя.",
            )
        },
        Step {
            place: "Настройки сайта → Формы → Общие настройки форм (1, 7, 60, 90 дней или не хранить).",
            check: "Срок выбран осознанно.",
            source_url: LEADS_DOC,
            guide: &[
                Part {
                    text: "В списке сайтов Tilda откройте проект, к которому относится рабочая форма.",
                    links: &[TILDA_PROJECTS],
                },
                part(
                    "Откройте «Настройки сайта» → «Формы» → «Общие настройки форм». Найдите настройку срока хранения заявок и посмотрите текущее значение.",
                ),
                part(
                    "Сверьте срок с тем, сколько времени команде нужно для обработки обращений. Если обращения нужно хранить дольше, убедитесь, что они поступают в выбранный внешний сервис. Если приёмщик - «Заявки» Tilda, убедитесь, что хранение включено.",
                ),
                part(
                    "Если изменили срок, сохраните настройки и откройте их повторно, чтобы проверить значение. Когда срок сверён, вернитесь в GURU и отметьте «Готово».",
                ),
            ],
            ..step(
                "storage",
                "Проверьте срок хранения заявок",
                "Сверьте выбранный срок хранения. По умолчанию заявки хранятся один месяц.",
            )
        },
    ],
};

const fn confirm(
    id: &'static str,
    title: &'static str,
    what: &'static str,
    markdown: &'static str,
) -> Step {
    Step {
        markdown,
        review: Review::Confirm,
        ..step(id, title, what)
    }
}

/// A step reviewed «Готово» / «Требует проверки» / «Проблема» with its Markdown guide.
const fn three(
    id: &'static str,
    title: &'static str,
    what: &'static str,
    markdown: &'static str,
) -> Step {
    Step {
        markdown,
        review: Review::Three,
        ..step(id, title, what)
    }
}

const fn goal(
    id: &'static str,
    number: &'static str,
    title: &'static str,
    what: &'static str,
    markdown: &'static str,
) -> Step {
    Step {
        markdown,
        review: Review::Three,
        number,
        optional: true,
        ..step(id, title, what)
    }
}

/// «Яндекс Метрика · Компания» (legacy `gate2-metrika-unified.js` `G2MU_SECTIONS`): four sections counted as a whole,
/// sections 1–2 confirmed against the live guides, sections 3–4 with the verbatim Markdown guides. Legacy mounts it
/// whatever Gate 0 says.
pub const YANDEX_METRIKA: Service = Service {
    id: "company-yandex-metrika",
    title: "Яндекс Метрика",
    service_url: "https://metrika.yandex.ru/",
    notice: "",
    rule: Rule::Always,
    not_needed_reason: "",
    groups: &[
        ("Подключение счётчика", &["s11", "s12", "s13", "s14"]),
        (
            "Базовые настройки",
            &["s21", "s22", "s23", "s24", "s25", "s26"],
        ),
        (
            "Конверсионные цели",
            &[
                "s311", "s312", "s313", "s314", "s315", "s316", "s317", "s321", "s322", "s331",
                "s332", "s333", "s334", "s335",
            ],
        ),
        ("Дополнительные инструменты", &["s4content", "s4tags"]),
    ],
    sectioned: true,
    purposes: &[
        "Найти счётчик, установить его и подтвердить передачу визитов.",
        "Параметры счётчика, автоцели, Вебвизор, фильтры и доступ.",
        "",
        "Контентная аналитика и Яндекс Тег Менеджер при необходимости.",
    ],
    subsections: &[
        (
            "3.1. Основные конверсии",
            &["s311", "s312", "s313", "s314", "s315", "s316", "s317"],
        ),
        ("3.2. Промежуточные конверсии", &["s321", "s322"]),
        (
            "3.3. Поведенческие цели",
            &["s331", "s332", "s333", "s334", "s335"],
        ),
    ],
    rechecks: true,
    count_sections: true,
    open_label: "Открыть Метрику ↗",
    steps: &[
        Step {
            site_context: true,
            ..confirm(
                "s11",
                "Найти или создать счётчик",
                "Найдите один счётчик для домена компании или создайте его, если счётчика ещё нет.",
                include_str!("../content/metrika/s11.md"),
            )
        },
        confirm(
            "s12",
            "Сохранить ID счётчика",
            "Скопируйте числовой ID действующего счётчика в GURU.",
            include_str!("../content/metrika/s12.md"),
        ),
        Step {
            site_context: true,
            ..confirm(
                "s13",
                "Подключить счётчик к сайту",
                "Добавьте этот же ID на рабочий сайт и опубликуйте изменения.",
                include_str!("../content/metrika/s13.md"),
            )
        },
        confirm(
            "s14",
            "Проверить установку и передачу данных",
            "Подтвердите наличие счётчика, отправку PageView и просмотры проверенной страницы в Метрике.",
            include_str!("../content/metrika/s14.md"),
        ),
        Step {
            site_context: true,
            ..confirm(
                "s21",
                "Проверить параметры счётчика",
                "Проверьте адрес сайта, часовой пояс, валюту и дополнительные адреса в Метрике.",
                include_str!("../content/metrika/s21.md"),
            )
        },
        confirm(
            "s22",
            "Проверить автоматические цели",
            "Зафиксируйте реальный режим автоматических целей.",
            include_str!("../content/metrika/s22.md"),
        ),
        confirm(
            "s23",
            "Настроить Вебвизор",
            "Зафиксируйте состояние записи визитов и проверьте защиту полей форм.",
            include_str!("../content/metrika/s23.md"),
        ),
        confirm(
            "s24",
            "Настроить внутренние визиты",
            "Включите «Не учитывать мои визиты» и проверьте, что собственный тест исключён, а визит из приватного окна учтён.",
            include_str!("../content/metrika/s24.md"),
        ),
        confirm(
            "s25",
            "Проверить учёт роботов",
            "Проверьте фильтрацию роботов и их влияние на отчёты Метрики для сайта проекта.",
            include_str!("../content/metrika/s25.md"),
        ),
        confirm(
            "s26",
            "Проверить права доступа",
            "Проверьте владельца счётчика проекта, права сотрудников и подрядчиков, представительский и публичный доступ.",
            include_str!("../content/metrika/s26.md"),
        ),
        Step {
            optional: false,
            ..goal(
                "s311",
                "3.1.1",
                "Оформленный заказ",
                "Настроить передачу сведений об оформленных заказах с сайта в Яндекс Метрику и подтвердить корректную работу конверсионной цели «Ecommerce: покупка».",
                include_str!("../content/metrika/order.md"),
            )
        },
        goal(
            "s312",
            "3.1.2",
            "Полученная заявка",
            "Настроить Яндекс Метрику для регистрации успешно отправленных заявок с сайта и подтвердить, что каждое зарегистрированное целевое действие соответствует фактическому обращению.",
            include_str!("../content/metrika/lead.md"),
        ),
        goal(
            "s313",
            "3.1.3",
            "Подтверждённая оплата",
            "Настроить в Яндекс Метрике отдельную конверсию, которая фиксирует фактически оплаченную покупку и может использоваться для оптимизации Яндекс Директа по оплаченным заказам.",
            include_str!("../content/metrika/payment.md"),
        ),
        goal(
            "s314",
            "3.1.4",
            "Состоявшийся целевой звонок",
            "Настроить Яндекс Метрику для регистрации реальных телефонных обращений клиентов и подтвердить, что целевые звонки корректно учитываются как конверсии.",
            include_str!("../content/metrika/call.md"),
        ),
        goal(
            "s315",
            "3.1.5",
            "Подтверждённая запись",
            "Настроить Яндекс Метрику для регистрации успешно созданных записей на услуги и проверить, что каждая конверсия соответствует реальной записи клиента.",
            include_str!("../content/metrika/booking.md"),
        ),
        goal(
            "s316",
            "3.1.6",
            "Успешная регистрация",
            "Настроить Яндекс Метрику для учёта новых пользователей, которые успешно создали учётную запись на сайте.",
            include_str!("../content/metrika/registration.md"),
        ),
        goal(
            "s317",
            "3.1.7",
            "Полученная заявка из окна (Pop-up)",
            "Настроить Яндекс Метрику для регистрации успешно отправленных заявок из всплывающих окон (Pop-up) сайта и убедиться, что каждое достижение цели соответствует фактически полученному обращению.",
            include_str!("../content/metrika/popup-lead.md"),
        ),
        goal(
            "s321",
            "3.2.1",
            "Добавление товара в корзину",
            "Настроить регистрацию добавлений товаров в корзину средствами Яндекс Метрики и подтвердить корректную передачу сведений о выбранном товаре.",
            include_str!("../content/metrika/add-to-cart.md"),
        ),
        goal(
            "s322",
            "3.2.2",
            "Клик по номеру телефона",
            "Настроить Яндекс Метрику для регистрации нажатий на телефонные номера сайта и подтвердить, что цель фиксирует именно клики, а не простое наведение курсора.",
            include_str!("../content/metrika/phone-click.md"),
        ),
        goal(
            "s331",
            "3.3.1",
            "Поиск по сайту",
            "Настроить и проверить внутренний поиск сайта, чтобы посетители могли находить товары, услуги или информацию по поисковому запросу.",
            include_str!("../content/metrika/site-search.md"),
        ),
        goal(
            "s332",
            "3.3.2",
            "Посещение ключевого раздела",
            "Настроить Яндекс Метрику для регистрации посещений коммерчески значимого раздела сайта и проверить, что соответствующая конверсия корректно передаётся и отображается в отчётах.",
            include_str!("../content/metrika/key-section-visit.md"),
        ),
        goal(
            "s333",
            "3.3.3",
            "Просмотр нескольких товаров",
            "Проверить, передаёт ли интернет-магазин в Яндекс Метрику данные о просмотре товаров, и определить возможность анализа нескольких просмотров в рамках одного визита.",
            include_str!("../content/metrika/multiple-product-views.md"),
        ),
        goal(
            "s334",
            "3.3.4",
            "Количество просмотров страниц",
            "Настроить Яндекс Метрику для регистрации визитов, в которых посетитель просмотрел определённое количество страниц сайта, и проверить корректность достижения цели.",
            include_str!("../content/metrika/pageview-count.md"),
        ),
        goal(
            "s335",
            "3.3.5",
            "Продолжительность визита",
            "Настроить Яндекс Метрику для регистрации визитов, продолжительность которых превышает установленное время, и проверить, что соответствующая конверсия корректно отображается в отчётах.",
            include_str!("../content/metrika/visit-duration.md"),
        ),
        goal(
            "s4content",
            "4.1",
            "Контентная аналитика",
            "Настроить контентную аналитику Яндекс Метрики для сбора статистики о просмотрах, доскроллах и дочитываниях текстовых материалов сайта, затем проверить правильность передачи данных и их отображение в отчётах.",
            include_str!("../content/metrika/content-analytics.md"),
        ),
        goal(
            "s4tags",
            "4.2",
            "Яндекс Тег Менеджер",
            "Проверить подключение Яндекс Тег Менеджера к действующему счётчику Яндекс Метрики, убедиться в доступности контейнера и сохранении работоспособности существующих аналитических интеграций.",
            include_str!("../content/metrika/tag-manager.md"),
        ),
    ],
};

/// «Сообщество VK · Компания» of the «VK» group (legacy `gate2-vk-company.js`, community and catalog sections): every
/// step reviewed «Готово» / «Требует проверки» / «Проблема» against the verbatim live guides; 4.1 may be «Не требуется».
pub const VK_COMMUNITY: Service = Service {
    id: "company-vk",
    title: "Сообщество VK",
    service_url: "https://vk.ru/",
    notice: "",
    rule: Rule::Infra {
        name: "vk_content",
        platform: None,
    },
    not_needed_reason: "Не требуется по Gate 0",
    groups: &[
        ("Подключение сообщества", &["s11", "s12"]),
        ("Базовые настройки", &["s21"]),
        ("Оформление и навигация", &["s22", "s31"]),
        ("Связь с клиентами", &["s32"]),
        (
            "Синхронизация товаров",
            &["sync_admin", "sync_goods", "sync_source", "sync_ready"],
        ),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        three(
            "s11",
            "Официальное сообщество",
            "Найти одно действующее официальное сообщество компании ВКонтакте. Если оно уже существует, использовать его без создания нового.",
            include_str!("../content/vk/s11.md"),
        ),
        three(
            "s12",
            "Права управления",
            "Проверить владельца официального сообщества и действующие права администратора или владельца у уполномоченного представителя компании.",
            include_str!("../content/vk/s12.md"),
        ),
        three(
            "s21",
            "Информация о компании",
            "Сверить название, описание деятельности, тематику, сайт, телефон и время связи сообщества с опубликованными данными компании.",
            include_str!("../content/vk/s21.md"),
        ),
        three(
            "s22",
            "Оформление сообщества",
            "Проверить и при необходимости установить фирменный аватар и главную обложку сообщества, затем сверить их отображение на компьютере и телефоне.",
            include_str!("../content/vk/s22.md"),
        ),
        three(
            "s31",
            "Основной маршрут клиента",
            "Проверить кнопку действия сообщества и настроить переход на опубликованный сайт компании, если он ещё не работает.",
            include_str!("../content/vk/s31.md"),
        ),
        Step {
            optional: true,
            ..three(
                "s32",
                "Сообщения сообщества",
                "Проверить, что посетитель может написать сообществу, а уполномоченный сотрудник получает обращение и отвечает от имени компании.",
                include_str!("../content/vk/s32.md"),
            )
        },
        three(
            "sync_admin",
            "Подтвердите сообщество для каталога",
            "Выберите уже существующее сообщество компании и аккаунт администратора. Результат — выгрузка будет направлена владельцу каталога.",
            include_str!("../content/vk/sync_admin.md"),
        ),
        three(
            "sync_goods",
            "Проверьте включение товаров VK",
            "Убедитесь, что в выбранном сообществе доступен магазин товаров. Уже включённый раздел оставьте без изменений.",
            include_str!("../content/vk/sync_goods.md"),
        ),
        three(
            "sync_source",
            "Определите источник товаров Tilda",
            "Установите, находятся ли позиции в модуле каталога Tilda. Товары, введённые только в контент блоков страницы, штатная связь каталога не выгружает.",
            include_str!("../content/vk/sync_source.md"),
        ),
        three(
            "sync_ready",
            "Синхронизация каталога Tilda с сообществом VK",
            "Проверьте подключение, сохранённые категории, выгрузку и автоматическое обновление товаров.",
            include_str!("../content/vk/sync_ready.md"),
        ),
    ],
};

/// «VK Реклама и пиксель · Компания» of the «VK» group (legacy `gate2-vk-company.js`, the `ads` sections).
pub const VK_ADS: Service = Service {
    id: "company-vk-ads",
    title: "VK Реклама и пиксель",
    service_url: "",
    notice: "",
    rule: Rule::Infra {
        name: "VK Ads",
        platform: Some("VK Ads"),
    },
    not_needed_reason: "Не требуется по Gate 0",
    groups: &[
        (
            "Подключение рекламного кабинета",
            &["ads_cabinet_id_v2", "ads_rights_v2", "ads_route_v3"],
        ),
        (
            "Базовые настройки",
            &["ads_requisites_v2", "ads_payment_v2"],
        ),
        (
            "Пиксель сайта",
            &[
                "ads_pixel_v2",
                "ads_pixel_reuse_v3",
                "ads_pixel_id_v3",
                "ads_pixel_install_v3",
                "ads_pixel_publish_v3",
                "ads_pixel_visit_v3",
                "ads_pixel_install_v2",
            ],
        ),
        (
            "Проверка установки",
            &["ads_cookie_v3", "ads_duplicate_v3", "ads_second_page_v3"],
        ),
        ("Итоговая сверка", &["ads_result_v3"]),
    ],
    sectioned: true,
    purposes: &[],
    subsections: &[],
    rechecks: false,
    count_sections: false,
    open_label: "",
    steps: &[
        three(
            "ads_cabinet_id_v2",
            "Рекламный кабинет и ID",
            "Найти существующий рекламный кабинет VK Рекламы, проверить его доступность и сверить числовой ID с сохранённым значением проекта.",
            include_str!("../content/vk/ads_cabinet_id_v2.md"),
        ),
        three(
            "ads_rights_v2",
            "Владелец и права доступа",
            "Установить владельца рекламного кабинета, проверить подключённые аккаунты и подтвердить необходимые права ответственных сотрудников.",
            include_str!("../content/vk/ads_rights_v2.md"),
        ),
        three(
            "ads_route_v3",
            "Подтвердите маршрут рекламы",
            "Установите, ведёт ли реклама на сайт или только в сообщения/лид-форму.",
            include_str!("../content/vk/ads_route_v3.md"),
        ),
        three(
            "ads_requisites_v2",
            "Реквизиты рекламодателя",
            "Сверить реквизиты рекламодателя в VK Рекламе с подтверждёнными данными владельца и проверить отсутствие ошибок платформы.",
            include_str!("../content/vk/ads_requisites_v2.md"),
        ),
        three(
            "ads_payment_v2",
            "Готовность к оплате",
            "Проверить доступность финансового раздела, способа оплаты и отсутствие ограничений перед запуском рекламы без обязательного пополнения баланса.",
            include_str!("../content/vk/ads_payment_v2.md"),
        ),
        three(
            "ads_pixel_v2",
            "Пиксель сайта",
            "Проверить наличие пикселя опубликованного домена в существующем кабинете.",
            include_str!("../content/vk/ads_pixel_v2.md"),
        ),
        three(
            "ads_pixel_reuse_v3",
            "Используйте найденный пиксель",
            "Выберите один пиксель; новый создаётся только при отсутствии подходящего.",
            include_str!("../content/vk/ads_pixel_reuse_v3.md"),
        ),
        three(
            "ads_pixel_id_v3",
            "Сверьте ID пикселя",
            "Сопоставьте числовой ID выбранного пикселя с существующим полем GURU.",
            include_str!("../content/vk/ads_pixel_id_v3.md"),
        ),
        three(
            "ads_pixel_install_v3",
            "Сохраните ID в Tilda",
            "Используйте штатную установку общего пикселя сайта.",
            include_str!("../content/vk/ads_pixel_install_v3.md"),
        ),
        three(
            "ads_pixel_publish_v3",
            "Опубликуйте страницы после изменения",
            "Передайте сохранённую настройку на рабочий сайт.",
            include_str!("../content/vk/ads_pixel_publish_v3.md"),
        ),
        three(
            "ads_pixel_visit_v3",
            "Выполните контрольный визит",
            "Создайте один проверяемый визит для общего пикселя.",
            include_str!("../content/vk/ads_pixel_visit_v3.md"),
        ),
        three(
            "ads_pixel_install_v2",
            "Подтверждение данных пикселя",
            "Подтвердить поступление контрольного визита у выбранного пикселя VK Рекламы.",
            include_str!("../content/vk/ads_pixel_install_v2.md"),
        ),
        three(
            "ads_cookie_v3",
            "Проверьте согласие на cookie",
            "Убедитесь, что выбранный режим согласия позволяет проверить рекламный счётчик.",
            include_str!("../content/vk/ads_cookie_v3.md"),
        ),
        three(
            "ads_duplicate_v3",
            "Исключите двойную установку",
            "Подтвердите один способ подключения выбранного счётчика.",
            include_str!("../content/vk/ads_duplicate_v3.md"),
        ),
        three(
            "ads_second_page_v3",
            "Проверьте другую страницу сайта",
            "Убедитесь, что общий пиксель доступен на другой посадочной странице.",
            include_str!("../content/vk/ads_second_page_v3.md"),
        ),
        three(
            "ads_result_v3",
            "Сведите доказательства рекламной настройки",
            "Подготовьте итоговую ручную проверку кабинета и общего пикселя.",
            include_str!("../content/vk/ads_result_v3.md"),
        ),
    ],
};

/// The ported company services (in port order; the page places each one where live shows it).
pub const COMPANY: [&Service; 11] = [
    &YANDEX_BUSINESS,
    &TELEGRAM_ADS,
    &META_ADS,
    &GA4,
    &SEARCH_CONSOLE,
    &GOOGLE_ADS,
    &LEADS,
    &YANDEX_DIRECT,
    &YANDEX_METRIKA,
    &VK_COMMUNITY,
    &VK_ADS,
];
/// The ported services of the «Яндекс» group in live order (Вебмастер is not ported yet).
pub const YANDEX_GROUP: [&str; 3] = [
    "company-yandex-metrika",
    "company-yandex-business",
    "company-yandex-direct",
];
/// The services of the «VK» group in live order («Сообщество», «Реклама»).
pub const VK_GROUP: [&str; 2] = ["company-vk", "company-vk-ads"];
/// The services of the «Google» group.
pub const GOOGLE_GROUP: [&str; 3] = ["company-ga4", "company-gsc", "company-google-ads"];

pub fn service(id: &str) -> Option<&'static Service> {
    COMPANY.iter().copied().find(|s| s.id == id)
}

impl Service {
    pub fn has_step(&self, id: &str) -> bool {
        self.steps.iter().any(|s| s.id == id)
    }
}

pub fn platform_not_needed(channels: &[ChannelRow], platform: &str) -> bool {
    let mut rows = channels
        .iter()
        .filter(|c| c.platform == platform)
        .peekable();
    rows.peek().is_some() && rows.all(|c| c.status == Some(ToolStatus::NotNeeded))
}

/// Whether Gate 0 asks for the service (legacy `g2ServiceBlockApplicability`).
pub fn needed(service: &Service, infra: &[InfraRow], channels: &[ChannelRow]) -> bool {
    let disabled = disabled_tools(infra, channels);
    match service.rule {
        Rule::Infra { name, platform } => {
            !disabled.contains(&tool_key(name))
                && !platform.is_some_and(|p| platform_not_needed(channels, p))
        }
        Rule::Channels(platform) => {
            !disabled.contains(&tool_key(platform)) && !platform_not_needed(channels, platform)
        }
        Rule::Channel { platform, kind } => {
            !disabled.contains(&tool_key(platform))
                && channels
                    .iter()
                    .find(|c| c.platform == platform && c.kind == kind)
                    .is_none_or(|row| channel_visible(row, &disabled))
        }
        Rule::Always => true,
    }
}

/// The receiving system named in Gate 0: the comment of the «CRM» infrastructure row (legacy `g2s3CrmName`).
pub fn crm_name(infra: &[InfraRow]) -> String {
    infra
        .iter()
        .find(|r| r.name == "CRM")
        .and_then(|r| r.comment.as_deref())
        .map(str::trim)
        .unwrap_or_default()
        .to_owned()
}

/// The state of a step from its saved result. A failed result wins; a step that needs the CRM is
/// «Требует проверки» until Gate 0 names it.
pub fn step_state(step: &Step, result: Option<StepResult>, crm: &str) -> StepState {
    match result {
        Some(StepResult::Failed) => StepState::Problem,
        _ if step.needs_crm && crm.is_empty() => StepState::NeedsCheck,
        Some(StepResult::Done) => StepState::Ready,
        Some(StepResult::Review) => StepState::Review,
        Some(StepResult::NotNeeded) => StepState::NotNeeded,
        None => StepState::NotStarted,
    }
}

/// Ongoing review replies are visible and editable but do not determine initial readiness.
pub fn readiness_step(service_id: &str, step_id: &str) -> bool {
    !(service_id == YANDEX_BUSINESS.id && step_id == "reviews")
}

/// Status of a service from its steps (legacy `g2ServiceBlockStatus`): a problem wins, then all ready.
pub fn status(needed: bool, states: &[StepState]) -> ServiceStatus {
    if needed {
        aggregate(false, states)
    } else {
        ServiceStatus::NotNeeded
    }
}

/// Status of a numbered section (legacy `g2SectionedGroupProgress`): as [`aggregate`], but a step that waits for
/// Gate 0 («Требует проверки» without the CRM) already makes it «В работе».
pub fn section_status(rechecks: bool, states: &[StepState]) -> ServiceStatus {
    match aggregate(rechecks, states) {
        ServiceStatus::NotStarted if states.contains(&StepState::NeedsCheck) => {
            ServiceStatus::InProgress
        }
        s => s,
    }
}

/// Status of steps (a section or a whole service; legacy `g2ServiceBlockStatus`, `g2directStatus`, `g2muAggregate`):
/// all «Не требуется» → «Не требуется»; a problem wins; with `rechecks` a «Требует проверки» makes it
/// «Требует повторной проверки»; all ready or not needed → «Готово»; any ready or «Требует проверки» → «В работе».
pub fn aggregate(rechecks: bool, states: &[StepState]) -> ServiceStatus {
    let done = |s: &StepState| matches!(s, StepState::Ready | StepState::NotNeeded);
    if !states.is_empty() && states.iter().all(|s| *s == StepState::NotNeeded) {
        ServiceStatus::NotNeeded
    } else if states.contains(&StepState::Problem) {
        ServiceStatus::Problem
    } else if rechecks
        && states
            .iter()
            .any(|s| matches!(s, StepState::Review | StepState::Recheck))
    {
        ServiceStatus::Recheck
    } else if states.iter().all(done) {
        ServiceStatus::Ready
    } else if states.iter().any(|s| {
        matches!(
            s,
            StepState::Ready | StepState::Review | StepState::Recheck | StepState::InProgress
        )
    }) {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    }
}

/// A group of services («Google»): ready over the applicable ones (legacy `g2gCompanySync`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupSummary {
    pub status: ServiceStatus,
    pub ready: usize,
    /// Services not marked «Не требуется».
    pub applicable: usize,
    pub total: usize,
}

pub fn group(statuses: &[ServiceStatus]) -> GroupSummary {
    let total = statuses.len();
    let not_needed = statuses
        .iter()
        .filter(|s| **s == ServiceStatus::NotNeeded)
        .count();
    let ready = statuses
        .iter()
        .filter(|s| **s == ServiceStatus::Ready)
        .count();
    let started = statuses.contains(&ServiceStatus::InProgress);
    let problem = statuses.contains(&ServiceStatus::Problem);
    let applicable = total - not_needed;
    let status = if applicable == 0 {
        ServiceStatus::NotNeeded
    } else if problem {
        ServiceStatus::Problem
    } else if ready == applicable {
        ServiceStatus::Ready
    } else if ready > 0 || started {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    };
    GroupSummary {
        status,
        ready,
        applicable,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketing::{ChannelEntry, InfraEntry, channel_rows, infra_rows};

    fn infra(key: &str, status: ToolStatus) -> InfraEntry {
        InfraEntry {
            key: Some(key.into()),
            status: Some(status),
            ..Default::default()
        }
    }

    fn channel(key: &str, status: ToolStatus) -> ChannelEntry {
        ChannelEntry {
            key: Some(key.into()),
            status: Some(status),
            ..Default::default()
        }
    }

    #[test]
    fn services_are_well_formed() {
        for s in COMPANY {
            // «VK Реклама и пиксель» has no service link on live.
            assert!(
                s.service_url.is_empty() || s.service_url.starts_with("https://"),
                "{}",
                s.id
            );
            for st in s.steps {
                assert!(
                    st.markdown.is_empty() || st.markdown.len() > 200,
                    "{}.{}",
                    s.id,
                    st.id
                );
            }
            let mut ids = std::collections::HashSet::new();
            for st in s.steps {
                assert!(ids.insert(st.id), "{}.{}", s.id, st.id);
                assert!(st.source_url.is_empty() || st.source_url.starts_with("https://"));
                for p in st.guide {
                    for l in p.links {
                        if let Target::Step(id) = l.target {
                            assert!(s.has_step(id), "{}.{} → {id}", s.id, st.id);
                        }
                        if let Target::ServiceStep(sid, id) = l.target {
                            assert!(service(sid).is_some_and(|x| x.has_step(id)));
                        }
                    }
                }
            }
            let grouped: Vec<&str> = s.groups.iter().flat_map(|g| g.1.iter().copied()).collect();
            if !s.groups.is_empty() {
                assert_eq!(grouped.len(), s.steps.len(), "{}", s.id);
                assert!(grouped.iter().all(|id| s.has_step(id)));
            }
        }
    }

    /// «Gate 2 · Готовность к трафику» — Gate 0 «Не требуется» applicability.
    #[test]
    fn gate0_makes_services_not_needed() {
        let none = (infra_rows(&[]), channel_rows(&[]));
        assert!(COMPANY.iter().all(|s| needed(s, &none.0, &none.1)));

        let off = infra_rows(&[infra("telegram-ads", ToolStatus::NotNeeded)]);
        assert!(!needed(&TELEGRAM_ADS, &off, &none.1));

        let tg_channels = channel_rows(&[channel("telegram-ads", ToolStatus::NotNeeded)]);
        assert!(!needed(&TELEGRAM_ADS, &none.0, &tg_channels));

        let meta = channel_rows(&[channel("meta-feed", ToolStatus::NotNeeded)]);
        assert!(!needed(&META_ADS, &none.0, &meta));
        let meta_used = channel_rows(&[channel("meta-feed", ToolStatus::Works)]);
        assert!(needed(&META_ADS, &none.0, &meta_used));

        // Google Ads: every Google Ads channel must be «Не требуется».
        let one = channel_rows(&[channel("google-search", ToolStatus::NotNeeded)]);
        assert!(needed(&GOOGLE_ADS, &none.0, &one));
        let both = channel_rows(&[
            channel("google-search", ToolStatus::NotNeeded),
            channel("google-display", ToolStatus::NotNeeded),
        ]);
        assert!(!needed(&GOOGLE_ADS, &none.0, &both));

        let ga = infra_rows(&[infra("ga4", ToolStatus::NotNeeded)]);
        assert!(!needed(&GA4, &ga, &none.1));
        assert!(needed(&SEARCH_CONSOLE, &ga, &none.1));

        // Яндекс Бизнес: the «Яндекс Карты · Карточка организации» channel.
        let maps = channel_rows(&[channel("yandex-maps", ToolStatus::NotNeeded)]);
        assert!(!needed(&YANDEX_BUSINESS, &none.0, &maps));
        assert!(needed(&YANDEX_BUSINESS, &none.0, &meta));
    }

    #[test]
    fn yandex_business_reviews_do_not_block_initial_readiness() {
        use StepState::{NotStarted, Problem, Ready};
        let readiness = |site, reviews| {
            let states = [
                ("add", Ready),
                ("rights", Ready),
                ("info", Ready),
                ("site", site),
                ("reviews", reviews),
            ]
            .into_iter()
            .filter(|(id, _)| readiness_step(YANDEX_BUSINESS.id, id))
            .map(|(_, state)| state)
            .collect::<Vec<_>>();
            status(true, &states)
        };
        assert_eq!(readiness(Ready, NotStarted), ServiceStatus::Ready);
        assert_eq!(readiness(Ready, Problem), ServiceStatus::Ready);
        assert_eq!(readiness(Problem, Ready), ServiceStatus::Problem);
        assert!(!readiness_step(YANDEX_BUSINESS.id, "reviews"));
        assert!(readiness_step(YANDEX_DIRECT.id, "reviews"));
    }

    #[test]
    fn service_status_from_steps() {
        use StepState::*;
        assert_eq!(status(false, &[Ready; 4]), ServiceStatus::NotNeeded);
        assert_eq!(status(true, &[NotStarted; 4]), ServiceStatus::NotStarted);
        assert_eq!(
            status(true, &[Ready, NotStarted]),
            ServiceStatus::InProgress
        );
        assert_eq!(
            status(true, &[NeedsCheck, NotStarted]),
            ServiceStatus::NotStarted
        );
        assert_eq!(status(true, &[Ready, Ready]), ServiceStatus::Ready);
        assert_eq!(status(true, &[Ready, Problem]), ServiceStatus::Problem);
    }

    /// «Яндекс Директ · кабинет»: «Требует проверки» keeps the service in progress; «Проблема» wins.
    #[test]
    fn direct_review_steps() {
        let s11 = &YANDEX_DIRECT.steps[0];
        assert!(s11.review == Review::Three && s11.markdown.contains("[[project]]"));
        assert!(!s11.markdown.contains("Коричн"));
        let review = step_state(s11, Some(StepResult::Review), "");
        assert_eq!(review, StepState::Review);
        assert_eq!(
            status(true, &[review, StepState::NotStarted]),
            ServiceStatus::InProgress
        );
        let failed = step_state(s11, Some(StepResult::Failed), "");
        assert_eq!(
            status(true, &[failed, StepState::Ready]),
            ServiceStatus::Problem
        );
        assert_eq!(
            status(true, &[StepState::Ready, StepState::Ready]),
            ServiceStatus::Ready
        );
        let rows = channel_rows(&[]);
        let infra = infra_rows(&[]);
        assert!(needed(&YANDEX_DIRECT, &infra, &rows));
    }

    /// «Яндекс Метрика · Компания»: «Требует проверки» → «Требует повторной проверки»; «Не требуется» counts as done
    /// and a section of only those is «Не требуется» (legacy `g2muAggregate`).
    #[test]
    fn metrika_sections_aggregate() {
        use StepState::*;
        let goals = &YANDEX_METRIKA.groups[2].1;
        assert_eq!(goals.len(), 14);
        assert!(YANDEX_METRIKA.steps.iter().all(|s| {
            YANDEX_METRIKA
                .groups
                .iter()
                .any(|(_, ids)| ids.contains(&s.id))
        }));
        let optional: Vec<&str> = YANDEX_METRIKA
            .steps
            .iter()
            .filter(|s| s.optional)
            .map(|s| s.id)
            .collect();
        assert_eq!(optional.len(), 15);
        assert!(!optional.contains(&"s311"));
        assert!(needed(&YANDEX_METRIKA, &[], &[]));
        assert_eq!(aggregate(true, &[Review, Ready]), ServiceStatus::Recheck);
        assert_eq!(
            aggregate(false, &[Review, Ready]),
            ServiceStatus::InProgress
        );
        assert_eq!(
            aggregate(true, &[NotNeeded, NotNeeded]),
            ServiceStatus::NotNeeded
        );
        assert_eq!(aggregate(true, &[NotNeeded, Ready]), ServiceStatus::Ready);
        assert_eq!(
            aggregate(true, &[NotNeeded, NotStarted]),
            ServiceStatus::NotStarted
        );
        assert_eq!(aggregate(true, &[Problem, Review]), ServiceStatus::Problem);
    }

    /// «Приём заявок»: «Требует проверки» without the CRM; «Не получена» is a problem.
    #[test]
    fn lead_steps_follow_crm_and_result() {
        let system = &LEADS.steps[0];
        let receive = LEADS.steps.iter().find(|s| s.id == "receive").unwrap();
        assert_eq!(step_state(system, None, ""), StepState::NeedsCheck);
        assert_eq!(
            step_state(system, Some(StepResult::Done), ""),
            StepState::NeedsCheck
        );
        assert_eq!(
            step_state(system, Some(StepResult::Done), "Битрикс24"),
            StepState::Ready
        );
        assert_eq!(step_state(system, None, "Битрикс24"), StepState::NotStarted);
        assert_eq!(
            step_state(receive, Some(StepResult::Failed), "x"),
            StepState::Problem
        );
        assert!(receive.result.is_some());
        let rows = infra_rows(&[InfraEntry {
            key: Some("crm".into()),
            comment: Some(" amoCRM ".into()),
            ..Default::default()
        }]);
        assert_eq!(crm_name(&rows), "amoCRM");
    }

    /// «Google» group: «Готово N из M сервисов» over the applicable ones.
    #[test]
    fn google_group_summary() {
        use ServiceStatus::*;
        let g = group(&[Ready, NotNeeded, NotStarted]);
        assert_eq!(
            (g.status, g.ready, g.applicable, g.total),
            (InProgress, 1, 2, 3)
        );
        assert_eq!(group(&[Ready, NotNeeded, Ready]).status, Ready);
        assert_eq!(group(&[NotNeeded; 3]).status, NotNeeded);
        assert_eq!(group(&[NotStarted; 3]).status, NotStarted);
        assert_eq!(
            group(&[InProgress, NotStarted, NotStarted]).status,
            InProgress
        );
        assert_eq!(group(&[Ready, Problem, Ready]).status, Problem);
    }
}
