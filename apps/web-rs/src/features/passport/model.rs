//! Pure texts and states of the passport. Port of `passport-sources-model.ts`,
//! `passport-source-panels-model.ts`, `passport-direct-import.ts` and the
//! model part of `passport-metric-rows.tsx`.

use chrono::NaiveDate;
use guru_contracts::{
    DirectImportJob, DirectImportStatus, YandexConnectionState, YandexResource, YandexSource,
    YandexSourceView,
};
use serde_json::Value;

use crate::i18n::{Options, t, translate};

pub const K: &str = "passportSources";

pub fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tka(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("{K}.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

/// `t(key, { defaultValue })`.
pub fn t_or(key: &str, default: String) -> String {
    translate(
        key,
        Options {
            default_value: Some(&Value::String(default)),
            ..Default::default()
        },
    )
}

/// A line under a card: an i18n key under `passportSources`, or a legacy action code.
#[derive(Clone, Debug, PartialEq)]
pub enum Feedback {
    Key(&'static str),
    Code(String),
}

impl Feedback {
    pub fn code(code: &str) -> Self {
        Self::Code(code.to_owned())
    }
}

/// The line under a card and whether it is an error: the explicit feedback, else
/// the last error, else the pending choice.
pub fn card_line(
    view: &YandexSourceView,
    feedback: Option<&Feedback>,
    choice: bool,
) -> Option<(Feedback, bool)> {
    use YandexConnectionState::*;
    if let Some(feedback) = feedback {
        return Some((feedback.clone(), matches!(feedback, Feedback::Code(_))));
    }
    if view.state == Reauthorize {
        return Some((Feedback::code("authorization_revoked"), true));
    }
    if view.source != YandexSource::Wordstat && view.state == NotConfigured {
        return Some((Feedback::code("not_configured"), false));
    }
    if view.state != Connected
        && let Some(error) = filled(&view.error)
    {
        return Some((Feedback::code(error), true));
    }
    choice.then_some((Feedback::Key("feedback.choose"), false))
}

/// JavaScript truthiness of an optional string.
pub fn filled(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|text| !text.is_empty())
}

pub fn needs_metrika_account_choice(view: &YandexSourceView) -> bool {
    view.source == YandexSource::Metrika
        && view.state == YandexConnectionState::Authorized
        && (view.metrika_read_scope == Some(false)
            || matches!(
                view.error.as_deref(),
                Some("permission_missing" | "resource_mismatch")
            ))
}

pub fn action_text(code: &str, source: YandexSource, read_scope: Option<bool>) -> String {
    let metrika = source == YandexSource::Metrika;
    if metrika && code == "permission_missing" && read_scope == Some(true) {
        return tk("feedback.metrikaResourceDenied");
    }
    let text = t_or(&format!("{K}.actions.{code}"), tk("feedback.fallback"));
    if metrika && matches!(code, "invalid_scope" | "permission_missing") {
        text + &tk("feedback.metrikaScope")
    } else {
        text
    }
}

/// Resource label: name · site · account · №id.
pub fn resource_label(resource: &YandexResource) -> String {
    let id = if resource.id.is_empty() {
        String::new()
    } else {
        format!("№{}", resource.id)
    };
    [&resource.name, &resource.site, &resource.owner, &id]
        .into_iter()
        .filter(|part| !part.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" · ")
}

/// The Direct role note of the guide; `CLIENT` depends on the representative role.
pub fn role_key(view: &YandexSourceView) -> Option<&'static str> {
    let account = view.account.as_ref()?;
    match (account.role.as_str(), account.representative.as_str()) {
        ("AGENCY", _) => Some("AGENCY"),
        ("SUBCLIENT", _) => Some("SUBCLIENT"),
        ("CLIENT", "CHIEF") => Some("CHIEF"),
        ("CLIENT", "" | "UNKNOWN") => None,
        ("CLIENT", _) => Some("OTHER"),
        _ => None,
    }
}

fn job(status: Option<&DirectImportStatus>) -> Option<&DirectImportJob> {
    status?.job.as_ref()
}

/// The job is being worked on right now: the button reads «Обновляем…».
pub fn import_busy(status: Option<&DirectImportStatus>) -> bool {
    job(status).is_some_and(|job| match job.status.as_str() {
        "running" => true,
        "queued" => filled(&job.note).is_none() && filled(&job.error).is_none(),
        _ => false,
    })
}

/// Polled while the job is queued (also again for later) or running.
pub fn import_active(status: &DirectImportStatus) -> bool {
    job(Some(status)).is_some_and(|job| matches!(job.status.as_str(), "queued" | "running"))
}

/// The line under the Direct card: a key under `passportSources`, with the failure
/// code whose `actions.<code>` text fills `{{text}}`.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportLine {
    pub key: &'static str,
    pub code: Option<String>,
    pub error: bool,
}

pub fn direct_import_line(
    status: Option<&DirectImportStatus>,
    requested_here: bool,
) -> Option<ImportLine> {
    let line = |key, error| {
        Some(ImportLine {
            key,
            code: None,
            error,
        })
    };
    let job = job(status)?;
    if import_busy(status) {
        return None;
    }
    let error = filled(&job.error).map(str::to_owned);
    let note = job.note.as_deref();
    if job.status == "queued" {
        return match (error, note) {
            (Some(error), _) if error == "rate_limit" => line("directImport.rateLimit", false),
            (code @ Some(_), _) => Some(ImportLine {
                key: "directImport.retry",
                code,
                error: true,
            }),
            (None, Some("report_pending")) => line("directImport.pending", false),
            _ => line("directImport.retry", true),
        };
    }
    if job.status == "failed" {
        return Some(ImportLine {
            key: if job.exhausted {
                "directImport.exhausted"
            } else {
                "directImport.failed"
            },
            code: error,
            error: true,
        });
    }
    let failed = job.imports.iter().filter(|item| item.failed).count();
    if failed > 0 && failed == job.imports.len() {
        return line("directImport.failed", true);
    }
    if failed > 0 || note == Some("partial_auxiliary") {
        return line("directImport.partial", true);
    }
    match note {
        Some("no_statistics") => line("actions.no_statistics", false),
        Some("awaiting_period") => line("directImport.awaitingPeriod", false),
        Some("reused") => line("directImport.reused", false),
        Some("legacy_account_overlap") => line("directImport.legacyAccountOverlap", false),
        _ if requested_here => line("directImport.updated", false),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Coverage {
    pub from: NaiveDate,
    pub through: NaiveDate,
    pub end: NaiveDate,
    pub partial: bool,
}

pub fn direct_import_coverage(status: Option<&DirectImportStatus>) -> Option<Coverage> {
    let job = job(status)?;
    let window = job.window.as_ref()?;
    let end = window.requested_to?;
    let refused = !job.imports.is_empty() && job.imports.iter().all(|item| item.failed);
    (job.status == "done" && window.to >= window.from && !refused).then(|| Coverage {
        from: window.from,
        through: window.to,
        end,
        partial: window.to < end,
    })
}

/// «Последнее обновление»: the time of the newest API import and «данные по
/// <дата>»; `None` = «Не выполнялось».
pub fn updated_text(
    status: Option<&DirectImportStatus>,
    format: impl Fn(&str) -> String,
) -> Option<String> {
    let status = status?;
    let at = format(&status.updated_at?.to_rfc3339());
    Some(match status.data_through {
        Some(date) => tka(
            "directImport.through",
            &[("at", &at), ("date", &date.to_string())],
        ),
        None => at,
    })
}

/// `YYYY-MM-DD` → `DD.MM.YYYY`, as the legacy passport shows dates.
pub fn day(value: &str, fallback: impl FnOnce() -> String) -> String {
    let bytes = value.as_bytes();
    let date = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, byte)| match i {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if date {
        format!("{}.{}.{}", &value[8..], &value[5..7], &value[..4])
    } else {
        fallback()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn view(over: Value) -> YandexSourceView {
        let mut base = json!({
            "source": "metrika", "state": "not_connected", "account": null, "resource": null,
            "access": null, "checked_at": null, "error": null, "note": "needs_account", "advertiser": "",
        });
        merge(&mut base, over);
        serde_json::from_value(base).unwrap()
    }

    fn merge(base: &mut Value, over: Value) {
        let Value::Object(over) = over else { return };
        base.as_object_mut().unwrap().extend(over);
    }

    fn import(over: Value) -> DirectImportStatus {
        let mut job = json!({
            "id": "00000000-0000-0000-0000-000000000001", "status": "queued", "note": null,
            "error": null, "run_at": "2026-12-06T10:00:00Z", "exhausted": false,
            "requested_at": "2026-12-06T10:00:00Z", "finished_at": null, "imports": [],
        });
        merge(&mut job, over);
        serde_json::from_value(json!({ "job": job, "updated_at": null, "data_through": null }))
            .unwrap()
    }

    fn line(over: Value, requested: bool) -> Option<ImportLine> {
        direct_import_line(Some(&import(over)), requested)
    }

    fn key(over: Value, requested: bool) -> Option<&'static str> {
        line(over, requested).map(|line| line.key)
    }

    #[test]
    fn labels_a_resource_as_name_site_account_id() {
        let label = |id: &str, name: &str, owner: &str, site: &str| {
            resource_label(
                &serde_json::from_value(json!({
                    "id": id, "name": name, "owner": owner, "site": site,
                    "client_login": "", "campaigns": [],
                }))
                .unwrap(),
            )
        };
        assert_eq!(
            label("98765432", "Пиццерия", "owner", "https://pizza.ru/"),
            "Пиццерия · https://pizza.ru/ · owner · №98765432"
        );
        assert_eq!(label("1", "", "", ""), "№1");
        assert_eq!(
            label("316033729", "", "k-apple-ru", "https://k-apple.ru/"),
            "https://k-apple.ru/ · k-apple-ru · №316033729"
        );
    }

    #[test]
    fn offers_a_metrika_account_and_tells_api_denial_from_missing_scope() {
        for (over, expected) in [
            (
                json!({"state": "authorized", "error": "permission_missing", "metrika_read_scope": true}),
                true,
            ),
            (
                json!({"state": "authorized", "metrika_read_scope": false}),
                true,
            ),
            (
                json!({"state": "authorized", "error": "binding_mismatch", "metrika_read_scope": true}),
                false,
            ),
            (
                json!({"source": "direct", "state": "authorized", "error": "permission_missing"}),
                false,
            ),
        ] {
            assert_eq!(needs_metrika_account_choice(&view(over)), expected);
        }
        let text = |code, scope| action_text(code, YandexSource::Metrika, Some(scope));
        assert_eq!(
            text("permission_missing", true),
            tk("feedback.metrikaResourceDenied")
        );
        assert!(text("permission_missing", false).ends_with(&tk("feedback.metrikaScope")));
        for code in [
            "metrika_write_scope_unavailable",
            "metrika_write_permission_missing",
        ] {
            assert_eq!(text(code, true), tk(&format!("actions.{code}")));
        }
        assert_eq!(
            action_text("never_seen", YandexSource::Direct, None),
            tk("feedback.fallback")
        );
    }

    #[test]
    fn card_line_prefers_feedback_then_grant_state_then_error() {
        let feedback = Feedback::Key("feedback.confirmed");
        let line = |over: Value| card_line(&view(over), None, false);
        assert_eq!(
            card_line(
                &view(json!({"error": "rate_limit"})),
                Some(&feedback),
                false
            ),
            Some((feedback, false))
        );
        assert_eq!(
            line(json!({"state": "reauthorize"})),
            Some((Feedback::code("authorization_revoked"), true))
        );
        assert_eq!(
            line(json!({"state": "not_configured"})),
            Some((Feedback::code("not_configured"), false))
        );
        assert_eq!(
            line(json!({"source": "wordstat", "state": "not_configured"})),
            None
        );
        assert_eq!(
            line(json!({"state": "authorized", "error": "host_not_found"})),
            Some((Feedback::code("host_not_found"), true))
        );
        assert_eq!(
            line(json!({"state": "connected", "error": "rate_limit"})),
            None
        );
        assert_eq!(
            card_line(&view(json!({"state": "authorized"})), None, true),
            Some((Feedback::Key("feedback.choose"), false))
        );
    }

    #[test]
    fn import_is_busy_while_freshly_queued_or_running() {
        for (over, busy, active) in [
            (json!({}), true, true),
            (json!({"status": "running"}), true, true),
            (json!({"note": "report_pending"}), false, true),
            (json!({"status": "done"}), false, false),
        ] {
            let status = import(over);
            assert_eq!(import_busy(Some(&status)), busy);
            assert_eq!(import_active(&status), active);
        }
        assert!(!import_busy(None));
        assert_eq!(line(json!({"status": "running"}), true), None);
    }

    #[test]
    fn says_why_a_queued_job_waits() {
        assert_eq!(
            line(json!({"note": "report_pending"}), false),
            Some(ImportLine {
                key: "directImport.pending",
                code: None,
                error: false
            })
        );
        assert_eq!(
            key(json!({"error": "rate_limit"}), false),
            Some("directImport.rateLimit")
        );
        assert_eq!(
            line(
                json!({"note": "report_pending", "error": "api_unavailable"}),
                false
            ),
            Some(ImportLine {
                key: "directImport.retry",
                code: Some("api_unavailable".into()),
                error: true
            })
        );
    }

    #[test]
    fn says_how_a_finished_job_ended() {
        let item = |slice: &str, failed: bool| json!({"slice": slice, "import_id": null, "outcome": null, "failed": failed});
        let done = json!({"status": "done", "imports": [item("search_perf", false)]});
        assert_eq!(key(done.clone(), true), Some("directImport.updated"));
        assert_eq!(key(done, false), None);
        for (over, expected) in [
            (
                json!({"status": "failed", "error": "binding_mismatch"}),
                "directImport.failed",
            ),
            (
                json!({"status": "failed", "error": "api_unavailable", "exhausted": true}),
                "directImport.exhausted",
            ),
            (
                json!({"status": "done", "note": "no_statistics"}),
                "actions.no_statistics",
            ),
            (
                json!({"status": "done", "note": "reused"}),
                "directImport.reused",
            ),
            (
                json!({"status": "done", "imports": [item("search_perf", false), item("rsya_perf", true)]}),
                "directImport.partial",
            ),
            (
                json!({"status": "done", "imports": [item("search_perf", true)]}),
                "directImport.failed",
            ),
        ] {
            assert_eq!(key(over, true), Some(expected));
        }
    }

    #[test]
    fn coverage_needs_a_finished_passport_period() {
        let window =
            |to: &str| json!({"from": "2026-12-07", "to": to, "requested_to": "2026-12-13"});
        let coverage = |status: &str, to: &str| {
            direct_import_coverage(Some(&import(
                json!({"status": status, "window": window(to)}),
            )))
        };
        assert_eq!(coverage("queued", "2026-12-11"), None);
        assert_eq!(coverage("done", "2026-12-06"), None);
        assert_eq!(
            coverage("done", "2026-12-11"),
            Some(Coverage {
                from: "2026-12-07".parse().unwrap(),
                through: "2026-12-11".parse().unwrap(),
                end: "2026-12-13".parse().unwrap(),
                partial: true,
            })
        );
        assert!(!coverage("done", "2026-12-13").unwrap().partial);
    }

    #[test]
    fn last_update_is_the_newest_import_with_its_data_date() {
        let format = |at: &str| at[..10].to_owned();
        let mut status = import(json!({}));
        assert_eq!(updated_text(None, format), None);
        assert_eq!(updated_text(Some(&status), format), None);
        status.updated_at = Some("2026-12-06T10:00:00Z".parse().unwrap());
        assert_eq!(updated_text(Some(&status), format).unwrap(), "2026-12-06");
        status.data_through = Some("2026-12-05".parse().unwrap());
        assert_eq!(
            updated_text(Some(&status), format).unwrap(),
            "2026-12-06 · данные по 2026-12-05"
        );
    }

    #[test]
    fn days_are_shown_in_the_legacy_order() {
        let none = || "—".to_owned();
        assert_eq!(day("2026-03-01", none), "01.03.2026");
        assert_eq!(day("", none), "—");
        assert_eq!(day("2026-3-011", none), "—");
    }
}
