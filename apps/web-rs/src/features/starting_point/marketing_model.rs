//! Pure state of «Текущее состояние маркетинговой системы · Компания»: the
//! edited document, its request, the table rows and `platform-url.ts`.

use std::collections::{BTreeMap, HashSet};

use guru_contracts::{
    ChannelInput, ChannelItem, CustomPage, InfraInput, InfraItem, LegalAnswers, ManualIntent,
    MarketingSystem, MarketingSystemRequest, PageGroup, PageType, PlatformInput, Product, Question,
    RowSource, ToolStatus, Uuid,
};
use serde_json::Value;
use url::Url;

use crate::forms::serial_save::{js_trim, or_null};

/// `PlatformDoc` of `platform.tsx`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlatformDoc {
    pub hub_name: String,
    pub fixed: BTreeMap<String, String>,
    pub categories: BTreeMap<Uuid, String>,
    pub products: BTreeMap<Uuid, String>,
    pub pages: Vec<CustomPage>,
    pub legal: LegalAnswers,
    pub intents: BTreeMap<String, ManualIntent>,
}

/// The page whose address a URL field edits.
#[derive(Clone, Debug, PartialEq)]
pub enum UrlOf {
    Fixed(String),
    Category(Uuid),
    Product(Uuid),
    Page(Uuid),
}

impl PlatformDoc {
    /// `None` when no address was ever set; an empty one is «cleared».
    pub fn url(&self, of: &UrlOf) -> Option<&str> {
        match of {
            UrlOf::Fixed(key) => self.fixed.get(key).map(String::as_str),
            UrlOf::Category(id) => self.categories.get(id).map(String::as_str),
            UrlOf::Product(id) => self.products.get(id).map(String::as_str),
            UrlOf::Page(id) => self.page(*id).map(|page| page.url.as_str()),
        }
    }

    pub fn set_url(&mut self, of: &UrlOf, url: String) {
        match of {
            UrlOf::Fixed(key) => {
                self.fixed.insert(key.clone(), url);
            }
            UrlOf::Category(id) => {
                self.categories.insert(*id, url);
            }
            UrlOf::Product(id) => {
                self.products.insert(*id, url);
            }
            UrlOf::Page(id) => self.edit_page(*id, |page| page.url = url),
        }
    }

    /// Every address in use, with the site's own.
    pub fn occupied(&self, website: &str) -> Vec<String> {
        std::iter::once(website)
            .chain(self.fixed.values().map(String::as_str))
            .chain(self.categories.values().map(String::as_str))
            .chain(self.products.values().map(String::as_str))
            .chain(self.pages.iter().map(|page| page.url.as_str()))
            .map(str::to_owned)
            .collect()
    }

    pub fn page(&self, id: Uuid) -> Option<&CustomPage> {
        self.pages.iter().find(|page| page.id == id)
    }

    pub fn edit_page(&mut self, id: Uuid, edit: impl FnOnce(&mut CustomPage)) {
        if let Some(page) = self.pages.iter_mut().find(|page| page.id == id) {
            edit(page);
        }
    }
}

/// The whole block is one document saved with one version.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Doc {
    pub platform: PlatformDoc,
    pub infra: Vec<InfraItem>,
    pub channels: Vec<ChannelItem>,
}

impl Doc {
    pub fn new(system: &MarketingSystem) -> Self {
        let p = system.platform.clone();
        Self {
            platform: PlatformDoc {
                hub_name: p.hub_name,
                fixed: p.fixed,
                categories: p.categories,
                products: p.products,
                pages: p.pages,
                legal: p.legal,
                intents: p.intents,
            },
            infra: system.infra.clone(),
            channels: system.channels.clone(),
        }
    }

    /// Take the server's visibility and source links: they depend on every
    /// row's status.
    pub fn take_view(&mut self, system: &MarketingSystem) {
        if self.infra.len() != system.infra.len() || self.channels.len() != system.channels.len() {
            return;
        }
        for (row, saved) in self.infra.iter_mut().zip(&system.infra) {
            row.visible = saved.visible;
            row.source.clone_from(&saved.source);
        }
        for (row, saved) in self.channels.iter_mut().zip(&system.channels) {
            row.visible = saved.visible;
            row.source.clone_from(&saved.source);
        }
    }

    pub fn request(&self) -> MarketingSystemRequest {
        let p = self.platform.clone();
        MarketingSystemRequest {
            platform: PlatformInput {
                hub_name: or_null(&p.hub_name),
                fixed: p.fixed,
                categories: p.categories,
                products: p.products,
                pages: p.pages,
                legal: p.legal,
                intents: p.intents,
            },
            infra: self
                .infra
                .iter()
                .map(|row| InfraInput {
                    key: row.key.clone(),
                    name: row.key.is_none().then(|| row.name.clone()),
                    status: row.status,
                    comment: row.comment.as_deref().and_then(or_null),
                })
                .collect(),
            channels: self
                .channels
                .iter()
                .map(|row| {
                    if row.key.is_some() {
                        ChannelInput {
                            key: row.key.clone(),
                            status: row.status,
                            ..Default::default()
                        }
                    } else {
                        ChannelInput {
                            key: None,
                            channel: or_null(&row.channel),
                            platform: or_null(&row.platform),
                            kind: or_null(&row.kind),
                            materials: or_null(&row.materials),
                            status: row.status,
                        }
                    }
                })
                .collect(),
        }
    }

    pub fn rows(&self, section: Section) -> Vec<Row> {
        match section {
            Section::Infra => self.infra.iter().map(infra_row).collect(),
            Section::Channels => self.channels.iter().map(channel_row).collect(),
        }
    }

    pub fn set_status(&mut self, section: Section, index: usize, status: Option<ToolStatus>) {
        let target = match section {
            Section::Infra => self.infra.get_mut(index).map(|row| &mut row.status),
            Section::Channels => self.channels.get_mut(index).map(|row| &mut row.status),
        };
        if let Some(target) = target {
            *target = status;
        }
    }

    pub fn remove(&mut self, section: Section, index: usize) {
        match section {
            Section::Infra if index < self.infra.len() => {
                self.infra.remove(index);
            }
            Section::Channels if index < self.channels.len() => {
                self.channels.remove(index);
            }
            _ => {}
        }
    }

    pub fn add_tool(&mut self, name: String) {
        self.infra.push(InfraItem {
            comment: None,
            group: None,
            hint: None,
            key: None,
            name,
            platform: String::new(),
            role: String::new(),
            source: None,
            status: None,
            visible: true,
        });
    }

    pub fn add_channel(&mut self) {
        self.channels.push(ChannelItem {
            channel: String::new(),
            key: None,
            kind: String::new(),
            materials: String::new(),
            platform: String::new(),
            source: None,
            status: None,
            visible: true,
        });
    }

    pub fn field(&self, field: Field, index: usize) -> String {
        match field {
            Field::Comment => self.infra.get(index).and_then(|row| row.comment.clone()),
            Field::Kind => self.channels.get(index).map(|row| row.kind.clone()),
            Field::Platform => self.channels.get(index).map(|row| row.platform.clone()),
            Field::Channel => self.channels.get(index).map(|row| row.channel.clone()),
        }
        .unwrap_or_default()
    }

    pub fn set_field(&mut self, field: Field, index: usize, value: String) {
        if field == Field::Comment {
            if let Some(row) = self.infra.get_mut(index) {
                row.comment = Some(value);
            }
        } else if let Some(row) = self.channels.get_mut(index) {
            match field {
                Field::Kind => row.kind = value,
                Field::Platform => row.platform = value,
                _ => row.channel = value,
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Infra,
    Channels,
}

impl Section {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Infra => "infra",
            Self::Channels => "channels",
        }
    }
}

/// The text cells edited in the tables: the CRM's comment and a custom
/// channel's three cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Comment,
    Kind,
    Platform,
    Channel,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub key: Option<String>,
    pub visible: bool,
    pub source: Option<RowSource>,
    pub status: Option<ToolStatus>,
    pub group: String,
    pub name: String,
    pub name_title: String,
    pub platform: String,
    pub role: String,
    pub role_title: String,
}

fn infra_row(row: &InfraItem) -> Row {
    let crm = row.key.as_deref() == Some("crm");
    Row {
        key: row.key.clone(),
        visible: row.visible,
        source: row.source.clone(),
        status: row.status,
        group: row.group.clone().unwrap_or_default(),
        name: row.name.clone(),
        name_title: row.comment.clone().filter(|_| !crm).unwrap_or_default(),
        platform: row.platform.clone(),
        role: row.role.clone(),
        role_title: row.hint.clone().unwrap_or_default(),
    }
}

fn channel_row(row: &ChannelItem) -> Row {
    let name = [&row.kind, &row.platform, &row.channel]
        .into_iter()
        .find(|text| !text.is_empty());
    Row {
        key: row.key.clone(),
        visible: row.visible,
        source: row.source.clone(),
        status: row.status,
        group: row.channel.clone(),
        name: name.cloned().unwrap_or_default(),
        name_title: String::new(),
        platform: row.platform.clone(),
        role: row.channel.clone(),
        role_title: row.materials.clone(),
    }
}

/// The rows of one table in order, each with the group heading above it: a
/// heading is shown where a non-empty group differs from the previous row's.
pub fn grouped(rows: &[Row], visible: bool) -> Vec<(usize, Option<String>)> {
    let mut previous = "";
    rows.iter()
        .enumerate()
        .filter(|(_, row)| row.visible == visible)
        .map(|(index, row)| {
            let heading = !row.group.is_empty() && row.group != previous;
            previous = &row.group;
            (index, heading.then(|| row.group.clone()))
        })
        .collect()
}

/// A page or product row of «Коммерческие страницы», in table order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CatalogRow {
    Category(Uuid),
    /// A product under a category, or without one.
    Product(Option<Uuid>, Uuid),
}

pub fn categorized(categories: &[Uuid], products: &[Product]) -> Vec<CatalogRow> {
    categories
        .iter()
        .flat_map(|&category| {
            std::iter::once(CatalogRow::Category(category)).chain(
                products
                    .iter()
                    .filter(move |p| {
                        p.primary_category_id == Some(category)
                            || p.additional_category_ids.contains(&category)
                    })
                    .map(move |p| CatalogRow::Product(Some(category), p.id)),
            )
        })
        .collect()
}

pub fn uncategorized(products: &[Product]) -> Vec<CatalogRow> {
    products
        .iter()
        .filter(|p| p.primary_category_id.is_none() && p.additional_category_ids.is_empty())
        .map(|p| CatalogRow::Product(None, p.id))
        .collect()
}

/// Custom commercial pages of the catalog list or of «Дополнительные страницы».
pub fn commercial_pages(pages: &[CustomPage], catalog: bool) -> Vec<Uuid> {
    pages
        .iter()
        .filter(|p| {
            p.group == PageGroup::Commercial
                && matches!(p.page_type, PageType::Category | PageType::Product) == catalog
        })
        .map(|p| p.id)
        .collect()
}

/// The group and the option values of a legal question.
pub const fn question(question: Question) -> (&'static str, &'static [&'static str]) {
    match question {
        Question::ProcessesPersonalData | Question::TrackingConsent => {
            ("personal", &["true", "false"])
        }
        Question::DataBasis => ("personal", &["consent", "contract", "other"]),
        Question::Audience => ("business", &["b2c", "b2b", "mixed", "none"]),
        Question::SaleType => (
            "sale",
            &[
                "shipped_goods",
                "goods",
                "services",
                "shipped_goods_services",
                "goods_services",
            ],
        ),
        Question::DistanceGoods => ("sale", &["true", "false"]),
        Question::Contract => ("sale", &["public", "individual"]),
        Question::SiteFunctions => (
            "usage",
            &[
                "informational",
                "own_shop",
                "service",
                "ugc",
                "aggregator",
                "consumer_aggregator",
                "digital_platform",
                "social_network",
                "both",
            ],
        ),
        Question::SiteRulesPlacement => ("usage", &["offer", "page"]),
    }
}

/// An answer as its option value; empty when it is not given.
pub fn answer(legal: &LegalAnswers, question: Question) -> String {
    match serde_json::to_value(legal)
        .ok()
        .and_then(|answers| answers.get(question.as_str()).cloned())
    {
        Some(Value::String(text)) => text,
        Some(Value::Bool(value)) => value.to_string(),
        _ => String::new(),
    }
}

pub fn set_answer(legal: &mut LegalAnswers, question: Question, option: &str) {
    let value = match option {
        "" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        text => Value::String(text.to_owned()),
    };
    if let Ok(mut answers) = serde_json::to_value(&*legal) {
        answers[question.as_str()] = value;
        if let Ok(next) = serde_json::from_value(answers) {
            *legal = next;
        }
    }
}

/// `String.prototype.normalize('NFC')`, by the browser as in React.
#[cfg(target_arch = "wasm32")]
fn composed(name: &str) -> String {
    js_sys::JsString::from(name).normalize("NFC").into()
}

#[cfg(not(target_arch = "wasm32"))]
fn composed(name: &str) -> String {
    name.to_owned()
}

/// Lower-case, Cyrillic transliterated, anything but `a-z0-9` → `-`, collapsed
/// and trimmed.
pub fn url_slug(name: &str) -> String {
    let mut slug = String::new();
    for c in composed(name).to_lowercase().chars() {
        let text = match c {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'е' => "e",
            'ё' => "yo",
            'ж' => "zh",
            'з' => "z",
            'и' => "i",
            'й' => "j",
            'к' => "k",
            'л' => "l",
            'м' => "m",
            'н' => "n",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => "u",
            'ф' => "f",
            'х' => "kh",
            'ц' => "c",
            'ч' => "ch",
            'ш' => "sh",
            'щ' => "shch",
            'ы' => "y",
            'э' => "eh",
            'ю' => "yu",
            'я' => "ya",
            'ъ' | 'ь' => "",
            'a'..='z' | '0'..='9' => {
                slug.push(c);
                continue;
            }
            _ => {
                if !slug.ends_with('-') {
                    slug.push('-');
                }
                continue;
            }
        };
        slug.push_str(text);
    }
    slug.trim_matches('-').to_owned()
}

fn site_origin(home: &str) -> Option<String> {
    let url = Url::parse(home).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.origin().ascii_serialization())
}

/// «Из названия»: `<site origin>/<slug>` (or `/<slug>` without a valid site
/// URL); `-2`, `-3`… when another page already has it. Empty when the name
/// gives no slug.
pub fn seo_url_from_name(name: &str, home: &str, occupied: &[String]) -> String {
    let slug = url_slug(name);
    if slug.is_empty() {
        return String::new();
    }
    let origin = site_origin(home);
    let address = |path: &str| format!("{}/{path}", origin.as_deref().unwrap_or_default());
    let base = Url::parse(origin.as_deref().unwrap_or("https://seo-address.invalid/")).ok();
    let key = |value: &str| {
        Url::options()
            .base_url(base.as_ref())
            .parse(value)
            .map_or_else(
                |_| value.to_owned(),
                |url| {
                    let path = url.path().trim_end_matches('/');
                    format!("{}{path}", url.origin().ascii_serialization())
                },
            )
    };
    let taken: HashSet<String> = occupied
        .iter()
        .filter(|url| !js_trim(url).is_empty())
        .map(|url| key(url))
        .collect();
    let mut candidate = address(&slug);
    let mut suffix = 2;
    while taken.contains(&key(&candidate)) {
        candidate = address(&format!("{slug}-{suffix}"));
        suffix += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cases of `platform-url.test.ts`.
    #[test]
    fn platform_names_become_unique_site_addresses() {
        assert_eq!(url_slug("Платья мини 2024"), "platya-mini-2024");
        assert_eq!(url_slug("  Щётки & Co!  "), "shchyotki-co");
        assert_eq!(url_slug("!!!"), "");
        let seo = |name: &str, home: &str, occupied: &[&str]| {
            let occupied: Vec<_> = occupied.iter().map(|u| (*u).to_owned()).collect();
            seo_url_from_name(name, home, &occupied)
        };
        assert_eq!(
            seo("Платья", "https://shop.ru/", &[]),
            "https://shop.ru/platya"
        );
        assert_eq!(seo("Платья", "shop.ru", &[]), "/platya");
        assert_eq!(
            seo(
                "Платья",
                "https://shop.ru",
                &["https://shop.ru/platya/", "https://shop.ru/platya-2"]
            ),
            "https://shop.ru/platya-3"
        );
        assert_eq!(seo("Платья", "", &["/platya"]), "/platya-2");
        assert_eq!(seo("!!", "https://shop.ru", &[]), "");
    }

    #[test]
    fn requests_keep_only_what_a_row_may_change() {
        let mut doc = Doc::default();
        doc.add_tool("Своя".into());
        doc.add_channel();
        doc.infra.push(InfraItem {
            key: Some("crm".into()),
            comment: Some(" ".into()),
            name: "CRM".into(),
            ..doc.infra[0].clone()
        });
        doc.set_field(Field::Platform, 0, "VK".into());
        doc.set_status(Section::Channels, 0, Some(ToolStatus::Works));
        let request = doc.request();
        assert_eq!(request.platform.hub_name, None);
        assert_eq!(request.infra[0].name.as_deref(), Some("Своя"));
        assert_eq!(request.infra[1].name, None);
        assert_eq!(request.infra[1].comment, None);
        assert_eq!(request.channels[0].platform.as_deref(), Some("VK"));
        assert_eq!(request.channels[0].kind, None);
        assert_eq!(request.channels[0].status, Some(ToolStatus::Works));
        assert_eq!(doc.rows(Section::Channels)[0].name, "VK");
        doc.remove(Section::Channels, 0);
        assert!(doc.channels.is_empty());
    }

    #[test]
    fn group_headings_follow_the_shown_rows() {
        let row = |group: &str, visible| Row {
            group: group.into(),
            visible,
            ..Default::default()
        };
        let rows = [
            row("a", true),
            row("b", false),
            row("a", true),
            row("", true),
            row("a", true),
        ];
        let heading = || Some("a".to_owned());
        assert_eq!(
            grouped(&rows, true),
            [(0, heading()), (2, None), (3, None), (4, heading())]
        );
        assert_eq!(grouped(&rows, false), [(1, Some("b".to_owned()))]);
    }

    #[test]
    fn legal_answers_are_edited_by_option_value() {
        let mut legal = LegalAnswers::default();
        for (q, option) in [
            (Question::DistanceGoods, "false"),
            (Question::SiteFunctions, "ugc"),
        ] {
            assert_eq!(answer(&legal, q), "");
            set_answer(&mut legal, q, option);
            assert_eq!(answer(&legal, q), option);
            assert!(question(q).1.contains(&option));
        }
        assert_eq!(legal.distance_goods, Some(false));
        set_answer(&mut legal, Question::DistanceGoods, "");
        assert_eq!(legal.distance_goods, None);
        assert_eq!(answer(&legal, Question::SiteFunctions), "ugc");
    }
}
