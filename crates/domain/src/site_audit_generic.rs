//! Page cards of «Структура сайта — аудит» built on the shared legacy page model (`v22TemplateForCard`): numbered
//! sections of text fields, a status select per field, the settings sections. docs/domain/01-gates-0-2.md
//! «Common page model».

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::gate0::BlockStatus;
use crate::site_audit::AuditCard;

/// A section of a generic page: its key and the text keys it shows (all required for its status).
pub struct Section {
    pub key: &'static str,
    pub fields: &'static [&'static str],
}

/// «О нас · Компания» (`card-26`, template `about`).
const ABOUT: &[Section] = &[
    Section {
        key: "about_hero",
        fields: &["h1", "about_hero_photo", "about_factoids"],
    },
    Section {
        key: "about_people",
        fields: &["about_founder", "about_team", "about_backstage"],
    },
    Section {
        key: "about_trust_cta",
        fields: &["about_client_wall", "about_certificates", "about_final_cta"],
    },
];

/// The generic template of a card; `None` for cards with their own model.
pub fn template(card: AuditCard) -> Option<&'static [Section]> {
    match card {
        AuditCard::About => Some(ABOUT),
        _ => None,
    }
}

/// «Заголовок и описание страницы» and «SEO-сниппет» of every page.
pub const SETTINGS: [&str; 5] = [
    "page_title",
    "page_description",
    "seo_title",
    "seo_description",
    "seo_keywords",
];

/// «Заголовок и описание страницы» and «SEO-сниппет» as sections (after the template's).
pub const SETTINGS_SECTIONS: [Section; 2] = [
    Section {
        key: "page_heading",
        fields: &["page_title", "page_description"],
    },
    Section {
        key: "seo",
        fields: &["seo_title", "seo_description", "seo_keywords"],
    },
];

/// Values of the per-field select «Статус элемента».
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FieldFlag {
    /// «Работает».
    Works,
    /// «Требует улучшения» — keeps the text and adds «Вариант улучшения».
    NeedsImprovement,
    /// «Не работает» — the field holds the plan.
    Broken,
    /// «Отсутствует» — the field holds the plan.
    Missing,
    /// «Не требуется».
    NotNeeded,
}

impl FieldFlag {
    pub const ALL: [FieldFlag; 5] = [
        FieldFlag::Works,
        FieldFlag::NeedsImprovement,
        FieldFlag::Broken,
        FieldFlag::Missing,
        FieldFlag::NotNeeded,
    ];

    pub fn key(self) -> &'static str {
        match self {
            FieldFlag::Works => "works",
            FieldFlag::NeedsImprovement => "needs_improvement",
            FieldFlag::Broken => "broken",
            FieldFlag::Missing => "missing",
            FieldFlag::NotNeeded => "not_needed",
        }
    }

    pub fn from_key(key: &str) -> Option<FieldFlag> {
        FieldFlag::ALL.into_iter().find(|f| f.key() == key)
    }

    /// «Не работает» / «Отсутствует»: the field shows the note in place of the text.
    pub fn inline(self) -> bool {
        matches!(self, FieldFlag::Broken | FieldFlag::Missing)
    }
}

/// Suffix of a field's flag («Статус элемента») and of its note («Вариант улучшения»).
pub const FLAG: &str = "__flag";
pub const NOTE: &str = "__flagNote";

fn fields(card: AuditCard) -> impl Iterator<Item = &'static str> {
    template(card)
        .unwrap_or_default()
        .iter()
        .flat_map(|s| s.fields.iter().copied())
}

/// A key the card's page accepts: a text, its flag or its note.
pub fn valid_key(card: AuditCard, key: &str) -> bool {
    if template(card).is_none() {
        return false;
    }
    let base = key
        .strip_suffix(FLAG)
        .or_else(|| key.strip_suffix(NOTE))
        .unwrap_or(key);
    SETTINGS.contains(&key) || fields(card).any(|f| f == base)
}

/// `Err` when a flag gets an unknown value ("" clears it).
pub fn check_value(key: &str, value: &str) -> Result<(), &'static str> {
    if key.ends_with(FLAG) && !value.is_empty() && FieldFlag::from_key(value).is_none() {
        Err("Выберите статус из списка.")
    } else {
        Ok(())
    }
}

/// Stored values after a flag change (`g1PreserveFlagTextOnStatusChange`): leaving «Не работает» /
/// «Отсутствует» keeps the visible note as the text; entering them copies the text into the empty note.
pub fn flag_change(
    fields: &BTreeMap<String, String>,
    field: &str,
    next: &str,
) -> Vec<(String, String)> {
    let get = |k: String| fields.get(&k).cloned().unwrap_or_default();
    let previous = FieldFlag::from_key(&get(format!("{field}{FLAG}")));
    let next_flag = FieldFlag::from_key(next);
    let mut source = get(field.to_owned());
    let note = get(format!("{field}{NOTE}"));
    let mut out = Vec::new();
    if previous.is_some_and(FieldFlag::inline) && !note.trim().is_empty() {
        source = note.clone();
        out.push((field.to_owned(), source.clone()));
    }
    if next_flag.is_some_and(FieldFlag::inline)
        && note.trim().is_empty()
        && !source.trim().is_empty()
    {
        out.push((format!("{field}{NOTE}"), source));
    }
    out.push((format!("{field}{FLAG}"), next.to_owned()));
    out
}

/// docs «Common page model · section status»: its texts all filled → ready, some → in progress (flags do not count).
pub fn section_status(section: &Section, fields: &BTreeMap<String, String>) -> BlockStatus {
    let n = section
        .fields
        .iter()
        .filter(|k| fields.get(**k).is_some_and(|v| !v.trim().is_empty()))
        .count();
    if n == 0 {
        BlockStatus::NotStarted
    } else if n == section.fields.len() {
        BlockStatus::Ready
    } else {
        BlockStatus::InProgress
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
    fn site_audit_generic_keys() {
        assert!(valid_key(AuditCard::About, "about_team"));
        assert!(valid_key(AuditCard::About, "h1__flag"));
        assert!(valid_key(AuditCard::About, "about_team__flagNote"));
        assert!(valid_key(AuditCard::About, "seo_title"));
        assert!(!valid_key(AuditCard::About, "nope"));
        assert!(!valid_key(AuditCard::Home, "about_team"));
        assert!(check_value("h1__flag", "broken").is_ok());
        assert!(check_value("h1__flag", "").is_ok());
        assert!(check_value("h1__flag", "x").is_err());
    }

    #[test]
    fn site_audit_generic_section_status() {
        let s = &ABOUT[0];
        assert_eq!(section_status(s, &map(&[])), BlockStatus::NotStarted);
        assert_eq!(
            section_status(s, &map(&[("h1", "Миссия")])),
            BlockStatus::InProgress
        );
        let all = map(&[
            ("h1", "a"),
            ("about_hero_photo", "b"),
            ("about_factoids", "c"),
        ]);
        assert_eq!(section_status(s, &all), BlockStatus::Ready);
    }

    #[test]
    fn site_audit_generic_flag_change() {
        // Entering «Отсутствует» copies the text into the note.
        let out = flag_change(&map(&[("h1", "Текст")]), "h1", "missing");
        assert_eq!(
            out,
            [
                ("h1__flagNote".into(), "Текст".into()),
                ("h1__flag".into(), "missing".into())
            ]
        );
        // Leaving it keeps the note as the text.
        let f = map(&[
            ("h1", "old"),
            ("h1__flag", "broken"),
            ("h1__flagNote", "План"),
        ]);
        let out = flag_change(&f, "h1", "works");
        assert_eq!(
            out,
            [
                ("h1".into(), "План".into()),
                ("h1__flag".into(), "works".into())
            ]
        );
    }
}
