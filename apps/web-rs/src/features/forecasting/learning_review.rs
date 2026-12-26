//! What a finished cycle showed: the diagnosis, the updated rates and the
//! decision. Port of `stepText`, `decisionText` and `ReviewPart` in
//! `learning-loop.tsx`.

use guru_contracts::{
    LearningDecision, LearningLink, LearningOutcome, LearningReview, LearningStep,
    LearningStepStatus as Status,
};
use leptos::prelude::*;

use super::learning::tl;
use super::learning_format::{Kind, fmt, link_info, none};

fn ts(key: &str, args: &[(&str, &str)]) -> String {
    tl(&format!("steps.{key}"), args)
}

fn td(key: &str, args: &[(&str, &str)]) -> String {
    tl(&format!("decision.{key}"), args)
}

fn link_name(link: LearningLink) -> String {
    tl(&format!("links.{}", link.as_str()), &[])
}

fn stage_name(link: LearningLink) -> String {
    let stage = link_info(link).1;
    stage.map_or_else(String::new, |stage| tl(&format!("stages.{stage}"), &[]))
}

/// The title, status and text of a diagnosis step.
fn step_text(step: &LearningStep) -> (String, Status, String) {
    match step {
        LearningStep::Data { reason, status } => {
            let text = ts(&format!("dataReason.{}", reason.as_str()), &[]);
            (ts("data", &[]), *status, text)
        }
        LearningStep::Fact => (ts("fact", &[]), Status::Nodata, ts("factText", &[])),
        LearningStep::Result { above } => {
            let text = ts(if *above { "above" } else { "hit" }, &[]);
            (ts("result", &[]), Status::Ok, text)
        }
        LearningStep::Execution {
            budget,
            moderation_failed,
            spent,
            status,
        } => {
            let money = fmt(*spent, Kind::Money);
            let text = if *moderation_failed {
                ts("moderation", &[])
            } else if *status == Status::Problem {
                let budget = fmt(*budget, Kind::Money);
                ts("underspent", &[("spent", &money), ("budget", &budget)])
            } else if spent.is_some() {
                ts("spent", &[("spent", &money)])
            } else {
                ts("noSpend", &[])
            };
            (ts("execution", &[]), *status, text)
        }
        LearningStep::Volume {
            chance,
            clicks,
            leads,
            p,
            status,
        } => {
            let chance = fmt(*chance, Kind::Rate);
            let text = match status {
                Status::Nodata => ts("volumeNodata", &[]),
                Status::Problem => {
                    let leads = if *leads == Some(0.0) {
                        ts("zero", &[])
                    } else {
                        ts("atMost", &[("n", &fmt(*leads, Kind::Count))])
                    };
                    ts(
                        "volumeLow",
                        &[
                            ("p", &fmt(*p, Kind::Rate)),
                            ("clicks", &fmt(*clicks, Kind::Count)),
                            ("leads", &leads),
                            ("chance", &chance),
                        ],
                    )
                }
                _ => ts("volumeOk", &[("chance", &chance)]),
            };
            (ts("volume", &[]), *status, text)
        }
        LearningStep::Bounce { bounce } => {
            let text = bounce.map_or_else(
                || ts("bounceNodata", &[]),
                |bounce| {
                    let bounce = fmt(Some(bounce / 100.0), Kind::Rate);
                    ts("bounce", &[("bounce", &bounce)])
                },
            );
            (tl("stages.ask", &[]), Status::Nodata, text)
        }
        LearningStep::Link {
            high,
            link,
            low,
            status,
            value,
        } => {
            let kind = link_info(*link).0;
            let name = link_name(*link);
            let value = fmt(*value, kind);
            let text = match status {
                Status::Nodata => ts("linkNodata", &[]),
                Status::Problem => ts(
                    "linkLow",
                    &[
                        ("link", &name),
                        ("value", &value),
                        ("low", &fmt(*low, kind)),
                        ("high", &fmt(*high, kind)),
                    ],
                ),
                _ => ts("linkOk", &[("value", &value)]),
            };
            (format!("{} · {name}", stage_name(*link)), *status, text)
        }
        LearningStep::External { status, text } => {
            let found = text.as_deref().filter(|text| !text.is_empty());
            let text = found.map_or_else(
                || ts("externalNone", &[]),
                |text| ts("externalFound", &[("text", text)]),
            );
            (ts("external", &[]), *status, text)
        }
    }
}

/// «5. Решение»: its title and text.
fn decision_text(decision: &LearningDecision) -> (String, String) {
    let plain = |title: &str, text: &str| (td(title, &[]), td(text, &[]));
    match decision {
        LearningDecision::Stop {
            allowed,
            sales,
            stop_chance,
        } => {
            let what = td(if *sales { "sale" } else { "lead" }, &[]);
            let args = [
                ("what", what.as_str()),
                ("allowed", &fmt(Some(*allowed), Kind::Money)),
                ("chance", &fmt(Some(*stop_chance), Kind::Rate)),
            ];
            (td("stop", &[]), td("stopText", &args))
        }
        LearningDecision::Scale { .. } => plain("scale", "scaleText"),
        LearningDecision::Volume {
            clicks_needed: Some(needed),
            more,
            ..
        } => {
            let count = |value: f64| fmt(Some(value), Kind::Count);
            let more = more.map(|more| td("more", &[("n", &count(more))]));
            let args = [("n", count(*needed)), ("more", more.unwrap_or_default())];
            let args = args.each_ref().map(|(key, value)| (*key, value.as_str()));
            (td("volume", &[]), td("volumeText", &args))
        }
        LearningDecision::Volume { .. } => plain("volume", "volumeMore"),
        LearningDecision::Repeat { .. } => plain("volume", "repeatText"),
        LearningDecision::FixMeasurement { .. } => plain("fixMeasurement", "fixMeasurementText"),
        LearningDecision::FixExecution { .. } => plain("fixExecution", "fixExecutionText"),
        LearningDecision::FixLink { link, .. } => {
            let stage = link.map(stage_name).unwrap_or_default();
            let name = link.map(link_name).unwrap_or_default();
            (
                td("fixLink", &[("stage", &stage)]),
                td("fixLinkText", &[("link", &name)]),
            )
        }
        LearningDecision::Nodata { .. } => plain("nodata", "nodataText"),
    }
}

pub(super) fn review_text(review: &LearningReview) -> impl IntoView + use<> {
    let (diagnosis, update) = (&review.diagnosis, &review.update);
    let steps = diagnosis.steps.iter().map(|step| {
        let (title, status, text) = step_text(step);
        let status = tl(&format!("status.{}", status.as_str()), &[]);
        view! { <li><b>{title}</b>{" — "}{status}{"."}{" "}{text}</li> }
    });
    let miss = match (diagnosis.miss, diagnosis.outcome) {
        (Some(miss), _) => tl(&format!("miss.{}", miss.as_str()), &[]),
        (None, LearningOutcome::Hit | LearningOutcome::Above) => tl("noMiss", &[]),
        _ => tl("missUnknown", &[]),
    };
    let rates = update.rates.iter().map(|row| {
        let own = &row.update;
        let rate = |value| fmt(Some(value), Kind::Rate);
        let count = |value| fmt(Some(value), Kind::Count);
        tl(
            "rateUpdate",
            &[
                ("link", &link_name(row.link)),
                ("prior", &rate(own.prior)),
                ("weight", &count(own.weight)),
                ("k", &count(own.k)),
                ("n", &count(own.n)),
                ("mean", &rate(own.mean)),
                ("p10", &rate(own.p10)),
                ("p90", &rate(own.p90)),
            ],
        )
    });
    let rates = rates.collect::<Vec<_>>().join("; ");
    let rates = if rates.is_empty() { none() } else { rates };
    let coverage = tl(
        "coverage",
        &[
            ("hits", &update.coverage.hits.to_string()),
            ("total", &update.coverage.total.to_string()),
            ("hypothesis", &update.sources.hypothesis.to_string()),
            ("aladdin", &update.sources.aladdin.to_string()),
        ],
    );
    let (title, text) = decision_text(&review.decision);
    view! {
        <ol class="flex list-decimal flex-col gap-1 pl-5">{steps.collect_view()}</ol>
        <p><b>{tl("missType", &[])}</b>{" "}{miss}</p>
        <p><b>{tl("updateStep", &[])}</b>{" "}{rates}{"."}{" "}{coverage}</p>
        <p><b>{tl("decisionStep", &[])}</b>{" "}{title}{". "}{text}</p>
    }
}
