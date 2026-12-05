//! Gate 0 «Текущее состояние маркетинговой системы · Компания»: «Инфраструктура» and «Каналы»
//! (docs/domain/01-gates-0-2.md).

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const NAME_MAX_CHARS: usize = 200;
pub const COMMENT_MAX_CHARS: usize = 500;
/// Custom rows per section.
pub const MAX_CUSTOM_ROWS: usize = 30;

/// Row status (`GURU_STATUS_OPTIONS`). Empty means «Выбрать».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolStatus {
    Works,
    NeedsImprovement,
    Broken,
    Missing,
    NotNeeded,
}

impl ToolStatus {
    /// «Не работает» and «Отсутствует» highlight the row.
    pub fn is_bad(self) -> bool {
        matches!(self, ToolStatus::Broken | ToolStatus::Missing)
    }
}

pub struct InfraDefault {
    pub key: &'static str,
    pub name: &'static str,
    pub hint: &'static str,
    pub group: &'static str,
}

pub struct ChannelDefault {
    pub key: &'static str,
    pub channel: &'static str,
    pub platform: &'static str,
    pub kind: &'static str,
    pub materials: &'static str,
}

const fn infra(
    key: &'static str,
    name: &'static str,
    hint: &'static str,
    group: &'static str,
) -> InfraDefault {
    InfraDefault {
        key,
        name,
        hint,
        group,
    }
}

const fn channel(
    key: &'static str,
    channel: &'static str,
    platform: &'static str,
    kind: &'static str,
    materials: &'static str,
) -> ChannelDefault {
    ChannelDefault {
        key,
        channel,
        platform,
        kind,
        materials,
    }
}

pub const INFRA_DEFAULTS: [InfraDefault; 13] = [
    infra(
        "yandex-metrika",
        "Яндекс Метрика",
        "счётчик установлен, цели настроены, вебвизор включён",
        "Аналитика",
    ),
    infra(
        "ga4",
        "Google Analytics 4",
        "счётчик установлен, конверсии настроены",
        "Аналитика",
    ),
    infra(
        "crm",
        "CRM",
        "подключена, воронка настроена, лиды фиксируются",
        "Лиды и коммуникации",
    ),
    infra(
        "utm",
        "UTM-разметка",
        "шаблон UTM зафиксирован, все ссылки размечены",
        "Лиды и коммуникации",
    ),
    infra(
        "calltracking",
        "Коллтрекинг",
        "номера подменяются, звонки фиксируются в аналитике",
        "Лиды и коммуникации",
    ),
    infra(
        "lead-notifications",
        "Уведомления о заявках",
        "Email / Telegram уведомления приходят мгновенно",
        "Лиды и коммуникации",
    ),
    infra(
        "yandex-webmaster",
        "Яндекс Вебмастер",
        "сайт подтверждён, sitemap отправлен, ошибки проверены",
        "SEO-инфраструктура",
    ),
    infra(
        "search-console",
        "Google Search Console",
        "сайт подтверждён, sitemap отправлен, индексация проверена",
        "SEO-инфраструктура",
    ),
    infra(
        "yandex-direct",
        "Яндекс Директ",
        "аккаунт создан, доступы выданы, счёт пополнен",
        "Рекламные кабинеты",
    ),
    infra(
        "google-ads",
        "Google Ads",
        "аккаунт создан, доступы выданы",
        "Рекламные кабинеты",
    ),
    infra(
        "vk-ads",
        "VK Ads",
        "аккаунт создан, пиксель установлен",
        "Рекламные кабинеты",
    ),
    infra(
        "meta-ads",
        "Meta Ads",
        "аккаунт создан, пиксель установлен",
        "Рекламные кабинеты",
    ),
    infra(
        "telegram-ads",
        "Telegram Ads",
        "аккаунт создан, пополнен",
        "Рекламные кабинеты",
    ),
];

pub const CHANNEL_DEFAULTS: [ChannelDefault; 15] = [
    channel(
        "direct-search",
        "Платная реклама",
        "Яндекс Директ",
        "Поиск",
        "объявления, быстрые ссылки, уточнения",
    ),
    channel(
        "direct-rsya",
        "Платная реклама",
        "Яндекс Директ",
        "РСЯ",
        "баннеры, объявления, видео",
    ),
    channel(
        "direct-master",
        "Платная реклама",
        "Яндекс Директ",
        "Мастер кампаний",
        "объявления, изображения",
    ),
    channel(
        "google-search",
        "Платная реклама",
        "Google Ads",
        "Search",
        "RSA, keywords",
    ),
    channel(
        "google-display",
        "Платная реклама",
        "Google Ads",
        "Display",
        "баннеры, responsive ads",
    ),
    channel(
        "vk-target",
        "Платная реклама",
        "VK Ads",
        "Таргет",
        "посты, баннеры, видео",
    ),
    channel(
        "meta-feed",
        "Платная реклама",
        "Meta Ads",
        "Feed / Reels",
        "баннеры, видео, карусель",
    ),
    channel(
        "telegram-ads",
        "Платная реклама",
        "Telegram Ads",
        "Посевы / Ads",
        "текст, баннер",
    ),
    channel(
        "seo",
        "Органика",
        "SEO",
        "Страницы сайта",
        "title, description, H1, тексты",
    ),
    channel(
        "yandex-maps",
        "Геосервисы",
        "Яндекс Карты",
        "Карточка организации",
        "фото, отзывы, описание, акции",
    ),
    channel(
        "google-business",
        "Геосервисы",
        "Google Business Profile",
        "Карточка организации",
        "фото, отзывы, описание",
    ),
    channel("vk", "SMM", "VK", "Контент", "посты, баннеры, видео"),
    channel(
        "telegram",
        "SMM",
        "Telegram",
        "Контент / посевы",
        "посты, баннеры",
    ),
    channel(
        "instagram",
        "SMM",
        "Instagram",
        "Reels / Stories",
        "видео, баннеры",
    ),
    channel("youtube", "SMM", "YouTube", "Shorts / Pre-roll", "видео"),
];

/// One stored infrastructure row: a default (`key`, status and comment only) or a custom one (`name`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfraEntry {
    pub key: Option<String>,
    pub name: Option<String>,
    pub status: Option<ToolStatus>,
    pub comment: Option<String>,
}

/// One stored channel row: a default (`key`, status only) or a custom one (all texts).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelEntry {
    pub key: Option<String>,
    pub channel: Option<String>,
    pub platform: Option<String>,
    pub kind: Option<String>,
    pub materials: Option<String>,
    pub status: Option<ToolStatus>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum MarketingError {
    #[error("{field}: {error}")]
    Text {
        field: &'static str,
        error: TextError,
    },
    #[error("unknown default row {0}")]
    UnknownKey(String),
    #[error("too many custom rows")]
    TooManyRows(&'static str),
}

fn text_field(
    field: &'static str,
    v: Option<&str>,
    max: usize,
) -> Result<Option<String>, MarketingError> {
    text::optional_text(v, max).map_err(|error| MarketingError::Text { field, error })
}

/// Trim texts; default rows keep only status/comment; a custom infra row needs a name.
/// Duplicate default keys keep the last one.
pub fn validate(
    infra: Vec<InfraEntry>,
    channels: Vec<ChannelEntry>,
) -> Result<(Vec<InfraEntry>, Vec<ChannelEntry>), MarketingError> {
    let mut infra_out: Vec<InfraEntry> = Vec::new();
    for e in infra {
        let comment = text_field("comment", e.comment.as_deref(), COMMENT_MAX_CHARS)?;
        match e.key {
            Some(key) => {
                if !INFRA_DEFAULTS.iter().any(|d| d.key == key) {
                    return Err(MarketingError::UnknownKey(key));
                }
                infra_out.retain(|x| x.key.as_deref() != Some(key.as_str()));
                infra_out.push(InfraEntry {
                    key: Some(key),
                    name: None,
                    status: e.status,
                    comment,
                });
            }
            None => {
                let name = text::name(e.name.as_deref().unwrap_or(""), NAME_MAX_CHARS).map_err(
                    |error| MarketingError::Text {
                        field: "name",
                        error,
                    },
                )?;
                infra_out.push(InfraEntry {
                    key: None,
                    name: Some(name),
                    status: e.status,
                    comment,
                });
            }
        }
    }
    let mut channels_out: Vec<ChannelEntry> = Vec::new();
    for e in channels {
        match e.key {
            Some(key) => {
                if !CHANNEL_DEFAULTS.iter().any(|d| d.key == key) {
                    return Err(MarketingError::UnknownKey(key));
                }
                channels_out.retain(|x| x.key.as_deref() != Some(key.as_str()));
                channels_out.push(ChannelEntry {
                    key: Some(key),
                    status: e.status,
                    ..Default::default()
                });
            }
            None => channels_out.push(ChannelEntry {
                key: None,
                channel: text_field("channel", e.channel.as_deref(), NAME_MAX_CHARS)?,
                platform: text_field("platform", e.platform.as_deref(), NAME_MAX_CHARS)?,
                kind: text_field("kind", e.kind.as_deref(), NAME_MAX_CHARS)?,
                materials: text_field("materials", e.materials.as_deref(), COMMENT_MAX_CHARS)?,
                status: e.status,
            }),
        }
    }
    if infra_out.iter().filter(|e| e.key.is_none()).count() > MAX_CUSTOM_ROWS {
        return Err(MarketingError::TooManyRows("infra"));
    }
    if channels_out.iter().filter(|e| e.key.is_none()).count() > MAX_CUSTOM_ROWS {
        return Err(MarketingError::TooManyRows("channels"));
    }
    Ok((infra_out, channels_out))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfraRow {
    /// `None` for a custom row.
    pub key: Option<&'static str>,
    pub name: String,
    pub hint: Option<&'static str>,
    pub group: Option<&'static str>,
    pub status: Option<ToolStatus>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelRow {
    pub key: Option<&'static str>,
    pub channel: String,
    pub platform: String,
    pub kind: String,
    pub materials: String,
    pub status: Option<ToolStatus>,
}

/// Every default row in order (with its stored status/comment), then the custom rows in stored order.
pub fn infra_rows(stored: &[InfraEntry]) -> Vec<InfraRow> {
    let mut rows: Vec<InfraRow> = INFRA_DEFAULTS
        .iter()
        .map(|d| {
            let s = stored.iter().find(|e| e.key.as_deref() == Some(d.key));
            InfraRow {
                key: Some(d.key),
                name: d.name.to_owned(),
                hint: Some(d.hint),
                group: Some(d.group),
                status: s.and_then(|e| e.status),
                comment: s.and_then(|e| e.comment.clone()),
            }
        })
        .collect();
    rows.extend(stored.iter().filter(|e| e.key.is_none()).map(|e| InfraRow {
        key: None,
        name: e.name.clone().unwrap_or_default(),
        hint: None,
        group: None,
        status: e.status,
        comment: e.comment.clone(),
    }));
    rows
}

pub fn channel_rows(stored: &[ChannelEntry]) -> Vec<ChannelRow> {
    let mut rows: Vec<ChannelRow> = CHANNEL_DEFAULTS
        .iter()
        .map(|d| ChannelRow {
            key: Some(d.key),
            channel: d.channel.to_owned(),
            platform: d.platform.to_owned(),
            kind: d.kind.to_owned(),
            materials: d.materials.to_owned(),
            status: stored
                .iter()
                .find(|e| e.key.as_deref() == Some(d.key))
                .and_then(|e| e.status),
        })
        .collect();
    rows.extend(
        stored
            .iter()
            .filter(|e| e.key.is_none())
            .map(|e| ChannelRow {
                key: None,
                channel: e.channel.clone().unwrap_or_default(),
                platform: e.platform.clone().unwrap_or_default(),
                kind: e.kind.clone().unwrap_or_default(),
                materials: e.materials.clone().unwrap_or_default(),
                status: e.status,
            }),
    );
    rows
}

/// Over every row's status and the «Платформа» readiness items (`platform::readiness`): none chosen → not started; all chosen (any value, «Не требуется» included) → ready;
/// otherwise in progress.
pub fn status(
    infra: &[InfraRow],
    channels: &[ChannelRow],
    platform: (usize, usize),
) -> BlockStatus {
    let (platform_filled, platform_total) = platform;
    let statuses: Vec<Option<ToolStatus>> = infra
        .iter()
        .map(|r| r.status)
        .chain(channels.iter().map(|r| r.status))
        .collect();
    let filled = statuses.iter().filter(|s| s.is_some()).count() + platform_filled;
    let total = statuses.len() + platform_total;
    if filled == 0 {
        BlockStatus::NotStarted
    } else if filled == total {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Текущее состояние маркетинговой системы · Компания»: rows.
    #[test]
    fn marketing_rows_merge_defaults_and_custom() {
        let infra = infra_rows(&[
            InfraEntry {
                key: Some("crm".into()),
                status: Some(ToolStatus::Broken),
                ..Default::default()
            },
            InfraEntry {
                name: Some("Roistat".into()),
                status: Some(ToolStatus::Works),
                ..Default::default()
            },
        ]);
        assert_eq!(infra.len(), 14);
        assert_eq!(infra[2].name, "CRM");
        assert!(infra[2].status.is_some_and(ToolStatus::is_bad));
        assert_eq!(infra[13].key, None);
        assert_eq!(infra[13].name, "Roistat");
        let channels = channel_rows(&[]);
        assert_eq!(channels.len(), 15);
        assert_eq!(channels[0].platform, "Яндекс Директ");
    }

    /// «Текущее состояние маркетинговой системы · Компания»: status.
    #[test]
    fn marketing_status() {
        let mut infra = infra_rows(&[]);
        let mut channels = channel_rows(&[]);
        assert_eq!(status(&infra, &channels, (0, 0)), BlockStatus::NotStarted);
        infra[0].status = Some(ToolStatus::Works);
        assert_eq!(status(&infra, &channels, (0, 0)), BlockStatus::InProgress);
        infra
            .iter_mut()
            .for_each(|r| r.status = Some(ToolStatus::NotNeeded));
        channels
            .iter_mut()
            .for_each(|r| r.status = Some(ToolStatus::Missing));
        assert_eq!(status(&infra, &channels, (0, 0)), BlockStatus::Ready);
        assert_eq!(status(&infra, &channels, (3, 4)), BlockStatus::InProgress);
        assert_eq!(
            status(&infra_rows(&[]), &channel_rows(&[]), (1, 4)),
            BlockStatus::InProgress
        );
    }

    /// «Текущее состояние маркетинговой системы · Компания»: validation.
    #[test]
    fn marketing_validation() {
        let (infra, channels) = validate(
            vec![
                InfraEntry {
                    key: Some("crm".into()),
                    name: Some("x".into()),
                    comment: Some("  ".into()),
                    ..Default::default()
                },
                InfraEntry {
                    name: Some("  Roistat  ".into()),
                    ..Default::default()
                },
            ],
            vec![ChannelEntry {
                platform: Some(" Дзен ".into()),
                ..Default::default()
            }],
        )
        .unwrap();
        assert_eq!(
            infra[0],
            InfraEntry {
                key: Some("crm".into()),
                ..Default::default()
            }
        );
        assert_eq!(infra[1].name.as_deref(), Some("Roistat"));
        assert_eq!(channels[0].platform.as_deref(), Some("Дзен"));
        assert!(matches!(
            validate(
                vec![InfraEntry {
                    key: Some("nope".into()),
                    ..Default::default()
                }],
                vec![]
            ),
            Err(MarketingError::UnknownKey(_))
        ));
        assert!(matches!(
            validate(vec![InfraEntry::default()], vec![]),
            Err(MarketingError::Text { field: "name", .. })
        ));
        let many = vec![
            InfraEntry {
                name: Some("x".into()),
                ..Default::default()
            };
            MAX_CUSTOM_ROWS + 1
        ];
        assert_eq!(
            validate(many, vec![]),
            Err(MarketingError::TooManyRows("infra"))
        );
    }
}
