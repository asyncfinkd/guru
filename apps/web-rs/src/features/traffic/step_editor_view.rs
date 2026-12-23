//! Pure layout changes of the step editor. Port of `step-editor-view.ts`
//! (docs/domain/01-gates-0-2.md «Gate 2 · Step editor»); the whole layout is
//! sent to `PUT …/services/{service_id}/layout`.

use guru_contracts::{
    ServiceStep, StepResult, TrafficCustomField, TrafficLayout, TrafficLayoutGroup, TrafficService,
    TrafficStepEdit,
};

use crate::forms::serial_save::js_trim;

/// The group a new step lands in when its group is missing.
pub const EXTRA_GROUP: &str = "Дополнительно";

/// One group of the edit view: its title and its steps in layout order.
#[derive(Clone, Debug, PartialEq)]
pub struct EditGroup {
    pub title: String,
    pub steps: Vec<ServiceStep>,
}

/// Every layout group (empty ones too), the steps looked up in the sections.
pub fn edit_groups(service: &TrafficService) -> Vec<EditGroup> {
    let find = |id: &String| {
        let mut steps = service.sections.iter().flat_map(|section| &section.steps);
        steps.find(|step| step.id == *id).cloned()
    };
    let groups = service.layout.iter().flat_map(|layout| &layout.groups);
    groups
        .map(|group| EditGroup {
            title: group.title.clone(),
            steps: group.steps.iter().filter_map(find).collect(),
        })
        .collect()
}

/// «Поля: …» of a compact row: system fields, then the step's own.
pub fn field_names(step: &ServiceStep) -> Vec<String> {
    let own = step.fields.iter().map(|field| &field.label);
    step.system_fields.iter().chain(own).cloned().collect()
}

/// Deleting asks first when the step holds data: a mark, a field value or a
/// Gate 0 value it shows.
pub fn has_data(step: &ServiceStep, website: &str, crm: &str) -> bool {
    let filled = |value: &str| !js_trim(value).is_empty();
    step.result == Some(StepResult::Done)
        || step.fields.iter().any(|field| filled(&field.value))
        || (step.site_context && filled(website))
        || (step.needs_crm && filled(crm))
}

pub fn remove_step(mut layout: TrafficLayout, id: &str) -> TrafficLayout {
    for group in &mut layout.groups {
        group.steps.retain(|step| step != id);
    }
    layout.added.retain(|step| step != id);
    layout.edits.remove(id);
    layout
}

/// What the form of a step holds; empty for a new one.
pub fn form_of(step: Option<&ServiceStep>) -> TrafficStepEdit {
    let text = |of: fn(&ServiceStep) -> &String| step.map(of).cloned().unwrap_or_default();
    TrafficStepEdit {
        what: text(|s| &s.what),
        r#where: text(|s| &s.r#where),
        check: text(|s| &s.check),
        troubleshooting: text(|s| &s.troubleshooting),
        reconciliation: text(|s| &s.reconciliation),
        source_url: text(|s| &s.source_url),
        fields: step
            .iter()
            .flat_map(|step| &step.fields)
            .map(|field| TrafficCustomField {
                id: field.id.clone(),
                kind: field.kind,
                label: field.label.clone(),
            })
            .collect(),
    }
}

/// The step a form saves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Draft {
    Edit(String),
    New { group: usize, id: String },
}

/// «Готово» of the form: every field is saved; a new step joins its group. A
/// step with system fields keeps no own fields.
pub fn save_step(
    mut layout: TrafficLayout,
    target: &Draft,
    form: &TrafficStepEdit,
    system_fields: bool,
) -> TrafficLayout {
    let trim = |text: &String| js_trim(text).to_owned();
    let field = |field: &TrafficCustomField| TrafficCustomField {
        label: Some(trim(&field.label))
            .filter(|label| !label.is_empty())
            .unwrap_or_else(|| "Поле".to_owned()),
        ..field.clone()
    };
    let edit = TrafficStepEdit {
        what: trim(&form.what),
        r#where: trim(&form.r#where),
        check: trim(&form.check),
        troubleshooting: trim(&form.troubleshooting),
        reconciliation: trim(&form.reconciliation),
        source_url: trim(&form.source_url),
        fields: if system_fields {
            Vec::new()
        } else {
            form.fields.iter().map(field).collect()
        },
    };
    let id = match target {
        Draft::Edit(id) => id,
        Draft::New { group, id } => {
            match layout.groups.get_mut(*group) {
                Some(group) => group.steps.push(id.clone()),
                None => layout.groups.push(TrafficLayoutGroup {
                    title: EXTRA_GROUP.to_owned(),
                    steps: vec![id.clone()],
                }),
            }
            layout.added.push(id.clone());
            id
        }
    };
    layout.edits.insert(id.clone(), edit);
    layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn step(id: &str, over: Value) -> ServiceStep {
        let mut step = json!({
            "id": id, "title": "", "what": format!("what {id}"), "where": "w", "check": "c",
            "source_url": "", "troubleshooting": "", "reconciliation": "", "guide": [],
            "site_context": false, "state": "not_started", "result": null, "ok_label": "",
            "fail_label": "", "needs_crm": false, "markdown": false, "review": "none",
            "number": "", "optional": false, "can_pass": true, "links": [], "fields": [],
            "system_fields": [], "custom": false, "field": null, "vk_field": null, "hint": null
        });
        for (key, value) in over.as_object().expect("object") {
            step[key] = value.clone();
        }
        serde_json::from_value(step).expect("step")
    }

    fn layout() -> TrafficLayout {
        serde_json::from_value(json!({
            "groups": [{"title": "A", "steps": ["a", "b"]}, {"title": "B", "steps": []}],
            "edits": {}, "added": [], "template_ids": ["a", "b"]
        }))
        .expect("layout")
    }

    fn field(label: &str, value: &str) -> Value {
        json!([{"id": "f", "label": label, "kind": "text", "value": value}])
    }

    #[test]
    fn lists_every_layout_group() {
        let steps = [step("b", json!({})), step("a", json!({}))];
        let service: TrafficService = serde_json::from_value(json!({
            "id": "s", "title": "S", "status": "not_started", "count_sections": false, "done": 0,
            "total": 0, "editable": true, "layout": layout(), "not_needed_reason": "",
            "notice": "", "open_label": "", "sectioned": false,
            "sections": [{"title": "", "purpose": "", "status": "not_started", "done": 0,
                "total": 2, "subsections": [], "steps": steps}],
            "sections_not_needed": 0, "sections_ready": 0, "sections_total": 0,
            "service_url": "", "verified": false
        }))
        .expect("service");
        let groups = edit_groups(&service);
        let ids = |group: &EditGroup| group.steps.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
        assert_eq!(groups.len(), 2);
        assert_eq!(
            (groups[0].title.as_str(), ids(&groups[0])),
            ("A", vec!["a".into(), "b".into()])
        );
        assert_eq!((groups[1].title.as_str(), ids(&groups[1])), ("B", vec![]));
    }

    #[test]
    fn names_system_fields_first() {
        let fields = json!({"system_fields": ["Адрес сайта из Gate 0"], "fields": field("ID", "")});
        assert_eq!(
            field_names(&step("a", fields)),
            ["Адрес сайта из Gate 0", "ID"]
        );
    }

    #[test]
    fn asks_before_deleting_a_step_with_data() {
        assert!(!has_data(&step("a", json!({})), "", ""));
        assert!(has_data(&step("a", json!({"result": "done"})), "", ""));
        assert!(!has_data(&step("a", json!({"result": "failed"})), "", ""));
        assert!(has_data(
            &step("a", json!({"site_context": true})),
            "https://x.ru",
            ""
        ));
        assert!(!has_data(&step("a", json!({"needs_crm": true})), "", " "));
        assert!(has_data(
            &step("a", json!({"fields": field("x", " 1 ")})),
            "",
            ""
        ));
    }

    #[test]
    fn removes_a_step_with_its_form() {
        let mut with_form = layout();
        with_form.added.push("a".into());
        with_form.edits.insert("a".into(), form_of(None));
        let next = remove_step(with_form, "a");
        assert_eq!(next.groups[0].steps, ["b"]);
        assert!(next.edits.is_empty() && next.added.is_empty());
    }

    #[test]
    fn saves_every_field_and_adds_new_steps() {
        let mut form = form_of(Some(&step("a", json!({"fields": field(" ", "1")}))));
        form.what = "  Новый текст ".into();
        let edit = Draft::Edit("a".into());
        let saved = save_step(layout(), &edit, &form, false);
        let saved = &saved.edits["a"];
        assert_eq!(
            (saved.what.as_str(), saved.r#where.as_str()),
            ("Новый текст", "w")
        );
        assert_eq!(saved.fields[0].label, "Поле");
        assert!(
            save_step(layout(), &edit, &form, true).edits["a"]
                .fields
                .is_empty()
        );

        let new = |group| Draft::New {
            group,
            id: "n".into(),
        };
        let added = save_step(layout(), &new(1), &form_of(None), false);
        assert_eq!(
            (added.groups[1].steps.as_slice(), added.added.as_slice()),
            (["n".to_owned()].as_slice(), ["n".to_owned()].as_slice())
        );
        let extra = save_step(layout(), &new(2), &form_of(None), false);
        assert_eq!(
            (
                extra.groups[2].title.as_str(),
                extra.groups[2].steps.as_slice()
            ),
            (EXTRA_GROUP, ["n".to_owned()].as_slice())
        );
    }
}
