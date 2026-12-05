//! «Страница блога · Компания» of «Структура сайта — аудит» (docs/domain/01-gates-0-2.md «Страница блога · Компания»).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;
use crate::site_audit::PageNeeded;

/// Sections of the blog page, then the two settings sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BlogSection {
    Hero,
    Rubrics,
    Feed,
    Navigation,
    PageHeading,
    Seo,
}

impl BlogSection {
    pub const ALL: [BlogSection; 6] = [
        BlogSection::Hero,
        BlogSection::Rubrics,
        BlogSection::Feed,
        BlogSection::Navigation,
        BlogSection::PageHeading,
        BlogSection::Seo,
    ];
    /// The four page sections (the page status needs each ready).
    pub const PAGE: [BlogSection; 4] = [
        BlogSection::Hero,
        BlogSection::Rubrics,
        BlogSection::Feed,
        BlogSection::Navigation,
    ];
}

/// Texts of the page.
pub const TEXTS: [&str; 12] = [
    "h1",
    "summary",
    "breadcrumbs",
    "cover_url",
    "cover_alt",
    "cover_ratio",
    "feed_title",
    "page_title",
    "page_description",
    "seo_title",
    "seo_description",
    "seo_keywords",
];

/// Settings of the page (`guruBlogHubOptionsV2`) with their allowed values.
pub const OPTIONS: [(&str, &[&str]); 8] = [
    ("opt_cover", &["yes", "no"]),
    ("opt_breadcrumbs", &["yes", "no"]),
    ("opt_rubrics", &["yes", "no"]),
    ("opt_method", &["ix", "fd"]),
    ("opt_index_code", &["IX01", "IX02"]),
    ("opt_dates", &["yes", "no"]),
    ("opt_navigation", &["none", "more"]),
    ("opt_page_size", &["3", "6", "12"]),
];

/// A key the page accepts.
pub fn valid_key(key: &str) -> bool {
    TEXTS.contains(&key) || OPTIONS.iter().any(|(k, _)| *k == key)
}

/// `Err` with the message when a setting gets a value it does not have.
pub fn check_value(key: &str, value: &str) -> Result<(), &'static str> {
    match OPTIONS.iter().find(|(k, _)| *k == key) {
        Some((_, allowed)) if !allowed.contains(&value) => Err("Выберите значение из списка."),
        _ => Ok(()),
    }
}

/// «Способ вывода».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FeedMethod {
    /// «Список страниц · IX».
    Ix,
    /// «Потоки и CMS · FD101N».
    Fd,
}

/// The page settings as legacy reads them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct BlogOptions {
    /// «Обложка»; until chosen, on when a cover link exists.
    pub cover: bool,
    /// «Хлебные крошки»; until chosen, on when the path is filled.
    pub breadcrumbs: bool,
    pub rubrics: bool,
    pub method: FeedMethod,
    /// «Компонент списка»: IX01 / IX02.
    pub index_code: String,
    pub dates: bool,
    /// «Показать ещё · IX» (never with FD).
    pub navigation: bool,
    /// «Публикаций за один раз».
    pub page_size: u32,
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

pub fn options(fields: &BTreeMap<String, String>) -> BlogOptions {
    let get = |k: &str| fields.get(k).map(String::as_str);
    let has = |k: &str| get(k).is_some_and(filled);
    let yes_or = |k: &str, default: bool| get(k).map_or(default, |v| v == "yes");
    let method = if get("opt_method") == Some("fd") {
        FeedMethod::Fd
    } else {
        FeedMethod::Ix
    };
    BlogOptions {
        cover: yes_or("opt_cover", has("cover_url")),
        breadcrumbs: yes_or("opt_breadcrumbs", has("breadcrumbs")),
        rubrics: get("opt_rubrics") == Some("yes"),
        method,
        index_code: if get("opt_index_code") == Some("IX02") {
            "IX02"
        } else {
            "IX01"
        }
        .to_owned(),
        dates: get("opt_dates") == Some("yes"),
        navigation: get("opt_navigation") == Some("more") && method == FeedMethod::Ix,
        page_size: get("opt_page_size")
            .and_then(|v| v.parse().ok())
            .unwrap_or(6)
            .clamp(1, 50),
    }
}

/// A publication of the feed (articles come with Gate 3 «Блог»).
#[derive(Debug, Clone, Default)]
pub struct Article {
    pub title: String,
    pub summary: String,
    pub image: String,
    pub url: String,
    pub date: String,
    pub rubric: String,
}

fn by_checks(checks: &[bool]) -> BlockStatus {
    if !checks.is_empty() && checks.iter().all(|c| *c) {
        BlockStatus::Ready
    } else if checks.iter().any(|c| *c) {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

/// docs «Страница блога · section status». A switched-off block is ready (pill «Не нужна»).
pub fn section_status(
    section: BlogSection,
    fields: &BTreeMap<String, String>,
    articles: &[Article],
) -> BlockStatus {
    let o = options(fields);
    let has = |k: &str| fields.get(k).is_some_and(|v| filled(v));
    // Only publications with a public link count.
    let live: Vec<&Article> = articles.iter().filter(|a| filled(&a.url)).collect();
    match section {
        BlogSection::Hero => {
            let mut checks = vec![has("h1"), has("summary")];
            if o.cover {
                checks.push(has("cover_url"));
            }
            if o.breadcrumbs {
                checks.push(has("breadcrumbs"));
            }
            by_checks(&checks)
        }
        BlogSection::Rubrics if !o.rubrics => BlockStatus::Ready,
        BlogSection::Rubrics => by_checks(&[live.iter().any(|a| filled(&a.rubric))]),
        BlogSection::Navigation if !o.navigation => BlockStatus::Ready,
        BlogSection::Navigation => by_checks(&[!live.is_empty()]),
        BlogSection::Feed => {
            let mut checks = vec![has("feed_title"), !live.is_empty()];
            for a in &live {
                checks.extend([
                    filled(&a.title),
                    filled(&a.summary),
                    filled(&a.image),
                    filled(&a.url),
                ]);
                if o.dates {
                    checks.push(filled(&a.date));
                }
            }
            by_checks(&checks)
        }
        BlogSection::PageHeading => by_checks(&[has("page_title"), has("page_description")]),
        BlogSection::Seo => by_checks(&[
            has("seo_title"),
            has("seo_description"),
            has("seo_keywords"),
        ]),
    }
}

/// True when the section is switched off («Не используется»).
pub fn section_off(section: BlogSection, fields: &BTreeMap<String, String>) -> bool {
    let o = options(fields);
    (section == BlogSection::Rubrics && !o.rubrics)
        || (section == BlogSection::Navigation && !o.navigation)
}

/// docs «Страница блога · page status»: ready with a URL, every page section and SEO ready (no CWV here);
/// else «В работе» once anything is filled.
pub fn page_status(
    needed: PageNeeded,
    url: &str,
    fields: &BTreeMap<String, String>,
    articles: &[Article],
) -> BlockStatus {
    match needed {
        PageNeeded::NotNeeded => return BlockStatus::NotRequired,
        PageNeeded::Undecided => return BlockStatus::InProgress,
        PageNeeded::Needed => {}
    }
    let content = BlogSection::PAGE
        .iter()
        .all(|s| section_status(*s, fields, articles) == BlockStatus::Ready);
    if content
        && filled(url)
        && section_status(BlogSection::Seo, fields, articles) == BlockStatus::Ready
    {
        BlockStatus::Ready
    } else if fields.values().any(|v| filled(v)) {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }

    #[test]
    fn site_audit_blog_options() {
        let o = options(&map(&[]));
        assert!(!o.cover && !o.breadcrumbs && !o.rubrics && !o.navigation);
        assert_eq!(
            (o.method, o.index_code.as_str(), o.page_size),
            (FeedMethod::Ix, "IX01", 6)
        );
        assert!(options(&map(&[("cover_url", "https://a.ru/c.png")])).cover);
        assert!(!options(&map(&[("cover_url", "x"), ("opt_cover", "no")])).cover);
        assert!(!options(&map(&[("opt_navigation", "more"), ("opt_method", "fd")])).navigation);
        assert!(check_value("opt_page_size", "7").is_err());
        assert!(check_value("h1", "anything").is_ok());
        assert!(valid_key("opt_dates") && !valid_key("nope"));
    }

    #[test]
    fn site_audit_blog_sections() {
        let f = map(&[("h1", "Блог")]);
        assert_eq!(
            section_status(BlogSection::Hero, &f, &[]),
            BlockStatus::InProgress
        );
        assert_eq!(
            section_status(BlogSection::Rubrics, &f, &[]),
            BlockStatus::Ready
        );
        assert_eq!(
            section_status(BlogSection::Navigation, &f, &[]),
            BlockStatus::Ready
        );
        assert_eq!(
            section_status(BlogSection::Feed, &f, &[]),
            BlockStatus::NotStarted
        );
        let on = map(&[("opt_rubrics", "yes"), ("feed_title", "Статьи")]);
        assert_eq!(
            section_status(BlogSection::Rubrics, &on, &[]),
            BlockStatus::NotStarted
        );
        // Without publications the feed is never ready.
        assert_eq!(
            section_status(BlogSection::Feed, &on, &[]),
            BlockStatus::InProgress
        );
        let a = Article {
            title: "t".into(),
            summary: "s".into(),
            image: "i".into(),
            url: "https://a.ru/x".into(),
            ..Default::default()
        };
        assert_eq!(
            section_status(BlogSection::Feed, &on, &[a]),
            BlockStatus::Ready
        );
    }

    #[test]
    fn site_audit_blog_page_status() {
        assert_eq!(
            page_status(PageNeeded::Needed, "", &map(&[]), &[]),
            BlockStatus::NotStarted
        );
        assert_eq!(
            page_status(PageNeeded::Needed, "", &map(&[("h1", "x")]), &[]),
            BlockStatus::InProgress
        );
        assert_eq!(
            page_status(PageNeeded::Undecided, "", &map(&[]), &[]),
            BlockStatus::InProgress
        );
    }
}
