//! Gate 3 «Реализация» → «Платные инструменты продукта» → «Яндекс Директ / РСЯ · Продукт/Услуга»: one ad group per
//! Gate 1 JTBD with combinatorial ads (headings, texts, images, button, callouts, sitelinks), the Direct technical
//! limits, group and card readiness, the conversion volume check, the strategy panel computed from the product's
//! Search forecast, the starter list of excluded placements and the launch count.
//! docs/domain/02-gates-3-5.md «Яндекс Директ / РСЯ · Продукт/Услуга (live 2.3.526)».

use std::collections::HashSet;

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc, Weekday};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::search_build::{self, CostStatus, Phrase, Scenario};

/// Ads a group may hold («до 3 неархивных комбинаторных объявлений»).
pub const MAX_ADS: usize = 3;
pub const MAX_HEADINGS: usize = 7;
pub const MAX_TEXTS: usize = 3;
pub const MAX_IMAGES: usize = 5;
pub const HEADING_CHARS: usize = 56;
pub const HEADING_WORD: usize = 22;
pub const TEXT_CHARS: usize = 81;
/// Narrow punctuation `! , . ; : "` counted apart from the regular characters.
pub const TEXT_NARROW_CHARS: usize = 15;
pub const TEXT_WORD: usize = 23;
pub const LINK_CHARS: usize = 1024;
pub const MAX_CALLOUTS: usize = 50;
pub const CALLOUT_CHARS: usize = 25;
pub const CALLOUT_DESKTOP_CHARS: usize = 132;
pub const CALLOUT_MOBILE_CHARS: usize = 76;
pub const MAX_SITELINKS: usize = 8;
pub const SITELINK_TITLE_CHARS: usize = 30;
pub const SITELINK_DESCRIPTION_CHARS: usize = 60;
pub const IMAGE_MIN_SIDE: u32 = 450;
pub const IMAGE_MAX_SIDE: u32 = 5000;
pub const IMAGE_WIDE_MIN_WIDTH: u32 = 1080;
pub const IMAGE_WIDE_MIN_HEIGHT: u32 = 607;
pub const IMAGE_WIDE_MAX_HEIGHT: u32 = 2812;
pub const IMAGE_BYTES: u64 = 10 * 1024 * 1024;
/// Empty callout and sitelink inputs the editor shows before the user adds more.
pub const DEFAULT_EXTRA_SLOTS: usize = 5;
/// Phrases the group takes from the JTBD's Search phrases with the cost status «Норма».
pub const DEFAULT_KEYWORDS: usize = 8;
/// «Свои площадки проекта · N из 1000».
pub const MAX_PLACEMENTS: usize = 1000;
/// «Интересы и привычки»: Direct allows 30 conditions per profile.
pub const MAX_COMPETITOR_INTERESTS: usize = 30;
pub const TEXT_MAX: usize = 10_000;
/// Direct's minimum weekly budget and conversion price.
pub const MIN_WEEKLY_BUDGET: f64 = 300.0;
pub const MIN_CONVERSION_PRICE: f64 = 0.9;
/// Conversions a week a conversion strategy needs.
pub const VOLUME_GOAL: i64 = 10;

/// The recommended UTM template of an РСЯ campaign.
pub const UTM_TEMPLATE: &str = "utm_source=yandex&utm_medium=cpc&utm_campaign={campaign_id}&utm_content={ad_id}&utm_term={source}";

/// «Запрет показов»: the starter list of excluded placements (the video author's list, not an official source).
pub const STARTER_PLACEMENTS: [&str; 54] = [
    "com.fugo.wowguru",
    "com.miui.player",
    "dsp.yandex.ru",
    "game.yandex.ru",
    "com.zhiliaoapp.musically",
    "dsp-webeye.yandex.ru",
    "free.vpn.proxy.secure",
    "dsp-minimob-ww.yandex.ru",
    "dsp-cheetahmobile.yandex.ru",
    "dsp-between-exchange.yandex.ru",
    "dsp-blueseax.yandex.ru",
    "ru.rp5.rp5weatherhorizontal",
    "dsp-opera-browser.yandex.ru",
    "free.vpn.unblock.proxy.vpn.master.pro",
    "com.bravestars.faling.blocks.slide.puzzle",
    "com.fugo.wow",
    "dsp-huawei.yandex.ru",
    "wi-fi.ru",
    "com.easybrain.block.puzzle.games",
    "com.camerasideas.instashot",
    "com.amanotes.beathopper",
    "com.miui.cleaner",
    "dsp-inneractive.yandex.ru",
    "dsp-ironsource.yandex.ru",
    "m.video.yandex.ru",
    "com.ihappydate",
    "ru.sports.euro2016liverus",
    "com.agedstudio.card.solitaire.klondike",
    "video.like",
    "dsp-minimob.yandex.ru",
    "dsp-betweenx.yandex.ru",
    "games.mail.ru",
    "dsp-mobfox.yandex.ru",
    "dsp-unityads.yandex.ru",
    "com.openmygame.games.android.wordsearchsea",
    "com.utilappsmasterpro.cleanmasterpro",
    "games.conifer.card.solitaire.klondike.free",
    "teskin.jewels.planet",
    "dsp-opera-exchange.yandex.ru",
    "com.agedstudio.hw.card.solitaire.klondike",
    "pddmaster.ru",
    "dsp-xapads.yandex.ru",
    "loppipoppi.dominoes",
    "video.yandex.ru",
    "coloring.color.number.happy.paint.art.drawing.puzzle",
    "com.openmygame.games.android.fillwordsoffline",
    "dsp-mintagral.yandex.ru",
    "com.openmygame.games.android.wordpizza",
    "com.lenovo.anyshare.gps",
    "com.inspiredsquare.jupiter",
    "com.openmygame.games.android.jigsawpuzzle",
    "dsp-start-io.yandex.ru",
    "checko.ru",
    "com.pixel.art.coloring.color.number",
];

fn chars(value: &str) -> usize {
    value.chars().count()
}

fn longest_word(value: &str) -> &str {
    value
        .split_whitespace()
        .fold("", |best, w| if chars(w) > chars(best) { w } else { best })
}

/// An http(s) URL with a host (`g4RsyaUrlValidV289`).
pub fn url_valid(value: &str) -> bool {
    let v = value.trim();
    let rest = v
        .strip_prefix("https://")
        .or_else(|| v.strip_prefix("http://"));
    match rest {
        Some(r) => {
            let host = r.split(['/', '?', '#']).next().unwrap_or("");
            let host = host.rsplit('@').next().unwrap_or("");
            let host = host.split(':').next().unwrap_or("");
            !host.is_empty() && !r.contains(char::is_whitespace)
        }
        None => false,
    }
}

/// What a text field is checked as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaTextKind)]
pub enum TextKind {
    Heading,
    Text,
    Url,
    Callout,
    SitelinkTitle,
    SitelinkDescription,
}

/// One problem of a field (`g4RsyaTextIssuesV289`); the page words it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = RsyaTextIssue)]
pub enum TextIssue {
    /// «Заполните поле».
    Required,
    /// «Сократите заголовок на N симв.» (heading, sitelink title).
    Shorten { over: u32 },
    /// «Сократите текст на N обычн. симв.».
    ShortenRegular { over: u32 },
    /// «Уберите N узк. знаков препинания».
    Narrow { over: u32 },
    /// «Слово «…» длиннее N симв.».
    LongWord { word: String, max: u32 },
    /// «Сократите ссылку на N симв.».
    ShortenUrl { over: u32 },
    /// «Укажите полный URL с http:// или https://».
    UrlInvalid,
    /// «Сократите уточнение на N симв.».
    ShortenCallout { over: u32 },
    /// «Удалите недопустимые ! ? [ ]».
    SitelinkChars,
    /// «Сократите описание на N симв.».
    ShortenDescription { over: u32 },
}

fn over(len: usize, max: usize) -> Option<u32> {
    (len > max).then(|| (len - max) as u32)
}

/// docs «Ограничения Директа»: the issues of one text value.
pub fn text_issues(value: &str, kind: TextKind, required: bool) -> Vec<TextIssue> {
    let text = value.trim();
    let mut issues = Vec::new();
    if text.is_empty() {
        if required {
            issues.push(TextIssue::Required);
        }
        return issues;
    }
    let len = chars(text);
    match kind {
        TextKind::Heading => {
            if let Some(o) = over(len, HEADING_CHARS) {
                issues.push(TextIssue::Shorten { over: o });
            }
            let w = longest_word(text);
            if chars(w) > HEADING_WORD {
                issues.push(TextIssue::LongWord {
                    word: w.to_owned(),
                    max: HEADING_WORD as u32,
                });
            }
        }
        TextKind::Text => {
            let narrow = text.chars().filter(|c| "!,.;:\"".contains(*c)).count();
            if let Some(o) = over(len - narrow, TEXT_CHARS) {
                issues.push(TextIssue::ShortenRegular { over: o });
            }
            if let Some(o) = over(narrow, TEXT_NARROW_CHARS) {
                issues.push(TextIssue::Narrow { over: o });
            }
            let w = longest_word(text);
            if chars(w) > TEXT_WORD {
                issues.push(TextIssue::LongWord {
                    word: w.to_owned(),
                    max: TEXT_WORD as u32,
                });
            }
        }
        TextKind::Url => {
            if let Some(o) = over(len, LINK_CHARS) {
                issues.push(TextIssue::ShortenUrl { over: o });
            }
            if !url_valid(text) {
                issues.push(TextIssue::UrlInvalid);
            }
        }
        TextKind::Callout => {
            if let Some(o) = over(len, CALLOUT_CHARS) {
                issues.push(TextIssue::ShortenCallout { over: o });
            }
        }
        TextKind::SitelinkTitle => {
            if let Some(o) = over(len, SITELINK_TITLE_CHARS) {
                issues.push(TextIssue::Shorten { over: o });
            }
            if text.contains(['!', '?', '[', ']']) {
                issues.push(TextIssue::SitelinkChars);
            }
        }
        TextKind::SitelinkDescription => {
            if let Some(o) = over(len, SITELINK_DESCRIPTION_CHARS) {
                issues.push(TextIssue::ShortenDescription { over: o });
            }
        }
    }
    issues
}

/// An image of an ad: an uploaded file or a direct link, with what the page measured.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaImage)]
pub struct Image {
    pub id: String,
    /// The uploaded file (`/api/projects/<id>/site-images/<image>#<name>`) or the direct link.
    pub url: String,
    /// «Название файла».
    pub name: String,
    /// `image/jpeg`, `image/png`, `image/gif`; empty when unknown (a link).
    #[serde(default)]
    pub mime: String,
    /// Bytes; 0 = unknown.
    #[serde(default)]
    pub size: u64,
    /// Pixels; 0 = unknown.
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    /// Added by «Добавить ссылку» (the link stays editable).
    #[serde(default)]
    pub link: bool,
}

/// The proportion family of an image (`g4RsyaImageFamilyV465`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaImageFamily)]
pub enum ImageFamily {
    /// «Широкоформатное · 16:9».
    Wide,
    /// «Стандартное · 1:1–4:3/3:4».
    Standard,
    /// «Неподдерживаемая пропорция».
    Unsupported,
    /// «Пропорция не определена».
    Unknown,
}

/// docs «Изображения»: 16:9 within 0.02, else 3:4 … 4:3.
pub fn image_family(width: u32, height: u32) -> ImageFamily {
    if width == 0 || height == 0 {
        return ImageFamily::Unknown;
    }
    let r = f64::from(width) / f64::from(height);
    if (r - 16.0 / 9.0).abs() <= 0.02 {
        ImageFamily::Wide
    } else if (3.0 / 4.0 - 0.005..=4.0 / 3.0 + 0.005).contains(&r) {
        ImageFamily::Standard
    } else {
        ImageFamily::Unsupported
    }
}

/// One problem of an image (`g4RsyaImageIssuesV289`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaImageIssue)]
pub enum ImageIssue {
    /// «Нужен JPG, PNG или GIF».
    Format,
    /// «Файл больше 10 МБ».
    TooHeavy,
    /// «Для 16:9 нужен размер не меньше 1080×607 px».
    WideTooSmall,
    /// «Для 16:9 допустимо не больше 5000×2812 px».
    WideTooLarge,
    /// «Каждая сторона должна быть не меньше 450 px».
    TooSmall,
    /// «Каждая сторона должна быть не больше 5000 px».
    TooLarge,
    /// «Нужна пропорция от 3:4 до 4:3 или точно 16:9».
    Ratio,
    /// «Размеры файла неизвестны — перепроверьте перед переносом».
    UnknownSize,
    /// «Добавьте файл или прямую ссылку на файл».
    NoFile,
    /// «Это похоже на ссылку на страницу, а не на файл изображения».
    PageLink,
}

fn image_extension(value: &str) -> bool {
    let v = value.to_lowercase();
    let path = v.split(['?', '#']).next().unwrap_or("");
    [".jpg", ".jpeg", ".png", ".gif"]
        .iter()
        .any(|e| path.ends_with(e))
}

/// docs «Изображения»: format, weight, size by family, file presence.
pub fn image_issues(image: &Image) -> Vec<ImageIssue> {
    let mut issues = Vec::new();
    let mime = image.mime.to_lowercase();
    let name = if image.name.trim().is_empty() {
        image.url.as_str()
    } else {
        image.name.as_str()
    };
    let compatible = ["image/jpeg", "image/png", "image/gif"].contains(&mime.as_str())
        || image_extension(name)
        || (image.link && image_extension(&image.url));
    if !compatible {
        issues.push(ImageIssue::Format);
    }
    if image.size > IMAGE_BYTES {
        issues.push(ImageIssue::TooHeavy);
    }
    let (w, h) = (image.width, image.height);
    if w > 0 && h > 0 {
        match image_family(w, h) {
            ImageFamily::Wide => {
                if w < IMAGE_WIDE_MIN_WIDTH || h < IMAGE_WIDE_MIN_HEIGHT {
                    issues.push(ImageIssue::WideTooSmall);
                }
                if w > IMAGE_MAX_SIDE || h > IMAGE_WIDE_MAX_HEIGHT {
                    issues.push(ImageIssue::WideTooLarge);
                }
            }
            ImageFamily::Standard => {
                if w < IMAGE_MIN_SIDE || h < IMAGE_MIN_SIDE {
                    issues.push(ImageIssue::TooSmall);
                }
                if w > IMAGE_MAX_SIDE || h > IMAGE_MAX_SIDE {
                    issues.push(ImageIssue::TooLarge);
                }
            }
            _ => issues.push(ImageIssue::Ratio),
        }
    } else {
        issues.push(ImageIssue::UnknownSize);
    }
    if image.url.trim().is_empty() {
        issues.push(ImageIssue::NoFile);
    } else if image.link && !image_extension(&image.url) {
        issues.push(ImageIssue::PageLink);
    }
    issues
}

/// «Кнопка действия».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaCta)]
pub enum Cta {
    /// «Без кнопки».
    #[default]
    None,
    /// «Автоматически (текст выбирает Директ)».
    Auto,
    /// «Узнать больше».
    LearnMore,
    /// «Перейти на сайт».
    GoToSite,
    /// «Заказать».
    Order,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaSitelink)]
pub struct Sitelink {
    pub title: String,
    pub description: String,
    pub url: String,
}

impl Sitelink {
    /// Any of its three values is filled (`g4RsyaSitelinkTouchedV482`).
    pub fn touched(&self) -> bool {
        [&self.title, &self.description, &self.url]
            .iter()
            .any(|v| !v.trim().is_empty())
    }
}

/// One combinatorial ad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaAd)]
pub struct Ad {
    pub id: String,
    pub headings: Vec<String>,
    pub texts: Vec<String>,
    pub images: Vec<Image>,
    /// The image shown in «В предпросмотре».
    #[serde(default)]
    pub preview_image: String,
    #[serde(default)]
    pub cta: Cta,
    #[serde(default)]
    pub callouts: Vec<String>,
    #[serde(default)]
    pub sitelinks: Vec<Sitelink>,
}

impl Ad {
    /// A new ad: one empty heading and one empty text, no images.
    pub fn blank(id: String) -> Self {
        Ad {
            id,
            headings: vec![String::new()],
            texts: vec![String::new()],
            images: Vec::new(),
            preview_image: String::new(),
            cta: Cta::None,
            callouts: Vec::new(),
            sitelinks: Vec::new(),
        }
    }

    /// A heading, a text and an image with a file (`g4RsyaGroupCardReadinessV458`).
    pub fn complete(&self) -> bool {
        self.headings.iter().any(|v| !v.trim().is_empty())
            && self.texts.iter().any(|v| !v.trim().is_empty())
            && self.images.iter().any(|i| !i.url.trim().is_empty())
    }

    pub fn filled_callouts(&self) -> u32 {
        self.callouts
            .iter()
            .filter(|v| !v.trim().is_empty())
            .count() as u32
    }

    pub fn filled_sitelinks(&self) -> u32 {
        self.sitelinks.iter().filter(|s| s.touched()).count() as u32
    }

    /// Total length of the filled callouts.
    pub fn callout_length(&self) -> u32 {
        self.callouts.iter().map(|v| chars(v.trim()) as u32).sum()
    }
}

/// One problem of an ad (`g4RsyaAdIssuesV289`): the field it belongs to (1-based index) and the issue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "at", rename_all = "snake_case")]
#[schema(as = RsyaAdIssue)]
pub enum AdIssue {
    /// «Добавьте хотя бы один заголовок».
    NoHeading,
    /// «Добавьте хотя бы один текст».
    NoText,
    Heading {
        index: u32,
        issue: TextIssue,
    },
    Text {
        index: u32,
        issue: TextIssue,
    },
    /// «Основная ссылка: …» (the product URL from the Gate 0 platform).
    Landing {
        issue: TextIssue,
    },
    /// «Добавьте хотя бы одно готовое изображение».
    NoImage,
    Image {
        index: u32,
        issue: ImageIssue,
    },
    /// «Не более 7 заголовков» / «Не более 3 текстов» / «Не более 5 изображений».
    TooMany {
        what: AdList,
    },
    Callout {
        index: u32,
        issue: TextIssue,
    },
    /// «Общая длина уточнений больше 132 симв.».
    CalloutsDesktop,
    /// «Для мобильного показа сократите общую длину уточнений до 76 симв.».
    CalloutsMobile,
    Sitelink {
        index: u32,
        issue: TextIssue,
    },
}

/// A list inside an ad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaAdList)]
pub enum AdList {
    Headings,
    Texts,
    Images,
    Callouts,
    Sitelinks,
}

impl AdList {
    pub fn max(self) -> usize {
        match self {
            AdList::Headings => MAX_HEADINGS,
            AdList::Texts => MAX_TEXTS,
            AdList::Images => MAX_IMAGES,
            AdList::Callouts => MAX_CALLOUTS,
            AdList::Sitelinks => MAX_SITELINKS,
        }
    }
}

/// docs «Проверка объявления»: every issue of an ad; `landing` is the product URL.
pub fn ad_issues(ad: &Ad, landing: &str) -> Vec<AdIssue> {
    let mut issues = Vec::new();
    if !ad.headings.iter().any(|v| !v.trim().is_empty()) {
        issues.push(AdIssue::NoHeading);
    }
    if !ad.texts.iter().any(|v| !v.trim().is_empty()) {
        issues.push(AdIssue::NoText);
    }
    let n = |i: usize| i as u32 + 1;
    for (i, v) in ad.headings.iter().enumerate() {
        for issue in text_issues(v, TextKind::Heading, true) {
            issues.push(AdIssue::Heading { index: n(i), issue });
        }
    }
    for (i, v) in ad.texts.iter().enumerate() {
        for issue in text_issues(v, TextKind::Text, true) {
            issues.push(AdIssue::Text { index: n(i), issue });
        }
    }
    for issue in text_issues(landing, TextKind::Url, true) {
        issues.push(AdIssue::Landing { issue });
    }
    if ad.images.is_empty() {
        issues.push(AdIssue::NoImage);
    }
    for (i, image) in ad.images.iter().enumerate() {
        for issue in image_issues(image) {
            issues.push(AdIssue::Image { index: n(i), issue });
        }
    }
    for (list, len) in [
        (AdList::Headings, ad.headings.len()),
        (AdList::Texts, ad.texts.len()),
        (AdList::Images, ad.images.len()),
    ] {
        if len > list.max() {
            issues.push(AdIssue::TooMany { what: list });
        }
    }
    for (i, v) in ad.callouts.iter().enumerate() {
        for issue in text_issues(v, TextKind::Callout, false) {
            issues.push(AdIssue::Callout { index: n(i), issue });
        }
    }
    let total = ad.callout_length() as usize;
    if total > CALLOUT_DESKTOP_CHARS {
        issues.push(AdIssue::CalloutsDesktop);
    } else if total > CALLOUT_MOBILE_CHARS {
        issues.push(AdIssue::CalloutsMobile);
    }
    for (i, s) in ad.sitelinks.iter().enumerate() {
        if !s.touched() {
            continue;
        }
        let rows = text_issues(&s.title, TextKind::SitelinkTitle, true)
            .into_iter()
            .chain(text_issues(&s.url, TextKind::Url, true))
            .chain(text_issues(
                &s.description,
                TextKind::SitelinkDescription,
                false,
            ));
        for issue in rows {
            issues.push(AdIssue::Sitelink { index: n(i), issue });
        }
    }
    issues
}

/// «Совпадает со ссылкой N, Яндекс не рекомендует дублировать адреса»: the first other sitelink with the same URL.
pub fn sitelink_duplicate(sitelinks: &[Sitelink], index: usize) -> Option<u32> {
    let url = sitelinks.get(index)?.url.trim();
    if !url_valid(url) {
        return None;
    }
    sitelinks
        .iter()
        .enumerate()
        .find(|(i, s)| *i != index && s.url.trim() == url)
        .map(|(i, _)| i as u32 + 1)
}

/// The callout summary: «N из 50 максимум», «L символов суммарно · лимит 132 десктоп / 76 мобильные».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaCalloutWarning)]
pub enum CalloutWarning {
    /// «Превышен лимит 132 символа для десктопа и 76 символов для мобильного показа».
    Desktop,
    /// «Для мобильного показа сократите общую длину до 76 символов; на десктопе лимит 132».
    Mobile,
}

pub fn callout_warning(length: u32) -> Option<CalloutWarning> {
    let l = length as usize;
    if l > CALLOUT_DESKTOP_CHARS {
        Some(CalloutWarning::Desktop)
    } else if l > CALLOUT_MOBILE_CHARS {
        Some(CalloutWarning::Mobile)
    } else {
        None
    }
}

/// «Рекомендация» of the button: the category closest to the target action (`g4RsyaCtaRecommendationV479`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaCtaCategory)]
pub enum CtaCategory {
    /// «Подробнее».
    More,
    /// «Купить».
    Buy,
    /// «Заказать».
    Order,
    /// «Оставить заявку».
    Request,
    /// «Скачать».
    Download,
    /// «Подписаться».
    Subscribe,
    /// «Записаться».
    SignUp,
}

pub fn cta_category(target_action: &str) -> CtaCategory {
    let t = target_action.to_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| t.contains(w));
    if any(&["куп", "корзин", "оплат", "приобрет"]) {
        CtaCategory::Buy
    } else if any(&["заказ", "заброни", "брон"]) {
        CtaCategory::Order
    } else if any(&[
        "заяв",
        "консультац",
        "рассчит",
        "расчет",
        "расчёт",
        "перезвон",
        "связ",
        "обсуд",
    ]) {
        CtaCategory::Request
    } else if any(&["скач", "загруз"]) {
        CtaCategory::Download
    } else if any(&["подпис"]) {
        CtaCategory::Subscribe
    } else if any(&["запис", "регист"]) {
        CtaCategory::SignUp
    } else {
        CtaCategory::More
    }
}

/// «Ключевые фразы / тематические сигналы» when the group has none of its own (`g4RsyaGroupGate1DefaultsV456`):
/// the JTBD's Search phrases with the cost status «Норма» against their group CPC, unique, at most 8.
pub fn default_keywords(phrases: &[Phrase], not_relevant: &HashSet<String>) -> Vec<String> {
    let cpc = search_build::group_cpc(&search_build::forecast(phrases));
    let mut seen = HashSet::new();
    phrases
        .iter()
        .filter(|p| !p.key.is_empty() && !not_relevant.contains(&p.key))
        .filter(|p| search_build::phrase_cost(p, cpc).status == CostStatus::Normal)
        .filter(|p| seen.insert(p.key.clone()))
        .map(|p| p.text.trim().to_owned())
        .take(DEFAULT_KEYWORDS)
        .collect()
}

/// Conditions explicitly prepared for this group. Missing values are unknown.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
#[schema(as = RsyaAudience)]
pub struct Audience {
    /// An empty value explicitly disables thematic phrases.
    pub keywords: Option<String>,
    pub segment: String,
    pub include: String,
    pub exclude: String,
    pub domains: String,
    pub autotargeting: Option<bool>,
}

impl Audience {
    pub fn validate(&self) -> Result<(), EditError> {
        for value in [
            self.keywords.as_deref().unwrap_or_default(),
            &self.segment,
            &self.include,
            &self.exclude,
            &self.domains,
        ] {
            if chars(value) > TEXT_MAX {
                return Err(EditError::TooLong);
            }
        }
        Ok(())
    }

    pub fn has_target(&self) -> bool {
        [&self.segment, &self.include, &self.domains]
            .into_iter()
            .any(|value| !value.trim().is_empty())
            || self.autotargeting == Some(true)
    }
}

/// A group as the rules read it, with the effective name and keywords.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Group {
    /// The manual name, else the JTBD (`← равно JTBD`).
    pub name: String,
    /// The prepared keywords. Existing groups can inherit their earlier defaults.
    pub keywords: String,
    pub interests: String,
    pub audience: Audience,
    pub ads: Vec<Ad>,
}

/// What «Фундамент группы» reads from Gate 0 / 1.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Foundation {
    pub segment: String,
    pub jtbd: String,
    pub offer: String,
}

/// «Для фиксации: …» (`g4RsyaGroupCardReadinessV458`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaGroupReadiness)]
pub struct CardReadiness {
    pub ready: bool,
    /// A positive audience condition is configured.
    pub audience_ready: bool,
    /// Ads with a heading, a text and an image.
    pub complete_ads: u32,
}

/// docs «Фиксация группы»: conditions of the audience and one complete ad; the group pill is «Готово» / «В работе».
pub fn card_readiness(g: &Group) -> CardReadiness {
    let audience_ready = has_audience(g);
    let complete_ads = g.ads.iter().filter(|a| a.complete()).count() as u32;
    CardReadiness {
        ready: audience_ready && complete_ads > 0,
        audience_ready,
        complete_ads,
    }
}

/// One problem of a group (`g4RsyaGroupIssuesV289`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaGroupIssue)]
pub enum GroupIssue {
    /// «Добавьте название группы».
    Name,
    /// «Сегмент аудитории: заполните источник Gate 0/1».
    Segment,
    /// «Задача клиента / JTBD: заполните источник Gate 0/1».
    Jtbd,
    /// «Оффер: заполните источник Gate 0/1».
    Offer,
    /// «Добавьте хотя бы одно условие подбора аудитории».
    Audience,
    /// «Добавьте объявление».
    NoAd,
    /// «В группе допускается до 3 неархивных комбинаторных объявлений».
    TooManyAds,
}

fn has_audience(g: &Group) -> bool {
    !g.keywords.trim().is_empty() || !g.interests.trim().is_empty() || g.audience.has_target()
}

pub fn group_issues(g: &Group, f: &Foundation) -> Vec<GroupIssue> {
    let mut issues = Vec::new();
    if g.name.trim().is_empty() {
        issues.push(GroupIssue::Name);
    }
    if f.segment.trim().is_empty() {
        issues.push(GroupIssue::Segment);
    }
    if f.jtbd.trim().is_empty() {
        issues.push(GroupIssue::Jtbd);
    }
    if f.offer.trim().is_empty() {
        issues.push(GroupIssue::Offer);
    }
    if !has_audience(g) {
        issues.push(GroupIssue::Audience);
    }
    if g.ads.is_empty() {
        issues.push(GroupIssue::NoAd);
    }
    if g.ads.len() > MAX_ADS {
        issues.push(GroupIssue::TooManyAds);
    }
    issues
}

/// The launch status of a group (`g4RsyaGroupStatusV289`): not started until anything is filled (the name equal
/// to the JTBD counts), ready without group and ad issues, else in progress.
pub fn group_status(g: &Group, f: &Foundation, landing: &str) -> crate::gate0::BlockStatus {
    use crate::gate0::BlockStatus;
    let touched = [
        &g.name,
        &f.segment,
        &f.jtbd,
        &f.offer,
        &g.keywords,
        &g.interests,
    ]
    .iter()
    .any(|v| !v.trim().is_empty())
        || g.ads.iter().any(|a| {
            !landing.trim().is_empty()
                || a.headings
                    .iter()
                    .chain(&a.texts)
                    .any(|v| !v.trim().is_empty())
        });
    if !touched && !g.audience.has_target() {
        BlockStatus::NotStarted
    } else if group_issues(g, f).is_empty()
        && g.ads.iter().all(|a| ad_issues(a, landing).is_empty())
    {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// «Проверка объёма конверсий» as entered.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaVolumeCheck)]
pub struct VolumeCheck {
    /// `YYYY-MM-DD`.
    pub from: String,
    pub to: String,
    pub count: String,
    pub evidence_url: String,
    /// When a value was last entered.
    pub checked_at: Option<DateTime<Utc>>,
    /// The goal and counter the count was entered for.
    pub goal_id: String,
    pub counter_id: String,
}

/// The verdict line of the volume check (`g4RsyaVolumeAssessmentV363`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = RsyaVolumeMessage)]
pub enum VolumeMessage {
    /// «Не проверено: укажите семь завершённых дней, число достижений выбранной цели и ссылку на отчёт.»
    Unchecked,
    /// «Период должен включать ровно семь завершённых дней.»
    NotSeven,
    /// «Проверка устарела: …»
    Stale,
    /// «Период, цель или счётчик изменились: …»
    GoalChanged,
    /// «Нужна корректная ссылка на отчёт по выбранной цели.»
    Evidence,
    /// «Недостаточно: N из 10 достижений цели за неделю.»
    Insufficient { count: i64 },
    /// «Подтверждено вручную: N достижений цели за неделю.»
    Confirmed { count: i64 },
}

/// The pill of the volume check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaVolumeTone)]
pub enum VolumeTone {
    /// «Не подтверждено».
    Unconfirmed,
    /// «Меньше 10».
    Low,
    /// «10–20 подтверждено».
    Medium,
    /// «>20 подтверждено».
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaVolume)]
pub struct Volume {
    pub complete: bool,
    /// At least 10 a week.
    pub passed: bool,
    pub count: Option<i64>,
    pub message: VolumeMessage,
    pub tone: VolumeTone,
}

fn iso_date(value: &str) -> Option<NaiveDate> {
    let v = value.trim();
    (v.len() == 10)
        .then(|| NaiveDate::parse_from_str(v, "%Y-%m-%d").ok())
        .flatten()
}

/// docs «Проверка объёма конверсий»: seven finished days ending yesterday or the day before, entered within a
/// week, for the campaign's goal and counter, with a report link.
pub fn volume(
    check: &VolumeCheck,
    goal: &str,
    counter: &str,
    today: NaiveDate,
    now: DateTime<Utc>,
) -> Volume {
    let count_text = check.count.trim();
    let count = (!count_text.is_empty() && count_text.chars().all(|c| c.is_ascii_digit()))
        .then(|| count_text.parse::<i64>().ok())
        .flatten();
    let (from, to) = (iso_date(&check.from), iso_date(&check.to));
    let days = match (from, to) {
        (Some(f), Some(t)) => (t - f).num_days() + 1,
        _ => 0,
    };
    let yesterday = today - Duration::days(1);
    let age = to.map(|t| (yesterday - t).num_days());
    let fresh = age.is_some_and(|a| (0..=1).contains(&a))
        && check
            .checked_at
            .is_some_and(|c| now - c <= Duration::days(7));
    let evidence = url_valid(&check.evidence_url);
    let goal_matches = !goal.trim().is_empty()
        && check.goal_id.trim().to_lowercase() == goal.trim().to_lowercase()
        && !counter.trim().is_empty()
        && check.counter_id.trim() == counter.trim();
    let complete = days == 7 && fresh && evidence && goal_matches && count.is_some();
    let message = if check.from.trim().is_empty()
        || check.to.trim().is_empty()
        || count.is_none()
        || check.evidence_url.trim().is_empty()
    {
        VolumeMessage::Unchecked
    } else if days != 7 {
        VolumeMessage::NotSeven
    } else if !fresh {
        VolumeMessage::Stale
    } else if !goal_matches {
        VolumeMessage::GoalChanged
    } else if !evidence {
        VolumeMessage::Evidence
    } else {
        let c = count.unwrap_or_default();
        if c < VOLUME_GOAL {
            VolumeMessage::Insufficient { count: c }
        } else {
            VolumeMessage::Confirmed { count: c }
        }
    };
    let tone = match (complete, count) {
        (true, Some(c)) if c > 20 => VolumeTone::High,
        (true, Some(c)) if c >= VOLUME_GOAL => VolumeTone::Medium,
        (true, _) => VolumeTone::Low,
        _ => VolumeTone::Unconfirmed,
    };
    Volume {
        complete,
        passed: complete && count.is_some_and(|c| c >= VOLUME_GOAL),
        count,
        message,
        tone,
    }
}

/// Up to the kopeck (`g4RsyaMoneyV532`).
pub fn money_up(value: f64) -> f64 {
    ((value - 1e-8) * 100.0).ceil() / 100.0
}

/// A positive number typed with a space or a comma.
pub fn positive(raw: &str) -> Option<f64> {
    let t: String = raw.trim().chars().filter(|c| !c.is_whitespace()).collect();
    let t = t.replacen(',', ".", 1);
    let valid = !t.is_empty()
        && t.chars().all(|c| c.is_ascii_digit() || c == '.')
        && t.matches('.').count() <= 1
        && !t.starts_with('.')
        && !t.ends_with('.');
    valid
        .then(|| t.parse::<f64>().ok())
        .flatten()
        .filter(|v| v.is_finite() && *v > 0.0)
}

/// What the strategy panel misses from the Search forecast.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = RsyaSearchMissing)]
pub enum SearchMissing {
    /// «нет сохранённых групп Поиска для этого товара».
    NoGroups,
    /// «группа N: нет ключевых фраз с прогнозом».
    NoPhrases { group: u32 },
    /// «группа N: прогноз бюджета у a из n фраз».
    Budget { group: u32, known: u32, count: u32 },
    /// «группа N: прогноз кликов у a из n фраз».
    Clicks { group: u32, known: u32, count: u32 },
    /// «сумма прогнозных бюджетов равна нулю».
    ZeroBudget,
    /// «заявки базового сценария равны нулю».
    ZeroLeads,
}

/// «Стратегия» to choose in Direct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaStrategy)]
pub enum Strategy {
    /// «Максимум конверсий».
    MaxConversions,
    /// «Оптимизация кликов» (a confirmed volume under 10 a week).
    ClickOptimization,
}

/// The budget pill of the strategy panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaBudgetStatus)]
pub enum BudgetStatus {
    /// «Нужно заполнить Search-прогноз: шаг 2».
    Missing,
    /// «Проверьте минимум Директа: 300 ₽ в неделю и 0,9 ₽ за конверсию».
    BelowMinimum,
    /// «Бюджета достаточно для обучения».
    Enough,
}

/// «Что вставить в Директ» / «Как посчитано» (`g4RsyaDirectPanelModelV533`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaDirectPanel)]
pub struct DirectPanel {
    /// Every Search group has full forecasts.
    pub has_search: bool,
    pub missing: Vec<SearchMissing>,
    /// Search group budgets (30 days), group order.
    pub group_budgets: Vec<Option<f64>>,
    /// Σ Search budgets.
    pub search_budget: Option<f64>,
    /// Σ base-scenario leads over the same 30 days.
    pub monthly_base_leads: Option<f64>,
    /// Base weekly leads of the Search summary.
    pub weekly_base_leads: Option<f64>,
    /// «Ожидаемая цена заявки» = budget ÷ leads (or the own estimate).
    pub expected: Option<f64>,
    /// «Цена конверсии» = expected × 2.
    pub price: Option<f64>,
    /// «Бюджет в неделю» = price × 10.
    pub budget: Option<f64>,
    /// «Минимум для 10 конверсий при ожидаемой цене» = expected × 10.
    pub expected_ten: Option<f64>,
    pub strategy: Strategy,
    pub budget_status: BudgetStatus,
}

/// docs «Стратегия»: the Search groups' forecasts give the expected lead price; ×2 is the conversion price, ×10
/// the weekly budget. Without a complete Search forecast the own estimate stands in.
pub fn direct_panel(search_groups: &[Vec<Phrase>], manual: &str, volume: &Volume) -> DirectPanel {
    let mut missing = Vec::new();
    if search_groups.is_empty() {
        missing.push(SearchMissing::NoGroups);
    }
    let mut monthly = 0.0;
    let mut weekly = 0.0;
    let mut total = 0.0;
    let mut group_budgets = Vec::new();
    for (i, phrases) in search_groups.iter().enumerate() {
        let f = search_build::forecast(phrases);
        let group = i as u32 + 1;
        group_budgets.push(f.budget);
        if f.count == 0 {
            missing.push(SearchMissing::NoPhrases { group });
        }
        if f.coverage.budget < f.count {
            missing.push(SearchMissing::Budget {
                group,
                known: f.coverage.budget,
                count: f.count,
            });
        }
        if f.coverage.clicks < f.count {
            missing.push(SearchMissing::Clicks {
                group,
                known: f.coverage.clicks,
                count: f.count,
            });
        }
        if let Some(b) = f.budget {
            total += b;
        }
        let base = search_build::scenarios(f.clicks, f.budget)
            .into_iter()
            .find(|s| s.scenario == Scenario::Base)
            .and_then(|s| s.conversions);
        if let Some(c) = base {
            monthly += c;
            weekly += c / search_build::WEEKS_PER_MONTH;
        }
    }
    if !search_groups.is_empty() && total <= 0.0 {
        missing.push(SearchMissing::ZeroBudget);
    }
    if !search_groups.is_empty() && monthly <= 0.0 {
        missing.push(SearchMissing::ZeroLeads);
    }
    let has_search = missing.is_empty();
    let expected = if has_search {
        Some(money_up(total / monthly))
    } else {
        positive(manual).map(money_up)
    };
    let price = expected.map(|e| money_up(e * 2.0));
    let budget = price.map(|p| money_up(p * 10.0));
    let budget_status = match (budget, price) {
        (Some(b), Some(p)) if b < MIN_WEEKLY_BUDGET || p < MIN_CONVERSION_PRICE => {
            BudgetStatus::BelowMinimum
        }
        (Some(_), _) => BudgetStatus::Enough,
        _ => BudgetStatus::Missing,
    };
    DirectPanel {
        has_search,
        missing,
        group_budgets,
        search_budget: (!search_groups.is_empty()).then_some(total),
        monthly_base_leads: has_search.then_some(monthly),
        weekly_base_leads: has_search.then_some(weekly),
        expected,
        price,
        budget,
        expected_ten: expected.map(|e| money_up(e * 10.0)),
        strategy: if volume.complete && volume.count.is_some_and(|c| c < VOLUME_GOAL) {
            Strategy::ClickOptimization
        } else {
            Strategy::MaxConversions
        },
        budget_status,
    }
}

/// One excluded placement of the project.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaPlacement)]
pub struct Placement {
    pub id: String,
    /// «Площадка / домен».
    pub placement: String,
    /// «Причина исключения».
    pub reason: String,
}

/// Why a placement repeats (`g4RsyaPlacementDuplicateV536`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaPlacementDuplicate)]
pub enum PlacementDuplicate {
    /// «Уже есть в стартовом списке.»
    Starter,
    /// «Уже есть в своих площадках проекта.»
    Own,
}

pub fn placement_duplicate(rows: &[Placement], index: usize) -> Option<PlacementDuplicate> {
    let key = rows.get(index)?.placement.trim().to_lowercase();
    if key.is_empty() {
        None
    } else if STARTER_PLACEMENTS.contains(&key.as_str()) {
        Some(PlacementDuplicate::Starter)
    } else if rows
        .iter()
        .enumerate()
        .any(|(i, r)| i != index && r.placement.trim().to_lowercase() == key)
    {
        Some(PlacementDuplicate::Own)
    } else {
        None
    }
}

/// «Копировать» of «Запрет показов»: the starter list then the project's own placements, without repeats.
pub fn exclusions_copy(rows: &[Placement]) -> String {
    let mut seen: HashSet<String> = STARTER_PLACEMENTS.iter().map(|p| p.to_string()).collect();
    let mut values: Vec<String> = STARTER_PLACEMENTS.iter().map(|p| p.to_string()).collect();
    for r in rows {
        let v = r.placement.trim();
        if !v.is_empty() && seen.insert(v.to_lowercase()) {
            values.push(v.to_owned());
        }
    }
    values.join(",")
}

/// One problem of the campaign level (`g4RsyaCampaignIssuesV289`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = RsyaCampaignIssue)]
pub enum CampaignIssue {
    /// «География: выберите регион в Директе и зафиксируйте его здесь».
    Geography,
    /// «Стратегия: проверьте объём конверсий за семь завершённых дней».
    Volume,
    /// «Search-прогноз: …».
    Search,
    /// «Бюджет РСЯ: нет данных для расчёта».
    Budget,
    /// «Для выбранной стратегии укажите счётчик Метрики».
    Counter,
    /// «Для выбранной стратегии укажите цель Метрики».
    Goal,
    /// «Целевая цена конверсии для РСЯ: минимум 0,9 ₽».
    Price,
    /// «Исключённая площадка N: укажите площадку или удалите строку».
    Placement { index: u32 },
}

/// The campaign values the issues read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CampaignInput {
    pub geography: String,
    pub counter: String,
    pub goal: String,
    pub placements: Vec<Placement>,
}

pub fn campaign_issues(
    c: &CampaignInput,
    panel: &DirectPanel,
    volume: &Volume,
) -> Vec<CampaignIssue> {
    let mut issues = Vec::new();
    if c.geography.trim().is_empty() {
        issues.push(CampaignIssue::Geography);
    }
    if !volume.complete {
        issues.push(CampaignIssue::Volume);
    }
    if !panel.has_search && panel.expected.is_none() {
        issues.push(CampaignIssue::Search);
    }
    if panel.budget.is_none() {
        issues.push(CampaignIssue::Budget);
    }
    if panel.strategy == Strategy::MaxConversions {
        if c.counter.trim().is_empty() {
            issues.push(CampaignIssue::Counter);
        }
        if c.goal.trim().is_empty() {
            issues.push(CampaignIssue::Goal);
        }
    }
    if panel.price.is_some_and(|p| p < MIN_CONVERSION_PRICE) {
        issues.push(CampaignIssue::Price);
    }
    for (i, p) in c.placements.iter().enumerate() {
        if p.placement.trim().is_empty() {
            issues.push(CampaignIssue::Placement {
                index: i as u32 + 1,
            });
        }
    }
    issues
}

/// «Запуск · Готово N из M» (`g4RsyaLaunchModelV528`): the campaign level plus each ready group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RsyaLaunchCount)]
pub struct LaunchCount {
    pub ready: u32,
    pub total: u32,
    pub groups_ready: u32,
    pub fixed: u32,
}

pub fn launch_count(
    campaign_ready: bool,
    groups: &[(bool, crate::gate0::BlockStatus)],
) -> LaunchCount {
    let groups_ready = groups
        .iter()
        .filter(|(_, s)| *s == crate::gate0::BlockStatus::Ready)
        .count() as u32;
    LaunchCount {
        ready: u32::from(campaign_ready) + groups_ready,
        total: 1 + groups.len() as u32,
        groups_ready,
        fixed: groups.iter().filter(|(f, _)| *f).count() as u32,
    }
}

/// The card pill (`g4RsyaCampaignStatusV289`): not started until a group or a campaign value is filled, ready
/// when the campaign and every group and ad pass their checks.
pub fn card_status(
    touched: bool,
    campaign_ready: bool,
    groups_ready: bool,
) -> crate::gate0::BlockStatus {
    use crate::gate0::BlockStatus;
    if !touched {
        BlockStatus::NotStarted
    } else if campaign_ready && groups_ready {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
    }
}

/// «Предложено системой»: «<тип> - <товар> - <платформа>» from the Gate 0 channel, «не задано» for a gap.
pub fn campaign_name(kind: &str, product: &str, platform: &str) -> String {
    [kind, product, platform]
        .iter()
        .map(|v| {
            let t = v.trim();
            if t.is_empty() { "не задано" } else { t }
        })
        .collect::<Vec<_>>()
        .join(" - ")
}

/// «Начало: … · ближайший понедельник»: today when it is a Monday, else the next Monday.
pub fn next_monday(today: NaiveDate) -> NaiveDate {
    let shift = (7 - today.weekday().num_days_from_monday()) % 7;
    today + Duration::days(i64::from(shift))
}

/// «Запуск в понедельник»: the start date is a Monday.
pub fn is_monday(date: &str) -> bool {
    iso_date(date).is_some_and(|d| d.weekday() == Weekday::Mon)
}

/// «Интересы и привычки» of the launch: the competitors' site domains, unique.
pub fn competitor_domains<'a>(sites: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = HashSet::new();
    sites
        .into_iter()
        .filter_map(|s| {
            let raw = s.trim().to_lowercase();
            let raw = raw
                .strip_prefix("https://")
                .or_else(|| raw.strip_prefix("http://"))
                .unwrap_or(&raw)
                .to_owned();
            let host = raw.split(['/', '?', '#']).next().unwrap_or("");
            let host = host.trim_end_matches('.');
            let host = host.strip_prefix("www.").unwrap_or(host);
            (host.contains('.') && seen.insert(host.to_owned())).then(|| host.to_owned())
        })
        .collect()
}

/// The unique values of one kind over the group's ads, for «8. Быстрые ссылки» / «9. Уточнения» of the launch.
pub fn launch_extras(ads: &[Ad], sitelinks: bool) -> Vec<String> {
    let mut seen = HashSet::new();
    let values: Vec<String> = if sitelinks {
        ads.iter()
            .flat_map(|a| a.sitelinks.iter().filter(|s| s.touched()))
            .map(|s| {
                [&s.title, &s.description, &s.url]
                    .iter()
                    .map(|v| v.trim())
                    .filter(|v| !v.is_empty())
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect()
    } else {
        ads.iter()
            .flat_map(|a| a.callouts.iter())
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .collect()
    };
    values
        .into_iter()
        .filter(|v| seen.insert(v.clone()))
        .collect()
}

/// One edit of a group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
#[schema(as = RsyaGroupEdit)]
pub enum Edit {
    /// «Название группы» (empty = the JTBD).
    Name {
        value: String,
    },
    /// «Ключевые фразы / тематические сигналы».
    Keywords {
        value: String,
    },
    Audience {
        value: Audience,
    },
    /// «Интересы и привычки».
    Interests {
        value: String,
    },
    /// «+ Добавить объявление» (up to 3).
    AdAdd,
    /// «Дублировать» an ad (up to 3).
    AdDuplicate {
        ad: String,
    },
    /// «×» of an ad (one stays).
    AdRemove {
        ad: String,
    },
    /// «Заголовок N» / «Текст N» / «Уточнение N»; an index past the end adds the item (callouts only).
    Item {
        ad: String,
        list: AdList,
        index: u32,
        value: String,
    },
    /// «+ Заголовок» / «+ Текст» / «+ Уточнение» / «+ Быстрая ссылка».
    ItemAdd {
        ad: String,
        list: AdList,
    },
    /// «×» of a heading, text, callout, sitelink or image (a heading and a text always stay).
    ItemRemove {
        ad: String,
        list: AdList,
        index: u32,
    },
    /// One field of «Быстрая ссылка N»; an index past the end adds the sitelink.
    Sitelink {
        ad: String,
        index: u32,
        field: SitelinkField,
        value: String,
    },
    /// «Кнопка действия».
    Cta {
        ad: String,
        value: Cta,
    },
    /// «Загрузить файлы» / «Добавить ссылку»: a new image.
    ImageAdd {
        ad: String,
        image: Image,
    },
    /// «Заменить» an image's file, or edit the link / name of an image.
    ImageSet {
        ad: String,
        index: u32,
        image: Image,
    },
    /// The image «В предпросмотре».
    Preview {
        ad: String,
        image: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaSitelinkField)]
pub enum SitelinkField {
    Title,
    Description,
    Url,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EditError {
    #[error("text too long")]
    TooLong,
    #[error("no such item")]
    NoItem,
    #[error("limit reached")]
    Limit,
    #[error("the last item stays")]
    Last,
}

/// The stored group content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Content {
    pub name: String,
    pub keywords: String,
    pub interests: String,
    pub audience: Option<Audience>,
    pub ads: Vec<Ad>,
}

fn bounded(value: &str) -> Result<String, EditError> {
    if chars(value) > TEXT_MAX {
        Err(EditError::TooLong)
    } else {
        Ok(value.to_owned())
    }
}

pub fn validate_image_fields(image: &Image) -> Result<(), EditError> {
    if chars(&image.url) > LINK_CHARS * 4 || chars(&image.name) > 500 || chars(&image.mime) > 64 {
        return Err(EditError::TooLong);
    }
    Ok(())
}

/// Drops the empty callouts and sitelinks at the end (an empty slot is a page state, not data).
fn prune(ad: &mut Ad) {
    while ad.callouts.last().is_some_and(|v| v.trim().is_empty()) {
        ad.callouts.pop();
    }
    while ad.sitelinks.last().is_some_and(|s| !s.touched()) {
        ad.sitelinks.pop();
    }
}

/// docs «Редактирование группы РСЯ»: applies one edit; `new_id` makes ids for new ads and images.
pub fn apply(
    content: &Content,
    edit: &Edit,
    new_id: &mut dyn FnMut() -> String,
) -> Result<Content, EditError> {
    let mut c = content.clone();
    let find = |c: &mut Content, id: &str| -> Result<usize, EditError> {
        c.ads
            .iter()
            .position(|a| a.id == id)
            .ok_or(EditError::NoItem)
    };
    match edit {
        Edit::Name { value } => c.name = bounded(value)?,
        Edit::Keywords { value } => {
            c.keywords = bounded(value)?;
            c.audience.get_or_insert_with(Audience::default).keywords = Some(c.keywords.clone());
        }
        Edit::Audience { value } => {
            value.validate()?;
            c.keywords = value.keywords.clone().unwrap_or_default();
            c.audience = Some(value.clone());
        }
        Edit::Interests { value } => c.interests = bounded(value)?,
        Edit::AdAdd => {
            if c.ads.len() >= MAX_ADS {
                return Err(EditError::Limit);
            }
            c.ads.push(Ad::blank(new_id()));
        }
        Edit::AdDuplicate { ad } => {
            let i = find(&mut c, ad)?;
            if c.ads.len() >= MAX_ADS {
                return Err(EditError::Limit);
            }
            let mut copy = c.ads[i].clone();
            copy.id = new_id();
            let preview = copy
                .images
                .iter()
                .position(|im| im.id == copy.preview_image);
            for im in &mut copy.images {
                im.id = new_id();
            }
            copy.preview_image = preview
                .map(|p| copy.images[p].id.clone())
                .unwrap_or_default();
            c.ads.insert(i + 1, copy);
        }
        Edit::AdRemove { ad } => {
            let i = find(&mut c, ad)?;
            if c.ads.len() <= 1 {
                return Err(EditError::Last);
            }
            c.ads.remove(i);
        }
        Edit::Item {
            ad,
            list,
            index,
            value,
        } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            let v = bounded(value)?;
            let idx = *index as usize;
            let items = match list {
                AdList::Headings => &mut a.headings,
                AdList::Texts => &mut a.texts,
                AdList::Callouts => &mut a.callouts,
                _ => return Err(EditError::NoItem),
            };
            if idx >= items.len() {
                if *list != AdList::Callouts || idx >= MAX_CALLOUTS {
                    return Err(EditError::NoItem);
                }
                items.resize(idx + 1, String::new());
            }
            items[idx] = v;
            prune(a);
        }
        Edit::ItemAdd { ad, list } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            let len = match list {
                AdList::Headings => a.headings.len(),
                AdList::Texts => a.texts.len(),
                AdList::Callouts => a.callouts.len(),
                AdList::Sitelinks => a.sitelinks.len(),
                AdList::Images => return Err(EditError::NoItem),
            };
            if len >= list.max() {
                return Err(EditError::Limit);
            }
            match list {
                AdList::Headings => a.headings.push(String::new()),
                AdList::Texts => a.texts.push(String::new()),
                AdList::Callouts => a.callouts.push(String::new()),
                _ => a.sitelinks.push(Sitelink::default()),
            }
        }
        Edit::ItemRemove { ad, list, index } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            let idx = *index as usize;
            let len = match list {
                AdList::Headings => a.headings.len(),
                AdList::Texts => a.texts.len(),
                AdList::Callouts => a.callouts.len(),
                AdList::Sitelinks => a.sitelinks.len(),
                AdList::Images => a.images.len(),
            };
            if idx >= len {
                return Err(EditError::NoItem);
            }
            if matches!(list, AdList::Headings | AdList::Texts) && len <= 1 {
                return Err(EditError::Last);
            }
            match list {
                AdList::Headings => {
                    a.headings.remove(idx);
                }
                AdList::Texts => {
                    a.texts.remove(idx);
                }
                AdList::Callouts => {
                    a.callouts.remove(idx);
                }
                AdList::Sitelinks => {
                    a.sitelinks.remove(idx);
                }
                AdList::Images => {
                    let removed = a.images.remove(idx);
                    if a.preview_image == removed.id {
                        a.preview_image =
                            a.images.first().map(|im| im.id.clone()).unwrap_or_default();
                    }
                }
            }
            prune(a);
        }
        Edit::Sitelink {
            ad,
            index,
            field,
            value,
        } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            let idx = *index as usize;
            if idx >= MAX_SITELINKS {
                return Err(EditError::NoItem);
            }
            if idx >= a.sitelinks.len() {
                a.sitelinks.resize(idx + 1, Sitelink::default());
            }
            let v = bounded(value)?;
            let s = &mut a.sitelinks[idx];
            match field {
                SitelinkField::Title => s.title = v,
                SitelinkField::Description => s.description = v,
                SitelinkField::Url => s.url = v,
            }
            prune(a);
        }
        Edit::Cta { ad, value } => {
            let i = find(&mut c, ad)?;
            c.ads[i].cta = *value;
        }
        Edit::ImageAdd { ad, image } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            if a.images.len() >= MAX_IMAGES {
                return Err(EditError::Limit);
            }
            validate_image_fields(image)?;
            let mut im = image.clone();
            im.id = new_id();
            if a.preview_image.is_empty() && !im.url.trim().is_empty() {
                a.preview_image = im.id.clone();
            }
            a.images.push(im);
        }
        Edit::ImageSet { ad, index, image } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            let idx = *index as usize;
            let old = a.images.get(idx).ok_or(EditError::NoItem)?.id.clone();
            validate_image_fields(image)?;
            let mut im = image.clone();
            im.id = old;
            a.images[idx] = im;
        }
        Edit::Preview { ad, image } => {
            let i = find(&mut c, ad)?;
            let a = &mut c.ads[i];
            if !a.images.iter().any(|im| &im.id == image) {
                return Err(EditError::NoItem);
            }
            a.preview_image = image.clone();
        }
    }
    Ok(c)
}

/// A campaign-level value of the РСЯ card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = RsyaField)]
pub enum Field {
    /// «2. Название кампании».
    CampaignName,
    /// «География для всех групп».
    Geography,
    /// «Дата начала».
    LaunchDate,
    /// «Параметры URL» / «UTM-шаблон РСЯ».
    UtmTemplate,
    /// «Тип промоакции»: скидка, выгода, кешбэк, подарок or empty.
    PromotionType,
    /// «Описание промоакции».
    PromotionDescription,
    /// «Размер скидки / выгоды / кешбэка».
    PromotionDiscount,
    /// «Промокод».
    PromotionCode,
    /// «Дата начала» of the promotion.
    PromotionFrom,
    /// «Дата окончания».
    PromotionTo,
    /// «Отдельная страница акции».
    PromotionUrl,
    /// «Своя оценка цены заявки, ₽».
    ExpectedCpa,
    /// «Начало периода» of the volume check.
    VolumeFrom,
    /// «Конец периода».
    VolumeTo,
    /// «Достижений выбранной цели».
    VolumeCount,
    /// «Ссылка на отчёт Метрики».
    VolumeEvidence,
}

/// Promotion types of the select (`G4_RSYA_PROMOTION_TYPES_V457`).
pub const PROMOTION_TYPES: [&str; 4] = ["скидка", "выгода", "кешбэк", "подарок"];

/// A field's value after its rule: dates `YYYY-MM-DD` or empty, the promotion type from the list.
pub fn normalize_field(field: Field, value: &str) -> Result<String, EditError> {
    let v = bounded(value)?;
    match field {
        Field::LaunchDate
        | Field::PromotionFrom
        | Field::PromotionTo
        | Field::VolumeFrom
        | Field::VolumeTo => {
            let t = v.trim();
            if t.is_empty() || iso_date(t).is_some() {
                Ok(t.to_owned())
            } else {
                Err(EditError::NoItem)
            }
        }
        Field::PromotionType => {
            if v.is_empty() || PROMOTION_TYPES.contains(&v.as_str()) {
                Ok(v)
            } else {
                Err(EditError::NoItem)
            }
        }
        _ => Ok(v),
    }
}

/// docs «Проверка объёма конверсий»: entering the count records the goal and counter it was checked for; changing
/// the period clears them; every entry stamps the check time.
pub fn volume_entry(
    check: &VolumeCheck,
    field: Field,
    value: &str,
    goal: &str,
    counter: &str,
    now: DateTime<Utc>,
) -> VolumeCheck {
    let mut c = check.clone();
    c.checked_at = Some(now);
    match field {
        Field::VolumeFrom => {
            c.from = value.to_owned();
            c.goal_id.clear();
            c.counter_id.clear();
        }
        Field::VolumeTo => {
            c.to = value.to_owned();
            c.goal_id.clear();
            c.counter_id.clear();
        }
        Field::VolumeCount => {
            c.count = value.to_owned();
            c.goal_id = goal.to_owned();
            c.counter_id = counter.to_owned();
        }
        Field::VolumeEvidence => c.evidence_url = value.to_owned(),
        _ => {}
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate0::BlockStatus;

    fn p(key: &str, i: f64, c: f64, b: f64) -> Phrase {
        Phrase {
            key: key.to_owned(),
            text: key.to_owned(),
            impressions: Some(i),
            clicks: Some(c),
            budget: Some(b),
        }
    }

    fn image(w: u32, h: u32) -> Image {
        Image {
            id: "i".into(),
            url: "/api/projects/x/site-images/y#a.jpg".into(),
            name: "a.jpg".into(),
            mime: "image/jpeg".into(),
            size: 200_000,
            width: w,
            height: h,
            link: false,
        }
    }

    fn ready_ad() -> Ad {
        let mut a = Ad::blank("a".into());
        a.headings = vec!["Пицца Маргарита".into()];
        a.texts = vec!["Горячая пицца с доставкой за 30 минут.".into()];
        a.images = vec![image(1080, 1080)];
        a
    }

    fn foundation() -> Foundation {
        Foundation {
            segment: "Семьи".into(),
            jtbd: "Когда голоден, хочу поесть".into(),
            offer: "Пицца за 30 минут".into(),
        }
    }

    #[test]
    fn limits_heading_text_and_words() {
        // docs «Ограничения Директа».
        let long = "а".repeat(60);
        assert_eq!(
            text_issues(&long, TextKind::Heading, true),
            vec![
                TextIssue::Shorten { over: 4 },
                TextIssue::LongWord {
                    word: long.clone(),
                    max: 22
                }
            ]
        );
        assert_eq!(
            text_issues("  ", TextKind::Heading, true),
            vec![TextIssue::Required]
        );
        assert!(text_issues("", TextKind::Callout, false).is_empty());
        // Narrow punctuation is counted apart: 81 regular characters + 3 commas pass, 82 do not.
        let text = format!("{}аа ,,,", "а б".repeat(26));
        assert!(text_issues(&text, TextKind::Text, true).is_empty());
        let text = format!("{}ааа ,,,", "а б".repeat(26));
        assert_eq!(
            text_issues(&text, TextKind::Text, true),
            vec![TextIssue::ShortenRegular { over: 1 }]
        );
        let narrow = format!("слово {}", "!".repeat(16));
        assert!(
            text_issues(&narrow, TextKind::Text, true).contains(&TextIssue::Narrow { over: 1 })
        );
        assert_eq!(
            text_issues("ftp://x", TextKind::Url, true),
            vec![TextIssue::UrlInvalid]
        );
        assert_eq!(
            text_issues("Скидка!", TextKind::SitelinkTitle, true),
            vec![TextIssue::SitelinkChars]
        );
        assert_eq!(
            text_issues(&"д".repeat(26), TextKind::Callout, false),
            vec![TextIssue::ShortenCallout { over: 1 }]
        );
    }

    #[test]
    fn images_family_and_size() {
        // docs «Изображения».
        assert_eq!(image_family(1920, 1080), ImageFamily::Wide);
        assert_eq!(image_family(800, 600), ImageFamily::Standard);
        assert_eq!(image_family(600, 800), ImageFamily::Standard);
        assert_eq!(image_family(1000, 300), ImageFamily::Unsupported);
        assert!(image_issues(&image(1080, 1080)).is_empty());
        assert_eq!(image_issues(&image(400, 400)), vec![ImageIssue::TooSmall]);
        assert_eq!(
            image_issues(&image(1000, 563)),
            vec![ImageIssue::WideTooSmall]
        );
        assert_eq!(image_issues(&image(1000, 300)), vec![ImageIssue::Ratio]);
        let mut webp = image(800, 800);
        webp.mime = "image/webp".into();
        webp.name = "a.webp".into();
        assert_eq!(image_issues(&webp), vec![ImageIssue::Format]);
        let link = Image {
            url: "https://site.ru/page".into(),
            link: true,
            ..Image::default()
        };
        assert_eq!(
            image_issues(&link),
            vec![
                ImageIssue::Format,
                ImageIssue::UnknownSize,
                ImageIssue::PageLink
            ]
        );
    }

    #[test]
    fn ad_check_lists_every_issue() {
        // docs «Проверка объявления».
        let a = ready_ad();
        assert!(ad_issues(&a, "https://pizza.ru/margarita/").is_empty());
        assert_eq!(
            ad_issues(&a, ""),
            vec![AdIssue::Landing {
                issue: TextIssue::Required
            }]
        );
        let blank = Ad::blank("b".into());
        let issues = ad_issues(&blank, "https://pizza.ru/");
        assert!(issues.contains(&AdIssue::NoHeading));
        assert!(issues.contains(&AdIssue::NoImage));
        let mut long = ready_ad();
        long.callouts = vec!["у".repeat(25); 4];
        assert!(ad_issues(&long, "https://pizza.ru/").contains(&AdIssue::CalloutsMobile));
        long.callouts = vec!["у".repeat(25); 6];
        assert!(ad_issues(&long, "https://pizza.ru/").contains(&AdIssue::CalloutsDesktop));
        let mut s = ready_ad();
        s.sitelinks = vec![Sitelink {
            title: "Меню".into(),
            ..Sitelink::default()
        }];
        assert_eq!(
            ad_issues(&s, "https://pizza.ru/"),
            vec![AdIssue::Sitelink {
                index: 1,
                issue: TextIssue::Required
            }]
        );
    }

    #[test]
    fn group_fixation_needs_a_positive_audience_condition() {
        let mut group = Group {
            audience: Audience {
                keywords: Some(String::new()),
                exclude: "Купил".into(),
                autotargeting: Some(false),
                ..Audience::default()
            },
            ads: vec![ready_ad()],
            ..Group::default()
        };
        assert!(!card_readiness(&group).audience_ready);
        group.audience.include = "Посмотрел карточку".into();
        assert!(card_readiness(&group).ready);
        assert!(group.keywords.is_empty());
    }

    #[test]
    fn group_fixation_needs_audience_and_complete_ad() {
        // docs «Фиксация группы РСЯ».
        let mut g = Group {
            name: "JTBD".into(),
            keywords: String::new(),
            interests: String::new(),
            audience: Audience::default(),
            ads: vec![ready_ad()],
        };
        assert!(!card_readiness(&g).ready);
        g.interests = "кулинария".into();
        assert_eq!(
            card_readiness(&g),
            CardReadiness {
                ready: true,
                audience_ready: true,
                complete_ads: 1
            }
        );
        assert_eq!(
            group_status(&g, &foundation(), "https://pizza.ru/"),
            BlockStatus::Ready
        );
        assert_eq!(
            group_status(&g, &Foundation::default(), "https://pizza.ru/"),
            BlockStatus::InProgress
        );
        let empty = Group {
            ads: vec![Ad::blank("x".into())],
            ..Group::default()
        };
        assert_eq!(
            group_status(&empty, &Foundation::default(), ""),
            BlockStatus::NotStarted
        );
        assert_eq!(
            group_issues(&empty, &Foundation::default()),
            vec![
                GroupIssue::Name,
                GroupIssue::Segment,
                GroupIssue::Jtbd,
                GroupIssue::Offer,
                GroupIssue::Audience
            ]
        );
    }

    #[test]
    fn default_keywords_take_normal_phrases() {
        // docs «Группы РСЯ»: «← Gate 1 · N · Норма».
        let phrases = vec![
            p("пицца", 1000.0, 50.0, 1000.0),
            p("пицца маргарита", 500.0, 20.0, 400.0),
            p("пицца дорого", 100.0, 10.0, 800.0),
            p("пицца", 1000.0, 50.0, 1000.0),
        ];
        assert_eq!(
            default_keywords(&phrases, &HashSet::new()),
            vec!["пицца", "пицца маргарита"]
        );
        let mut flagged = HashSet::from([phrases[0].key.clone()]);
        assert_eq!(
            default_keywords(&phrases, &flagged),
            vec!["пицца маргарита"]
        );
        flagged.insert(phrases[1].key.clone());
        assert!(default_keywords(&phrases, &flagged).is_empty());
    }

    #[test]
    fn volume_check_seven_fresh_days_for_the_goal() {
        // docs «Проверка объёма конверсий».
        let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let now = Utc::now();
        let check = VolumeCheck {
            from: "2026-11-30".into(),
            to: "2026-12-06".into(),
            count: "12".into(),
            evidence_url: "https://metrika.yandex.ru/r".into(),
            checked_at: Some(now),
            goal_id: "123".into(),
            counter_id: "456".into(),
        };
        let v = volume(&check, "123", "456", today, now);
        assert!(v.complete && v.passed);
        assert_eq!(v.message, VolumeMessage::Confirmed { count: 12 });
        assert_eq!(v.tone, VolumeTone::Medium);
        let v = volume(&check, "", "456", today, now);
        assert_eq!(v.message, VolumeMessage::GoalChanged);
        let mut six = check.clone();
        six.from = "2026-12-01".into();
        assert_eq!(
            volume(&six, "123", "456", today, now).message,
            VolumeMessage::NotSeven
        );
        let old = volume(&check, "123", "456", today + Duration::days(5), now);
        assert_eq!(old.message, VolumeMessage::Stale);
        assert_eq!(
            volume(&VolumeCheck::default(), "", "", today, now).message,
            VolumeMessage::Unchecked
        );
        let mut low = check.clone();
        low.count = "4".into();
        let v = volume(&low, "123", "456", today, now);
        assert_eq!((v.passed, v.tone), (false, VolumeTone::Low));
        // Entering the count records the goal; changing the period clears it.
        let e = volume_entry(
            &VolumeCheck::default(),
            Field::VolumeCount,
            "5",
            "g",
            "c",
            now,
        );
        assert_eq!((e.goal_id.as_str(), e.counter_id.as_str()), ("g", "c"));
        let e = volume_entry(&e, Field::VolumeFrom, "2026-11-30", "g", "c", now);
        assert!(e.goal_id.is_empty());
    }

    #[test]
    fn strategy_from_search_forecast() {
        // docs «Стратегия РСЯ»: expected = Search budget ÷ base leads; price ×2; weekly budget ×10.
        let groups = vec![
            vec![p("a", 1000.0, 100.0, 2000.0)],
            vec![p("b", 500.0, 40.0, 1000.0)],
        ];
        let unchecked = volume(
            &VolumeCheck::default(),
            "",
            "",
            NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
            Utc::now(),
        );
        let d = direct_panel(&groups, "", &unchecked);
        assert!(d.has_search);
        // 3000 ₽ ÷ (5 + 2) leads = 428.571… → 428.58.
        assert_eq!(d.expected, Some(428.58));
        assert_eq!(d.price, Some(857.16));
        assert_eq!(d.budget, Some(8571.6));
        assert_eq!(d.expected_ten, Some(4285.8));
        assert_eq!(d.strategy, Strategy::MaxConversions);
        assert_eq!(d.budget_status, BudgetStatus::Enough);
        let none = direct_panel(&[], "", &unchecked);
        assert_eq!(none.missing, vec![SearchMissing::NoGroups]);
        assert_eq!(none.budget_status, BudgetStatus::Missing);
        let own = direct_panel(&[], "10", &unchecked);
        assert_eq!((own.price, own.budget), (Some(20.0), Some(200.0)));
        assert_eq!(own.budget_status, BudgetStatus::BelowMinimum);
        let partial = direct_panel(
            &[vec![
                p("a", 10.0, 1.0, 10.0),
                Phrase {
                    key: "b".into(),
                    text: "b".into(),
                    impressions: Some(5.0),
                    clicks: None,
                    budget: None,
                },
            ]],
            "",
            &unchecked,
        );
        assert!(partial.missing.contains(&SearchMissing::Budget {
            group: 1,
            known: 1,
            count: 2
        }));
        assert_eq!(money_up(1.001), 1.01);
        assert_eq!(money_up(2.0), 2.0);
    }

    #[test]
    fn campaign_issues_and_launch_count() {
        // docs «Запуск РСЯ».
        let unchecked = volume(
            &VolumeCheck::default(),
            "",
            "",
            NaiveDate::from_ymd_opt(2026, 12, 7).unwrap(),
            Utc::now(),
        );
        let panel = direct_panel(&[], "", &unchecked);
        let c = CampaignInput {
            placements: vec![Placement::default()],
            ..CampaignInput::default()
        };
        assert_eq!(
            campaign_issues(&c, &panel, &unchecked),
            vec![
                CampaignIssue::Geography,
                CampaignIssue::Volume,
                CampaignIssue::Search,
                CampaignIssue::Budget,
                CampaignIssue::Counter,
                CampaignIssue::Goal,
                CampaignIssue::Placement { index: 1 }
            ]
        );
        let count = launch_count(
            false,
            &[(true, BlockStatus::Ready), (false, BlockStatus::InProgress)],
        );
        assert_eq!(
            count,
            LaunchCount {
                ready: 1,
                total: 3,
                groups_ready: 1,
                fixed: 1
            }
        );
        assert_eq!(card_status(false, false, false), BlockStatus::NotStarted);
        assert_eq!(card_status(true, true, true), BlockStatus::Ready);
    }

    #[test]
    fn placements_starter_and_own() {
        // docs «Запрет показов».
        let rows = vec![
            Placement {
                id: "1".into(),
                placement: "games.mail.ru".into(),
                reason: String::new(),
            },
            Placement {
                id: "2".into(),
                placement: "Bad.ru".into(),
                reason: String::new(),
            },
            Placement {
                id: "3".into(),
                placement: "bad.ru".into(),
                reason: String::new(),
            },
        ];
        assert_eq!(
            placement_duplicate(&rows, 0),
            Some(PlacementDuplicate::Starter)
        );
        assert_eq!(placement_duplicate(&rows, 1), Some(PlacementDuplicate::Own));
        let copy = exclusions_copy(&rows);
        assert!(copy.ends_with(",checko.ru,com.pixel.art.coloring.color.number,Bad.ru"));
    }

    #[test]
    fn launch_names_dates_and_extras() {
        // docs «Запуск РСЯ».
        assert_eq!(
            campaign_name("РСЯ", "Маргарита", "Яндекс Директ"),
            "РСЯ - Маргарита - Яндекс Директ"
        );
        assert_eq!(
            campaign_name("", "Маргарита", ""),
            "не задано - Маргарита - не задано"
        );
        let sunday = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        assert_eq!(
            next_monday(sunday),
            NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()
        );
        assert_eq!(
            next_monday(sunday + Duration::days(1)),
            sunday + Duration::days(1)
        );
        assert!(is_monday("2026-12-07"));
        assert!(!is_monday("2026-12-06"));
        assert_eq!(
            competitor_domains(["https://www.Dodo.ru/menu", "dodo.ru", "", "localhost"]),
            vec!["dodo.ru"]
        );
        let mut a = ready_ad();
        a.callouts = vec!["Быстро".into(), "".into(), "Быстро".into()];
        a.sitelinks = vec![Sitelink {
            title: "Меню".into(),
            description: String::new(),
            url: "https://p.ru/menu".into(),
        }];
        assert_eq!(
            launch_extras(std::slice::from_ref(&a), false),
            vec!["Быстро"]
        );
        assert_eq!(launch_extras(&[a], true), vec!["Меню | https://p.ru/menu"]);
        assert_eq!(cta_category("Оформить заказ"), CtaCategory::Order);
        assert_eq!(
            cta_category("Оставить заявку на расчёт"),
            CtaCategory::Request
        );
        assert_eq!(cta_category(""), CtaCategory::More);
    }

    #[test]
    fn edits_respect_limits() {
        // docs «Редактирование группы РСЯ».
        let mut n = 0;
        let mut id = || {
            n += 1;
            format!("id{n}")
        };
        let c = Content {
            ads: vec![Ad::blank("a".into())],
            ..Content::default()
        };
        let c = apply(&c, &Edit::AdAdd, &mut id).unwrap();
        let c = apply(&c, &Edit::AdDuplicate { ad: "a".into() }, &mut id).unwrap();
        assert_eq!(c.ads.len(), 3);
        assert_eq!(apply(&c, &Edit::AdAdd, &mut id), Err(EditError::Limit));
        let one = Content {
            ads: vec![Ad::blank("a".into())],
            ..Content::default()
        };
        assert_eq!(
            apply(&one, &Edit::AdRemove { ad: "a".into() }, &mut id),
            Err(EditError::Last)
        );
        assert_eq!(
            apply(
                &one,
                &Edit::ItemRemove {
                    ad: "a".into(),
                    list: AdList::Headings,
                    index: 0
                },
                &mut id
            ),
            Err(EditError::Last)
        );
        // A callout typed into the third empty slot pads the list; clearing it drops the empty tail.
        let c = apply(
            &one,
            &Edit::Item {
                ad: "a".into(),
                list: AdList::Callouts,
                index: 2,
                value: "Быстро".into(),
            },
            &mut id,
        )
        .unwrap();
        assert_eq!(c.ads[0].callouts, vec!["", "", "Быстро"]);
        let c = apply(
            &c,
            &Edit::Item {
                ad: "a".into(),
                list: AdList::Callouts,
                index: 2,
                value: String::new(),
            },
            &mut id,
        )
        .unwrap();
        assert!(c.ads[0].callouts.is_empty());
        let c = apply(
            &one,
            &Edit::ImageAdd {
                ad: "a".into(),
                image: image(800, 800),
            },
            &mut id,
        )
        .unwrap();
        assert_eq!(c.ads[0].preview_image, c.ads[0].images[0].id);
        let c = apply(
            &c,
            &Edit::ItemRemove {
                ad: "a".into(),
                list: AdList::Images,
                index: 0,
            },
            &mut id,
        )
        .unwrap();
        assert!(c.ads[0].preview_image.is_empty());
        assert_eq!(
            normalize_field(Field::PromotionType, "акция"),
            Err(EditError::NoItem)
        );
        assert_eq!(
            normalize_field(Field::LaunchDate, "2026-12-07").unwrap(),
            "2026-12-07"
        );
        assert_eq!(
            normalize_field(Field::LaunchDate, "07.12.2026"),
            Err(EditError::NoItem)
        );
    }
}
