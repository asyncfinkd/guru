//! Gate 1 «Сравнение проектов · Продукт/Услуга» (Bergen–Peteraf): competitors of one product found by its JTBD
//! phrases, their type, the two-stage comparison criteria and the block status.
//! docs/domain/01-gates-0-2.md «Сравнение проектов · Продукт/Услуга».

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;

/// Competitor type (`g1BergenTypeV543`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductCompetitorKind)]
pub enum Kind {
    /// «Прямой конкурент».
    Direct,
    /// «Заменитель».
    Substitute,
    /// «Потенциальный».
    Potential,
    /// «Не конкурент».
    Unrelated,
    /// «Не классифицирован».
    Unclassified,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Direct,
        Kind::Substitute,
        Kind::Potential,
        Kind::Unrelated,
        Kind::Unclassified,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Kind::Direct => "direct",
            Kind::Substitute => "substitute",
            Kind::Potential => "potential",
            Kind::Unrelated => "unrelated",
            Kind::Unclassified => "unclassified",
        }
    }

    /// The type the user can pick («Прямой» / «Заменитель»).
    pub fn parse_choice(value: &str) -> Option<Kind> {
        match value {
            "direct" => Some(Kind::Direct),
            "substitute" => Some(Kind::Substitute),
            _ => None,
        }
    }
}

/// The type: the explicit choice; else, with «Похожесть предложения», direct / substitute when the competitor is
/// found by a phrase of some JTBD and potential / unrelated otherwise; else unclassified.
pub fn kind(explicit: Option<Kind>, similar: Option<bool>, matched_jtbd: bool) -> Kind {
    if let Some(k) = explicit.filter(|k| matches!(k, Kind::Direct | Kind::Substitute)) {
        return k;
    }
    match (similar, matched_jtbd) {
        (None, _) => Kind::Unclassified,
        (Some(true), true) => Kind::Direct,
        (Some(false), true) => Kind::Substitute,
        (Some(true), false) => Kind::Potential,
        (Some(false), false) => Kind::Unrelated,
    }
}

/// The note under the type choice (`g1pcTypeChoiceNoteV603`).
pub fn kind_note(explicit: bool, kind: Kind) -> String {
    let source = if explicit {
        "Выбран вручную"
    } else if matches!(kind, Kind::Direct | Kind::Substitute) {
        "Определён автоматически"
    } else {
        "Тип не определён"
    };
    let stage = match kind {
        Kind::Substitute => " · этап 2 не требуется",
        Kind::Direct => " · этап 2 доступен",
        _ => "",
    };
    format!("{source}{stage}")
}

/// The competitor's answers counted by the status (`G1_BERGEN_FIELDS_V543`). `advertisements` is the search
/// result («Заголовок в выдаче» or «Описание»).
pub const REQUIRED: &[&str] = &[
    "marketSegment",
    "marketGeography",
    "businessType",
    "made",
    "salesChannels",
    "similarity",
    "product",
    "price",
    "landingUrl",
    "advertisements",
    "positioning",
    "parity",
    "offerCta",
    "adsKeywords",
    "delivery",
    "trust",
    "taskClosure",
    "strengths",
    "weaknesses",
    "takeaway",
    "differentiate",
    "fixedDate",
    "evidence",
];

/// Free-text keys of a competitor record: the answers above (except `similarity` and `advertisements`, stored
/// apart) and the search result («Заголовок в выдаче», «Описание», «Доставка / дополнительная строка»,
/// «Рейтинг ★», «Количество отзывов») and `image`, the uploaded product photo of the search and landing cards
/// (a `site_image` value; legacy `searchPreviewV569.image`).
pub fn valid_field(key: &str) -> bool {
    matches!(
        key,
        "title" | "description" | "details" | "rating" | "reviews" | "image"
    ) || (REQUIRED.contains(&key) && !matches!(key, "similarity" | "advertisements"))
}

/// «Цена»: digits and one decimal separator (`g1BergenCleanPriceV579`).
pub fn clean_price(value: &str) -> String {
    let numeric: String = value
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    match numeric.find(['.', ',']) {
        None => numeric,
        Some(i) => {
            let (head, tail) = numeric.split_at(i + 1);
            format!(
                "{head}{}",
                tail.chars()
                    .filter(|c| *c != '.' && *c != ',')
                    .collect::<String>()
            )
        }
    }
}

/// «Ссылка на сайт целиком»: the «Главная» URL; else the origin of the product page address.
pub fn website(home: &str, page_url: &str) -> String {
    if !home.trim().is_empty() {
        return home.trim().to_owned();
    }
    url::Url::parse(page_url.trim())
        .ok()
        .filter(|u| matches!(u.scheme(), "http" | "https"))
        .map(|u| format!("{}/", u.origin().ascii_serialization()))
        .unwrap_or_default()
}

/// One competitor for the status.
pub struct Record<'a> {
    pub kind: Kind,
    pub similar: Option<bool>,
    pub fields: &'a BTreeMap<String, String>,
}

fn filled(fields: &BTreeMap<String, String>, key: &str) -> bool {
    fields.get(key).is_some_and(|v| !v.trim().is_empty())
}

/// `(status, filled, total)` over direct competitors × [`REQUIRED`] (`g1BergenStatusV543`).
pub fn answers_status(records: &[Record<'_>]) -> (BlockStatus, u32, u32) {
    let direct: Vec<&Record<'_>> = records.iter().filter(|r| r.kind == Kind::Direct).collect();
    let total = (direct.len() * REQUIRED.len()) as u32;
    let done = direct
        .iter()
        .map(|r| {
            REQUIRED
                .iter()
                .filter(|&&key| match key {
                    "similarity" => r.similar.is_some(),
                    "advertisements" => {
                        filled(r.fields, "title") || filled(r.fields, "description")
                    }
                    _ => filled(r.fields, key),
                })
                .count() as u32
        })
        .sum::<u32>();
    let status = if done == 0 {
        BlockStatus::NotStarted
    } else if done == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    };
    (status, done, total)
}

/// Where «Наш источник» of a criterion comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductCriterionSource)]
pub enum Source {
    Segment,
    Geography,
    Business,
    Channels,
    Phrases,
    Jtbd,
    Parity,
    Offer,
    Delivery,
    Trust,
}

/// One comparison criterion (`G1PC_CRITERIA_V603`).
pub struct Criterion {
    pub id: &'static str,
    pub title: &'static str,
    /// 1 = «Этап 1. Кто конкурент», 2 = «Этап 2. Насколько он силён».
    pub group: u8,
    pub source: Source,
    /// «Прежние поля»: label and field key.
    pub fields: &'static [(&'static str, &'static str)],
}

pub const CRITERIA: &[Criterion] = &[
    Criterion {
        id: "audience",
        title: "Та же аудитория",
        group: 1,
        source: Source::Segment,
        fields: &[("Кому", "marketSegment")],
    },
    Criterion {
        id: "region",
        title: "Тот же регион",
        group: 1,
        source: Source::Geography,
        fields: &[("География", "marketGeography")],
    },
    Criterion {
        id: "business",
        title: "Тот же тип бизнеса и производство",
        group: 1,
        source: Source::Business,
        fields: &[
            ("Тип бизнеса", "businessType"),
            ("Как сделан продукт", "made"),
            ("Сведения о продукте", "product"),
        ],
    },
    Criterion {
        id: "channels",
        title: "Те же каналы продаж",
        group: 1,
        source: Source::Channels,
        fields: &[("Где продаёт", "salesChannels")],
    },
    Criterion {
        id: "ads",
        title: "Те же запросы в рекламе",
        group: 1,
        source: Source::Phrases,
        fields: &[("Реклама и ключевые слова", "adsKeywords")],
    },
    Criterion {
        id: "task",
        title: "Закрывает задачу клиента",
        group: 2,
        source: Source::Jtbd,
        fields: &[
            ("Закрывает задачу клиента", "taskClosure"),
            ("Позиционирование", "positioning"),
        ],
    },
    Criterion {
        id: "parity",
        title: "Есть всё обязательное для категории (паритет)",
        group: 2,
        source: Source::Parity,
        fields: &[
            ("Паритет", "parity"),
            ("Сильные стороны", "strengths"),
            ("Слабые стороны", "weaknesses"),
        ],
    },
    Criterion {
        id: "offer",
        title: "Понятный оффер и призыв к действию",
        group: 2,
        source: Source::Offer,
        fields: &[("Оффер / CTA", "offerCta")],
    },
    Criterion {
        id: "delivery",
        title: "Доставка надёжная и в срок",
        group: 2,
        source: Source::Delivery,
        fields: &[("Доставка", "delivery")],
    },
    Criterion {
        id: "trust",
        title: "Есть доверие: отзывы, гарантии",
        group: 2,
        source: Source::Trust,
        fields: &[
            ("Доверие", "trust"),
            ("Что нам взять", "takeaway"),
            ("Чем отличаться", "differentiate"),
        ],
    },
];

pub fn criterion(id: &str) -> Option<&'static Criterion> {
    CRITERIA.iter().find(|c| c.id == id)
}

/// A criterion answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = ProductCriterionAnswer)]
pub enum Answer {
    Yes,
    No,
    Unknown,
    /// «не требуется»: stage 2 of a substitute.
    NotRequired,
}

impl Answer {
    /// What the user can store: Да / Нет / Неизвестно.
    pub fn parse(value: &str) -> Option<Answer> {
        match value {
            "yes" => Some(Answer::Yes),
            "no" => Some(Answer::No),
            "unknown" => Some(Answer::Unknown),
            _ => None,
        }
    }
}

/// «У нас» (stage 2 only): the stored answer; else «Да» when the source has text, else «Неизвестно».
pub fn own_answer(
    criterion: &Criterion,
    saved: Option<Answer>,
    source_text: &str,
) -> Option<Answer> {
    (criterion.group == 2).then(|| {
        saved.unwrap_or(if source_text.trim().is_empty() {
            Answer::Unknown
        } else {
            Answer::Yes
        })
    })
}

/// A competitor's answer: stage 2 of a substitute is not required; the stored answer; «Та же аудитория»
/// defaults to whether the competitor is found by a JTBD phrase (when the product has JTBD); else unknown.
pub fn competitor_answer(
    criterion: &Criterion,
    kind: Kind,
    saved: Option<Answer>,
    matched_jtbd: bool,
    has_jtbd: bool,
) -> Answer {
    if criterion.group == 2 && kind == Kind::Substitute {
        return Answer::NotRequired;
    }
    if let Some(a) = saved.filter(|a| *a != Answer::NotRequired) {
        return a;
    }
    if criterion.id == "audience" && has_jtbd {
        return if matched_jtbd {
            Answer::Yes
        } else {
            Answer::No
        };
    }
    Answer::Unknown
}

/// «▲» our advantage (we yes, they no), «▼» our lag (we no, they yes); stage 2 only.
pub fn signal(own: Option<Answer>, answer: Answer) -> Option<&'static str> {
    match (own?, answer) {
        (Answer::Yes, Answer::No) => Some("▲"),
        (Answer::No, Answer::Yes) => Some("▼"),
        _ => None,
    }
}

/// Per competitor: advantages, lags and missing answers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = ProductCriteriaSummary)]
pub struct Summary {
    pub up: u32,
    pub down: u32,
    pub missing: u32,
}

/// «N из M ответов» of «Критерии сравнения» (`g1pcCriteriaStatsV603`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriteriaStats {
    pub total: u32,
    pub answered: u32,
    pub status: BlockStatus,
    pub summaries: Vec<Summary>,
}

/// `own[i]` and `answers[c][i]` follow [`CRITERIA`].
pub fn criteria_stats(own: &[Option<Answer>], answers: &[Vec<Answer>]) -> CriteriaStats {
    let mut total = 0;
    let mut answered = 0;
    let mut summaries = vec![Summary::default(); answers.len()];
    for (i, c) in CRITERIA.iter().enumerate() {
        let mine = own.get(i).copied().flatten();
        if c.group == 2 {
            total += 1;
            if mine != Some(Answer::Unknown) {
                answered += 1;
            }
        }
        for (row, summary) in answers.iter().zip(summaries.iter_mut()) {
            let a = row.get(i).copied().unwrap_or(Answer::Unknown);
            if a == Answer::NotRequired {
                continue;
            }
            total += 1;
            if a == Answer::Unknown {
                summary.missing += 1;
            } else {
                answered += 1;
            }
            match signal(mine, a) {
                Some("▲") => summary.up += 1,
                Some("▼") => summary.down += 1,
                _ => {}
            }
        }
    }
    let status = if total > 0 && answered == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    };
    CriteriaStats {
        total,
        answered,
        status,
        summaries,
    }
}

/// The block status (`projectComparisonProductStatus`): the answers status, unless criteria answers were stored
/// and the answers are not all filled — then the criteria count.
pub fn block_status(
    answers: (BlockStatus, u32, u32),
    has_criteria_answers: bool,
    criteria: &CriteriaStats,
) -> (BlockStatus, u32, u32) {
    if !has_criteria_answers || answers.0 == BlockStatus::Ready {
        answers
    } else {
        (criteria.status, criteria.answered, criteria.total)
    }
}

/// The number of JTBD whose phrases found the competitor (`g1BergenMatchedJtbdCountV581`) is above zero.
pub fn matched_jtbd(found: &HashSet<&str>, jtbd_phrases: &[Vec<&str>]) -> bool {
    jtbd_phrases
        .iter()
        .any(|keys| keys.iter().any(|k| found.contains(k)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn competitor_type() {
        assert_eq!(kind(None, None, true), Kind::Unclassified);
        assert_eq!(kind(None, Some(true), true), Kind::Direct);
        assert_eq!(kind(None, Some(false), true), Kind::Substitute);
        assert_eq!(kind(None, Some(true), false), Kind::Potential);
        assert_eq!(kind(None, Some(false), false), Kind::Unrelated);
        assert_eq!(
            kind(Some(Kind::Substitute), Some(true), true),
            Kind::Substitute
        );
        assert_eq!(kind(Some(Kind::Potential), None, true), Kind::Unclassified);
        assert_eq!(
            kind_note(true, Kind::Direct),
            "Выбран вручную · этап 2 доступен"
        );
        assert_eq!(
            kind_note(false, Kind::Substitute),
            "Определён автоматически · этап 2 не требуется"
        );
        assert_eq!(kind_note(false, Kind::Unrelated), "Тип не определён");
    }

    #[test]
    fn price() {
        assert_eq!(clean_price("1 200,50 ₽"), "1200,50");
        assert_eq!(clean_price("1.2.3"), "1.23");
        assert_eq!(clean_price("abc"), "");
        assert!(valid_field("title") && valid_field("evidence") && valid_field("price"));
        assert!(valid_field("image"));
        assert!(!valid_field("similarity") && !valid_field("advertisements") && !valid_field("x"));
    }

    #[test]
    fn answers_status_counts_direct_competitors() {
        let empty = map(&[]);
        let some = map(&[("title", "Пицца"), ("price", "500")]);
        let records = [
            Record {
                kind: Kind::Direct,
                similar: Some(true),
                fields: &some,
            },
            Record {
                kind: Kind::Substitute,
                similar: None,
                fields: &empty,
            },
        ];
        assert_eq!(answers_status(&records), (BlockStatus::InProgress, 3, 23));
        assert_eq!(
            answers_status(&records[1..]),
            (BlockStatus::NotStarted, 0, 0)
        );
        let all: BTreeMap<String, String> = REQUIRED
            .iter()
            .chain(&["title"])
            .map(|k| ((*k).to_owned(), "x".to_owned()))
            .collect();
        let full = [Record {
            kind: Kind::Direct,
            similar: Some(true),
            fields: &all,
        }];
        assert_eq!(answers_status(&full), (BlockStatus::Ready, 23, 23));
    }

    #[test]
    fn criteria() {
        let task = criterion("task").unwrap();
        let audience = criterion("audience").unwrap();
        assert_eq!(own_answer(audience, None, "x"), None);
        assert_eq!(own_answer(task, None, "Пицца"), Some(Answer::Yes));
        assert_eq!(own_answer(task, None, " "), Some(Answer::Unknown));
        assert_eq!(own_answer(task, Some(Answer::No), "x"), Some(Answer::No));
        assert_eq!(
            competitor_answer(task, Kind::Substitute, Some(Answer::Yes), true, true),
            Answer::NotRequired
        );
        assert_eq!(
            competitor_answer(audience, Kind::Direct, None, true, true),
            Answer::Yes
        );
        assert_eq!(
            competitor_answer(audience, Kind::Direct, None, false, true),
            Answer::No
        );
        assert_eq!(
            competitor_answer(audience, Kind::Direct, None, false, false),
            Answer::Unknown
        );
        assert_eq!(signal(Some(Answer::Yes), Answer::No), Some("▲"));
        assert_eq!(signal(Some(Answer::No), Answer::Yes), Some("▼"));
        assert_eq!(signal(None, Answer::Yes), None);

        // Live with no competitors and no sources: «0 из 5 ответов», «В работе».
        let own: Vec<Option<Answer>> = CRITERIA.iter().map(|c| own_answer(c, None, "")).collect();
        let stats = criteria_stats(&own, &[]);
        assert_eq!(
            (stats.answered, stats.total, stats.status),
            (0, 5, BlockStatus::InProgress)
        );

        let mut row = vec![Answer::Unknown; CRITERIA.len()];
        row[5] = Answer::No; // task: we yes (source filled), they no → ▲
        let mut own = own;
        own[5] = Some(Answer::Yes);
        let stats = criteria_stats(&own, &[row]);
        assert_eq!(stats.total, 15);
        assert_eq!(stats.answered, 2);
        assert_eq!(
            stats.summaries[0],
            Summary {
                up: 1,
                down: 0,
                missing: 9
            }
        );

        let answers = (BlockStatus::InProgress, 3, 23);
        assert_eq!(block_status(answers, false, &stats), answers);
        assert_eq!(
            block_status(answers, true, &stats),
            (BlockStatus::InProgress, 2, 15)
        );
    }

    #[test]
    fn own_website() {
        assert_eq!(
            website(" https://a.ru/ ", "https://b.ru/x"),
            "https://a.ru/"
        );
        assert_eq!(website("", "https://b.ru/pizza/x"), "https://b.ru/");
        assert_eq!(website("", "b.ru"), "");
    }

    #[test]
    fn matched() {
        let found: HashSet<&str> = ["x"].into();
        assert!(matched_jtbd(&found, &[vec!["y"], vec!["x"]]));
        assert!(!matched_jtbd(&found, &[vec!["y"]]));
    }
}
