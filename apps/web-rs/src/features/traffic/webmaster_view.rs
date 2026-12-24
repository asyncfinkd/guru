//! Pure rules of «Яндекс Вебмастер · Компания». Port of `webmaster-view.ts`:
//! texts are i18n keys, their values come beside them.

use std::fmt::Write as _;

use guru_contracts::{
    SiteCheckVerdict, StepResult, StepState, WebmasterPageResult, WebmasterService, WebmasterStep,
    YandexConnectionState, YandexSourceView,
};

/// «Яндекс Вебмастер» home: the manual steps and the generic links.
pub const WEBMASTER_URL: &str = "https://webmaster.yandex.ru/";

/// Yandex help on «Обход по счётчикам»: an optional setting in 3.4, not a
/// readiness condition (#27).
pub const METRIKA_CRAWL_HELP: &str =
    "https://yandex.ru/support/webmaster/ru/indexing-options/link-metrica";

/// «Открыть настройку» of a step: its section, else the home page.
pub fn setting_url(step: &str) -> &'static str {
    match step {
        "s22" => "https://webmaster.yandex.ru/site/indexing/sitemap/",
        "s34" => "https://webmaster.yandex.ru/site/indexing/reindex/",
        _ => WEBMASTER_URL,
    }
}

pub fn state_key(state: StepState) -> &'static str {
    match state {
        StepState::NeedsCheck | StepState::Review => "traffic.needsCheck",
        StepState::Ready => "traffic.status.ready",
        StepState::Problem => "traffic.status.problem",
        StepState::NotNeeded => "traffic.status.not_needed",
        StepState::Recheck => "traffic.status.recheck",
        StepState::InProgress => "traffic.status.in_progress",
        StepState::NotStarted => "traffic.status.not_started",
    }
}

/// The marker before a step title.
pub const fn marker(state: StepState) -> &'static str {
    match state {
        StepState::Ready => "✓",
        StepState::Problem => "!",
        _ => "",
    }
}

/// A sentence: a key under `traffic.webmaster` with its values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fact {
    pub key: String,
    pub count: Option<u64>,
    pub args: Vec<(&'static str, String)>,
}

fn fact(key: impl Into<String>) -> Fact {
    Fact {
        key: key.into(),
        ..Default::default()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepView {
    /// «Текущее состояние: …».
    pub label: &'static str,
    /// «Результат: …», joined.
    pub facts: Vec<Fact>,
    /// The full «Как сделать» and «Следующее действие».
    pub action: bool,
    /// «Следующее действие: …»; none for a step that is not needed.
    pub next: &'static str,
    /// The first page problem.
    pub primary: Option<(String, Fact)>,
    /// «Подтвердить успешную проверку в сервисе».
    pub confirm: bool,
    /// «Снять подтверждение»: enabled only for a confirmed step.
    pub reset: bool,
}

const CANT_CHECK: &str = "traffic.webmaster.cantCheck";
const ACTION_NEEDED: &str = "traffic.webmaster.actionNeeded";

/// The message of a page problem.
pub fn issue_fact(page: &WebmasterPageResult, code: &str) -> Fact {
    let answer = page.code.map(|code| code.to_string()).unwrap_or_default();
    Fact {
        key: format!("issue.{code}"),
        count: None,
        args: vec![("code", answer), ("rule", page.rule.clone())],
    }
}

/// 1.1 / 1.2 follow the Webmaster API read, else the user's observation; 2.1,
/// 2.2 and 3.4 the public crawl, with the Sitemap problem the API reports.
pub fn step_view(step: &WebmasterStep, service: &WebmasterService) -> StepView {
    if step.state == StepState::NotNeeded {
        return StepView {
            label: state_key(step.state),
            facts: vec![fact("fact.notNeeded")],
            action: true,
            next: "",
            primary: None,
            confirm: false,
            reset: false,
        };
    }
    if step.manual {
        manual_view(step, service)
    } else {
        automatic_view(step, service)
    }
}

fn manual_view(step: &WebmasterStep, service: &WebmasterService) -> StepView {
    let ready = step.state == StepState::Ready;
    let mut facts = vec![match step.api {
        Some(StepState::Ready) => fact(format!("fact.apiReady.{}", step.id)),
        Some(StepState::NeedsCheck) => fact("fact.apiHttps"),
        Some(StepState::Problem) => {
            let error = service.api.as_ref().map_or("", |api| api.error.as_str());
            match error {
                "host_not_found" | "host_not_verified" | "permission_missing" => {
                    fact(format!("fact.apiError.{error}"))
                }
                _ => fact("fact.apiFallback"),
            }
        }
        _ if ready => fact("fact.confirmed"),
        _ if connected(&service.connection) => fact("fact.apiConnected"),
        _ => fact("fact.connection"),
    }];
    if step.id == "s11" && service.https_confirmed {
        facts.push(fact("fact.https"));
    }
    StepView {
        label: state_key(step.state),
        facts,
        action: !ready,
        next: "next.manual",
        primary: None,
        confirm: !ready && service.site_target,
        reset: step.result.is_some(),
    }
}

/// The bound site was found and access confirmed.
fn connected(connection: &YandexSourceView) -> bool {
    connection.state == YandexConnectionState::Connected
        && connection.access.as_deref() != Some("forbidden")
}

fn automatic_view(step: &WebmasterStep, service: &WebmasterService) -> StepView {
    let current = service.pages.as_ref().filter(|_| service.pages_current);
    let mut facts = vec![match (&service.pages, current, step.crawl) {
        (None, ..) => fact("fact.notRun"),
        (_, None, _) => fact("fact.stale"),
        (_, Some(crawl), Some(SiteCheckVerdict::Passed)) => Fact {
            key: format!("fact.passed.{}", step.id),
            count: Some(crawl.pages.len() as u64),
            args: Vec::new(),
        },
        (.., Some(SiteCheckVerdict::Failed)) => fact("fact.failed"),
        _ => fact("fact.unknown"),
    }];
    let map_issue = step.id == "s34"
        && current.is_some_and(|crawl| crawl.sitemap.result != SiteCheckVerdict::Passed);
    if map_issue {
        facts.push(fact("fact.sitemapStep"));
    }
    let reported = service.api_sitemap.as_deref().filter(|s| !s.is_empty());
    if let Some(sitemap) = reported.filter(|_| step.id != "s21") {
        facts.push(fact(if sitemap == "errors" {
            "fact.apiSitemapErrors"
        } else {
            "fact.apiSitemapUndiscovered"
        }));
    }
    let primary = current.filter(|_| step.id != "s22").and_then(|crawl| {
        let page = crawl.pages.iter().find(|page| !page.issues.is_empty())?;
        Some((page.url.clone(), issue_fact(page, page.issues.first()?)))
    });
    StepView {
        label: if step.state == StepState::Ready {
            state_key(step.state)
        } else if current.is_some() && step.crawl == Some(SiteCheckVerdict::Unknown) {
            CANT_CHECK
        } else {
            ACTION_NEEDED
        },
        facts,
        action: primary.is_some() || map_issue || current.is_none(),
        next: if primary.is_some() {
            "next.issue"
        } else if map_issue {
            "next.sitemap"
        } else {
            "next.auto"
        },
        primary,
        confirm: false,
        reset: false,
    }
}

/// The saved mark as `JSON.stringify(…, null, 2)` prints it.
pub fn history_json(step: &WebmasterStep) -> String {
    let Some(result) = step.result else {
        return "{}".to_owned();
    };
    let result = match result {
        StepResult::Done => "passed",
        StepResult::Failed => "failed",
        StepResult::Review => "pending",
        StepResult::NotNeeded => "not_needed",
    };
    let made_for = serde_json::Value::from(step.made_for.as_deref().unwrap_or_default());
    let mut json = String::new();
    let _ = write!(
        json,
        "{{\n  \"result\": \"{result}\",\n  \"fingerprint\": {made_for}\n}}"
    );
    json
}

/// «Подключение Яндекс Вебмастера»: keys under `traffic.webmaster.connection`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionView {
    pub label: String,
    pub auth: &'static str,
    pub site: String,
    pub connected: bool,
}

pub fn connection_view(connection: &YandexSourceView) -> ConnectionView {
    use YandexConnectionState as State;
    let forbidden = connection.access.as_deref() == Some("forbidden");
    let site = match connection.error.as_deref() {
        _ if forbidden => "site.forbidden".to_owned(),
        _ if connection.state == State::Connected => "site.available".to_owned(),
        Some(error @ ("host_not_found" | "host_not_verified")) => format!("site.{error}"),
        _ => "accessUnchecked".to_owned(),
    };
    ConnectionView {
        label: if forbidden {
            "label.forbidden".to_owned()
        } else {
            format!("label.{}", connection.state.as_str())
        },
        auth: match connection.state {
            State::Reauthorize => "auth.reauthorize",
            State::Authorized | State::Connected => "auth.authorized",
            _ => "authUnconfirmed",
        },
        site,
        connected: connected(connection),
    }
}

/// The Metrika line under the manual check of the counter: a key under
/// `traffic.yandex.audit` with its value. `ids` are the counters started in the
/// published home page, `None` before a current crawl has read it.
pub fn metrika_audit(counter: &str, ids: Option<&[String]>) -> (&'static str, String) {
    match ids {
        _ if counter.is_empty() => ("metrikaNoCounter", String::new()),
        None => ("metrikaUnchecked", String::new()),
        Some([]) => ("metrikaMissing", String::new()),
        Some(ids) if ids.iter().any(|id| id == counter) => ("metrikaFound", counter.to_owned()),
        Some(ids) => ("metrikaOther", ids.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn step(change: serde_json::Value) -> WebmasterStep {
        let mut step = json!({
            "id": "s11", "number": "1.1", "manual": true, "state": "not_started",
        });
        merge(&mut step, change);
        serde_json::from_value(step).unwrap()
    }
    fn service(change: serde_json::Value) -> WebmasterService {
        let mut service = json!({
            "address": "a.ru", "connection": connection(json!({})), "done": 0,
            "https_confirmed": false, "pages_current": false,
            "recrawl": {"batch_size": 10, "pages": [], "unchecked": 0},
            "sections": [], "site_target": true, "status": "not_started",
            "total": 5, "unpublished": [],
        });
        merge(&mut service, change);
        serde_json::from_value(service).unwrap()
    }
    fn connection(change: serde_json::Value) -> serde_json::Value {
        let mut connection = json!({
            "source": "webmaster", "state": "not_connected", "note": "confirmed",
            "advertiser": "",
        });
        merge(&mut connection, change);
        connection
    }
    fn merge(into: &mut serde_json::Value, change: serde_json::Value) {
        let into = into.as_object_mut().unwrap();
        into.extend(change.as_object().unwrap().clone());
    }
    fn page(input: &str, code: u32, result: &str, issues: &[&str]) -> serde_json::Value {
        json!({
            "available": code == 200, "canonical": "", "code": code, "input": input,
            "issues": issues, "name": "", "result": result, "rule": "", "url": input,
        })
    }
    fn crawl() -> serde_json::Value {
        json!({
            "checked_at": "2026-12-01T10:00:00Z",
            "coverage": {"available": 1, "checked": 2, "complete": true,
                "problems": 1, "total": 2, "unknown": 0},
            "pages": [page("https://a.ru/", 200, "passed", &[]),
                page("https://a.ru/x", 404, "failed", &["http_error"])],
            "policy": "", "robots_readable": true, "settings": "",
            "sitemap": {"files": [], "issues": [], "partial": false,
                "result": "failed", "total_locations": 0},
            "target": "https://a.ru/",
        })
    }
    fn keys(view: &StepView) -> Vec<&str> {
        view.facts.iter().map(|fact| fact.key.as_str()).collect()
    }

    #[test]
    fn asks_for_the_observation_until_a_step_is_confirmed() {
        let view = step_view(&step(json!({})), &service(json!({})));
        assert_eq!(view.label, "traffic.status.not_started");
        assert_eq!(keys(&view), ["fact.connection"]);
        assert_eq!((view.action, view.confirm, view.reset), (true, true, false));
        let no_site = service(json!({"site_target": false}));
        assert!(!step_view(&step(json!({})), &no_site).confirm);
        let granted = connection(json!({"state": "connected", "access": "available"}));
        let view = step_view(&step(json!({})), &service(json!({"connection": granted})));
        assert_eq!(keys(&view), ["fact.apiConnected"]);
    }

    #[test]
    fn shows_a_confirmed_step_with_the_domain_check() {
        let secure = service(json!({"https_confirmed": true}));
        let view = step_view(&step(json!({"state": "ready", "result": "done"})), &secure);
        assert_eq!(keys(&view), ["fact.confirmed", "fact.https"]);
        assert_eq!(
            (view.action, view.confirm, view.reset),
            (false, false, true)
        );
        let view = step_view(&step(json!({"id": "s12", "state": "ready"})), &secure);
        assert_eq!(keys(&view), ["fact.confirmed"]);
    }

    #[test]
    fn explains_what_the_api_decided() {
        let api = |error: &str| {
            service(json!({"api": {"error": error, "status": "unavailable",
                "target": "", "checked_at": "2026-12-01T10:00:00Z"}}))
        };
        let ready = step(json!({"id": "s12", "state": "ready", "api": "ready"}));
        assert_eq!(keys(&step_view(&ready, &api(""))), ["fact.apiReady.s12"]);
        let problem = step(json!({"state": "problem", "api": "problem"}));
        assert_eq!(
            keys(&step_view(&problem, &api("host_not_found"))),
            ["fact.apiError.host_not_found"]
        );
        assert_eq!(
            keys(&step_view(&problem, &api("other"))),
            ["fact.apiFallback"]
        );
        let check = step(json!({"state": "needs_check", "api": "needs_check"}));
        assert_eq!(keys(&step_view(&check, &api(""))), ["fact.apiHttps"]);
    }

    #[test]
    fn automatic_checks_wait_for_a_current_run() {
        let auto = step(json!({"id": "s22", "manual": false}));
        let view = step_view(&auto, &service(json!({})));
        assert_eq!((view.label, view.next), (ACTION_NEEDED, "next.auto"));
        assert_eq!(keys(&view), ["fact.notRun"]);
        let view = step_view(&auto, &service(json!({"pages": crawl()})));
        assert_eq!(keys(&view), ["fact.stale"]);
        let skipped = step(json!({"state": "not_needed"}));
        let view = step_view(&skipped, &service(json!({})));
        assert_eq!(keys(&view), ["fact.notNeeded"]);
    }

    #[test]
    fn reports_the_crawl_and_the_sitemap_problem_of_the_api() {
        let checked = service(json!({
            "pages": crawl(), "pages_current": true, "api_sitemap": "undiscovered",
        }));
        let auto = |id: &str, state: &str, crawl: &str| {
            step(json!({"id": id, "manual": false, "state": state, "crawl": crawl}))
        };
        let view = step_view(&auto("s34", "problem", "failed"), &checked);
        assert_eq!(
            keys(&view),
            [
                "fact.failed",
                "fact.sitemapStep",
                "fact.apiSitemapUndiscovered"
            ]
        );
        let (url, issue) = view.primary.unwrap();
        assert_eq!((url.as_str(), view.next), ("https://a.ru/x", "next.issue"));
        assert_eq!(issue.key, "issue.http_error");
        assert_eq!(
            issue.args,
            [("code", "404".to_owned()), ("rule", String::new())]
        );
        let view = step_view(&auto("s21", "ready", "passed"), &checked);
        assert_eq!(keys(&view), ["fact.passed.s21"]);
        assert_eq!(view.facts[0].count, Some(2));
        assert_eq!(view.label, "traffic.status.ready");
        let view = step_view(&auto("s22", "needs_check", "unknown"), &checked);
        assert_eq!((view.label, view.primary), (CANT_CHECK, None));
    }

    #[test]
    fn labels_the_connection() {
        let view = |change| connection_view(&serde_json::from_value(connection(change)).unwrap());
        let none = view(json!({}));
        assert_eq!(
            (none.label.as_str(), none.connected),
            ("label.not_connected", false)
        );
        let bound = view(json!({"state": "connected"}));
        assert_eq!(
            (bound.auth, bound.site.as_str()),
            ("auth.authorized", "site.available")
        );
        assert!(bound.connected);
        let refused = view(json!({"state": "connected", "access": "forbidden"}));
        assert_eq!(refused.label, "label.forbidden");
        assert_eq!(
            (refused.site.as_str(), refused.connected),
            ("site.forbidden", false)
        );
        let lost = view(json!({"state": "authorized", "error": "host_not_found"}));
        assert_eq!(lost.site, "site.host_not_found");
    }

    #[test]
    fn prints_the_saved_mark_as_react() {
        assert_eq!(history_json(&step(json!({}))), "{}");
        let saved = step(json!({"result": "review", "made_for": "[\"https://a.ru\",\"\"]"}));
        assert_eq!(
            history_json(&saved),
            "{\n  \"result\": \"pending\",\n  \"fingerprint\": \"[\\\"https://a.ru\\\",\\\"\\\"]\"\n}"
        );
    }

    #[test]
    fn opens_the_section_of_an_automatic_step() {
        assert!(setting_url("s22").ends_with("/sitemap/"));
        assert!(setting_url("s34").ends_with("/reindex/"));
        assert_eq!(setting_url("s11"), WEBMASTER_URL);
    }

    #[test]
    fn compares_the_metrika_counter_with_the_home_page() {
        let ids = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
        assert_eq!(metrika_audit("", Some(&ids(&["1"]))).0, "metrikaNoCounter");
        let found = metrika_audit("5", Some(&ids(&["5"])));
        assert_eq!(found, ("metrikaFound", "5".to_owned()));
        let other = metrika_audit("5", Some(&ids(&["6", "7"])));
        assert_eq!(other, ("metrikaOther", "6, 7".to_owned()));
        assert_eq!(metrika_audit("5", Some(&[])).0, "metrikaMissing");
        assert_eq!(metrika_audit("5", None).0, "metrikaUnchecked");
    }
}
