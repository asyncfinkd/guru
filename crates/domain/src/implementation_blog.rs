//! Gate 3 «Реализация» · «Блог · Компания» (docs/domain/02-gates-3-5.md «Блог · Компания»): the blog articles of
//! the project, each edited as a page model (title, byline, cover, table of contents, text blocks, FAQ, author,
//! CTA, SEO settings) and linked to catalog products. The block status follows the articles' readiness.

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::gate0::BlockStatus;

/// A text field of an article (legacy `guruBlogPathsV1`, kind `planned`).
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogArticleField)]
pub enum ArticleField {
    /// «Главный заголовок статьи».
    Title,
    /// «Краткое описание статьи» (also the hub list text).
    Summary,
    /// «Вступление к статье».
    Introduction,
    /// «Сохранённый основной текст» (paragraphs, `##` / `###`, links, `![ALT](URL "Подпись")`).
    Body,
    CoverUrl,
    CoverAlt,
    CoverCaption,
    /// «Пропорции обложки: 16/9, 3/2, 4/3, 1/1».
    CoverRatio,
    AuthorName,
    AuthorRole,
    /// «Об авторе».
    AuthorCredentials,
    /// «Ссылка автора».
    AuthorSocialUrl,
    PublicationDate,
    UpdatedDate,
    /// «Время чтения, мин.».
    ReadingMinutes,
    /// «Главная → Блог → Статья».
    Breadcrumbs,
    /// «Текст CTA / кнопки».
    CtaText,
    CtaUrl,
    SeoTitle,
    SeoDescription,
    /// «Публичный URL».
    PublicUrl,
}

impl ArticleField {
    pub const ALL: [ArticleField; 21] = [
        ArticleField::Title,
        ArticleField::Summary,
        ArticleField::Introduction,
        ArticleField::Body,
        ArticleField::CoverUrl,
        ArticleField::CoverAlt,
        ArticleField::CoverCaption,
        ArticleField::CoverRatio,
        ArticleField::AuthorName,
        ArticleField::AuthorRole,
        ArticleField::AuthorCredentials,
        ArticleField::AuthorSocialUrl,
        ArticleField::PublicationDate,
        ArticleField::UpdatedDate,
        ArticleField::ReadingMinutes,
        ArticleField::Breadcrumbs,
        ArticleField::CtaText,
        ArticleField::CtaUrl,
        ArticleField::SeoTitle,
        ArticleField::SeoDescription,
        ArticleField::PublicUrl,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ArticleField::Title => "title",
            ArticleField::Summary => "summary",
            ArticleField::Introduction => "introduction",
            ArticleField::Body => "body",
            ArticleField::CoverUrl => "cover_url",
            ArticleField::CoverAlt => "cover_alt",
            ArticleField::CoverCaption => "cover_caption",
            ArticleField::CoverRatio => "cover_ratio",
            ArticleField::AuthorName => "author_name",
            ArticleField::AuthorRole => "author_role",
            ArticleField::AuthorCredentials => "author_credentials",
            ArticleField::AuthorSocialUrl => "author_social_url",
            ArticleField::PublicationDate => "publication_date",
            ArticleField::UpdatedDate => "updated_date",
            ArticleField::ReadingMinutes => "reading_minutes",
            ArticleField::Breadcrumbs => "breadcrumbs",
            ArticleField::CtaText => "cta_text",
            ArticleField::CtaUrl => "cta_url",
            ArticleField::SeoTitle => "seo_title",
            ArticleField::SeoDescription => "seo_description",
            ArticleField::PublicUrl => "public_url",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.key() == s)
    }

    /// The longest value accepted: the saved main text is long, every other field is a line or a short text.
    pub fn max_chars(self) -> usize {
        match self {
            ArticleField::Body => BODY_MAX,
            _ => FIELD_MAX,
        }
    }
}

pub const FIELD_MAX: usize = 10_000;
pub const BODY_MAX: usize = 200_000;
/// The cover ratios the page model knows; anything else shows as 16/9.
pub const RATIOS: [&str; 4] = ["16/9", "3/2", "4/3", "1/1"];

/// A visual block added under the saved text («+ Абзац», «+ H2», «+ H3», «+ Фотография»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogBlockKind)]
pub enum BlockKind {
    Paragraph,
    H2,
    H3,
    Image,
}

impl BlockKind {
    pub fn key(self) -> &'static str {
        match self {
            BlockKind::Paragraph => "paragraph",
            BlockKind::H2 => "h2",
            BlockKind::H3 => "h3",
            BlockKind::Image => "image",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Paragraph, Self::H2, Self::H3, Self::Image]
            .into_iter()
            .find(|k| k.key() == s)
    }
}

/// A text of a visual block: `text` for paragraphs and headings, `src` / `alt` / `caption` for photos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogBlockField)]
pub enum BlockField {
    Text,
    Src,
    Alt,
    Caption,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub id: Uuid,
    pub kind: BlockKind,
    pub text: String,
    pub src: String,
    pub alt: String,
    pub caption: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = BlogFaqItem)]
pub struct FaqItem {
    pub question: String,
    pub answer: String,
}

/// Part of a FAQ entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogFaqPart)]
pub enum FaqPart {
    Question,
    Answer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogMoveDirection)]
pub enum Direction {
    Up,
    Down,
}

/// One article. A new article has one empty table-of-contents entry and one empty FAQ entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub id: Uuid,
    pub fields: std::collections::BTreeMap<ArticleField, String>,
    /// Never empty.
    pub toc: Vec<String>,
    /// Never empty.
    pub faq: Vec<FaqItem>,
    pub blocks: Vec<Block>,
    /// Linked catalog products, in link order.
    pub products: Vec<Uuid>,
}

impl Article {
    /// «+ Добавить статью».
    pub fn new(id: Uuid) -> Self {
        Article {
            id,
            fields: Default::default(),
            toc: vec![String::new()],
            faq: vec![FaqItem::default()],
            blocks: Vec::new(),
            products: Vec::new(),
        }
    }

    pub fn get(&self, field: ArticleField) -> &str {
        self.fields.get(&field).map(String::as_str).unwrap_or("")
    }
}

/// One change of an article.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, utoipa::ToSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
#[schema(as = BlogEdit)]
pub enum Edit {
    /// A text field; stored as typed.
    Field { field: ArticleField, value: String },
    /// «+ Раздел оглавления».
    AddToc,
    /// «Раздел статьи».
    Toc { index: usize, value: String },
    /// «Удалить раздел» (not the last one).
    RemoveToc { index: usize },
    /// «+ Вопрос FAQ».
    AddFaq,
    /// «Вопрос» / «Ответ».
    Faq {
        index: usize,
        part: FaqPart,
        value: String,
    },
    /// «Удалить вопрос» (not the last one).
    RemoveFaq { index: usize },
    /// «+ Абзац» / «+ H2» / «+ H3» / «+ Фотография»: appended at the end.
    AddBlock { kind: BlockKind },
    /// A text of a visual block.
    Block {
        block: Uuid,
        field: BlockField,
        value: String,
    },
    /// «↑» / «↓».
    MoveBlock { block: Uuid, direction: Direction },
    /// «Удалить блок».
    RemoveBlock { block: Uuid },
    /// «Связанные товары и услуги»: tick or untick a catalog product.
    Product { product: Uuid, linked: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BlogError {
    #[error("the value is too long")]
    TooLong,
    #[error("unknown entry")]
    UnknownEntry,
    #[error("the last entry cannot be removed")]
    LastEntry,
    #[error("unknown block")]
    UnknownBlock,
    #[error("this field does not belong to the block")]
    WrongBlockField,
    #[error("the block cannot move further")]
    CannotMove,
}

fn checked(value: &str, max: usize) -> Result<String, BlogError> {
    if value.chars().count() > max {
        return Err(BlogError::TooLong);
    }
    Ok(value.to_owned())
}

/// docs «Блог · Компания · Editing»: applies one change. `fresh` is the id a new block gets. Linking a product
/// already linked (or unlinking one that is not) changes nothing; the caller checks the product exists.
pub fn apply(article: &Article, edit: &Edit, fresh: Uuid) -> Result<Article, BlogError> {
    let mut next = article.clone();
    match edit {
        Edit::Field { field, value } => {
            let value = checked(value, field.max_chars())?;
            if value.is_empty() {
                next.fields.remove(field);
            } else {
                next.fields.insert(*field, value);
            }
        }
        Edit::AddToc => next.toc.push(String::new()),
        Edit::Toc { index, value } => {
            *next.toc.get_mut(*index).ok_or(BlogError::UnknownEntry)? = checked(value, FIELD_MAX)?
        }
        Edit::RemoveToc { index } => {
            if *index >= next.toc.len() {
                return Err(BlogError::UnknownEntry);
            }
            if next.toc.len() <= 1 {
                return Err(BlogError::LastEntry);
            }
            next.toc.remove(*index);
        }
        Edit::AddFaq => next.faq.push(FaqItem::default()),
        Edit::Faq { index, part, value } => {
            let item = next.faq.get_mut(*index).ok_or(BlogError::UnknownEntry)?;
            let value = checked(value, FIELD_MAX)?;
            match part {
                FaqPart::Question => item.question = value,
                FaqPart::Answer => item.answer = value,
            }
        }
        Edit::RemoveFaq { index } => {
            if *index >= next.faq.len() {
                return Err(BlogError::UnknownEntry);
            }
            if next.faq.len() <= 1 {
                return Err(BlogError::LastEntry);
            }
            next.faq.remove(*index);
        }
        Edit::AddBlock { kind } => next.blocks.push(Block {
            id: fresh,
            kind: *kind,
            text: String::new(),
            src: String::new(),
            alt: String::new(),
            caption: String::new(),
        }),
        Edit::Block {
            block,
            field,
            value,
        } => {
            let b = next
                .blocks
                .iter_mut()
                .find(|b| b.id == *block)
                .ok_or(BlogError::UnknownBlock)?;
            let image = b.kind == BlockKind::Image;
            let value = checked(value, FIELD_MAX)?;
            match field {
                BlockField::Text if !image => b.text = value,
                BlockField::Src if image => b.src = value,
                BlockField::Alt if image => b.alt = value,
                BlockField::Caption if image => b.caption = value,
                _ => return Err(BlogError::WrongBlockField),
            }
        }
        Edit::MoveBlock { block, direction } => {
            let i = next
                .blocks
                .iter()
                .position(|b| b.id == *block)
                .ok_or(BlogError::UnknownBlock)?;
            let j = match direction {
                Direction::Up => i.checked_sub(1),
                Direction::Down => Some(i + 1).filter(|j| *j < next.blocks.len()),
            }
            .ok_or(BlogError::CannotMove)?;
            next.blocks.swap(i, j);
        }
        Edit::RemoveBlock { block } => {
            let i = next
                .blocks
                .iter()
                .position(|b| b.id == *block)
                .ok_or(BlogError::UnknownBlock)?;
            next.blocks.remove(i);
        }
        Edit::Product { product, linked } => {
            let has = next.products.contains(product);
            if *linked && !has {
                next.products.push(*product);
            } else if !*linked && has {
                next.products.retain(|p| p != product);
            }
        }
    }
    Ok(next)
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

/// docs «Блог · Компания · Status»: an article is ready with a title, a summary, a publication date, a reading
/// time, a filled table-of-contents entry, a FAQ entry with both question and answer, the author's name and role.
pub fn article_ready(a: &Article) -> bool {
    use ArticleField::*;
    [
        Title,
        Summary,
        PublicationDate,
        ReadingMinutes,
        AuthorName,
        AuthorRole,
    ]
    .into_iter()
    .all(|f| filled(a.get(f)))
        && a.toc.iter().any(|t| filled(t))
        && a.faq
            .iter()
            .any(|q| filled(&q.question) && filled(&q.answer))
}

/// docs «Блог · Компания · Status»: no articles → not started; every article ready → ready; else in progress.
pub fn status(articles: &[Article]) -> BlockStatus {
    if articles.is_empty() {
        BlockStatus::NotStarted
    } else if articles.iter().all(article_ready) {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// A link the page may open (legacy `guruBlogSafeLinkV1`): `#anchor`, or an http(s) URL without credentials
/// (normalised). Anything else → `None`.
pub fn safe_link(raw: &str) -> Option<String> {
    static ANCHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^#[\w-]+$").expect("anchor"));
    let value = raw.trim();
    if ANCHOR.is_match(value) {
        return Some(value.to_owned());
    }
    let url = url::Url::parse(value).ok()?;
    (matches!(url.scheme(), "http" | "https")
        && url.username().is_empty()
        && url.password().is_none())
    .then(|| url.to_string())
}

/// A `YYYY-MM-DD` value that names a real day (the page shows it as a long Russian date), else `None`.
pub fn day(raw: &str) -> Option<chrono::NaiveDate> {
    static ISO: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("iso"));
    ISO.is_match(raw)
        .then(|| chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").ok())
        .flatten()
}

/// The cover ratio the page uses: a known ratio, else 16/9.
pub fn ratio(raw: &str) -> &'static str {
    let v = raw.trim();
    RATIOS.into_iter().find(|r| *r == v).unwrap_or(RATIOS[0])
}

/// A run of text, optionally a link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = BlogSpan)]
pub struct Span {
    pub text: String,
    /// A safe link (`[label](url)` with an allowed URL); an unsafe link keeps only its label.
    pub href: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = BlogNodeKind)]
pub enum NodeKind {
    Paragraph,
    H2,
    H3,
    Figure,
}

/// One rendered piece of the saved main text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = BlogNode)]
pub struct Node {
    pub kind: NodeKind,
    /// Paragraphs and headings.
    pub spans: Vec<Span>,
    /// Figures: image link, ALT, caption.
    pub src: String,
    pub alt: String,
    pub caption: String,
}

fn spans(line: &str) -> Vec<Span> {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[([^\]\n]+)\]\(([^)\s]+)\)").expect("link"));
    let mut out = Vec::new();
    let mut last = 0;
    for m in LINK.captures_iter(line) {
        let whole = m.get(0).expect("match");
        if whole.start() > last {
            out.push(Span {
                text: line[last..whole.start()].to_owned(),
                href: None,
            });
        }
        out.push(Span {
            text: m[1].to_owned(),
            href: safe_link(&m[2]),
        });
        last = whole.end();
    }
    if last < line.len() {
        out.push(Span {
            text: line[last..].to_owned(),
            href: None,
        });
    }
    out
}

/// docs «Блог · Компания · Saved text»: blank lines split parts; a part that is exactly `![ALT](URL "Подпись")` is a
/// figure; otherwise each non-empty line is a paragraph, or a heading when it starts with `## ` / `### `.
pub fn body(raw: &str) -> Vec<Node> {
    static PARTS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\n\s*\n").expect("parts"));
    static IMAGE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"^!\[([^\]]*)\]\((\S+?)(?:\s+"([^"]*)")?\)$"#).expect("image")
    });
    static HEADING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(#{2,3})\s+(.+)$").expect("heading"));
    let raw = raw.replace("\r\n", "\n");
    if raw.trim().is_empty() {
        return Vec::new();
    }
    let node = |kind, spans| Node {
        kind,
        spans,
        src: String::new(),
        alt: String::new(),
        caption: String::new(),
    };
    let mut out = Vec::new();
    for part in PARTS.split(&raw) {
        if let Some(c) = IMAGE.captures(part.trim()) {
            out.push(Node {
                kind: NodeKind::Figure,
                spans: Vec::new(),
                src: c[2].to_owned(),
                alt: c[1].to_owned(),
                caption: c.get(3).map(|m| m.as_str().to_owned()).unwrap_or_default(),
            });
            continue;
        }
        for line in part.split('\n').filter(|l| filled(l)) {
            match HEADING.captures(line) {
                Some(h) => out.push(node(
                    if h[1].len() == 2 {
                        NodeKind::H2
                    } else {
                        NodeKind::H3
                    },
                    spans(&h[2]),
                )),
                None => out.push(node(NodeKind::Paragraph, spans(line))),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> Uuid {
        Uuid::from_u128(n)
    }

    fn ready_article() -> Article {
        let mut a = Article::new(id(1));
        for (f, v) in [
            (ArticleField::Title, "Как выбрать"),
            (ArticleField::Summary, "Коротко"),
            (ArticleField::PublicationDate, "2026-12-06"),
            (ArticleField::ReadingMinutes, "5"),
            (ArticleField::AuthorName, "Анна"),
            (ArticleField::AuthorRole, "Редактор"),
        ] {
            a.fields.insert(f, v.into());
        }
        a.toc = vec![String::new(), "Введение".into()];
        a.faq = vec![FaqItem {
            question: "Почему?".into(),
            answer: "Потому что".into(),
        }];
        a
    }

    #[test]
    fn blog_company_new_article_has_one_toc_and_faq_entry() {
        let a = Article::new(id(1));
        assert_eq!(a.toc, vec![String::new()]);
        assert_eq!(a.faq, vec![FaqItem::default()]);
        assert!(a.blocks.is_empty() && a.products.is_empty());
    }

    #[test]
    fn blog_company_status() {
        assert_eq!(status(&[]), BlockStatus::NotStarted);
        let ready = ready_article();
        assert!(article_ready(&ready));
        assert_eq!(status(std::slice::from_ref(&ready)), BlockStatus::Ready);
        assert_eq!(
            status(&[ready.clone(), Article::new(id(2))]),
            BlockStatus::InProgress
        );
        // Each check matters: blank (whitespace) values do not count.
        for f in [
            ArticleField::Title,
            ArticleField::Summary,
            ArticleField::PublicationDate,
            ArticleField::ReadingMinutes,
            ArticleField::AuthorName,
            ArticleField::AuthorRole,
        ] {
            let mut a = ready.clone();
            a.fields.insert(f, "  ".into());
            assert!(!article_ready(&a), "{f:?}");
        }
        let mut a = ready.clone();
        a.toc = vec![" ".into()];
        assert!(!article_ready(&a));
        let mut a = ready.clone();
        a.faq = vec![
            FaqItem {
                question: "Q".into(),
                answer: String::new(),
            },
            FaqItem {
                question: String::new(),
                answer: "A".into(),
            },
        ];
        assert!(!article_ready(&a));
        // Other fields are not checked.
        let mut a = ready;
        a.fields.insert(ArticleField::SeoTitle, String::new());
        assert!(article_ready(&a));
    }

    #[test]
    fn blog_company_editing_fields_and_lists() {
        let a = Article::new(id(1));
        let f = |field, value: &str| Edit::Field {
            field,
            value: value.into(),
        };
        let a = apply(&a, &f(ArticleField::Title, " Заголовок "), id(9)).unwrap();
        assert_eq!(a.get(ArticleField::Title), " Заголовок ");
        let cleared = apply(&a, &f(ArticleField::Title, ""), id(9)).unwrap();
        assert!(!cleared.fields.contains_key(&ArticleField::Title));
        assert_eq!(
            apply(
                &a,
                &f(ArticleField::Title, &"x".repeat(FIELD_MAX + 1)),
                id(9)
            ),
            Err(BlogError::TooLong)
        );
        assert!(
            apply(
                &a,
                &f(ArticleField::Body, &"x".repeat(FIELD_MAX + 1)),
                id(9)
            )
            .is_ok()
        );

        assert_eq!(
            apply(&a, &Edit::RemoveToc { index: 0 }, id(9)),
            Err(BlogError::LastEntry)
        );
        let a = apply(&a, &Edit::AddToc, id(9)).unwrap();
        let a = apply(
            &a,
            &Edit::Toc {
                index: 1,
                value: "Второй".into(),
            },
            id(9),
        )
        .unwrap();
        let a = apply(&a, &Edit::RemoveToc { index: 0 }, id(9)).unwrap();
        assert_eq!(a.toc, vec!["Второй".to_owned()]);
        assert_eq!(
            apply(&a, &Edit::RemoveToc { index: 3 }, id(9)),
            Err(BlogError::UnknownEntry)
        );

        assert_eq!(
            apply(&a, &Edit::RemoveFaq { index: 0 }, id(9)),
            Err(BlogError::LastEntry)
        );
        let a = apply(&a, &Edit::AddFaq, id(9)).unwrap();
        let a = apply(
            &a,
            &Edit::Faq {
                index: 1,
                part: FaqPart::Answer,
                value: "Ответ".into(),
            },
            id(9),
        )
        .unwrap();
        assert_eq!(a.faq[1].answer, "Ответ");
        let a = apply(&a, &Edit::RemoveFaq { index: 0 }, id(9)).unwrap();
        assert_eq!(a.faq.len(), 1);
    }

    #[test]
    fn blog_company_editing_blocks() {
        let a = Article::new(id(1));
        let a = apply(
            &a,
            &Edit::AddBlock {
                kind: BlockKind::Paragraph,
            },
            id(10),
        )
        .unwrap();
        let a = apply(
            &a,
            &Edit::AddBlock {
                kind: BlockKind::Image,
            },
            id(11),
        )
        .unwrap();
        let order = |a: &Article| a.blocks.iter().map(|b| b.id).collect::<Vec<_>>();
        assert_eq!(order(&a), vec![id(10), id(11)]);
        assert_eq!(
            apply(
                &a,
                &Edit::MoveBlock {
                    block: id(10),
                    direction: Direction::Up
                },
                id(0)
            ),
            Err(BlogError::CannotMove)
        );
        let moved = apply(
            &a,
            &Edit::MoveBlock {
                block: id(10),
                direction: Direction::Down,
            },
            id(0),
        )
        .unwrap();
        assert_eq!(order(&moved), vec![id(11), id(10)]);
        // Photos take src / alt / caption; text blocks take text.
        let text = |block, field| Edit::Block {
            block,
            field,
            value: "v".into(),
        };
        assert!(apply(&a, &text(id(11), BlockField::Src), id(0)).is_ok());
        assert_eq!(
            apply(&a, &text(id(11), BlockField::Text), id(0)),
            Err(BlogError::WrongBlockField)
        );
        assert_eq!(
            apply(&a, &text(id(10), BlockField::Caption), id(0)),
            Err(BlogError::WrongBlockField)
        );
        assert_eq!(
            apply(&a, &text(id(99), BlockField::Text), id(0)),
            Err(BlogError::UnknownBlock)
        );
        let removed = apply(&a, &Edit::RemoveBlock { block: id(10) }, id(0)).unwrap();
        assert_eq!(order(&removed), vec![id(11)]);
    }

    #[test]
    fn blog_company_editing_product_links() {
        let a = Article::new(id(1));
        let link = |linked| Edit::Product {
            product: id(5),
            linked,
        };
        let a = apply(&a, &link(true), id(0)).unwrap();
        let again = apply(&a, &link(true), id(0)).unwrap();
        assert_eq!(again.products, vec![id(5)]);
        let a = apply(&a, &link(false), id(0)).unwrap();
        assert!(a.products.is_empty());
    }

    #[test]
    fn blog_company_safe_links_and_dates() {
        assert_eq!(safe_link("#faq").as_deref(), Some("#faq"));
        assert_eq!(
            safe_link(" https://example.com ").as_deref(),
            Some("https://example.com/")
        );
        assert_eq!(safe_link("javascript:alert(1)"), None);
        assert_eq!(safe_link("https://u:p@example.com"), None);
        assert_eq!(safe_link("example.com"), None);
        assert_eq!(
            day("2026-02-28"),
            chrono::NaiveDate::from_ymd_opt(2026, 2, 28)
        );
        assert_eq!(day("2026-02-30"), None);
        assert_eq!(day("06.12.2026"), None);
        assert_eq!(ratio("4/3"), "4/3");
        assert_eq!(ratio("2/1"), "16/9");
    }

    #[test]
    fn blog_company_saved_text() {
        assert!(body("  \n ").is_empty());
        let nodes = body(
            "## Раздел\nТекст со [ссылкой](https://example.com) и [плохой](javascript:x)\n\n![Фото](https://img.example/a.png \"Подпись\")\n\n### Подраздел",
        );
        let kinds: Vec<NodeKind> = nodes.iter().map(|n| n.kind).collect();
        assert_eq!(
            kinds,
            vec![
                NodeKind::H2,
                NodeKind::Paragraph,
                NodeKind::Figure,
                NodeKind::H3
            ]
        );
        assert_eq!(nodes[0].spans[0].text, "Раздел");
        let p = &nodes[1].spans;
        assert_eq!(p[0].text, "Текст со ");
        assert_eq!(p[1].href.as_deref(), Some("https://example.com/"));
        assert_eq!(p[3].text, "плохой");
        assert_eq!(p[3].href, None);
        assert_eq!(nodes[2].src, "https://img.example/a.png");
        assert_eq!(nodes[2].alt, "Фото");
        assert_eq!(nodes[2].caption, "Подпись");
    }
}
