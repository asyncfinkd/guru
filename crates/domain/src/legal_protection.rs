//! Gate 2 «Юридическая защита · Компания» (docs/domain/01-gates-0-2.md «Юридическая защита»; legacy
//! `gate2-company-services-step3.js` `G2L_*`): a checklist of the site's legal duties built from the chosen
//! jurisdictions and the Gate 0 «Платформа» answers. Documents are not written here: the Gate 0 URLs, the domain
//! check and manual confirmations decide each item.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::platform::{
    self, Decision, LegalAnswers, LegalPage, LegalRow, Question, SaleType, SiteFunctions,
};
use crate::traffic_services::{Link, Part, Step, Target, step};

/// «Применимое законодательство».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Jurisdiction {
    Ru,
    Eu,
    Ge,
    Other,
}

impl Jurisdiction {
    pub const ALL: [Jurisdiction; 4] = [
        Jurisdiction::Ru,
        Jurisdiction::Eu,
        Jurisdiction::Ge,
        Jurisdiction::Other,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Jurisdiction::Ru => "ru",
            Jurisdiction::Eu => "eu",
            Jurisdiction::Ge => "ge",
            Jurisdiction::Other => "other",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|j| j.key() == key)
    }
}

/// The saved choice («ru,eu»): unknown keys are dropped, duplicates removed, the order of [`Jurisdiction::ALL`] kept.
pub fn parse_selection(value: &str) -> Vec<Jurisdiction> {
    let keys: Vec<&str> = value.split(',').map(str::trim).collect();
    Jurisdiction::ALL
        .into_iter()
        .filter(|j| keys.contains(&j.key()))
        .collect()
}

pub fn selection_value(selected: &[Jurisdiction]) -> String {
    Jurisdiction::ALL
        .into_iter()
        .filter(|j| selected.contains(j))
        .map(Jurisdiction::key)
        .collect::<Vec<_>>()
        .join(",")
}

/// Until the user confirms a choice, Russia applies (legacy `G2L_DEFAULT`).
pub fn effective(explicit: Option<&[Jurisdiction]>) -> Vec<Jurisdiction> {
    match explicit {
        Some(s) if !s.is_empty() => s.to_vec(),
        _ => vec![Jurisdiction::Ru],
    }
}

/// What the page check looks for in a document (legacy `G2L_MARKERS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Marker {
    Pd,
    Operator,
    Company,
    Inn,
    Ogrn,
    Regno,
    Email,
    Phone,
    Address,
    Purposes,
    Rights,
    Retention,
    Cookies,
    Law152,
    Consent,
    Withdraw,
    LegalBasis,
    Recipients,
    Complaint,
    Offer,
    Price,
    Payment,
    Delivery,
    Returns,
    Period,
    SiteRules,
    UserDuties,
    ModerationRules,
    UserAppeals,
    Days14,
    WithdrawalRight,
    Refund,
}

const PD152: &str = "https://mintrud.gov.ru/docs/laws/130";
const CONSUMER_RU: &str = "https://pravo.gov.ru/proxy/ips/?docbody=&nd=102014512";
const RETAIL_RU: &str = "https://publication.pravo.gov.ru/document/0001202606010077";
const ADS38: &str = "https://www.consultant.ru/document/cons_doc_LAW_58968/";
const RKN: &str = "https://pd.rkn.gov.ru/";
const GDPR: &str = "https://eur-lex.europa.eu/eli/reg/2016/679/oj";
const EPRIVACY: &str = "https://eur-lex.europa.eu/eli/dir/2002/58/oj";
const CONSUMER_EU: &str = "https://eur-lex.europa.eu/eli/dir/2011/83/oj";
const ECOMMERCE_EU: &str = "https://eur-lex.europa.eu/eli/dir/2000/31/oj";
const GEORGIA: &str = "https://matsne.gov.ge/";
const SITE_RULES_PLATFORM: &str = "https://publication.pravo.gov.ru/document/0001202507310020";
const SITE_RULES_SOCIAL: &str = "https://www.398-fz.rkn.gov.ru/docs/149-FZ.pdf";

/// One jurisdiction's requirement of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub law: &'static str,
    pub source: &'static str,
    pub markers: &'static [Marker],
}

const fn entry(law: &'static str, source: &'static str, markers: &'static [Marker]) -> Entry {
    Entry {
        law,
        source,
        markers,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// A document whose URL is set in Gate 0 «Платформа».
    Page(LegalPage),
    /// The cookie banner agreed in Gate 1.
    Cookie,
    /// Checked outside the site and marked «Готово».
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: &'static str,
    pub kind: ItemKind,
    /// The document's name («Политика обработки персональных данных»); empty for manual items.
    pub name: &'static str,
    pub title: &'static str,
    /// «Что проверить» of a manual item.
    pub check: &'static str,
    /// The action of a manual item.
    pub action: Option<Link>,
    pub jur: &'static [(Jurisdiction, Entry)],
}

use Jurisdiction::{Eu, Ge, Other, Ru};
use Marker::*;

/// The items in live order (legacy `G2L_ITEMS`).
pub const ITEMS: [Item; 13] = [
    Item {
        id: "legal_privacy",
        kind: ItemKind::Page(LegalPage::Privacy),
        name: "Политика обработки персональных данных",
        title: "Проверьте полноту политики обработки данных",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "152-ФЗ, ч. 2 ст. 18.1: публичный доступ к политике, в том числе со страниц, на которых собираются данные",
                    PD152,
                    &[Operator, Pd, Purposes, Rights, Retention, Law152],
                ),
            ),
            (
                Eu,
                entry(
                    "GDPR, ст. 13: сведения для субъекта данных при сборе",
                    GDPR,
                    &[
                        Operator, Email, Purposes, LegalBasis, Recipients, Retention, Rights,
                        Complaint,
                    ],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите персональных данных»: информирование субъекта данных",
                    GEORGIA,
                    &[Operator, Email, Purposes, LegalBasis, Rights, Retention],
                ),
            ),
            (
                Other,
                entry(
                    "Базовые сведения политики конфиденциальности",
                    "",
                    &[Operator, Email, Purposes, Rights],
                ),
            ),
        ],
    },
    Item {
        id: "legal_consent_doc",
        kind: ItemKind::Page(LegalPage::DataConsent),
        name: "Согласие на обработку персональных данных",
        title: "Проверьте согласие на обработку персональных данных",
        check: "",
        action: None,
        jur: &[(
            Ru,
            entry(
                "152-ФЗ, ст. 9: согласие конкретное, информированное и сознательное; с 1 сентября 2025 года — отдельный документ",
                PD152,
                &[Consent, Operator, Pd, Purposes, Retention, Withdraw],
            ),
        )],
    },
    Item {
        id: "legal_details",
        kind: ItemKind::Page(LegalPage::CompanyDetails),
        name: "Реквизиты компании",
        title: "Проверьте реквизиты продавца или исполнителя",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "Закон «О защите прав потребителей», ст. 9 и 26.1: наименование, адрес, регистрационные данные продавца",
                    CONSUMER_RU,
                    &[Company, Inn, Ogrn, Address, Email, Phone],
                ),
            ),
            (
                Eu,
                entry(
                    "Директива 2000/31/EC, ст. 5: наименование, адрес, email, регистрационный и налоговый номер",
                    ECOMMERCE_EU,
                    &[Company, Address, Email, Regno],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите прав потребителей»: сведения о продавце до заключения договора",
                    GEORGIA,
                    &[Company, Regno, Address, Email, Phone],
                ),
            ),
            (
                Other,
                entry(
                    "Базовые сведения о продавце",
                    "",
                    &[Company, Address, Email],
                ),
            ),
        ],
    },
    Item {
        id: "legal_offer",
        kind: ItemKind::Page(LegalPage::Offer),
        name: "Публичная оферта",
        title: "Проверьте оферту или условия договора",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "ГК РФ, ст. 437 и Правила № 657: доступ к условиям оферты до заключения дистанционного розничного договора",
                    RETAIL_RU,
                    &[Offer],
                ),
            ),
            (
                Eu,
                entry(
                    "Директива 2011/83/EU, ст. 6: информация до заключения дистанционного договора",
                    CONSUMER_EU,
                    &[Offer, Price, Payment, Delivery, WithdrawalRight],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите прав потребителей»: информация до заключения дистанционного договора",
                    GEORGIA,
                    &[Offer, Price, Payment, Delivery],
                ),
            ),
            (
                Other,
                entry("Базовые условия продажи", "", &[Offer, Price, Payment]),
            ),
        ],
    },
    Item {
        id: "legal_user_agreement",
        kind: ItemKind::Page(LegalPage::UserAgreement),
        name: "Пользовательское соглашение",
        title: "Проверьте опубликованные правила использования",
        check: "",
        action: None,
        jur: &[],
    },
    Item {
        id: "legal_returns",
        kind: ItemKind::Page(LegalPage::Returns),
        name: "Условия возврата",
        title: "Проверьте условия возврата",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "Закон «О защите прав потребителей», ст. 26.1: отказ от товара до передачи и в течение 7 дней после неё",
                    CONSUMER_RU,
                    &[Returns, Period, Refund],
                ),
            ),
            (
                Eu,
                entry(
                    "Директива 2011/83/EU, ст. 9–11: право отказа 14 дней и порядок отказа",
                    CONSUMER_EU,
                    &[WithdrawalRight, Days14, Refund],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите прав потребителей»: отказ от дистанционного договора",
                    GEORGIA,
                    &[Returns, Period, Refund],
                ),
            ),
            (
                Other,
                entry("Базовые условия возврата", "", &[Returns, Period]),
            ),
        ],
    },
    Item {
        id: "legal_payment",
        kind: ItemKind::Page(LegalPage::Payment),
        name: "Оплата",
        title: "Проверьте цену и способы оплаты",
        check: "",
        action: None,
        jur: &[(
            Ru,
            entry(
                "Закон «О защите прав потребителей», ст. 10 и 16.1: сведения о цене и оплате до заключения договора",
                CONSUMER_RU,
                &[Price, Payment],
            ),
        )],
    },
    Item {
        id: "legal_delivery",
        kind: ItemKind::Page(LegalPage::Delivery),
        name: "Доставка и гарантии",
        title: "Проверьте условия доставки",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "Закон «О защите прав потребителей», ст. 26.1 и Правила № 657: условия доставки дистанционно проданного товара",
                    RETAIL_RU,
                    &[Delivery],
                ),
            ),
            (
                Eu,
                entry(
                    "Директива 2011/83/EU, ст. 6: способ оплаты, доставки и срок исполнения",
                    CONSUMER_EU,
                    &[Delivery, Payment],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите прав потребителей»: условия оплаты и исполнения",
                    GEORGIA,
                    &[Delivery, Payment],
                ),
            ),
            (
                Other,
                entry(
                    "Базовые условия доставки и оплаты",
                    "",
                    &[Delivery, Payment],
                ),
            ),
        ],
    },
    Item {
        id: "legal_cookie",
        kind: ItemKind::Cookie,
        name: "Cookie-баннер с согласием",
        title: "Проверьте согласие на обработку данных через cookie",
        check: "",
        action: None,
        jur: &[
            (
                Ru,
                entry(
                    "152-ФЗ, ст. 6 и 9: когда для инструментов выбрано основание «согласие», проверьте его получение до начала такой обработки",
                    PD152,
                    &[],
                ),
            ),
            (
                Eu,
                entry(
                    "Директива ePrivacy, ст. 5(3): согласие до установки необязательных cookie, отказ так же доступен, как согласие",
                    EPRIVACY,
                    &[],
                ),
            ),
            (
                Ge,
                entry(
                    "Закон Грузии «О защите персональных данных»: прозрачное основание обработки данных посетителей",
                    GEORGIA,
                    &[],
                ),
            ),
            (
                Other,
                entry("Уведомление о cookie по местным требованиям", "", &[]),
            ),
        ],
    },
    Item {
        id: "legal_rkn",
        kind: ItemKind::Manual,
        name: "",
        title: "Проверьте уведомление Роскомнадзора об обработке данных",
        check: "Компания есть в реестре операторов персональных данных, сведения в уведомлении совпадают с сайтом и формами.",
        action: Some(Link {
            label: "Открыть реестр операторов",
            target: Target::Href(RKN),
        }),
        jur: &[(
            Ru,
            entry(
                "152-ФЗ, ст. 22: уведомление уполномоченного органа до начала обработки",
                RKN,
                &[],
            ),
        )],
    },
    Item {
        id: "legal_localization",
        kind: ItemKind::Manual,
        name: "",
        title: "Проверьте, где хранятся заявки с персональными данными",
        check: "Первичная запись и хранение данных граждан РФ из форм выполняются в базах на территории РФ: CRM, почта, хранилище заявок.",
        action: Some(LEADS_SYSTEM),
        jur: &[(
            Ru,
            entry(
                "152-ФЗ, ч. 5 ст. 18: базы данных граждан РФ находятся на территории РФ",
                PD152,
                &[],
            ),
        )],
    },
    Item {
        id: "legal_ads",
        kind: ItemKind::Manual,
        name: "",
        title: "Проверьте маркировку интернет-рекламы",
        check: "Каждое объявление помечено «Реклама», содержит сведения о рекламодателе и токен erid. Данные переданы через оператора рекламных данных.",
        action: Some(Link {
            label: "Открыть блок «Яндекс Директ»",
            target: Target::ServiceStep("company-yandex-direct", ""),
        }),
        jur: &[(
            Ru,
            entry(
                "38-ФЗ «О рекламе», ст. 18.1: маркировка интернет-рекламы и учёт в ЕРИР",
                ADS38,
                &[],
            ),
        )],
    },
    Item {
        id: "legal_eu_processors",
        kind: ItemKind::Manual,
        name: "",
        title: "Проверьте договоры с обработчиками данных",
        check: "С сервисами форм, CRM, почты и аналитики заключены договоры обработки данных. Для передачи за пределы ЕЭЗ есть основание.",
        action: Some(LEADS_SYSTEM),
        jur: &[(
            Eu,
            entry(
                "GDPR, ст. 28 и 44–49: договор с обработчиком, передача за пределы ЕЭЗ",
                GDPR,
                &[],
            ),
        )],
    },
];

/// «Сверьте документы с местным законодательством» comes last among the duties.
pub const OTHER_REVIEW: Item = Item {
    id: "legal_other_review",
    kind: ItemKind::Manual,
    name: "",
    title: "Сверьте документы с местным законодательством",
    check: "Юрист или ответственный сверил документы сайта с требованиями страны: персональные данные, права потребителей, реклама.",
    action: Some(POLICY_FIELD),
    jur: &[(
        Other,
        entry(
            "Требования выбранной страны к сайту, документам и рекламе",
            "",
            &[],
        ),
    )],
};

const LEADS_SYSTEM: Link = Link {
    label: "Открыть систему заявок в «Приёме заявок»",
    target: Target::ServiceStep("company-leads", "system"),
};
const POLICY_FIELD: Link = Link {
    label: "Открыть поле URL политики в Gate 0",
    target: Target::Gate0Platform,
};
const SITE_CHECK: Link = Link {
    label: "Открыть «Проверить сайт» в блоке «Домен и HTTPS»",
    target: Target::SiteCheck,
};
const WEBSITE: Link = Link {
    label: "Открыть поле «Сайт» в Паспорте",
    target: Target::Passport,
};

/// Every item of the checklist in order.
pub fn items() -> impl Iterator<Item = &'static Item> {
    ITEMS.iter().chain(std::iter::once(&OTHER_REVIEW))
}

pub fn item(id: &str) -> Option<&'static Item> {
    items().find(|i| i.id == id)
}

/// A requirement shown under «Требования».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requirement {
    pub jurisdiction: Jurisdiction,
    pub law: String,
    pub source: &'static str,
    pub markers: Vec<Marker>,
}

/// How a Gate 0 row applies (legacy `deriveLegalPages` `mode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Standard,
    DistanceRetail,
    Services,
    GoodsServices,
    Pending,
}

pub fn mode(page: LegalPage, a: &LegalAnswers) -> Mode {
    let distance = platform::distance_retail(a);
    let services = a.sale_type.is_some_and(SaleType::services);
    let goods = a.sale_type.is_some_and(SaleType::goods);
    match page {
        LegalPage::Returns if services => {
            if distance {
                Mode::GoodsServices
            } else if goods && a.distance_goods.is_none() {
                Mode::Pending
            } else {
                Mode::Services
            }
        }
        LegalPage::Delivery | LegalPage::Offer if distance => Mode::DistanceRetail,
        _ => Mode::Standard,
    }
}

fn row(rows: &[LegalRow], page: LegalPage) -> Option<&LegalRow> {
    rows.iter().find(|r| r.page == page)
}

/// What an item requires under the chosen jurisdictions (legacy `g2LegalRequirements`); empty → the item is hidden.
pub fn requirements(
    item: &Item,
    selected: &[Jurisdiction],
    a: &LegalAnswers,
    rows: &[LegalRow],
) -> Vec<Requirement> {
    let page = match item.kind {
        ItemKind::Page(p) => Some(p),
        ItemKind::Cookie => Some(LegalPage::CookieBanner),
        ItemKind::Manual => None,
    };
    if page == Some(LegalPage::UserAgreement) {
        let required =
            row(rows, LegalPage::UserAgreement).is_some_and(|r| r.decision == Decision::Required);
        if !required || !selected.contains(&Ru) {
            return vec![];
        }
        let f = a.site_functions;
        let mut out = vec![];
        if matches!(
            f,
            Some(SiteFunctions::DigitalPlatform | SiteFunctions::Both)
        ) {
            out.push(Requirement {
                jurisdiction: Ru,
                law: "289-ФЗ, п. 1 ч. 1 ст. 4: обеспечьте свободный и открытый доступ к правилам пользования цифровой платформой".into(),
                source: SITE_RULES_PLATFORM,
                markers: vec![SiteRules],
            });
        }
        if matches!(f, Some(SiteFunctions::SocialNetwork | SiteFunctions::Both)) {
            out.push(Requirement {
                jurisdiction: Ru,
                law: "149-ФЗ, ч. 1–3 ст. 10.6: опубликуйте правила на русском языке в открытом доступе. Сверьте права и обязанности сторон, требования к публикациям, порядок мониторинга и рассмотрения обращений в срок до 30 календарных дней".into(),
                source: SITE_RULES_SOCIAL,
                markers: vec![SiteRules, UserDuties, ModerationRules, UserAppeals],
            });
        }
        return out;
    }
    let rule = page.and_then(|p| row(rows, p));
    let privacy_off = matches!(
        item.id,
        "legal_rkn" | "legal_localization" | "legal_eu_processors"
    ) && row(rows, LegalPage::Privacy).is_some_and(|r| !r.needed);
    if privacy_off {
        return vec![];
    }
    selected
        .iter()
        .filter_map(|j| {
            let e = item.jur.iter().find(|(k, _)| k == j).map(|(_, e)| *e)?;
            if *j == Ru && rule.is_some_and(|r| !r.needed) {
                return None;
            }
            let mut r = Requirement {
                jurisdiction: *j,
                law: e.law.to_owned(),
                source: e.source,
                markers: e.markers.to_vec(),
            };
            if *j == Ru {
                let m = page.map_or(Mode::Standard, |p| mode(p, a));
                match page {
                    Some(LegalPage::Delivery) if m != Mode::DistanceRetail => {
                        r = Requirement {
                            jurisdiction: Ru,
                            law: "Условия доставки по договору: согласуйте способ, срок и место передачи товара".into(),
                            source: "",
                            markers: vec![Delivery],
                        };
                    }
                    Some(LegalPage::Offer) if m != Mode::DistanceRetail => {
                        r = Requirement {
                            jurisdiction: Ru,
                            law: "ГК РФ, ст. 437: проверьте общие условия публичного предложения и способ их принятия".into(),
                            source: "",
                            markers: vec![Offer],
                        };
                    }
                    Some(LegalPage::Privacy)
                        if row(rows, LegalPage::CookieBanner)
                            .is_some_and(|c| c.decision == Decision::Required) =>
                    {
                        r.markers.push(Cookies);
                    }
                    Some(LegalPage::Returns) if m == Mode::Services => {
                        r = Requirement {
                            jurisdiction: Ru,
                            law: "Закон «О защите прав потребителей», ст. 32: право отказаться от договора оказания услуг с оплатой фактических расходов исполнителя".into(),
                            source: CONSUMER_RU,
                            markers: vec![WithdrawalRight],
                        };
                    }
                    Some(LegalPage::Returns) if m == Mode::GoodsServices => {
                        r.law.push_str(". Для услуг действует ст. 32: право отказаться от договора с оплатой фактических расходов исполнителя");
                        r.markers.push(WithdrawalRight);
                    }
                    _ => {}
                }
            }
            Some(r)
        })
        .collect()
}

/// The policy steps of «Защита сайта» are shown (legacy `g2LegalHasPolicy`).
pub fn has_policy(rows: &[LegalRow], selected: &[Jurisdiction]) -> bool {
    row(rows, LegalPage::Privacy).is_none_or(|r| r.needed) || selected.iter().any(|j| *j != Ru)
}

/// The first Gate 0 «Условия проекта» question still to answer, when Russia applies (legacy `g2LegalPendingQuestion`).
pub fn pending_question(a: &LegalAnswers, selected: &[Jurisdiction]) -> Option<Question> {
    if !selected.contains(&Ru) {
        return None;
    }
    platform::questions(a)
        .into_iter()
        .find(|q| q.blocking && !q.filled)
        .map(|q| q.question)
}

/// Returns for services only, with Russia alone: the right of withdrawal may sit in the client contract.
pub fn service_contract(item: &Item, selected: &[Jurisdiction], a: &LegalAnswers) -> bool {
    item.kind == ItemKind::Page(LegalPage::Returns)
        && selected.iter().all(|j| *j == Ru)
        && mode(LegalPage::Returns, a) == Mode::Services
}

/// The state of a document item (legacy `g2LegalVerdict` before the page check).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PageState {
    /// Confirmed by hand for the current address (or the contract).
    Ready,
    /// «Проверьте право на отказ в договоре с клиентом или укажите страницу с условиями.»
    ServiceContract,
    /// «Укажите, где опубликованы обязательные правила.»
    NoRulesPlace,
    /// The Gate 0 URL is empty.
    NoUrl,
    NotHttps,
    /// On another domain than the site: compare and confirm by hand.
    OtherHost,
    /// «Страница ещё не проверялась.»
    Unchecked,
    /// «Ответ страницы не получен: сеть или время ожидания. Повторите проверку.»
    NoAnswer,
    /// «Страница не открылась (HTTP N). Проверьте адрес и публикацию.»
    Unavailable,
    /// «Найдено N из M. Не найдено: …»
    Incomplete,
    /// The rules open and their markers are there: compare the content and confirm.
    ManualReview,
}

/// The URL as legacy keys a confirmation: without the fragment; empty when not a URL.
pub fn url_key(url: &str) -> String {
    let url = url.trim();
    let Some((scheme, rest)) = url.split_once("://") else {
        return String::new();
    };
    if !matches!(scheme.to_ascii_lowercase().as_str(), "http" | "https") || rest.is_empty() {
        return String::new();
    }
    url.split('#').next().unwrap_or_default().to_owned()
}

pub fn host(url: &str) -> String {
    let rest = url.trim().split_once("://").map_or("", |(_, r)| r);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit('@').next().unwrap_or_default();
    let host = host
        .split(':')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    host.strip_prefix("www.").unwrap_or(&host).to_owned()
}

fn https(url: &str) -> bool {
    url.trim()
        .split_once("://")
        .is_some_and(|(s, r)| s.eq_ignore_ascii_case("https") && !r.is_empty())
}

/// What a manual confirmation of a document is tied to: the contract, the rules' place, or the page URL.
pub fn manual_value(item: &Item, url: &str, service_contract: bool, rows: &[LegalRow]) -> String {
    if service_contract {
        "service-contract".into()
    } else if item.kind == ItemKind::Page(LegalPage::UserAgreement) {
        let in_offer = row(rows, LegalPage::UserAgreement).is_some_and(|r| r.in_offer);
        format!(
            "rules:{}:{}",
            if in_offer { "offer" } else { "page" },
            url_key(url)
        )
    } else {
        url_key(url)
    }
}

/// The verdict of a document (legacy `g2LegalVerdict`): `manual` is a «Готово» saved for [`manual_value`].
pub fn page_state(
    item: &Item,
    url: &str,
    home: &str,
    manual: bool,
    service_contract: bool,
    rows: &[LegalRow],
) -> PageState {
    let agreement_without_place = item.kind == ItemKind::Page(LegalPage::UserAgreement)
        && !row(rows, LegalPage::UserAgreement).is_some_and(|r| r.needed && rules_placed(r));
    if service_contract {
        if manual {
            PageState::Ready
        } else {
            PageState::ServiceContract
        }
    } else if agreement_without_place {
        PageState::NoRulesPlace
    } else if url.trim().is_empty() {
        PageState::NoUrl
    } else if !https(url) {
        PageState::NotHttps
    } else if manual {
        PageState::Ready
    } else if host(home).is_empty() || host(url) != host(home) {
        PageState::OtherHost
    } else {
        PageState::Unchecked
    }
}

/// Refines an [`PageState::Unchecked`] document by its page check (legacy `g2LegalVerdict` after
/// `legalCheckV1`): `check` is the stored answer for the current URL, `required` the markers it must carry.
pub fn checked_state(
    state: PageState,
    item: &Item,
    check: Option<&crate::legal_check::PageCheck>,
    required: &[Marker],
) -> PageState {
    if state != PageState::Unchecked {
        return state;
    }
    let Some(c) = check else {
        return PageState::Unchecked;
    };
    let (_, missing) = crate::legal_check::split(Some(c), required);
    if c.available && c.legal.is_none() {
        PageState::Unchecked
    } else if !c.available && c.code.is_none() {
        PageState::NoAnswer
    } else if !c.available {
        PageState::Unavailable
    } else if !missing.is_empty() {
        PageState::Incomplete
    } else if item.kind == ItemKind::Page(LegalPage::UserAgreement) {
        PageState::ManualReview
    } else {
        PageState::Ready
    }
}

/// The Gate 1 card of a document, for «Страница в GURU» (legacy `g2LegalPageCardId`): rules placed in the offer
/// open the offer card; delivery and payment live on «Доставка / гарантии».
pub fn gate1_card(item: &Item, rows: &[LegalRow]) -> Option<crate::site_audit::AuditCard> {
    use crate::site_audit::AuditCard as C;
    match item.kind {
        ItemKind::Cookie => Some(C::Cookie),
        ItemKind::Manual => None,
        ItemKind::Page(page) => Some(match page {
            LegalPage::CompanyDetails => C::Contacts,
            LegalPage::Privacy => C::Privacy,
            LegalPage::DataConsent => C::DataConsent,
            LegalPage::Offer => C::LegalOffer,
            LegalPage::Returns => C::LegalReturns,
            LegalPage::UserAgreement
                if row(rows, LegalPage::UserAgreement).is_some_and(|r| r.in_offer) =>
            {
                C::LegalOffer
            }
            LegalPage::UserAgreement => C::LegalUserAgreement,
            LegalPage::Delivery | LegalPage::Payment => C::Delivery,
            LegalPage::CookieBanner => C::Cookie,
        }),
    }
}

fn rules_placed(r: &LegalRow) -> bool {
    r.in_offer
        || r.url_key == "user_agreement" && r.label != platform::LegalLabel::RulesRequiredNoPlace
}

/// The URL a document item reads (legacy `g2LegalPageUrl`): the rules have none until their place is chosen.
pub fn page_url(item: &Item, rows: &[LegalRow]) -> String {
    let ItemKind::Page(page) = item.kind else {
        return String::new();
    };
    match row(rows, page) {
        Some(r) if page == LegalPage::UserAgreement && !(r.needed && rules_placed(r)) => {
            String::new()
        }
        Some(r) => r.url.trim().to_owned(),
        None => String::new(),
    }
}

/// The base steps of «Защита сайта» and «Проверка формы» (legacy `company-safety` steps).
pub const HTTPS: Step = Step {
    source_url: "https://tilda.cc/ru/answers/a/https/",
    guide: &[
        Part {
            text: "Откройте проверку сайта. Сверьте показанный домен с опубликованным адресом. Если адрес пуст или относится к другому сайту, исправьте его в Паспорте проекта.",
            links: &[SITE_CHECK, WEBSITE],
        },
        Part {
            text: "Нажмите «Проверить сайт» и дождитесь результата. Найдите строку «HTTPS». После успешной проверки здесь появится отметка автоматически.",
            links: &[],
        },
        Part {
            text: "Если проверка выявила проблему или результат устарел, раскройте «Детали проверки». Сверьте указанный адрес и передайте сообщение об ошибке тому, кто управляет сайтом. После исправления запустите проверку снова.",
            links: &[],
        },
    ],
    ..step(
        "https",
        "Проверьте HTTPS на рабочем сайте",
        "Убедитесь, что рабочий сайт открывается по защищённому адресу. Результат берётся из блока «Домен и HTTPS».",
    )
};
pub const POLICY: Step = Step {
    source_url: "https://help-ru.tilda.cc/forms/settings",
    guide: &[
        Part {
            text: "Откройте опубликованную политику в браузере без входа в редактор. Если ссылка устарела или отсутствует, скопируйте рабочий адрес из строки браузера и вставьте его в поле URL политики в GURU.",
            links: &[POLICY_FIELD],
        },
        Part {
            text: "Проверьте, что адрес начинается с https://, документ открывается целиком и относится к этой компании. Сверьте версию с документом, который утвердил ответственный за сайт.",
            links: &[],
        },
        Part {
            text: "Если по ссылке открывается страница входа, черновик или ошибка, опубликуйте нужную страницу и проверьте её ещё раз. Нажмите «Готово», когда опубликованная версия открывается по сохранённому адресу.",
            links: &[],
        },
    ],
    ..step(
        "policy",
        "Проверьте опубликованную политику",
        "Откройте страницу политики по адресу из Платформы. Сверьте её с документом, утверждённым для этого сайта.",
    )
};
pub const CONSENT: Step = Step {
    source_url: "https://help-ru.tilda.cc/forms/settings",
    guide: &[
        Part {
            text: "Откройте опубликованную страницу и найдите форму, которую будут заполнять посетители. Прочитайте текст рядом с кнопкой отправки. Откройте ссылки в тексте и сверяйте политику с проверенным адресом.",
            links: &[Link {
                label: "Открыть шаг «Проверьте опубликованную политику»",
                target: Target::Step("policy"),
            }],
        },
        Part {
            text: "Если для этой формы предусмотрено отдельное согласие, убедитесь, что его поле видно и галочка изначально снята. Для обязательной галочки заполните остальные обязательные поля тестовыми данными и проверьте, что отправка без галочки останавливается.",
            links: &[],
        },
        Part {
            text: "Если поле или ссылка отсутствуют, в редакторе Tilda откройте «Контент» блока формы → «Поля для ввода». Сверьте тип «Галочка», утверждённый текст и настройку обязательности. После изменения опубликуйте страницу и повторите проверку.",
            links: &[],
        },
        Part {
            text: "Повторите проверку на рабочих формах, к которым относится настройка. Отметьте «Готово», когда предусмотренные элементы видны, ссылки работают и форма соблюдает проверенную настройку.",
            links: &[],
        },
    ],
    ..step(
        "consent",
        "Проверьте согласия и ссылки рядом с формой",
        "Убедитесь, что посетитель видит предусмотренные для формы условия и может открыть документы до отправки.",
    )
};
pub const SPAM: Step = Step {
    source_url: "https://help-ru.tilda.cc/forms/errors",
    guide: &[
        Part {
            text: "Откройте настройки рабочей формы и выясните, какой способ защиты используется. В Tilda настройки форм находятся в «Настройки сайта» → «Формы» → «Общие настройки форм». Если защиту обеспечивает другой сервис, проверьте её в этом сервисе.",
            links: &[],
        },
        Part {
            text: "На опубликованной странице выполните одну обычную тестовую отправку. Если сервис показывает проверку, пройдите её как посетитель. Для теста используйте свой доступный контакт.",
            links: &[Link {
                label: "Открыть шаг тестовой заявки",
                target: Target::Step("test"),
            }],
        },
        Part {
            text: "Если отправка отклонена, запишите время и сообщение. В Tilda откройте «Заявки» → «Журнал ошибок» и найдите запись по времени. Исправьте причину и повторите тест. Нажмите «Готово», когда проверены настройка и обычная отправка.",
            links: &[],
        },
    ],
    ..step(
        "spam",
        "Проверьте защиту формы от спама",
        "Уточните, какая защита включена для формы, и проверьте, что она пропускает обычную заявку.",
    )
};
pub const TEST: Step = Step {
    source_url: "https://help-ru.tilda.cc/leads",
    site_context: true,
    result: Some(("Работает", "Не работает")),
    guide: &[
        Part {
            text: "Откройте опубликованную страницу с проверяемой формой. Введите тестовое имя или пометку и контакт, который вам доступен. Выполните предусмотренные действия в форме, нажмите кнопку отправки и запишите время.",
            links: &[],
        },
        Part {
            text: "В почте, чате, CRM или списке заявок Tilda найдите запись с той же пометкой, временем и контактом. Если не знаете, где искать, откройте инструкцию приёма заявок.",
            links: &[Link {
                label: "Открыть шаг «Подтвердите получение заявки»",
                target: Target::ServiceStep("company-leads", "receive"),
            }],
        },
        Part {
            text: "Если форма показала ошибку или запись не появилась, проверьте журнал ошибок и подключение приёмщика. Если у вас нет доступа к приёмщику, сначала уточните результат у его владельца.",
            links: &[],
        },
        Part {
            text: "Отметьте выполненный шаг. Нажмите «Работает», если нашли свою заявку, или «Не работает», если тест выявил ошибку.",
            links: &[],
        },
    ],
    ..step(
        "test",
        "Проверьте форму тестовой заявкой",
        "Отправьте заявку с опубликованной страницы, найдите её у получателя и зафиксируйте итог.",
    )
};
pub const SCOPE: Step = Step {
    guide: &[
        Part {
            text: "Отметьте страны, где зарегистрирована компания и где находятся клиенты сайта. Можно выбрать несколько вариантов.",
            links: &[],
        },
        Part {
            text: "Нажмите «Подтвердить» или измените отметку. Чек-лист ниже перестроится сразу.",
            links: &[],
        },
        Part {
            text: "Если нужной страны нет, выберите «Другая юрисдикция»: GURU проверит базовые документы, а соответствие местному закону отметьте вручную.",
            links: &[],
        },
    ],
    ..step(
        "legal_scope",
        "Выберите применимое законодательство",
        "Чек-лист строится по законам стран, где работает сайт и находятся клиенты.",
    )
};

/// The guide of a document, cookie or manual item (legacy `g2LegalGuide`); `{name}` is the document's name.
pub fn item_guide(item: &Item) -> Vec<(String, Vec<Link>)> {
    match item.kind {
        ItemKind::Page(LegalPage::UserAgreement) => vec![
            ("Укажите в Платформе, где опубликованы правила. Используйте адрес существующего документа или оферты.".into(), vec![Link { label: "Открыть поле в Gate 0", target: Target::Gate0Platform }]),
            ("Запустите «Проверить страницы». Проверьте, что правила можно открыть без регистрации и платы.".into(), vec![]),
            ("Сверьте документ с перечисленными требованиями. В «Подробностях» нажмите «Сведения есть, подтвердить вручную».".into(), vec![]),
        ],
        ItemKind::Page(_) => vec![
            (format!("Откройте поле URL «{}» в Платформе. Укажите адрес страницы или раздела, где доступны нужные сведения.", item.name), vec![Link { label: "Открыть поле в Gate 0", target: Target::Gate0Platform }]),
            ("Нажмите «Проверить страницы». GURU откроет опубликованные адреса и найдёт в HTML обязательные сведения для выбранного законодательства.".into(), vec![]),
            ("Если сведений не хватает, дополните документ на сайте, опубликуйте его и повторите проверку. Если сведения есть, но записаны иначе, сверьте текст и подтвердите вручную в «Подробностях».".into(), vec![]),
        ],
        ItemKind::Cookie => vec![
            ("Раскройте «Согласовано в Gate 1» и сверьте сценарий, текст и подписи. Ссылка на карточку требований расположена под инструкцией.".into(), vec![]),
            ("Выполните проверку на опубликованном сайте в приватном окне. Запишите наблюдения и доказательство в этом шаге.".into(), vec![]),
        ],
        ItemKind::Manual => vec![
            (item.check.into(), item.action.into_iter().collect()),
            ("Если требование выполнено, нажмите «Готово». Если нет, передайте задачу ответственному и вернитесь после исправления.".into(), vec![]),
        ],
    }
}

/// «Россия: …. Европейский союз: ….» under the step title.
pub fn what(reqs: &[Requirement], label: impl Fn(Jurisdiction) -> &'static str) -> String {
    let parts: Vec<String> = reqs
        .iter()
        .map(|r| format!("{}: {}", label(r.jurisdiction), r.law))
        .collect();
    format!("{}.", parts.join(". "))
}

pub fn label(j: Jurisdiction) -> &'static str {
    match j {
        Ru => "Россия",
        Eu => "Европейский союз",
        Ge => "Грузия",
        Other => "Другая юрисдикция",
    }
}

/// «Применимое законодательство» → «Проверка формы» (legacy `G2L_GROUPS`).
pub const GROUPS: [&str; 5] = [
    "Применимое законодательство",
    "Защита сайта",
    "Документы и сведения",
    "Обязанности по закону",
    "Проверка формы",
];

/// «Что проверяет ИИ» (legacy `g2LegalWhatHtml`): the documents of the shown checklist, lower-cased, and its
/// duties outside the site, each title without a leading «Проверьте » / «Сверьте ».
pub fn ai_scope<'a>(shown: impl IntoIterator<Item = &'a Item>) -> (Vec<String>, Vec<String>) {
    let mut documents = Vec::new();
    let mut duties = Vec::new();
    for item in shown {
        match item.kind {
            ItemKind::Page(_) => documents.push(item.name.to_lowercase()),
            ItemKind::Manual => {
                let t = item.title;
                let t = t.strip_prefix("Проверьте ").unwrap_or(t);
                let t = t.strip_prefix("Сверьте ").unwrap_or(t);
                duties.push(t.trim_start().to_owned());
            }
            ItemKind::Cookie => {}
        }
    }
    (documents, duties)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::platform::{Audience, ContractKind, DataBasis, legal_rows};

    fn retail() -> LegalAnswers {
        LegalAnswers {
            processes_personal_data: Some(true),
            data_basis: Some(DataBasis::Consent),
            tracking_consent: Some(true),
            audience: Some(Audience::B2c),
            sale_type: Some(SaleType::ShippedGoods),
            distance_goods: Some(true),
            contract: Some(ContractKind::Public),
            site_functions: Some(SiteFunctions::OwnShop),
            site_rules_placement: None,
        }
    }

    /// «Юридическая защита» · «Требования»: Russia by default, the delivery and offer texts follow the sale.
    #[test]
    fn legal_protection_requirements() {
        assert_eq!(effective(None), vec![Ru]);
        assert_eq!(parse_selection("eu, ru,xx,eu"), vec![Ru, Eu]);
        assert_eq!(selection_value(&[Eu, Ru]), "ru,eu");
        let a = retail();
        let rows = legal_rows(&a, &BTreeMap::new());
        let delivery = item("legal_delivery").unwrap();
        let r = requirements(delivery, &[Ru], &a, &rows);
        assert_eq!(r[0].markers, vec![Delivery]);
        assert!(r[0].law.contains("Правила № 657"));
        let privacy = requirements(item("legal_privacy").unwrap(), &[Ru, Eu], &a, &rows);
        assert_eq!(privacy.len(), 2);
        assert!(privacy[0].markers.contains(&Cookies));
        let mut services = a.clone();
        services.sale_type = Some(SaleType::Services);
        services.distance_goods = None;
        let rows = legal_rows(&services, &BTreeMap::new());
        let returns = item("legal_returns").unwrap();
        let r = requirements(returns, &[Ru], &services, &rows);
        assert_eq!(r[0].markers, vec![WithdrawalRight]);
        assert!(service_contract(returns, &[Ru], &services));
        assert!(!service_contract(returns, &[Ru, Eu], &services));
        // No personal data: privacy, consent and the Roskomnadzor duty disappear for Russia.
        let none = LegalAnswers {
            processes_personal_data: Some(false),
            ..Default::default()
        };
        let rows = legal_rows(&none, &BTreeMap::new());
        assert!(requirements(item("legal_privacy").unwrap(), &[Ru], &none, &rows).is_empty());
        assert!(requirements(item("legal_rkn").unwrap(), &[Ru], &none, &rows).is_empty());
        assert!(!has_policy(&rows, &[Ru]));
        assert!(has_policy(&rows, &[Ru, Ge]));
        assert!(requirements(&OTHER_REVIEW, &[Ru], &none, &rows).is_empty());
        assert_eq!(requirements(&OTHER_REVIEW, &[Other], &none, &rows).len(), 1);
    }

    /// «Юридическая защита» · document verdict: URL, HTTPS, the site's domain, a manual confirmation.
    #[test]
    fn legal_protection_page_state() {
        let a = retail();
        let rows = legal_rows(&a, &BTreeMap::new());
        let privacy = item("legal_privacy").unwrap();
        let home = "https://shop.example/";
        let state = |url: &str, manual: bool| page_state(privacy, url, home, manual, false, &rows);
        assert_eq!(state("", false), PageState::NoUrl);
        assert_eq!(state("http://shop.example/p", false), PageState::NotHttps);
        assert_eq!(
            state("https://www.shop.example/p", false),
            PageState::Unchecked
        );
        assert_eq!(state("https://docs.other/p", false), PageState::OtherHost);
        assert_eq!(state("https://docs.other/p", true), PageState::Ready);
        let at = chrono::Utc::now();
        let check = |code: Option<u16>, available: bool, legal: Option<Vec<Marker>>| {
            crate::legal_check::PageCheck {
                url: "https://shop.example/p".into(),
                code,
                available,
                legal,
                error: None,
                checked_at: at,
            }
        };
        let req = [Marker::Pd, Marker::Operator];
        let refine = |c: Option<&crate::legal_check::PageCheck>| {
            checked_state(PageState::Unchecked, privacy, c, &req)
        };
        assert_eq!(refine(None), PageState::Unchecked);
        assert_eq!(
            refine(Some(&check(Some(200), true, None))),
            PageState::Unchecked
        );
        assert_eq!(refine(Some(&check(None, false, None))), PageState::NoAnswer);
        assert_eq!(
            refine(Some(&check(Some(404), false, None))),
            PageState::Unavailable
        );
        assert_eq!(
            refine(Some(&check(Some(200), true, Some(vec![Marker::Pd])))),
            PageState::Incomplete
        );
        let full = check(Some(200), true, Some(vec![Marker::Pd, Marker::Operator]));
        assert_eq!(refine(Some(&full)), PageState::Ready);
        assert_eq!(
            checked_state(PageState::OtherHost, privacy, Some(&full), &req),
            PageState::OtherHost
        );
        assert_eq!(
            gate1_card(privacy, &rows),
            Some(crate::site_audit::AuditCard::Privacy)
        );
        assert_eq!(
            gate1_card(item("legal_cookie").unwrap(), &rows),
            Some(crate::site_audit::AuditCard::Cookie)
        );
        assert_eq!(gate1_card(item("legal_rkn").unwrap(), &rows), None);
        let agreement = item("legal_user_agreement").unwrap();
        assert_eq!(
            checked_state(PageState::Unchecked, agreement, Some(&full), &req),
            PageState::ManualReview
        );
        assert_eq!(url_key("https://a.example/p#x"), "https://a.example/p");
        assert_eq!(url_key("a.example"), "");
        let agreement = item("legal_user_agreement").unwrap();
        assert_eq!(
            page_state(agreement, "", home, false, false, &rows),
            PageState::NoRulesPlace
        );
        assert_eq!(pending_question(&a, &[Ru]), None);
        assert_eq!(
            pending_question(&LegalAnswers::default(), &[Ru]),
            Some(Question::ProcessesPersonalData)
        );
        assert_eq!(pending_question(&LegalAnswers::default(), &[Eu]), None);
    }

    /// docs/domain/01-gates-0-2.md «Юридическая защита» → «Проверка сайта и документов»: «Что проверяет ИИ».
    #[test]
    fn legal_protection_ai_scope() {
        let shown = [
            "legal_privacy",
            "legal_delivery",
            "legal_cookie",
            "legal_rkn",
            "legal_localization",
        ]
        .iter()
        .filter_map(|id| item(id));
        let (docs, duties) = ai_scope(shown);
        assert_eq!(
            docs,
            [
                "политика обработки персональных данных",
                "доставка и гарантии"
            ]
        );
        assert_eq!(
            duties,
            [
                "уведомление Роскомнадзора об обработке данных",
                "Проверьте, где хранятся заявки с персональными данными"
            ]
        );
    }
}
