//! Pure rules of the company services. Port of `traffic-view.ts` and
//! `retired-cards-model.ts`.

use guru_contracts::{
    ProductService, Review, ServiceStatus, ServiceStep, StepResult, StepState, TrafficService,
};

/// The DOM id of a step, for «Открыть шаг …» links.
pub fn step_anchor(service: &str, step: &str) -> String {
    format!("g2-{service}-{step}")
}

/// The DOM id of a step's title row (a sidebar target that opens no guide).
pub fn step_title_anchor(service: &str, step: &str) -> String {
    format!("{}-title", step_anchor(service, step))
}

/// The DOM id of a numbered section's header (`n` from 1).
pub fn section_anchor(service: &str, n: usize) -> String {
    format!("g2-{service}-section-{n}")
}

/// A step is titled by its title, or by «что сделать» when it has none.
pub fn step_title(step: &ServiceStep) -> &str {
    if step.title.is_empty() {
        &step.what
    } else {
        &step.title
    }
}

/// «01», «02» … of a plain list; «1.1», «2.1» … of a sectioned service; a step's
/// own number («3.1.1») wins.
pub fn step_number(sectioned: bool, section: usize, index: usize, own: &str) -> String {
    if !own.is_empty() {
        own.to_owned()
    } else if sectioned {
        format!("{}.{}", section + 1, index + 1)
    } else {
        format!("{:02}", index + 1)
    }
}

/// The first step that is neither ready nor «Не требуется»: it opens by default.
pub fn current_step(service: &TrafficService) -> Option<&str> {
    if service.status == ServiceStatus::NotNeeded {
        return None;
    }
    service
        .sections
        .iter()
        .flat_map(|section| &section.steps)
        .find(|step| !matches!(step.state, StepState::Ready | StepState::NotNeeded))
        .map(|step| step.id.as_str())
}

/// Steps before a section, so a plain list keeps counting across its groups.
pub fn step_offset(service: &TrafficService, section: usize) -> usize {
    service
        .sections
        .iter()
        .take(section)
        .map(|section| section.steps.len())
        .sum()
}

/// The buttons of a reviewed step.
pub fn review_buttons(review: Review, optional: bool) -> Vec<StepResult> {
    let mut buttons = match review {
        Review::None => return Vec::new(),
        Review::Three => vec![StepResult::Done, StepResult::Review, StepResult::Failed],
        Review::Confirm => vec![StepResult::Done, StepResult::Failed],
    };
    if optional {
        buttons.push(StepResult::NotNeeded);
    }
    buttons
}

/// Ready and applicable services of a group.
pub fn group_progress(services: &[ServiceStatus]) -> (usize, usize) {
    let count = |status| services.iter().filter(|s| **s == status).count();
    (
        count(ServiceStatus::Ready),
        services.len() - count(ServiceStatus::NotNeeded),
    )
}

pub fn group_status(services: &[ServiceStatus]) -> ServiceStatus {
    let mut active = services
        .iter()
        .copied()
        .filter(|status| *status != ServiceStatus::NotNeeded)
        .peekable();
    if active.peek().is_none() {
        return ServiceStatus::NotNeeded;
    }
    let active: Vec<_> = active.collect();
    if active.contains(&ServiceStatus::Problem) {
        ServiceStatus::Problem
    } else if active.contains(&ServiceStatus::Recheck) {
        ServiceStatus::Recheck
    } else if active.iter().all(|s| *s == ServiceStatus::Ready) {
        ServiceStatus::Ready
    } else if active.iter().any(|s| *s != ServiceStatus::NotStarted) {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VkGroup {
    pub status: ServiceStatus,
    pub done: u64,
    pub total: u64,
    pub ready: usize,
    pub count: usize,
}

/// The «VK» group header: a problem wins, all ready (or not needed) is ready,
/// anything started is in progress.
pub fn vk_group(services: &[(ServiceStatus, u64, u64)]) -> VkGroup {
    use ServiceStatus::*;
    let statuses: Vec<_> = services.iter().map(|(status, ..)| *status).collect();
    let settled = |status: &ServiceStatus| matches!(status, Ready | NotNeeded);
    let status = if !statuses.is_empty() && statuses.iter().all(|s| *s == NotNeeded) {
        NotNeeded
    } else if statuses.contains(&Problem) {
        Problem
    } else if statuses.iter().all(settled) {
        Ready
    } else if statuses
        .iter()
        .any(|s| !matches!(s, NotStarted | NotNeeded))
    {
        InProgress
    } else {
        NotStarted
    };
    VkGroup {
        status,
        done: services.iter().map(|(_, done, _)| done).sum(),
        total: services.iter().map(|(.., total)| total).sum(),
        ready: statuses.iter().filter(|s| settled(s)).count(),
        count: services.len(),
    }
}

/// The read-only company archive as the live site shows it: nothing in it is
/// stored or editable, so every status is «Не начато».
pub const RETIRED_COUNT: usize = 16;
pub const RETIRED_SECTIONS: [(&str, usize); 2] = [("technical", 4), ("search", 6)];
pub const RETIRED_CARDS: [&str; 10] = [
    "platform",
    "trust",
    "measurement",
    "visibility",
    "local",
    "paid",
    "leads",
    "handoff",
    "feedback",
    "legal",
];

/// The number of a product step, counted from 1 across the sections.
pub fn product_number(service: &ProductService, step: &str) -> usize {
    let mut steps = service.sections.iter().flat_map(|section| &section.steps);
    steps.position(|s| s.id == step).map_or(0, |at| at + 1)
}

/// The first step that does not count yet, numbered section.step: id, number and
/// what to do.
pub fn product_hint(service: &ProductService) -> Option<(&str, String, &str)> {
    let mut sections = service.sections.iter().enumerate();
    sections.find_map(|(section, of)| {
        let at = of.steps.iter().position(|step| !step.ready)?;
        let step = &of.steps[at];
        let number = format!("{}.{}", section + 1, at + 1);
        Some((step.id.as_str(), number, step.what.as_str()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::t;
    use ServiceStatus::*;
    use serde_json::{Value, json};

    fn step(id: &str, state: &str, title: &str) -> Value {
        json!({
            "id": id, "title": title, "what": format!("what {id}"), "where": "", "check": "",
            "source_url": "", "troubleshooting": "", "reconciliation": "", "guide": [],
            "site_context": false, "state": state, "result": null, "ok_label": "",
            "fail_label": "", "needs_crm": false, "markdown": false, "review": "none",
            "number": "", "optional": false, "can_pass": true, "links": [], "fields": [],
            "system_fields": [], "custom": false, "field": null, "vk_field": null, "hint": null
        })
    }

    fn service(status: &str, sections: &[&[Value]]) -> TrafficService {
        let sections: Vec<_> = sections
            .iter()
            .map(|steps| {
                json!({"title": "", "purpose": "", "status": "not_started", "done": 0,
                    "total": steps.len(), "subsections": [], "steps": steps})
            })
            .collect();
        serde_json::from_value(json!({
            "id": "s", "title": "S", "status": status, "count_sections": false, "done": 0,
            "total": 0, "editable": false, "layout": null, "not_needed_reason": "",
            "notice": "", "open_label": "", "sectioned": false, "sections": sections,
            "sections_not_needed": 0, "sections_ready": 0, "sections_total": 0,
            "service_url": "", "verified": false
        }))
        .expect("service")
    }

    #[test]
    fn titles_and_numbers_steps_like_live() {
        let titled = |title| serde_json::from_value(step("a", "ready", title)).expect("step");
        assert_eq!(step_title(&titled("Title")), "Title");
        assert_eq!(step_title(&titled("")), "what a");
        assert_eq!(step_number(false, 0, 2, ""), "03");
        assert_eq!(step_number(true, 1, 0, ""), "2.1");
        assert_eq!(step_number(true, 2, 0, "3.1.1"), "3.1.1");
    }

    #[test]
    fn keeps_counting_across_titled_groups() {
        let new = |id| step(id, "not_started", "");
        let service = service(
            "in_progress",
            &[&[new("a"), new("b"), new("c")], &[new("d")]],
        );
        assert_eq!([0, 1].map(|at| step_offset(&service, at)), [0, 3]);
    }

    #[test]
    fn opens_the_first_step_that_is_not_done() {
        let steps = [
            step("a", "ready", ""),
            step("b", "not_needed", ""),
            step("c", "not_started", ""),
        ];
        assert_eq!(current_step(&service("in_progress", &[&steps])), Some("c"));
        assert_eq!(current_step(&service("not_needed", &[&steps])), None);
        assert_eq!(current_step(&service("ready", &[&steps[..2]])), None);
    }

    #[test]
    fn offers_the_buttons_of_a_reviewed_step() {
        let keys = |review, optional| {
            review_buttons(review, optional)
                .into_iter()
                .map(StepResult::as_str)
                .collect::<Vec<_>>()
        };
        assert!(keys(Review::None, true).is_empty());
        assert_eq!(keys(Review::Three, false), ["done", "review", "failed"]);
        assert_eq!(keys(Review::Confirm, false), ["done", "failed"]);
        assert_eq!(
            keys(Review::Three, true),
            ["done", "review", "failed", "not_needed"]
        );
    }

    #[test]
    fn summarizes_applicable_services_without_marking_an_empty_group_ready() {
        assert_eq!(group_progress(&[Ready, NotNeeded, InProgress]), (1, 2));
        for (services, expected) in [
            (&[][..], NotNeeded),
            (&[NotNeeded], NotNeeded),
            (&[Ready, NotNeeded], Ready),
            (&[Ready, NotStarted], InProgress),
            (&[Ready, Recheck], Recheck),
            (&[Recheck, Problem], Problem),
        ] {
            assert_eq!(group_status(services), expected, "{services:?}");
        }
    }

    #[test]
    fn sums_the_vk_group_like_live() {
        assert_eq!(
            vk_group(&[(NotStarted, 0, 10), (NotStarted, 0, 16)]),
            VkGroup {
                status: NotStarted,
                done: 0,
                total: 26,
                ready: 0,
                count: 2
            }
        );
        let status = |second| vk_group(&[(Ready, 10, 10), second]).status;
        assert_eq!(status((InProgress, 3, 16)), InProgress);
        assert_eq!(status((Problem, 3, 16)), Problem);
        let skipped = vk_group(&[(Ready, 10, 10), (NotNeeded, 0, 0)]);
        assert_eq!((skipped.status, skipped.ready), (Ready, 2));
    }

    #[test]
    fn every_retired_card_has_its_text() {
        let keys = RETIRED_SECTIONS.map(|(key, _)| format!("sections.{key}"));
        let cards = RETIRED_CARDS.map(|key| format!("cards.{key}"));
        for key in keys.iter().chain(&cards) {
            let key = format!("traffic.retired.{key}");
            assert_ne!(t(&key), key);
        }
    }

    #[test]
    fn numbers_product_steps_and_hints_the_first_missing_one() {
        let step = |id: &str, ready: bool| {
            json!({
                "id": id, "title": "", "what": format!("Шаг {id}"), "where_": "", "how": "",
                "source_url": "", "extra": "none", "can_mark": true, "marked": ready,
                "ready": ready, "stale": false, "technical": null,
            })
        };
        let service = |last: bool| -> ProductService {
            serde_json::from_value(json!({
                "id": "product-lead", "title": "", "status": "in_progress", "route": "website",
                "complete": last, "done": 2, "total": 3, "has_outcome": true, "outcome": null,
                "sections": [
                    { "title": "A", "steps": [step("a", true)] },
                    { "title": "B", "steps": [step("b", true), step("c", last)] },
                ],
            }))
            .unwrap()
        };
        assert_eq!(product_number(&service(false), "a"), 1);
        assert_eq!(product_number(&service(false), "c"), 3);
        let hint = Some(("c", "2.2".to_owned(), "Шаг c"));
        assert_eq!(product_hint(&service(false)), hint);
        assert_eq!(product_hint(&service(true)), None);
    }
}
