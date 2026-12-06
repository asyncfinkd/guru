//! Gate 2 «Изменить»: the project's own step layout of a company service (docs/domain/01-gates-0-2.md
//! «Gate 2 · Step editor»; legacy `gate2-step-editor.js`). The catalogue in [`crate::traffic_services`] stays an
//! immutable template; a project may reorder nothing but may delete template steps, add its own steps («+ Добавить
//! шаг»), rewrite a step's texts and give a step of its own fields. Marks stay keyed by the step id.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::traffic_services::{Link, Service, Step};

/// The company services whose header shows «Изменить» on live (and that the rewrite draws from the catalogue).
pub const EDITABLE: [&str; 7] = [
    "company-yandex-business",
    "company-telegram-ads",
    "company-meta-ads",
    "company-ga4",
    "company-gsc",
    "company-google-ads",
    "company-leads",
];

pub fn editable(service_id: &str) -> bool {
    EDITABLE.contains(&service_id)
}

/// The title legacy gives a step group created for a new step without one (`g2StepSaveForm`, `g2UnifiedStepGroups`).
pub const EXTRA_GROUP: &str = "Дополнительно";

pub const MAX_GROUPS: usize = 20;
pub const MAX_STEPS: usize = 100;
pub const MAX_FIELDS: usize = 20;
pub const TEXT_MAX_CHARS: usize = 4000;
pub const LABEL_MAX_CHARS: usize = 200;
pub const VALUE_MAX_CHARS: usize = 2000;

/// The type of a step's own field («Текст», «Число», «Ссылка»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = TrafficFieldKind)]
pub enum FieldKind {
    Text,
    Digits,
    Url,
}

/// A field the user gave a step («Поля шага» → «+ Поле»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = TrafficCustomField)]
pub struct CustomField {
    /// `field_` + 32 hex digits.
    pub id: String,
    /// «Название»; empty → «Поле».
    pub label: String,
    pub kind: FieldKind,
}

/// The texts of a saved step form (every field of the form, as legacy saves them).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = TrafficStepEdit)]
pub struct StepEdit {
    /// «Что сделать» (required).
    pub what: String,
    /// «Где нажать».
    #[serde(rename = "where")]
    pub place: String,
    /// «Как проверить».
    pub check: String,
    /// «Если не получилось».
    pub troubleshooting: String,
    /// «Сверка».
    pub reconciliation: String,
    /// «Справка (ссылка)».
    pub source_url: String,
    /// The step's own fields; only for a step without system fields.
    pub fields: Vec<CustomField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = TrafficLayoutGroup)]
pub struct LayoutGroup {
    /// Empty for the one list of a service without groups.
    pub title: String,
    pub steps: Vec<String>,
}

/// A project's layout of one service (legacy `gate2StepLayoutsV1.company["service:<id>"]`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = TrafficLayout)]
pub struct Layout {
    pub groups: Vec<LayoutGroup>,
    /// Saved forms by step id.
    pub edits: BTreeMap<String, StepEdit>,
    /// Ids of the steps the project added (`custom_` + 32 hex digits).
    pub added: Vec<String>,
    /// The template steps that existed when the layout was made: a template step added later is appended.
    pub template_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    #[error("unknown step {0}")]
    UnknownStep(String),
    #[error("step {0} appears twice")]
    Duplicate(String),
    #[error("a step needs «Что сделать»")]
    EmptyWhat,
    #[error("text too long")]
    TooLong,
    #[error("too many groups, steps or fields")]
    TooMany,
    #[error("the help link must be an http(s) address")]
    BadUrl,
    #[error("bad field id {0}")]
    BadField(String),
    #[error("a step with system fields cannot have its own fields")]
    SystemFields,
}

/// The layout a service starts from (legacy `g2StepEnsure`): its groups, or one untitled list.
pub fn initial(service: &Service) -> Layout {
    let groups = if service.groups.is_empty() {
        vec![LayoutGroup {
            title: String::new(),
            steps: service.steps.iter().map(|s| s.id.to_owned()).collect(),
        }]
    } else {
        service
            .groups
            .iter()
            .map(|(title, ids)| LayoutGroup {
                title: (*title).to_owned(),
                steps: ids.iter().map(|id| (*id).to_owned()).collect(),
            })
            .collect()
    };
    Layout {
        groups,
        edits: BTreeMap::new(),
        added: Vec::new(),
        template_ids: service.steps.iter().map(|s| s.id.to_owned()).collect(),
    }
}

fn hex_id(id: &str, prefix: &str) -> bool {
    id.strip_prefix(prefix)
        .is_some_and(|h| h.len() == 32 && h.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Whether `id` names a step the project added.
pub fn custom_id(id: &str) -> bool {
    hex_id(id, "custom_")
}

/// The names of the fields a step already has (legacy `g2StepSystemFields`): the form then shows «Поля шага
/// заданы системой: …» and no field list.
pub fn system_fields(step: &Step) -> Vec<&'static str> {
    let mut names = Vec::new();
    if step.needs_crm {
        names.push("CRM из Gate 0");
    }
    if step.site_context {
        names.push("Адрес сайта из Gate 0");
    }
    names
}

fn too_long(s: &str, max: usize) -> bool {
    s.chars().count() > max
}

/// Checks and normalises a layout sent by the editor (texts trimmed, empty field names → «Поле»).
pub fn validate(service: &Service, layout: Layout) -> Result<Layout, LayoutError> {
    let mut layout = layout;
    if layout.groups.len() > MAX_GROUPS || layout.added.len() > MAX_STEPS {
        return Err(LayoutError::TooMany);
    }
    let added: BTreeSet<String> = layout.added.iter().cloned().collect();
    let mut seen = BTreeSet::new();
    for g in &mut layout.groups {
        g.title = g.title.trim().to_owned();
        if too_long(&g.title, LABEL_MAX_CHARS) {
            return Err(LayoutError::TooLong);
        }
        for id in &g.steps {
            if !service.has_step(id) && !(custom_id(id) && added.contains(id)) {
                return Err(LayoutError::UnknownStep(id.clone()));
            }
            if !seen.insert(id.clone()) {
                return Err(LayoutError::Duplicate(id.clone()));
            }
        }
    }
    if seen.len() > MAX_STEPS {
        return Err(LayoutError::TooMany);
    }
    // An added step that is in no group is gone; so are the forms of steps that are gone.
    let mut kept = BTreeSet::new();
    layout
        .added
        .retain(|id| seen.contains(id) && kept.insert(id.clone()));
    layout.edits.retain(|id, _| seen.contains(id));
    let mut kept = BTreeSet::new();
    layout
        .template_ids
        .retain(|id| service.has_step(id) && kept.insert(id.clone()));
    for (id, e) in &mut layout.edits {
        for s in [
            &mut e.what,
            &mut e.place,
            &mut e.check,
            &mut e.troubleshooting,
            &mut e.reconciliation,
            &mut e.source_url,
        ] {
            *s = s.trim().to_owned();
            if too_long(s, TEXT_MAX_CHARS) {
                return Err(LayoutError::TooLong);
            }
        }
        if e.what.is_empty() {
            return Err(LayoutError::EmptyWhat);
        }
        let url = e.source_url.to_ascii_lowercase();
        if !e.source_url.is_empty() && !url.starts_with("https://") && !url.starts_with("http://") {
            return Err(LayoutError::BadUrl);
        }
        if e.fields.len() > MAX_FIELDS {
            return Err(LayoutError::TooMany);
        }
        let template = service.steps.iter().find(|s| s.id == id.as_str());
        if !e.fields.is_empty() && template.is_some_and(|s| !system_fields(s).is_empty()) {
            return Err(LayoutError::SystemFields);
        }
        let mut ids = BTreeSet::new();
        for f in &mut e.fields {
            if !hex_id(&f.id, "field_") || !ids.insert(f.id.clone()) {
                return Err(LayoutError::BadField(f.id.clone()));
            }
            f.label = f.label.trim().to_owned();
            if f.label.is_empty() {
                f.label = "Поле".to_owned();
            }
            if too_long(&f.label, LABEL_MAX_CHARS) {
                return Err(LayoutError::TooLong);
            }
        }
    }
    Ok(layout)
}

/// What an added step is marked like (legacy `resultType: "checkbox"`).
const PLAIN: Step = crate::traffic_services::step("", "", "");

/// One step as the project sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub id: String,
    /// The catalogue step; `None` for an added step.
    pub template: Option<&'static Step>,
    /// Shown above «Что сделать»; dropped once the step's form was saved (legacy `g2UnifiedStepHtml`).
    pub title: String,
    pub what: String,
    pub place: String,
    pub check: String,
    pub troubleshooting: String,
    pub reconciliation: String,
    pub source_url: String,
    /// «Где нажать» / «Как проверить» differ from the template: the written guide gives way to them and only
    /// its links are kept.
    pub custom_instructions: bool,
    pub fields: Vec<CustomField>,
}

impl Resolved {
    fn template(step: &'static Step, edit: Option<&StepEdit>) -> Self {
        match edit {
            None => Resolved {
                id: step.id.to_owned(),
                template: Some(step),
                title: step.title.to_owned(),
                what: step.what.to_owned(),
                place: step.place.to_owned(),
                check: step.check.to_owned(),
                troubleshooting: step.troubleshooting.to_owned(),
                reconciliation: step.reconciliation.to_owned(),
                source_url: step.source_url.to_owned(),
                custom_instructions: false,
                fields: Vec::new(),
            },
            Some(e) => Resolved {
                id: step.id.to_owned(),
                template: Some(step),
                title: String::new(),
                what: e.what.clone(),
                place: e.place.clone(),
                check: e.check.clone(),
                troubleshooting: e.troubleshooting.clone(),
                reconciliation: e.reconciliation.clone(),
                source_url: e.source_url.clone(),
                custom_instructions: e.place != step.place || e.check != step.check,
                fields: e.fields.clone(),
            },
        }
    }

    fn added(id: &str, edit: Option<&StepEdit>) -> Self {
        let e = edit.cloned().unwrap_or_else(|| StepEdit {
            what: "Новый шаг".to_owned(),
            ..StepEdit::default()
        });
        Resolved {
            id: id.to_owned(),
            template: None,
            title: String::new(),
            what: e.what,
            place: e.place,
            check: e.check,
            troubleshooting: e.troubleshooting,
            reconciliation: e.reconciliation,
            source_url: e.source_url,
            custom_instructions: true,
            fields: e.fields,
        }
    }

    /// The catalogue step behind it; an added step is a plain «Готово» step.
    pub fn base(&self) -> &'static Step {
        self.template.unwrap_or(&PLAIN)
    }

    /// The links of the written guide that stay next to «Справка» when the instructions were rewritten.
    pub fn retained_links(&self) -> Vec<&'static Link> {
        match self.template {
            Some(t) if self.custom_instructions => {
                t.guide.iter().flat_map(|p| p.links.iter()).collect()
            }
            _ => Vec::new(),
        }
    }

    /// «Поля: …» of the editor list (system fields, then the step's own).
    pub fn field_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .template
            .map(system_fields)
            .unwrap_or_default()
            .into_iter()
            .map(str::to_owned)
            .collect();
        names.extend(self.fields.iter().map(|f| f.label.clone()));
        names
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedGroup {
    pub title: String,
    pub steps: Vec<Resolved>,
}

/// The project's groups and steps (legacy `g2StepServiceConfig` + `g2UnifiedStepGroups`). Without a layout:
/// the template. With one: its groups in order; a template step that is not in the layout but was in the
/// template when the layout was made stays deleted; a newer template step goes to «Дополнительно».
pub fn resolve(service: &'static Service, layout: Option<&Layout>) -> Vec<ResolvedGroup> {
    let Some(layout) = layout else {
        let l = initial(service);
        return l
            .groups
            .iter()
            .map(|g| ResolvedGroup {
                title: g.title.clone(),
                steps: g
                    .steps
                    .iter()
                    .filter_map(|id| service.steps.iter().find(|s| s.id == id.as_str()))
                    .map(|s| Resolved::template(s, None))
                    .collect(),
            })
            .collect();
    };
    let mut seen = BTreeSet::new();
    let mut groups: Vec<ResolvedGroup> = layout
        .groups
        .iter()
        .map(|g| ResolvedGroup {
            title: g.title.clone(),
            steps: g
                .steps
                .iter()
                .filter_map(|id| {
                    if !seen.insert(id.clone()) {
                        return None;
                    }
                    let edit = layout.edits.get(id);
                    match service.steps.iter().find(|s| s.id == id.as_str()) {
                        Some(s) => Some(Resolved::template(s, edit)),
                        None if layout.added.contains(id) => Some(Resolved::added(id, edit)),
                        None => None,
                    }
                })
                .collect(),
        })
        .collect();
    let newer: Vec<Resolved> = service
        .steps
        .iter()
        .filter(|s| !seen.contains(s.id) && !layout.template_ids.iter().any(|t| t == s.id))
        .map(|s| Resolved::template(s, None))
        .collect();
    if !newer.is_empty() {
        groups.push(ResolvedGroup {
            title: EXTRA_GROUP.to_owned(),
            steps: newer,
        });
    }
    groups
}

/// Whether a step id belongs to the project's version of the service.
pub fn has_step(service: &'static Service, layout: Option<&Layout>, id: &str) -> bool {
    resolve(service, layout)
        .iter()
        .any(|g| g.steps.iter().any(|s| s.id == id))
}

/// The ids of every step in the project's version of the service.
pub fn step_ids(service: &'static Service, layout: Option<&Layout>) -> Vec<String> {
    resolve(service, layout)
        .into_iter()
        .flat_map(|g| g.steps.into_iter().map(|s| s.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traffic_services::{GA4, LEADS, TELEGRAM_ADS};

    fn edit(what: &str) -> StepEdit {
        StepEdit {
            what: what.to_owned(),
            ..StepEdit::default()
        }
    }

    const CUSTOM: &str = "custom_0123456789abcdef0123456789abcdef";

    /// docs/domain/01-gates-0-2.md «Gate 2 · Step editor»: the starting layout is the template.
    #[test]
    fn step_editor_initial_layout() {
        let l = initial(&TELEGRAM_ADS);
        assert_eq!(l.groups.len(), 1);
        assert_eq!(l.groups[0].title, "");
        assert_eq!(l.groups[0].steps, ["auth", "channels", "ad", "payment"]);
        let g = initial(&GA4);
        assert_eq!(g.groups[0].title, "Ресурс и веб-поток");
        assert_eq!(g.groups[1].steps, ["install", "check"]);
        assert_eq!(resolve(&GA4, None).len(), 2);
    }

    /// «Gate 2 · Step editor»: delete, add, rewrite.
    #[test]
    fn step_editor_resolve() {
        let mut l = initial(&TELEGRAM_ADS);
        l.groups[0].steps.retain(|s| s != "channels");
        l.groups[0].steps.push(CUSTOM.to_owned());
        l.added.push(CUSTOM.to_owned());
        l.edits
            .insert(CUSTOM.to_owned(), edit("Проверьте модерацию"));
        let mut e = edit("Войдите в кабинет");
        e.place = TELEGRAM_ADS.steps[0].place.to_owned();
        e.check = TELEGRAM_ADS.steps[0].check.to_owned();
        l.edits.insert("auth".to_owned(), e);
        let l = validate(&TELEGRAM_ADS, l).unwrap();
        let r = resolve(&TELEGRAM_ADS, Some(&l));
        let ids: Vec<&str> = r[0].steps.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["auth", "ad", "payment", CUSTOM]);
        // A saved form drops the template title; same «Где нажать» / «Как проверить» keep the written guide.
        assert_eq!(r[0].steps[0].title, "");
        assert_eq!(r[0].steps[0].what, "Войдите в кабинет");
        assert!(!r[0].steps[0].custom_instructions);
        assert_eq!(r[0].steps[1].title, "Создайте тестовое объявление");
        assert_eq!(r[0].steps[3].what, "Проверьте модерацию");
        assert!(r[0].steps[3].template.is_none());
        assert!(!has_step(&TELEGRAM_ADS, Some(&l), "channels"));
        assert!(has_step(&TELEGRAM_ADS, Some(&l), CUSTOM));
    }

    /// «Gate 2 · Step editor»: rewritten instructions replace the written guide but keep its links.
    #[test]
    fn step_editor_custom_instructions() {
        let mut l = initial(&GA4);
        let mut e = edit("Выберите поток");
        e.place = "Администратор → Потоки".to_owned();
        l.edits.insert("stream".to_owned(), e);
        let r = resolve(&GA4, Some(&l));
        let s = &r[0].steps[2];
        assert!(s.custom_instructions);
        assert!(!s.retained_links().is_empty());
        assert_eq!(s.field_names(), ["Адрес сайта из Gate 0"]);
    }

    /// «Gate 2 · Step editor»: a template step added after the layout was saved is not lost.
    #[test]
    fn step_editor_newer_template_step() {
        let mut l = initial(&TELEGRAM_ADS);
        l.groups[0].steps.retain(|s| s != "payment");
        l.template_ids.retain(|s| s != "payment");
        let r = resolve(&TELEGRAM_ADS, Some(&l));
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].title, EXTRA_GROUP);
        assert_eq!(r[1].steps[0].id, "payment");
    }

    /// «Gate 2 · Step editor»: what a saved layout may contain.
    #[test]
    fn step_editor_validate() {
        let mut l = initial(&LEADS);
        l.groups[0].steps.push("nope".to_owned());
        assert_eq!(
            validate(&LEADS, l),
            Err(LayoutError::UnknownStep("nope".into()))
        );
        let mut l = initial(&LEADS);
        l.groups[1].steps.push("system".to_owned());
        assert_eq!(
            validate(&LEADS, l),
            Err(LayoutError::Duplicate("system".into()))
        );
        let mut l = initial(&LEADS);
        l.edits.insert("connect".to_owned(), edit("  "));
        assert_eq!(validate(&LEADS, l), Err(LayoutError::EmptyWhat));
        let mut l = initial(&LEADS);
        let mut e = edit("x");
        e.source_url = "javascript:alert(1)".to_owned();
        l.edits.insert("connect".to_owned(), e);
        assert_eq!(validate(&LEADS, l), Err(LayoutError::BadUrl));
        // «system» has «CRM из Gate 0»: no fields of its own.
        let mut l = initial(&LEADS);
        let mut e = edit("x");
        e.fields.push(CustomField {
            id: "field_0123456789abcdef0123456789abcdef".to_owned(),
            label: String::new(),
            kind: FieldKind::Text,
        });
        l.edits.insert("system".to_owned(), e.clone());
        assert_eq!(validate(&LEADS, l), Err(LayoutError::SystemFields));
        // An empty field name becomes «Поле»; forms of deleted steps are dropped.
        let mut l = initial(&LEADS);
        l.edits.insert("connect".to_owned(), e);
        l.groups[0].steps.retain(|s| s != "system");
        l.edits.insert("system".to_owned(), edit("x"));
        let l = validate(&LEADS, l).unwrap();
        assert_eq!(l.edits["connect"].fields[0].label, "Поле");
        assert!(!l.edits.contains_key("system"));
        // An added id must look like one.
        let mut l = initial(&LEADS);
        l.groups[0].steps.push("custom_x".to_owned());
        l.added.push("custom_x".to_owned());
        assert!(validate(&LEADS, l).is_err());
    }
}
