//! Gate 2 «Яндекс Метрика · Компания»: the values saved with the steps and what a confirmation was made for
//! (legacy `gate2-metrika-unified.js`: `g2muFields`, `g2muFingerprint`, `g2muRequiredValues`, `g2muStatus`).
//! Rules: docs/domain/01-gates-0-2.md «Яндекс Метрика · Компания».

use serde::{Deserialize, Serialize};

use crate::text::{self, TextError};
use crate::traffic_services::{self, ServiceStatus, StepResult, StepState};

pub const SERVICE_ID: &str = "company-yandex-metrika";
pub const COUNTER_ID_MAX_CHARS: usize = 40;

/// «Вкл» / «Откл» (legacy `G2_METRIKA_COMPANY_SETTING_STATE_V376`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MetrikaYesNo)]
pub enum YesNo {
    Yes,
    No,
}

/// «Фактический режим в Метрике» of 2.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MetrikaFilterMode)]
pub enum FilterMode {
    /// «Только фильтр по IP».
    Ip,
    /// «„Не учитывать мои визиты“ включено».
    Cookie,
    /// «Выключен».
    Off,
}

impl YesNo {
    pub fn key(self) -> &'static str {
        match self {
            YesNo::Yes => "yes",
            YesNo::No => "no",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [YesNo::Yes, YesNo::No].into_iter().find(|v| v.key() == k)
    }
}

impl FilterMode {
    pub fn key(self) -> &'static str {
        match self {
            FilterMode::Ip => "ip",
            FilterMode::Cookie => "cookie",
            FilterMode::Off => "off",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [FilterMode::Ip, FilterMode::Cookie, FilterMode::Off]
            .into_iter()
            .find(|v| v.key() == k)
    }
}

/// «Результат проверки счётчика» (legacy `counterCheck`), set by step 1.4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MetrikaCounterCheck)]
pub enum CounterCheck {
    /// «Найден».
    Found,
    /// «Не найден».
    NotFound,
}

impl CounterCheck {
    pub fn key(self) -> &'static str {
        match self {
            CounterCheck::Found => "found",
            CounterCheck::NotFound => "not_found",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [CounterCheck::Found, CounterCheck::NotFound]
            .into_iter()
            .find(|v| v.key() == k)
    }

    /// 1.4 «Подтвердить сверку» → «Найден», «Проблема» → «Не найден»; clearing keeps the last result.
    pub fn from_result(r: StepResult) -> Option<Self> {
        match r {
            StepResult::Done => Some(CounterCheck::Found),
            StepResult::Failed => Some(CounterCheck::NotFound),
            _ => None,
        }
    }
}

/// «Работает» / «Не работает» of the main goal (legacy `primaryGoal.state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MetrikaGoalState)]
pub enum GoalState {
    Works,
    NotWorks,
}

impl GoalState {
    pub fn key(self) -> &'static str {
        match self {
            GoalState::Works => "works",
            GoalState::NotWorks => "not_works",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [GoalState::Works, GoalState::NotWorks]
            .into_iter()
            .find(|v| v.key() == k)
    }
}

/// The main conversion goal of the company (legacy `metrikaCompanyV374.goals.primaryGoal`): a goal of the counter
/// bound in the passport, picked from the Metrika goal list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = MetrikaPrimaryGoal)]
pub struct PrimaryGoal {
    /// The Metrika goal ID (digits).
    pub id: String,
    /// The goal name as Metrika gave it when it was picked.
    pub name: String,
    /// The counter the goal belongs to.
    pub counter: String,
    /// Not checked yet → none.
    pub state: Option<GoalState>,
}

/// A Metrika goal ID: 1–20 digits.
pub fn goal_id_valid(id: &str) -> bool {
    (1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
}

/// The goal the passport reads (legacy `guruPassportV7Goal`): the main goal once it «Работает», and only for the
/// counter bound in the passport.
pub fn confirmed_goal<'a>(f: &'a Fields, bound_counter: Option<&str>) -> Option<&'a str> {
    let g = f.primary_goal.as_ref()?;
    (g.state == Some(GoalState::Works)
        && bound_counter == Some(g.counter.as_str())
        && goal_id_valid(&g.id))
    .then_some(g.id.as_str())
}

/// The saved values of the block.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = MetrikaFields)]
pub struct Fields {
    /// «ID счётчика» (1.2), trimmed; any text is kept, only digits count.
    pub counter_id: Option<String>,
    /// «Автоматические цели» (2.2).
    pub automatic_goals: Option<YesNo>,
    /// «Вебвизор» (2.3).
    pub webvisor: Option<YesNo>,
    /// «Фактический режим в Метрике» (2.4).
    pub filter_mode: Option<FilterMode>,
    /// Read-only: set by the 1.4 result and cleared when the counter ID changes.
    #[serde(default)]
    pub counter_check: Option<CounterCheck>,
    /// Read-only here: set by `PUT …/traffic-readiness/metrika/primary-goal`.
    #[serde(default)]
    pub primary_goal: Option<PrimaryGoal>,
}

/// Which value a step edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = MetrikaField)]
pub enum Field {
    CounterId,
    AutomaticGoals,
    Webvisor,
    FilterMode,
    /// Read-only «Результат проверки счётчика» (1.4).
    CounterCheck,
}

pub fn field(step_id: &str) -> Option<Field> {
    match step_id {
        "s12" => Some(Field::CounterId),
        "s22" => Some(Field::AutomaticGoals),
        "s23" => Some(Field::Webvisor),
        "s24" => Some(Field::FilterMode),
        "s14" => Some(Field::CounterCheck),
        _ => None,
    }
}

/// Trims the counter ID (empty → none).
pub fn normalize(mut f: Fields) -> Result<Fields, TextError> {
    f.counter_id = text::optional_text(f.counter_id.as_deref(), COUNTER_ID_MAX_CHARS)?;
    Ok(f)
}

/// Only digits make a counter ID (legacy `/^\d+$/`).
pub fn counter_id_valid(f: &Fields) -> bool {
    f.counter_id
        .as_deref()
        .is_some_and(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit()))
}

/// The site of the checks: the home page of Gate 0 «Платформа», else the passport website.
pub fn site<'a>(home: &'a str, website: &'a str) -> &'a str {
    if home.trim().is_empty() {
        website.trim()
    } else {
        home.trim()
    }
}

/// What a confirmation of the step depends on (legacy `g2muFingerprint`). The Gate 2 platform, the goal condition
/// and e-commerce settings are not ported and count as empty; the goal is the main goal's name and ID.
pub fn fingerprint(step_id: &str, site: &str, f: &Fields) -> String {
    let counter = f.counter_id.as_deref().unwrap_or_default();
    let yn = |v: Option<YesNo>| v.map_or("", YesNo::key);
    let platform = "";
    let main = f.primary_goal.as_ref();
    let goal = [
        main.map_or("", |g| g.name.as_str()),
        main.map_or("", |g| g.id.as_str()),
        "",
    ];
    let deps: Vec<&str> = match step_id {
        "s11" => vec![site],
        "s12" => vec![counter],
        "s13" => vec![site, counter, platform],
        "s14" => vec![
            site,
            counter,
            f.counter_check.map_or("", CounterCheck::key),
            platform,
        ],
        "s21" | "s25" | "s26" => vec![site, counter],
        "s22" => vec![yn(f.automatic_goals)],
        "s23" => vec![yn(f.webvisor)],
        "s24" => vec![
            site,
            counter,
            f.filter_mode.map_or("", FilterMode::key),
            "",
            "",
            "",
        ],
        "s311" | "s321" => vec![site, counter, platform, "", "", "", ""],
        "s313" => vec![site, counter, platform, "", "", goal[0], goal[1], goal[2]],
        "s333" => vec![site, counter, platform, "", "", ""],
        "s312" | "s314" | "s315" | "s316" | "s317" | "s322" | "s331" | "s332" | "s334" | "s335" => {
            vec![site, counter, platform, goal[0], goal[1], goal[2]]
        }
        "s4tags" => vec![site, counter, platform, "", ""],
        "s4content" => vec![site, counter, platform, ""],
        _ => vec![],
    };
    serde_json::to_string(&deps).expect("strings serialize")
}

/// The value a confirmed step needs (legacy `g2muRequiredValues`).
pub fn required_values(step_id: &str, f: &Fields) -> bool {
    match step_id {
        "s12" => counter_id_valid(f),
        "s22" => f.automatic_goals.is_some(),
        "s23" => f.webvisor.is_some(),
        "s24" => f.filter_mode == Some(FilterMode::Cookie),
        _ => true,
    }
}

/// A value entered without a confirmation (legacy `g2muLegacyEvidence` for the ported fields).
fn evidence(step_id: &str, f: &Fields) -> bool {
    match step_id {
        "s12" => f.counter_id.is_some(),
        "s22" => f.automatic_goals.is_some(),
        "s23" => f.webvisor.is_some(),
        "s24" => f.filter_mode.is_some(),
        "s14" => f.counter_check.is_some(),
        _ => false,
    }
}

/// The state of a step (legacy `g2muStatus`): a result saved for other inputs, or a value without a
/// confirmation → «Требует повторной проверки»; a confirmation without its value → «В работе».
pub fn step_state(
    step_id: &str,
    optional: bool,
    result: Option<StepResult>,
    saved_fingerprint: &str,
    current: &str,
    f: &Fields,
) -> StepState {
    match result {
        Some(_) if saved_fingerprint != current => StepState::Recheck,
        Some(StepResult::NotNeeded) if optional => StepState::NotNeeded,
        Some(StepResult::Review) => StepState::Review,
        Some(StepResult::Failed) => StepState::Problem,
        Some(StepResult::Done) if !required_values(step_id, f) => StepState::InProgress,
        Some(StepResult::Done)
            if step_id == "s14" && f.counter_check != Some(CounterCheck::Found) =>
        {
            StepState::Recheck
        }
        Some(StepResult::Done) => StepState::Ready,
        Some(StepResult::NotNeeded) => StepState::NotStarted,
        None if evidence(step_id, f) => StepState::Recheck,
        None => StepState::NotStarted,
    }
}

/// The sidebar unit «Яндекс Метрика · счётчик» and the steps its status is made of (legacy `g2wStatus` over
/// `g2MetrikaCompanyStatusV374`, kind `counter`): sections 1 and 2 without 2.4 and 2.5.
pub const COUNTER_UNIT: &str = "company-counter";
pub const COUNTER_UNIT_STEPS: [&str; 8] = ["s11", "s12", "s13", "s14", "s21", "s22", "s23", "s26"];
/// The sidebar unit «Яндекс Метрика · конверсионная цель»: sections 3 and 4 (kind `goals`).
pub const GOAL_UNIT: &str = "company-goal";
pub const GOAL_UNIT_STEPS: [&str; 16] = [
    "s311",
    "s312",
    "s313",
    "s314",
    "s315",
    "s316",
    "s317",
    "s321",
    "s322",
    "s331",
    "s332",
    "s333",
    "s334",
    "s335",
    "s4content",
    "s4tags",
];
/// Section 1 «Подключение счётчика»: the goal unit is «Готово» only when it is.
const CONNECTION_STEPS: [&str; 4] = ["s11", "s12", "s13", "s14"];

/// The statuses of the two sidebar units of the block (counter, goal), from the step states (`state(step_id)`).
/// Each is the block rule over its steps; «Требует повторной проверки» counts as «В работе»; the goal unit is
/// «В работе» instead of «Готово» while section 1 is not ready.
pub fn unit_statuses(state: impl Fn(&str) -> StepState) -> (ServiceStatus, ServiceStatus) {
    let over = |ids: &[&str]| {
        let states: Vec<StepState> = ids.iter().map(|id| state(id)).collect();
        traffic_services::aggregate(true, &states)
    };
    let unit = |s: ServiceStatus| match s {
        ServiceStatus::Recheck => ServiceStatus::InProgress,
        s => s,
    };
    let counter = unit(over(&COUNTER_UNIT_STEPS));
    let goal = match over(&GOAL_UNIT_STEPS) {
        ServiceStatus::Ready if over(&CONNECTION_STEPS) != ServiceStatus::Ready => {
            ServiceStatus::InProgress
        }
        s => unit(s),
    };
    (counter, goal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Fields {
        Fields {
            counter_id: Some("12345".into()),
            automatic_goals: Some(YesNo::Yes),
            webvisor: None,
            filter_mode: Some(FilterMode::Ip),
            counter_check: None,
            primary_goal: None,
        }
    }

    #[test]
    fn metrika_fingerprint() {
        let f = fields();
        assert_eq!(
            fingerprint("s11", "https://a.example", &f),
            r#"["https://a.example"]"#
        );
        assert_eq!(fingerprint("s12", "x", &f), r#"["12345"]"#);
        assert_eq!(fingerprint("s22", "x", &f), r#"["yes"]"#);
        assert_eq!(
            fingerprint("s24", "s", &f),
            r#"["s","12345","ip","","",""]"#
        );
        assert_eq!(fingerprint("s4tags", "s", &f), r#"["s","12345","","",""]"#);
        assert_eq!(fingerprint("s4content", "s", &f), r#"["s","12345","",""]"#);
        assert_eq!(fingerprint("s312", "s", &f), r#"["s","12345","","","",""]"#);
        assert_eq!(fingerprint("nope", "s", &f), "[]");
        assert_eq!(site(" ", " https://b.example "), "https://b.example");
        assert_eq!(
            site("https://home.example", "https://b.example"),
            "https://home.example"
        );
    }

    #[test]
    fn metrika_required_values() {
        let mut f = fields();
        assert!(required_values("s12", &f) && required_values("s22", &f));
        assert!(!required_values("s23", &f) && !required_values("s24", &f));
        f.counter_id = Some("ID 123".into());
        assert!(!required_values("s12", &f));
        f.filter_mode = Some(FilterMode::Cookie);
        assert!(required_values("s24", &f));
        assert!(required_values("s21", &Fields::default()));
        let n = normalize(Fields {
            counter_id: Some("  ".into()),
            ..Fields::default()
        })
        .unwrap();
        assert_eq!(n.counter_id, None);
        assert!(
            normalize(Fields {
                counter_id: Some("1".repeat(41)),
                ..Fields::default()
            })
            .is_err()
        );
    }

    #[test]
    fn metrika_step_state() {
        let mut f = fields();
        // 1.4 needs the counter found; a result without a confirmation needs one.
        f.counter_check = Some(CounterCheck::Found);
        let fp14 = fingerprint("s14", "", &f);
        assert_eq!(fp14, r#"["","12345","found",""]"#);
        assert_eq!(
            step_state("s14", false, Some(StepResult::Done), &fp14, &fp14, &f),
            StepState::Ready
        );
        assert_eq!(
            step_state("s14", false, None, "", &fp14, &f),
            StepState::Recheck
        );
        f.counter_check = Some(CounterCheck::NotFound);
        let fp14 = fingerprint("s14", "", &f);
        assert_eq!(
            step_state("s14", false, Some(StepResult::Done), &fp14, &fp14, &f),
            StepState::Recheck
        );
        assert_eq!(
            CounterCheck::from_result(StepResult::Failed),
            Some(CounterCheck::NotFound)
        );
        assert_eq!(CounterCheck::from_result(StepResult::Review), None);
        let f = fields();
        let fp = fingerprint("s12", "", &f);
        let done = Some(StepResult::Done);
        assert_eq!(
            step_state("s12", false, done, &fp, &fp, &f),
            StepState::Ready
        );
        // Saved for another counter.
        assert_eq!(
            step_state("s12", false, done, r#"["9"]"#, &fp, &f),
            StepState::Recheck
        );
        // A value without a confirmation.
        assert_eq!(
            step_state("s12", false, None, "", &fp, &f),
            StepState::Recheck
        );
        assert_eq!(
            step_state("s23", false, None, "", "", &f),
            StepState::NotStarted
        );
        // Confirmed without the value.
        let fp23 = fingerprint("s23", "", &f);
        assert_eq!(
            step_state("s23", false, done, &fp23, &fp23, &f),
            StepState::InProgress
        );
        assert_eq!(
            step_state("s21", false, Some(StepResult::Failed), "x", "x", &f),
            StepState::Problem
        );
        assert_eq!(
            step_state("s311", true, Some(StepResult::NotNeeded), "x", "x", &f),
            StepState::NotNeeded
        );
        assert_eq!(
            step_state("s311", true, Some(StepResult::Review), "x", "x", &f),
            StepState::Review
        );
    }

    /// 01 «Яндекс Метрика · Компания» → «Sidebar units»: the counter and goal units over their steps.
    #[test]
    fn metrika_sidebar_units() {
        use std::collections::HashMap;
        let run = |m: &[(&str, StepState)]| {
            let m: HashMap<&str, StepState> = m.iter().copied().collect();
            unit_statuses(|id| m.get(id).copied().unwrap_or(StepState::NotStarted))
        };
        use ServiceStatus as S;
        assert_eq!(run(&[]), (S::NotStarted, S::NotStarted));
        // 2.4 and 2.5 belong to neither unit.
        assert_eq!(
            run(&[("s24", StepState::Problem), ("s25", StepState::Ready)]),
            (S::NotStarted, S::NotStarted)
        );
        assert_eq!(
            run(&[("s12", StepState::Recheck), ("s311", StepState::Review)]),
            (S::InProgress, S::InProgress)
        );
        assert_eq!(
            run(&[("s26", StepState::Problem), ("s4tags", StepState::Problem)]),
            (S::Problem, S::Problem)
        );
        let all = |ids: &[&'static str], st: StepState| -> Vec<(&'static str, StepState)> {
            ids.iter().map(|id| (*id, st)).collect()
        };
        // Every goal step done, section 1 not → the goal is «В работе».
        let goals = all(&GOAL_UNIT_STEPS, StepState::Ready);
        assert_eq!(run(&goals), (S::NotStarted, S::InProgress));
        let mut both = goals.clone();
        both.extend(all(&CONNECTION_STEPS, StepState::Ready));
        assert_eq!(run(&both), (S::InProgress, S::Ready));
        both.extend(all(&COUNTER_UNIT_STEPS, StepState::Ready));
        assert_eq!(run(&both), (S::Ready, S::Ready));
        // «Не требуется» steps count as done.
        let mut optional = all(&GOAL_UNIT_STEPS[1..], StepState::NotNeeded);
        optional.push(("s311", StepState::Ready));
        optional.extend(all(&CONNECTION_STEPS, StepState::Ready));
        assert_eq!(run(&optional).1, S::Ready);
    }

    /// docs/domain/01-gates-0-2.md «Главная цель»: the passport reads the main goal once it works, for the bound
    /// counter only; a picked goal enters the goal steps' fingerprints.
    #[test]
    fn metrika_primary_goal() {
        let mut f = fields();
        assert_eq!(confirmed_goal(&f, Some("12345")), None);
        let goal = |state| PrimaryGoal {
            id: "101".into(),
            name: "Заявка".into(),
            counter: "12345".into(),
            state,
        };
        f.primary_goal = Some(goal(None));
        assert_eq!(confirmed_goal(&f, Some("12345")), None, "not checked");
        f.primary_goal = Some(goal(Some(GoalState::NotWorks)));
        assert_eq!(confirmed_goal(&f, Some("12345")), None);
        f.primary_goal = Some(goal(Some(GoalState::Works)));
        assert_eq!(confirmed_goal(&f, Some("12345")), Some("101"));
        assert_eq!(
            confirmed_goal(&f, Some("999")),
            None,
            "another counter is bound"
        );
        assert_eq!(confirmed_goal(&f, None), None);
        assert!(goal_id_valid("101") && !goal_id_valid("") && !goal_id_valid("1a"));
        let without = fields();
        assert_ne!(
            fingerprint("s312", "https://a.ru", &f),
            fingerprint("s312", "https://a.ru", &without)
        );
        assert_eq!(
            fingerprint("s11", "https://a.ru", &f),
            fingerprint("s11", "https://a.ru", &without)
        );
        assert_eq!(GoalState::from_key("works"), Some(GoalState::Works));
    }
}
