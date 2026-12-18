//! Images attached to the service page mockup. Lists keep the text and its images together.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Photo {
    pub url: String,
    pub alt: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Photos {
    pub after: Option<Photo>,
    pub before: Option<Photo>,
}

impl Photos {
    pub fn present(&self) -> bool {
        self.after.as_ref().is_some_and(|p| !p.url.is_empty())
    }
    pub fn iter(&self) -> impl Iterator<Item = &Photo> {
        self.after.iter().chain(self.before.iter())
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub id: String,
    pub text: String,
    pub photos: Photos,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Cards {
    // The existing plain-text field is retained for existing readers and exports.
    pub source: String,
    pub cards: Vec<Card>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaUpdate {
    pub previous_source: Option<String>,
    pub previous_media: String,
    pub value: String,
}

pub fn text_key(key: &str) -> Option<&'static str> {
    match key {
        "service_cases_media" => Some("service_cases"),
        "service_related_media" => Some("service_other_services"),
        _ => None,
    }
}

pub fn single(key: &str) -> bool {
    matches!(key, "service_hero_media" | "service_process_media")
}

pub fn ready(section: &str, fields: &BTreeMap<String, String>) -> bool {
    let key = match section {
        "service_hero" => "service_hero_media",
        "service_process" => "service_process_media",
        "service_cases" => "service_cases_media",
        "service_cross" => "service_related_media",
        _ => return true,
    };
    let Some(value) = fields.get(key) else {
        return false;
    };
    if let Some(text_key) = text_key(key) {
        serde_json::from_str::<Cards>(value).is_ok_and(|list| {
            fields.get(text_key).map(String::as_str).unwrap_or("") == list.source
                && list.cards.iter().any(|card| card.photos.present())
                && list
                    .cards
                    .iter()
                    .filter(|card| {
                        !card.text.trim().is_empty() || card.photos.iter().next().is_some()
                    })
                    .all(|card| card.photos.present())
        })
    } else {
        serde_json::from_str::<Photos>(value).is_ok_and(|photos| photos.present())
    }
}
