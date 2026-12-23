//! Pure rules of «Юридическая защита». Port of `legal-view.ts`.

use guru_contracts::{
    Jurisdiction, LegalPageView, LegalSection, LegalStep, LegalStepKind, PageState, StepState,
};

/// The order of the chips.
pub const JURISDICTIONS: [Jurisdiction; 4] = [
    Jurisdiction::Ru,
    Jurisdiction::Eu,
    Jurisdiction::Ge,
    Jurisdiction::Other,
];

/// Ticks or unticks a chip, keeping the chips' order.
pub fn toggle_jurisdiction(selected: &[Jurisdiction], chip: Jurisdiction) -> Vec<Jurisdiction> {
    JURISDICTIONS
        .into_iter()
        .filter(|of| selected.contains(of) != (*of == chip))
        .collect()
}

/// The badge word of a step that has not started: «Не готово» for the scope,
/// documents and the banner, «Не проверено» for HTTPS.
pub fn pending_label(step: &LegalStep) -> Option<&'static str> {
    if step.state != StepState::NotStarted {
        return None;
    }
    match step.kind {
        LegalStepKind::Https => Some("notChecked"),
        LegalStepKind::Scope | LegalStepKind::Page | LegalStepKind::Cookie => Some("notReady"),
        _ => None,
    }
}

/// The result line of a document: its state, or how it was confirmed.
pub fn page_result_key(page: &LegalPageView) -> &'static str {
    match (page.state, page.manual, page.service_contract) {
        (PageState::Ready, true, true) => "contractDone",
        (PageState::Ready, true, false) => "manual",
        (state, ..) => state.as_str(),
    }
}

/// Where a document's action leads: the Gate 0 field, the page or its check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageAction {
    Gate0,
    Open,
    Run,
}

pub fn page_action(page: &LegalPageView) -> Option<PageAction> {
    match page.state {
        PageState::Ready => None,
        PageState::Unchecked | PageState::NoAnswer => Some(PageAction::Run),
        PageState::OtherHost | PageState::Incomplete | PageState::ManualReview => {
            Some(PageAction::Open)
        }
        _ => Some(PageAction::Gate0),
    }
}

/// «ответ получен / не получен (HTTP N)» of the details.
pub fn check_answer(page: &LegalPageView) -> &'static str {
    match &page.check {
        None => "never",
        Some(check) if check.available => "ok",
        Some(check) if check.code.is_some_and(|code| code != 0) => "code",
        Some(_) => "none",
    }
}

/// A Gate 1 card title as the link names it: without « · Компания».
pub fn card_title(full: &str) -> &str {
    full.strip_suffix(" · Компания").unwrap_or(full)
}

/// The first step a confirmed test lead still waits for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestBlocker {
    pub id: String,
    pub number: String,
    pub title: String,
    pub label: &'static str,
}

/// «Работает» of the test lead is possible once every other step is ready;
/// otherwise the first step that is not, numbered as shown.
pub fn test_blocker(sections: &[LegalSection]) -> Option<TestBlocker> {
    for (at, section) in sections.iter().enumerate() {
        for (index, step) in section.steps.iter().enumerate() {
            if step.kind == LegalStepKind::Result || step.state == StepState::Ready {
                continue;
            }
            // An unconfirmed scope and a step waiting for its input need a check.
            let label = if step.state == StepState::Problem {
                "problem"
            } else if step.kind == LegalStepKind::Scope
                || step.result.is_some()
                || step.state != StepState::NotStarted
            {
                "needsCheck"
            } else {
                "notStarted"
            };
            return Some(TestBlocker {
                id: step.id.clone(),
                number: format!("{}.{}", at + 1, index + 1),
                title: step.title.clone(),
                label,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::LegalPageCheckView;
    use serde_json::json;

    fn step(id: &str, kind: &str, state: &str) -> LegalStep {
        serde_json::from_value(json!({
            "id": id, "kind": kind, "title": format!("t {id}"), "what": "", "state": state,
            "result": null, "guide": [], "source_url": "", "requirements": [], "page": null,
            "check": "", "action": null, "gate1_card": null, "site_context": false
        }))
        .expect("step")
    }

    fn page(state: &str, service_contract: bool) -> LegalPageView {
        serde_json::from_value(json!({
            "page": "privacy", "name": "Политика", "url": "", "state": state,
            "manual": state == "ready", "service_contract": service_contract,
            "can_confirm": false, "same_host": false, "markers": [], "found": [],
            "missing": [], "check": null
        }))
        .expect("page")
    }

    #[test]
    fn keeps_the_chips_in_order() {
        use Jurisdiction::*;
        assert_eq!(toggle_jurisdiction(&[Ru], Other), [Ru, Other]);
        assert_eq!(toggle_jurisdiction(&[Eu, Ru], Ge), [Ru, Eu, Ge]);
        assert_eq!(toggle_jurisdiction(&[Ru, Eu], Ru), [Eu]);
    }

    #[test]
    fn labels_pending_steps() {
        let label = |kind, state| pending_label(&step("x", kind, state));
        assert_eq!(label("https", "not_started"), Some("notChecked"));
        assert_eq!(label("page", "not_started"), Some("notReady"));
        assert_eq!(label("manual", "not_started"), None);
        assert_eq!(label("page", "ready"), None);
    }

    #[test]
    fn says_what_a_document_needs_next() {
        assert_eq!(page_result_key(&page("no_url", false)), "no_url");
        assert_eq!(page_result_key(&page("ready", false)), "manual");
        assert_eq!(page_result_key(&page("ready", true)), "contractDone");
        let checked = LegalPageView {
            manual: false,
            ..page("ready", false)
        };
        assert_eq!(page_result_key(&checked), "ready");
        for (state, action) in [
            ("ready", None),
            ("no_url", Some(PageAction::Gate0)),
            ("unavailable", Some(PageAction::Gate0)),
            ("unchecked", Some(PageAction::Run)),
            ("no_answer", Some(PageAction::Run)),
            ("other_host", Some(PageAction::Open)),
            ("incomplete", Some(PageAction::Open)),
            ("manual_review", Some(PageAction::Open)),
        ] {
            assert_eq!(page_action(&page(state, false)), action, "{state}");
        }
    }

    #[test]
    fn describes_the_last_check() {
        let answer = |available, code| {
            let check = LegalPageCheckView {
                available,
                checked_at: "2026-12-06T10:00:00Z".parse().expect("time"),
                code,
            };
            check_answer(&LegalPageView {
                check: Some(check),
                ..page("unchecked", false)
            })
        };
        assert_eq!(check_answer(&page("unchecked", false)), "never");
        assert_eq!(answer(true, Some(200)), "ok");
        assert_eq!(answer(false, Some(404)), "code");
        assert_eq!(answer(false, None), "none");
        assert_eq!(card_title("Контакты · Компания"), "Контакты");
        assert_eq!(card_title("Публичная оферта"), "Публичная оферта");
    }

    #[test]
    fn gates_the_test_lead_on_every_other_step() {
        let section = |steps: Vec<LegalStep>| -> LegalSection {
            serde_json::from_value(json!({"title": "", "done": 0, "total": 0,
                "status": "not_started", "verified": false, "steps": steps}))
            .expect("section")
        };
        let mut sections = [
            section(vec![step("scope", "scope", "not_started")]),
            section(vec![
                step("https", "https", "ready"),
                step("policy", "policy", "needs_check"),
            ]),
            section(vec![step("test", "result", "not_started")]),
        ];
        let blocker = test_blocker(&sections).expect("scope");
        assert_eq!(
            (
                blocker.id.as_str(),
                blocker.number.as_str(),
                blocker.title.as_str(),
                blocker.label
            ),
            ("scope", "1.1", "t scope", "needsCheck")
        );
        sections[0].steps[0].state = StepState::Ready;
        assert_eq!(test_blocker(&sections).expect("policy").number, "2.2");
        sections[1].steps[1].state = StepState::NotStarted;
        assert_eq!(test_blocker(&sections).expect("policy").label, "notStarted");
        sections[1].steps[1].state = StepState::Ready;
        assert_eq!(test_blocker(&sections), None);
    }
}
