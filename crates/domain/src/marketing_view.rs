//! How Gate 0 «Инфраструктура · Компания» and «Каналы · Компания» rows are shown: platform/role cells, the block a
//! row comes from, and project-wide visibility («Неиспользуемые инструменты»).
//! docs/domain/01-gates-0-2.md «Текущее состояние маркетинговой системы · Компания» → «Таблицы».

use std::collections::{BTreeMap, BTreeSet};

use crate::gate::GateSlug;
use crate::marketing::{ChannelRow, InfraRow, ToolStatus};

/// «Платформа» and «Роль / назначение» of an infrastructure row; unknown names show their group as the role.
pub fn infra_presentation<'a>(name: &str, group: Option<&'a str>) -> (&'a str, &'a str) {
    match name {
        "Яндекс Метрика" => ("Яндекс", "Аналитика"),
        "Google Analytics 4" => ("Google", "Аналитика"),
        "CRM" => ("", "Работа с лидами"),
        "UTM-разметка" => ("", "Атрибуция"),
        "Коллтрекинг" => ("", "Аналитика звонков"),
        "Уведомления о заявках" => ("Email / Telegram", "Уведомления о лидах"),
        "Яндекс Вебмастер" => ("Яндекс", "SEO"),
        "Google Search Console" => ("Google", "SEO"),
        "Яндекс Директ" => ("Яндекс", "Рекламный кабинет"),
        "Google Ads" => ("Google", "Рекламный кабинет"),
        "VK Ads" => ("VK", "Рекламный кабинет"),
        "Meta Ads" => ("Meta", "Рекламный кабинет"),
        "Telegram Ads" => ("Telegram", "Рекламный кабинет"),
        _ => ("", group.unwrap_or("")),
    }
}

/// The block a default row is managed in («Источник»).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub gate: GateSlug,
    pub label: &'static str,
    /// Company-level tool; otherwise it belongs to a product plan.
    pub company: bool,
}

const fn gate2(label: &'static str) -> Option<Source> {
    Some(Source {
        gate: GateSlug::TrafficReadiness,
        label,
        company: true,
    })
}

const fn implementation(label: &'static str, company: bool) -> Option<Source> {
    Some(Source {
        gate: GateSlug::Implementation,
        label,
        company,
    })
}

/// Source of a default infrastructure row (custom rows have none).
pub fn infra_source(name: &str) -> Option<Source> {
    match name {
        "Яндекс Метрика" => gate2("Яндекс Метрика · счётчик проекта"),
        "Google Analytics 4" => gate2("Google Analytics 4"),
        "CRM" => gate2("Приём заявок · Компания"),
        "UTM-разметка" => gate2("UTM-разметка"),
        "Коллтрекинг" => gate2("Коллтрекинг"),
        "Уведомления о заявках" => gate2("Email-уведомления"),
        "Яндекс Вебмастер" => gate2("Яндекс Вебмастер"),
        "Google Search Console" => gate2("Google Search Console"),
        "Яндекс Директ" => gate2("Яндекс Директ · рекламный кабинет"),
        "Google Ads" => gate2("Google Ads · рекламный кабинет"),
        "VK Ads" => gate2("VK Ads · рекламный кабинет"),
        "Meta Ads" => gate2("Meta Ads · рекламный кабинет"),
        "Telegram Ads" => gate2("Telegram Ads · рекламный кабинет"),
        _ => None,
    }
}

/// Source of a default channel row by platform and type.
pub fn channel_source(platform: &str, kind: &str) -> Option<Source> {
    match (platform, kind) {
        ("Яндекс Директ", "Поиск") => {
            implementation("Яндекс Директ · Поиск", false)
        }
        ("Яндекс Директ", "РСЯ") => implementation("Яндекс Директ · РСЯ", false),
        ("Яндекс Директ", "Мастер кампаний") => {
            implementation("Яндекс Директ · Мастер кампаний", false)
        }
        ("VK Ads", "Таргет") => implementation("VK Реклама · Таргет", false),
        ("Яндекс Карты", "Карточка организации") => {
            implementation("Яндекс Карты · карточка организации", true)
        }
        ("Google Business Profile", "Карточка организации") => {
            implementation("Google Business Profile · карточка организации", true)
        }
        _ => None,
    }
}

/// Lower case, every run of non-letters/digits → one space, trimmed.
fn normalize(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.trim().to_owned()
}

fn is_email(n: &str) -> bool {
    let mailing = |s: &str| s == "рассылка" || s == "рассылки";
    if matches!(n, "unisender" | "mailchimp") {
        return true;
    }
    if n.strip_prefix("crm ").is_some_and(mailing) || n.strip_suffix(" email").is_some_and(mailing)
    {
        return true;
    }
    let Some(rest) = n.strip_prefix("e mail").or_else(|| n.strip_prefix("email")) else {
        return false;
    };
    if rest.is_empty() || rest == " crm" {
        return true;
    }
    let Some(rest) = rest.strip_prefix(' ') else {
        return false;
    };
    let rest = rest
        .strip_prefix("crm ")
        .or_else(|| rest.strip_prefix("мессенджер "))
        .unwrap_or(rest);
    mailing(rest.strip_suffix(" после покупки").unwrap_or(rest))
}

/// Tool aliases, tried in order.
const ALIASES: &[(&str, &[&str])] = &[
    ("google", &["google", "гугл"]),
    (
        "google_analytics",
        &[
            "google analytics",
            "google analytics 4",
            "ga4",
            "company ga4",
        ],
    ),
    (
        "google_organic",
        &[
            "google search console",
            "google organic",
            "google search",
            "gsc",
            "company gsc",
        ],
    ),
    ("google_ads", &["google ads", "company google ads"]),
    ("google_display", &["google display", "google ads display"]),
    ("google_search", &["google ads search"]),
    (
        "google_business",
        &[
            "google business",
            "google business profile",
            "google organization",
            "карточка google",
        ],
    ),
    (
        "youtube_content",
        &[
            "youtube",
            "youtube content",
            "youtube shorts",
            "youtube shorts pre roll",
        ],
    ),
    ("youtube_video", &["youtube video", "youtube ads"]),
    ("meta", &["meta"]),
    ("meta_ads", &["meta ads", "facebook ads", "instagram ads"]),
    (
        "instagram_content",
        &[
            "instagram",
            "instagram content",
            "инстаграм",
            "instagram reels",
            "instagram stories",
        ],
    ),
    (
        "facebook_content",
        &["facebook", "facebook content", "фейсбук"],
    ),
    ("telegram", &["telegram", "телеграм"]),
    (
        "telegram_ads",
        &["telegram ads", "реклама telegram", "реклама в telegram"],
    ),
    (
        "telegram_seeding",
        &[
            "telegram seeding",
            "посевы telegram",
            "посевы телеграм",
            "посевы в telegram",
            "посевы в телеграм",
        ],
    ),
    (
        "telegram_content",
        &[
            "telegram content",
            "telegram канал",
            "канал telegram",
            "канал телеграм",
        ],
    ),
    ("email", &[]),
    (
        "abandoned_cart",
        &[
            "abandoned cart",
            "письма о брошенной корзине",
            "брошенная корзина",
        ],
    ),
    ("vk", &["vk", "вконтакте"]),
    (
        "vk_ads",
        &[
            "vk ads",
            "vk реклама",
            "vk target",
            "paid vk",
            "vk retargeting",
        ],
    ),
    ("vk_content", &["vk content"]),
    ("yandex_direct", &["yandex direct", "яндекс директ"]),
    (
        "yandex_search",
        &["yandex search", "директ поиск", "яндекс директ поиск"],
    ),
    (
        "yandex_rsya",
        &[
            "yandex rsya",
            "rsya",
            "рся",
            "media yandex",
            "яндекс директ рся",
        ],
    ),
    ("master_campaign", &["master campaign", "мастер кампаний"]),
    ("yandex_metrika", &["yandex metrika", "яндекс метрика"]),
    ("yandex_organic", &["yandex organic", "яндекс вебмастер"]),
    (
        "yandex_business",
        &[
            "yandex business",
            "yandex organization",
            "яндекс карты",
            "яндекс бизнес",
        ],
    ),
];

/// A tool's canonical key: its alias, else its normalised name.
pub fn tool_key(raw: &str) -> String {
    let name = normalize(raw);
    ALIASES
        .iter()
        .find(|(key, names)| {
            if *key == "email" {
                is_email(&name)
            } else {
                names.contains(&name.as_str())
            }
        })
        .map_or(name, |(key, _)| (*key).to_owned())
}

/// The key of a tool given by its id: an id that is itself an alias key stays as it is (`google_search` is not
/// «google search» → `google_organic`), any other id goes through [`tool_key`].
pub fn id_key(id: &str) -> String {
    if ALIASES.iter().any(|(key, _)| *key == id) {
        id.to_owned()
    } else {
        tool_key(id)
    }
}

/// A channel row's tool key from its platform and type.
pub fn channel_key(row: &ChannelRow) -> String {
    let platform = tool_key(&row.platform);
    let kind = tool_key(&row.kind);
    if platform == "google_ads" && (kind == "search" || kind == "display") {
        return format!("google_{kind}");
    }
    if platform == "yandex_direct" {
        if kind == "поиск" {
            return "yandex_search".to_owned();
        }
        if kind == "yandex_rsya" || kind == "master_campaign" {
            return kind;
        }
    }
    if platform == "telegram" && !kind.is_empty() && kind != platform {
        return if kind.contains("посев") && !kind.contains("контент") {
            "telegram_seeding"
        } else {
            "telegram_content"
        }
        .to_owned();
    }
    if platform == "vk" && kind == "контент" {
        return "vk_content".to_owned();
    }
    if !platform.is_empty() {
        platform
    } else if !kind.is_empty() {
        kind
    } else {
        tool_key(&row.channel)
    }
}

struct Family {
    id: &'static str,
    tools: &'static [&'static str],
    anchors: &'static [&'static str],
}

const FAMILIES: [Family; 5] = [
    Family {
        id: "google",
        tools: &[
            "google_analytics",
            "google_organic",
            "google_ads",
            "google_search",
            "google_display",
            "google_business",
            "youtube_content",
            "youtube_video",
        ],
        anchors: &["google_analytics", "google_organic", "google_ads"],
    },
    Family {
        id: "meta",
        tools: &["meta_ads", "instagram_content", "facebook_content"],
        anchors: &["meta_ads"],
    },
    Family {
        id: "telegram",
        tools: &["telegram_ads", "telegram_seeding", "telegram_content"],
        anchors: &["telegram_ads"],
    },
    Family {
        id: "vk",
        tools: &["vk_ads", "vk_content"],
        anchors: &[],
    },
    Family {
        id: "email",
        tools: &["abandoned_cart"],
        anchors: &[],
    },
];

const PARENTS: [(&str, &str); 5] = [
    ("google_search", "google_ads"),
    ("google_display", "google_ads"),
    ("yandex_search", "yandex_direct"),
    ("yandex_rsya", "yandex_direct"),
    ("master_campaign", "yandex_direct"),
];

fn parent(tool: &str) -> Option<&'static str> {
    PARENTS.iter().find(|(t, _)| *t == tool).map(|(_, p)| *p)
}

/// Tools switched off for the project: «Не требуется» on a row, a whole family whose anchors are all off (a
/// working member stays), email when two of Google/Meta/Telegram are off and it was never decided, and every
/// child of a switched-off parent. Infrastructure decides over channels for the same tool; a working duplicate
/// wins within one table.
pub fn disabled_tools(infra: &[InfraRow], channels: &[ChannelRow]) -> BTreeSet<String> {
    let mut decisions: BTreeMap<String, ToolStatus> = BTreeMap::new();
    let mut working: BTreeSet<String> = BTreeSet::new();
    let tables: [Vec<(String, Option<ToolStatus>)>; 2] = [
        channels
            .iter()
            .map(|r| (channel_key(r), r.status))
            .collect(),
        infra
            .iter()
            .map(|r| (tool_key(&r.name), r.status))
            .collect(),
    ];
    for rows in tables {
        let mut source: BTreeMap<String, ToolStatus> = BTreeMap::new();
        for (id, status) in rows {
            let Some(status) = status else { continue };
            if id.is_empty() {
                continue;
            }
            if status == ToolStatus::Works {
                working.insert(id.clone());
            }
            if source.get(&id) == Some(&ToolStatus::Works) {
                continue;
            }
            if !source.contains_key(&id)
                || matches!(status, ToolStatus::Works | ToolStatus::NotNeeded)
            {
                source.insert(id, status);
            }
        }
        decisions.extend(source);
    }
    let mut disabled: BTreeSet<String> = decisions
        .iter()
        .filter(|(_, s)| **s == ToolStatus::NotNeeded)
        .map(|(id, _)| id.clone())
        .collect();
    let used = |tool: &str| {
        matches!(
            decisions.get(tool),
            Some(ToolStatus::Works | ToolStatus::NeedsImprovement | ToolStatus::Broken)
        )
    };
    for f in &FAMILIES {
        if decisions.contains_key(f.id)
            || f.anchors.is_empty()
            || !f.anchors.iter().all(|a| disabled.contains(*a))
        {
            continue;
        }
        for tool in f.tools {
            if !working.contains(*tool) || parent(tool).is_some_and(|p| disabled.contains(p)) {
                disabled.insert((*tool).to_owned());
            }
        }
        if f.tools.iter().all(|t| disabled.contains(*t)) {
            disabled.insert(f.id.to_owned());
        }
    }
    let excluded = ["google", "meta", "telegram"]
        .iter()
        .filter(|p| disabled.contains(**p))
        .count();
    if excluded >= 2 && !decisions.contains_key("email") {
        disabled.insert("email".to_owned());
    }
    for f in &FAMILIES {
        if disabled.contains(f.id) {
            for tool in f.tools {
                if *tool != "abandoned_cart" || !used(tool) {
                    disabled.insert((*tool).to_owned());
                }
            }
        }
    }
    for (tool, parent) in PARENTS {
        if disabled.contains(parent) {
            disabled.insert(tool.to_owned());
        }
    }
    disabled
}

pub fn infra_visible(row: &InfraRow, disabled: &BTreeSet<String>) -> bool {
    row.status != Some(ToolStatus::NotNeeded) && !disabled.contains(&tool_key(&row.name))
}

pub fn channel_visible(row: &ChannelRow, disabled: &BTreeSet<String>) -> bool {
    row.status != Some(ToolStatus::NotNeeded) && !disabled.contains(&channel_key(row))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketing::{ChannelEntry, InfraEntry, channel_rows, infra_rows};

    fn infra_with(statuses: &[(&str, ToolStatus)]) -> Vec<InfraRow> {
        infra_rows(
            &statuses
                .iter()
                .map(|(key, s)| InfraEntry {
                    key: Some((*key).into()),
                    status: Some(*s),
                    ..Default::default()
                })
                .collect::<Vec<_>>(),
        )
    }

    /// «Текущее состояние маркетинговой системы · Компания» → «Таблицы»: keys.
    #[test]
    fn marketing_tables_keys() {
        let channels = channel_rows(&[]);
        let keys: Vec<String> = channels.iter().map(channel_key).collect();
        assert_eq!(
            keys,
            [
                "yandex_search",
                "yandex_rsya",
                "master_campaign",
                "google_search",
                "google_display",
                "vk_ads",
                "meta_ads",
                "telegram_ads",
                "seo",
                "yandex_business",
                "google_business",
                "vk_content",
                "telegram_content",
                "instagram_content",
                "youtube_content",
            ]
        );
        assert_eq!(tool_key("Google Analytics 4"), "google_analytics");
        assert_eq!(tool_key("Яндекс Вебмастер"), "yandex_organic");
        assert_eq!(tool_key("E-mail рассылка после покупки"), "email");
        assert_eq!(tool_key("Email CRM"), "email");
        assert_eq!(tool_key("Roistat"), "roistat");
        assert_eq!(
            infra_presentation("CRM", Some("x")),
            ("", "Работа с лидами")
        );
        assert_eq!(infra_presentation("Roistat", None), ("", ""));
        assert_eq!(
            channel_source("Яндекс Карты", "Карточка организации").map(|s| s.company),
            Some(true)
        );
    }

    /// «Текущее состояние маркетинговой системы · Компания» → «Таблицы»: visibility.
    #[test]
    fn marketing_tables_visibility() {
        let channels = channel_rows(&[]);
        let none = disabled_tools(&infra_rows(&[]), &channels);
        assert!(none.is_empty());

        // Яндекс Директ off hides its campaigns; the row itself goes to «Неиспользуемые».
        let infra = infra_with(&[("yandex-direct", ToolStatus::NotNeeded)]);
        let off = disabled_tools(&infra, &channels);
        assert!(!infra_visible(&infra[8], &off));
        assert!(!channel_visible(&channels[0], &off));
        assert!(!channel_visible(&channels[2], &off));
        assert!(channel_visible(&channels[3], &off));

        // All Google anchors off hide the family; a working member stays.
        let infra = infra_with(&[
            ("ga4", ToolStatus::NotNeeded),
            ("search-console", ToolStatus::NotNeeded),
            ("google-ads", ToolStatus::NotNeeded),
        ]);
        let mut channels = channel_rows(&[ChannelEntry {
            key: Some("youtube".into()),
            status: Some(ToolStatus::Works),
            ..Default::default()
        }]);
        let off = disabled_tools(&infra, &channels);
        assert!(!channel_visible(&channels[10], &off));
        assert!(!channel_visible(&channels[4], &off));
        assert!(channel_visible(&channels[14], &off));
        assert!(!off.contains("email"));

        // Two families off and email never decided → email off too.
        let mut infra = infra;
        infra.push(InfraRow {
            key: None,
            name: "Meta Ads".into(),
            hint: None,
            group: None,
            status: Some(ToolStatus::NotNeeded),
            comment: None,
        });
        channels[14].status = None;
        let off = disabled_tools(&infra, &channels);
        assert!(off.contains("google") && off.contains("meta") && off.contains("email"));
        assert!(!channel_visible(&channels[14], &off));
    }
}
