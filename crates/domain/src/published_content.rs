//! A field-by-field comparison against an explicitly confirmed Gate 1 page version.
use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::{legal_check::Response, metrika_landing::page_identity, site_product_page::Section};

pub type Fields = BTreeMap<String, String>;
pub type Sections = BTreeMap<String, Fields>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub section: String,
    pub url: String,
    pub fields: Fields,
    pub confirmed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Match,
    Different,
    Unverifiable,
    NotConfirmed,
    NotChecked,
    Stale,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct FieldResult {
    pub section: String,
    pub key: String,
    pub expected: Option<String>,
    pub observed: Option<String>,
    pub verdict: Verdict,
    pub reason: Option<String>,
    pub critical: bool,
    pub confirmed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ContentObservation {
    pub requested_url: String,
    pub final_url: String,
    pub canonical: Vec<String>,
    pub http_status: Option<u16>,
    pub error: Option<String>,
    pub checked_at: DateTime<Utc>,
    pub fields: Vec<FieldResult>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ContentComparison {
    pub url: String,
    pub fields: Vec<FieldResult>,
    pub latest: Option<ContentObservation>,
}

/// The fields belonging to each explicit product-page decision. A different section never confirms them.
pub fn product_sections(
    values: &Fields,
    conditions: &[crate::site_product_page::Condition],
) -> Sections {
    let mut sections = Sections::new();
    let definitions: [(Section, &[&str]); 8] = [
        (
            Section::Hero,
            &[
                "h1",
                "price",
                "button_primary",
                "button_secondary",
                "short_description",
            ],
        ),
        (
            Section::Delivery,
            &["delivery_title", "delivery_description"],
        ),
        (
            Section::Meaning,
            &["meaning_title", "meaning_text", "meaning_button"],
        ),
        (Section::Creation, &["creation"]),
        (Section::Reviews, &["reviews_title", "reviews_has_cases"]),
        (
            Section::FinalCta,
            &[
                "final_heading",
                "final_cta_description",
                "final_cta_name",
                "final_cta_phone",
                "final_cta_topic",
                "final_cta_consent",
                "final_cta_consent_link",
                "final_cta_button",
                "final_cta_destination",
            ],
        ),
        (Section::PageHeading, &["page_title", "page_description"]),
        (
            Section::Seo,
            &["seo_title", "seo_description", "seo_keywords"],
        ),
    ];
    for (section, keys) in definitions {
        sections.insert(section.key().into(), selected(values, keys));
    }
    let delivery = sections.entry(Section::Delivery.key().into()).or_default();
    for condition in conditions.iter().filter(|condition| condition.filled()) {
        delivery.insert(
            format!("condition:{}:title", condition.id),
            condition.title.clone(),
        );
        delivery.insert(
            format!("condition:{}:description", condition.id),
            condition.description.clone(),
        );
    }
    sections
}

pub fn hub_sections(values: &Fields) -> Sections {
    let keys = [
        "h1",
        "intro",
        "lead_title",
        "lead_body",
        "lead_button",
        "trust_has_reviews",
        "trust_reference",
        "breadcrumbs_path",
        "final_cta",
        "final_target",
        "page_title",
        "page_description",
        "seo_title",
        "seo_description",
        "seo_keywords",
    ];
    BTreeMap::from([("catalog-hub".into(), selected(values, &keys))])
}

fn selected(values: &Fields, keys: &[&str]) -> Fields {
    keys.iter()
        .filter_map(|key| {
            values
                .get(*key)
                .filter(|v| !v.trim().is_empty())
                .map(|v| ((*key).into(), v.clone()))
        })
        .collect()
}

fn normalized(s: &str) -> String {
    crate::legal_check::decode_entities(s)
        .replace("&nbsp;", "\u{a0}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Keep functional query parameters and case-sensitive paths; only a same-site HTTP→HTTPS or WWW redirect
/// and tracking parameters can identify the same published page.
pub fn same_page(a: &str, b: &str) -> bool {
    let (Some(a), Some(b)) = (
        page_identity(a).and_then(|u| Url::parse(&u).ok()),
        page_identity(b).and_then(|u| Url::parse(&u).ok()),
    ) else {
        return false;
    };
    let host = |u: &Url| {
        u.host_str()
            .unwrap_or_default()
            .trim_start_matches("www.")
            .to_owned()
    };
    host(&a) == host(&b)
        && a.path() == b.path()
        && a.query() == b.query()
        && a.port_or_known_default().is_some()
        && b.port_or_known_default().is_some()
        && a.port().is_none()
        && b.port().is_none()
        && !(a.scheme() == "https" && b.scheme() == "http")
}

fn critical(key: &str) -> bool {
    matches!(
        key,
        "price"
            | "button_primary"
            | "button_secondary"
            | "final_cta_button"
            | "final_cta_destination"
            | "final_cta"
            | "final_target"
            | "lead_button"
    ) || key.starts_with("condition:")
        || key.starts_with("delivery_")
}

fn tag(node: &Handle) -> &str {
    match &node.data {
        NodeData::Element { name, .. } => name.local.as_ref(),
        _ => "",
    }
}

fn attr(node: &Handle, key: &str) -> Option<String> {
    let NodeData::Element { attrs, .. } = &node.data else {
        return None;
    };
    attrs
        .borrow()
        .iter()
        .find(|attr| &*attr.name.local == key)
        .map(|attr| attr.value.to_string())
}

fn has_class(node: &Handle, names: &[&str]) -> bool {
    attr(node, "class")
        .is_some_and(|classes| classes.split_whitespace().any(|name| names.contains(&name)))
}

fn hidden(node: &Handle) -> bool {
    if matches!(
        tag(node),
        "nav" | "footer" | "aside" | "script" | "style" | "template" | "svg" | "noscript"
    ) || attr(node, "hidden").is_some()
        || attr(node, "aria-hidden").as_deref() == Some("true")
    {
        return true;
    }
    if attr(node, "style").is_some_and(|s| {
        let s = s.to_ascii_lowercase().replace(char::is_whitespace, "");
        s.contains("display:none") || s.contains("visibility:hidden")
    }) {
        return true;
    }
    has_class(
        node,
        &[
            "related-products",
            "recommendations",
            "t-store__card",
            "t-store__relevants",
            "t-store__related",
            "t-catalog__card",
            "t-catalog__prod-popup",
            "t-popup",
            "t706__cartwin",
            "t-menu-popover",
            "t-header",
            "t-footer",
        ],
    )
}

fn descendants(root: &Handle, visible_only: bool) -> impl Iterator<Item = Handle> {
    let mut pending = vec![root.clone()];
    std::iter::from_fn(move || {
        while let Some(node) = pending.pop() {
            if visible_only && hidden(&node) {
                continue;
            }
            pending.extend(node.children.borrow().iter().rev().cloned());
            return Some(node);
        }
        None
    })
}

fn visible_text(node: &Handle) -> String {
    let mut text = String::new();
    for (index, child) in descendants(node, true).enumerate() {
        if index >= 1024 {
            return String::new();
        }
        if let NodeData::Text { contents } = &child.data {
            text.push_str(&contents.borrow());
            if text.len() > 16_000 {
                return String::new();
            }
        }
    }
    normalized(&text)
}

fn unique(values: impl IntoIterator<Item = String>) -> Option<String> {
    let mut set: BTreeSet<_> = values
        .into_iter()
        .map(|v| normalized(&v))
        .filter(|v| !v.is_empty())
        .collect();
    (set.len() == 1).then(|| set.pop_first()).flatten()
}

fn head_text(document: &RcDom, name: &str, meta: bool) -> Option<String> {
    let head = descendants(&document.document, false).find(|node| tag(node) == "head")?;
    unique(head.children.borrow().iter().filter_map(|node| {
        if meta
            && tag(node) == "meta"
            && attr(node, "name").is_some_and(|v| v.eq_ignore_ascii_case(name))
        {
            attr(node, "content")
        } else if !meta && tag(node) == name {
            Some(visible_text(node))
        } else {
            None
        }
    }))
}

fn body_root(document: &RcDom) -> Option<Handle> {
    let body = descendants(&document.document, false).find(|node| tag(node) == "body")?;
    let main = descendants(&body, true)
        .filter(|node| tag(node) == "main" || attr(node, "role").as_deref() == Some("main"))
        .collect::<Vec<_>>();
    match main.as_slice() {
        [one] => Some(one.clone()),
        [] => Some(body),
        _ => None,
    }
}

fn field_text(root: &Handle, matches: impl Fn(&Handle) -> bool) -> Option<String> {
    unique(
        descendants(root, true)
            .filter(matches)
            .map(|node| visible_text(&node)),
    )
}

/// Generic content is only comparable when its text can be identified unambiguously.
fn text_occurrence(root: &Handle, expected: &str) -> Option<String> {
    let expected = normalized(expected);
    descendants(root, true)
        .filter(|node| matches!(tag(node), "h2" | "h3" | "h4" | "p" | "li" | "span" | "div"))
        .take(1024)
        .find_map(|node| {
            let value = visible_text(&node);
            (value == expected).then_some(value)
        })
}

fn is_button(node: &Handle) -> bool {
    (tag(node) == "a" && attr(node, "href").is_some())
        || tag(node) == "button"
        || attr(node, "role").as_deref() == Some("button")
        || (tag(node) == "input" && attr(node, "type").as_deref() == Some("submit"))
}

fn button_text(root: &Handle, expected: &str) -> Option<String> {
    let buttons: Vec<_> = descendants(root, true)
        .filter(is_button)
        .map(|node| {
            if tag(&node) == "input" {
                attr(&node, "value").unwrap_or_default()
            } else {
                visible_text(&node)
            }
        })
        .filter(|v| !v.is_empty())
        .collect();
    if buttons
        .iter()
        .any(|v| normalized(v) == normalized(expected))
    {
        Some(normalized(expected))
    } else {
        unique(buttons)
    }
}

fn button_target(root: &Handle, label: &str, page_url: &str) -> Option<String> {
    let page = Url::parse(page_url).ok()?;
    let matches: Vec<_> = descendants(root, true)
        .filter(is_button)
        .filter(|node| visible_text(node) == normalized(label))
        .collect();
    if matches.is_empty() || matches.iter().any(|node| tag(node) != "a") {
        return None;
    }
    let destinations = matches
        .into_iter()
        .map(|node| {
            let href = attr(&node, "href")?;
            if href.starts_with('#') {
                return None;
            }
            let resolved = page.join(&href).ok()?;
            matches!(resolved.scheme(), "http" | "https").then(|| resolved.to_string())
        })
        .collect::<Option<Vec<_>>>()?;
    unique(destinations)
}

/// A price must have one amount, with an explicit currency if one is shown.
fn price(s: &str) -> Option<(Decimal, Option<&'static str>)> {
    let s = normalized(s).to_lowercase();
    let currency = if s.contains('₽') || s.contains("руб") || s.contains("rub") || s.contains("р.")
    {
        Some("RUB")
    } else if s.contains('$') || s.contains("usd") {
        Some("USD")
    } else if s.contains('€') || s.contains("eur") {
        Some("EUR")
    } else {
        None
    };
    static NUMBER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"[0-9][0-9\s]*(?:[.,][0-9]{1,2})?").unwrap()
    });
    let amounts: Vec<_> = NUMBER.find_iter(&s).collect();
    if amounts.len() != 1 || s.contains('-') || s.contains('–') {
        return None;
    }
    let raw = amounts[0]
        .as_str()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(',', ".");
    Some((raw.parse().ok()?, currency))
}

fn price_text(root: &Handle) -> Option<String> {
    let containers = [
        "js-store-prod-price",
        "t-store__prod-popup__price",
        "t-store__product-snippet__price",
        "product-price",
    ];
    let values = [
        "t-store__prod-popup__price-value",
        "t-store__product-snippet__price-value",
    ];
    let primary = descendants(root, true)
        .filter(|node| has_class(node, &containers) || attr(node, "data-product-price").is_some())
        .map(|node| visible_text(&node))
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>();
    let selected = if primary.is_empty() {
        field_text(root, |node| {
            has_class(node, &values) || attr(node, "itemprop").as_deref() == Some("price")
        })
    } else {
        unique(primary)
    };
    selected.filter(|v| price(v).is_some())
}

fn observed(
    document: &RcDom,
    root: Option<&Handle>,
    key: &str,
    expected: &str,
    fields: &Fields,
    url: &str,
) -> Option<String> {
    match key {
        "seo_title" | "page_title" => return head_text(document, "title", false),
        "seo_description" | "page_description" => return head_text(document, "description", true),
        "seo_keywords" => return head_text(document, "keywords", true),
        _ => {}
    }
    let root = root?;
    match key {
        "reviews_has_cases" | "trust_has_reviews" => None,
        "h1" => field_text(root, |node| tag(node) == "h1"),
        "price" => price_text(root),
        "short_description" | "intro" => field_text(root, |node| {
            attr(node, "itemprop").as_deref() == Some("description")
                || has_class(
                    node,
                    &[
                        "js-store-prod-text",
                        "t-store__prod-popup__description",
                        "product-description",
                        "page-intro",
                    ],
                )
        })
        .or_else(|| text_occurrence(root, expected)),
        "button_primary" | "button_secondary" | "final_cta_button" | "final_cta"
        | "lead_button" | "meaning_button" => button_text(root, expected),
        "final_cta_destination" | "final_target" => {
            let label = fields.get(if key == "final_target" {
                "final_cta"
            } else {
                "final_cta_button"
            })?;
            if !(expected.starts_with('/')
                || expected.starts_with("https://")
                || expected.starts_with("http://"))
            {
                return None;
            }
            button_target(root, label, url)
        }
        _ => text_occurrence(root, expected),
    }
}

fn result(
    section: &str,
    key: &str,
    expected: Option<String>,
    verdict: Verdict,
    reason: Option<&str>,
    at: Option<DateTime<Utc>>,
) -> FieldResult {
    FieldResult {
        section: section.into(),
        key: key.into(),
        expected,
        observed: None,
        verdict,
        reason: reason.map(str::to_owned),
        critical: critical(key),
        confirmed_at: at,
    }
}

/// Fetch results contain only bounded, extracted field values; no HTML is persisted or returned to the browser.
pub fn compare(
    requested_url: &str,
    response: &Response,
    snapshots: &[Snapshot],
    at: DateTime<Utc>,
) -> ContentObservation {
    let mut error = response.error.map(|code| format!("{code:?}"));
    if error.is_none() && response.code != Some(200) {
        error = Some("http_status".into());
    }
    if error.is_none() && !same_page(requested_url, &response.url) {
        error = Some("different_page".into());
    }
    let body = response
        .body
        .as_ref()
        .filter(|_| response.content_type.to_lowercase().contains("html"));
    if error.is_none() && body.is_none() {
        error = Some("body_unavailable".into());
    }
    let canonical = body
        .map(|body| {
            crate::webmaster_audit::html_facts(body, &response.url, &response.robots).canonicals
        })
        .unwrap_or_default();
    if error.is_none()
        && (canonical.len() > 1
            || canonical
                .first()
                .is_some_and(|url| !same_page(requested_url, url)))
    {
        error = Some("canonical_mismatch".into());
    }
    let document = body
        .filter(|_| error.is_none())
        .map(|body| parse_document(RcDom::default(), Default::default()).one(body.as_str()));
    let root = document.as_ref().and_then(body_root);
    let mut fields = Vec::new();
    for snapshot in snapshots
        .iter()
        .filter(|s| same_page(&s.url, requested_url))
    {
        for (key, value) in &snapshot.fields {
            if value.trim().is_empty() {
                continue;
            }
            let mut field = result(
                &snapshot.section,
                key,
                Some(value.clone()),
                Verdict::Unverifiable,
                error.as_deref().or(Some("ambiguous_or_unavailable")),
                Some(snapshot.confirmed_at),
            );
            if let Some(doc) = &document
                && let Some(actual) = observed(
                    doc,
                    root.as_ref(),
                    key,
                    value,
                    &snapshot.fields,
                    &response.url,
                )
            {
                let same = if key == "price" {
                    price(value)
                        .zip(price(&actual))
                        .and_then(|(expected, found)| {
                            if expected.1.is_some() && found.1.is_none() {
                                return None;
                            }
                            Some(
                                expected.0 == found.0
                                    && expected.1.is_none_or(|currency| found.1 == Some(currency)),
                            )
                        })
                } else if matches!(key.as_str(), "final_cta_destination" | "final_target") {
                    Url::parse(&response.url)
                        .ok()
                        .and_then(|url| url.join(value).ok())
                        .map(|url| same_page(url.as_str(), &actual))
                } else {
                    Some(normalized(value) == normalized(&actual))
                };
                field.observed = Some(actual.chars().take(4000).collect());
                if let Some(equal) = same {
                    field.verdict = if equal {
                        Verdict::Match
                    } else {
                        Verdict::Different
                    };
                    field.reason = None;
                }
            }
            fields.push(field);
        }
    }
    ContentObservation {
        requested_url: requested_url.into(),
        final_url: response.url.clone(),
        canonical,
        http_status: response.code,
        error,
        checked_at: at,
        fields,
    }
}

/// A changed draft or newly confirmed value invalidates just its own old result. A check for another URL is stale.
pub fn view(
    url: &str,
    current: &Sections,
    snapshots: &[Snapshot],
    latest: Option<ContentObservation>,
) -> ContentComparison {
    let latest = latest.filter(|observation| same_page(&observation.requested_url, url));
    let mut fields = Vec::new();
    for (section, draft) in current {
        let snapshot = snapshots
            .iter()
            .find(|s| &s.section == section && same_page(&s.url, url));
        let keys: BTreeSet<_> = draft
            .keys()
            .chain(snapshot.into_iter().flat_map(|s| s.fields.keys()))
            .collect();
        for key in keys {
            let expected = snapshot
                .and_then(|s| s.fields.get(key))
                .filter(|v| !v.trim().is_empty());
            let Some(expected) = expected else {
                fields.push(result(
                    section,
                    key,
                    None,
                    Verdict::NotConfirmed,
                    None,
                    None,
                ));
                continue;
            };
            let at = snapshot.map(|s| s.confirmed_at);
            let fresh = draft
                .get(key)
                .is_some_and(|v| normalized(v) == normalized(expected));
            let old = latest
                .as_ref()
                .filter(|o| same_page(&o.requested_url, url))
                .and_then(|o| {
                    o.fields
                        .iter()
                        .find(|f| f.section == *section && f.key == *key)
                });
            let mut row = if !fresh {
                result(
                    section,
                    key,
                    Some(expected.clone()),
                    Verdict::Stale,
                    Some("draft_changed"),
                    at,
                )
            } else if let Some(old) = old.filter(|f| {
                f.expected
                    .as_ref()
                    .is_some_and(|v| normalized(v) == normalized(expected))
            }) {
                let mut row = old.clone();
                row.confirmed_at = at;
                row
            } else if old.is_some() || latest.is_some() {
                result(
                    section,
                    key,
                    Some(expected.clone()),
                    Verdict::Stale,
                    Some("confirmation_changed"),
                    at,
                )
            } else {
                result(
                    section,
                    key,
                    Some(expected.clone()),
                    Verdict::NotChecked,
                    None,
                    at,
                )
            };
            if row.verdict == Verdict::Stale {
                row.observed = old.and_then(|field| field.observed.clone());
            }
            fields.push(row);
        }
    }
    ContentComparison {
        url: url.into(),
        fields,
        latest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields(entries: &[(&str, &str)]) -> Fields {
        entries
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }
    fn snapshot(section: &str, entries: &[(&str, &str)]) -> Snapshot {
        Snapshot {
            section: section.into(),
            url: "https://shop.example/koza".into(),
            fields: fields(entries),
            confirmed_at: Utc::now(),
        }
    }
    fn response(body: &str) -> Response {
        Response {
            url: "https://shop.example/koza".into(),
            code: Some(200),
            content_type: "text/html".into(),
            body: Some(body.into()),
            ..Default::default()
        }
    }
    fn item<'a>(obs: &'a ContentObservation, key: &str) -> &'a FieldResult {
        obs.fields.iter().find(|f| f.key == key).unwrap()
    }

    #[test]
    fn independently_compares_price_cta_target_and_seo_and_excludes_other_products() {
        let snapshots = vec![
            snapshot("hero", &[("price", "3 000 ₽"), ("h1", "Коза")]),
            snapshot(
                "final_cta",
                &[
                    ("final_cta_button", "Оформить заказ"),
                    ("final_cta_destination", "/koza/order"),
                ],
            ),
            snapshot(
                "seo",
                &[
                    ("seo_title", "Коза & подарок"),
                    ("seo_description", "Ручная работа"),
                ],
            ),
        ];
        let html = r#"<html><head><title>Коза &amp; подарок</title><meta name='description' content='Ручная работа'><link rel='canonical' href='/koza'></head><body><nav><h1>Other</h1><a href='/koza/order'>Оформить заказ</a></nav><main><h1>Коза</h1><div class='js-store-prod-price'><div>3&nbsp;500</div><div>р.</div></div><a href='/other/order'>Оформить заказ</a><div class='t-catalog__card'><span class='js-store-prod-price'>1000 ₽</span></div><template><a href='/koza/order'>Оформить заказ</a></template></main></body></html>"#;
        let result = compare(
            "https://shop.example/koza",
            &response(html),
            &snapshots,
            Utc::now(),
        );
        assert_eq!(item(&result, "price").verdict, Verdict::Different);
        assert_eq!(
            item(&result, "final_cta_destination").verdict,
            Verdict::Different
        );
        assert_eq!(item(&result, "final_cta_button").verdict, Verdict::Match);
        assert_eq!(item(&result, "seo_title").verdict, Verdict::Match);
        assert_eq!(item(&result, "seo_description").verdict, Verdict::Match);
        assert_eq!(item(&result, "h1").verdict, Verdict::Match);
        let corrected = compare(
            "https://shop.example/koza",
            &response(&html.replace("3&nbsp;500", "3000")),
            &snapshots,
            Utc::now(),
        );
        assert_eq!(item(&corrected, "price").verdict, Verdict::Match);
        assert_eq!(
            item(&corrected, "final_cta_destination").verdict,
            Verdict::Different
        );
    }

    #[test]
    fn stale_only_changed_field_and_no_confirmation_for_other_section() {
        let seo = snapshot(
            "seo",
            &[("seo_title", "Коза"), ("seo_description", "Описание")],
        );
        let check = compare(
            &seo.url,
            &response(
                "<html><head><title>Коза</title><meta name='description' content='Описание'></head><body></body></html>",
            ),
            std::slice::from_ref(&seo),
            Utc::now(),
        );
        let draft = product_sections(
            &fields(&[
                ("seo_title", "Новый заголовок"),
                ("seo_description", "Описание"),
                ("price", "3000 ₽"),
            ]),
            &[],
        );
        let result = view(&seo.url, &draft, std::slice::from_ref(&seo), Some(check));
        let find = |key| result.fields.iter().find(|f| f.key == key).unwrap();
        assert_eq!(find("seo_title").verdict, Verdict::Stale);
        assert_eq!(find("seo_description").verdict, Verdict::Match);
        assert_eq!(find("price").verdict, Verdict::NotConfirmed);
    }

    #[test]
    fn wrong_page_unavailable_or_ambiguous_never_inherits_a_success() {
        let snapshot = snapshot("hero", &[("price", "3000 ₽")]);
        let mut r = response(
            "<html><head><link rel='canonical' href='/hat'></head><body><div class='product-price'>3000 ₽</div></body></html>",
        );
        assert_eq!(
            compare(
                &snapshot.url,
                &r,
                std::slice::from_ref(&snapshot),
                Utc::now()
            )
            .fields[0]
                .reason
                .as_deref(),
            Some("canonical_mismatch")
        );
        r.url = "https://shop.example/hat".into();
        assert_eq!(
            compare(
                &snapshot.url,
                &r,
                std::slice::from_ref(&snapshot),
                Utc::now()
            )
            .fields[0]
                .reason
                .as_deref(),
            Some("different_page")
        );
        let r = response(
            "<html><body><div class='product-price'>3000 ₽</div><div class='product-price'>3500 ₽</div></body></html>",
        );
        assert_eq!(
            compare(
                &snapshot.url,
                &r,
                std::slice::from_ref(&snapshot),
                Utc::now()
            )
            .fields[0]
                .verdict,
            Verdict::Unverifiable
        );
        let mut r = response("<html><body><div class='product-price'>3000</div></body></html>");
        assert_eq!(
            compare(
                &snapshot.url,
                &r,
                std::slice::from_ref(&snapshot),
                Utc::now()
            )
            .fields[0]
                .verdict,
            Verdict::Unverifiable
        );
        r.code = Some(503);
        assert_eq!(
            compare(
                &snapshot.url,
                &r,
                std::slice::from_ref(&snapshot),
                Utc::now()
            )
            .fields[0]
                .reason
                .as_deref(),
            Some("http_status")
        );
    }
}
