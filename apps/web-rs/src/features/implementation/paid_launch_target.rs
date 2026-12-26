//! Focus targets for the existing paid-tool launch and plan controls.
use guru_contracts::{EvaluationTool, PlanPaidCheck, RsyaCampaignIssue, Uuid};

pub(super) const SEARCH_LAUNCH: &str = "product-search-launch";
pub(super) const SEARCH_PLAN: &str = "product-search-plan";
pub(super) const RSYA_LAUNCH: &str = "product-rsya-launch";
pub(super) const RSYA_PLAN: &str = "product-rsya-plan";

pub(super) fn search_point(key: &str) -> String {
    format!("product-search-launch-check:{key}")
}

pub(super) fn search_group(id: Uuid) -> String {
    format!("product-search-launch-group-{id}")
}

pub(super) fn rsya_group(id: Uuid) -> String {
    format!("product-rsya-launch-group-{id}")
}

pub(super) fn rsya_check(key: &str) -> String {
    format!("product-rsya-launch-check-{key}")
}

pub(super) fn rsya_issue(issue: &RsyaCampaignIssue) -> String {
    use RsyaCampaignIssue::*;
    let key = match issue {
        Placement { index } => return format!("product-rsya-issue-placement-{index}"),
        Geography => "geography",
        Volume => "volume",
        Search => "search",
        Budget => "budget",
        Counter => "counter",
        Goal => "goal",
        Price => "price",
    };
    format!("product-rsya-issue-{key}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Target {
    pub id: String,
    pub step: &'static str,
    pub group: Option<Uuid>,
    pub missing_group: bool,
}

impl Target {
    pub fn parent(tool: EvaluationTool) -> &'static str {
        match tool {
            EvaluationTool::YandexSearch => "g4-product-direct-search",
            _ => "g4-product-direct-rsya",
        }
    }

    pub fn launch(tool: EvaluationTool) -> &'static str {
        match tool {
            EvaluationTool::YandexSearch => SEARCH_LAUNCH,
            _ => RSYA_LAUNCH,
        }
    }

    pub fn check(tool: EvaluationTool, check: &PlanPaidCheck) -> Self {
        use PlanPaidCheck::*;
        let step = Self::launch(tool);
        let mut group = None;
        let mut missing_group = false;
        let id = match check {
            SearchCampaign { step } => search_point(&format!("campaign:{step}")),
            SearchGroup {
                group_id: Some(id),
                check,
                ..
            } => {
                group = Some(*id);
                match check.as_deref() {
                    Some("phrases") => search_point(&format!("group:{id}:5")),
                    Some("callouts") => search_point(&format!("group:{id}:7")),
                    Some(key) if key.starts_with(&format!("group:{id}:")) => search_point(key),
                    _ => search_group(*id),
                }
            }
            RsyaGroup {
                group_id: Some(id), ..
            } => {
                group = Some(*id);
                rsya_group(*id)
            }
            SearchGroup { .. } | RsyaGroup { .. } => {
                missing_group = true;
                Self::parent(tool).into()
            }
            Landing if tool == EvaluationTool::YandexSearch => search_point("campaign:7"),
            Landing => "product-rsya-launch-page".into(),
            FixedGroups if tool == EvaluationTool::YandexSearch => {
                "product-search-launch-groups".into()
            }
            FixedGroups => "product-rsya-launch-groups".into(),
            SearchDuplicates => "product-search-launch-duplicates".into(),
            SearchContent => "product-search-launch-groups".into(),
            RsyaGoalCheck => rsya_check("goal_green"),
            RsyaBalanceCheck => rsya_check("balance_ready"),
        };
        Self {
            id,
            step,
            group,
            missing_group,
        }
    }

    pub fn issue(issue: &RsyaCampaignIssue) -> Self {
        Self {
            id: rsya_issue(issue),
            step: RSYA_LAUNCH,
            group: None,
            missing_group: false,
        }
    }

    pub fn plan(tool: EvaluationTool) -> Self {
        match tool {
            EvaluationTool::YandexSearch => Self {
                id: SEARCH_PLAN.into(),
                step: SEARCH_PLAN,
                group: None,
                missing_group: false,
            },
            _ => Self {
                id: RSYA_PLAN.into(),
                step: RSYA_LAUNCH,
                group: None,
                missing_group: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_group_keys_do_not_alias_by_ordinal_and_approval_stays_separate() {
        let check = |id| PlanPaidCheck::SearchGroup {
            number: 1,
            group_id: Some(id),
            check: Some(format!("group:{id}:ad:1")),
        };
        let product_search = EvaluationTool::YandexSearch;
        let rsya = EvaluationTool::YandexRsya;
        let first = Target::check(product_search, &check(Uuid::from_u128(1)));
        let second = Target::check(product_search, &check(Uuid::from_u128(2)));
        assert_ne!(first.id, second.id);
        assert!(first.id.ends_with(":ad:1"));
        assert_eq!(first.group, Some(Uuid::from_u128(1)));
        assert_eq!(first.step, SEARCH_LAUNCH);
        assert_eq!(
            Target::issue(&RsyaCampaignIssue::Placement { index: 2 }).id,
            "product-rsya-issue-placement-2"
        );
        assert_eq!(Target::plan(product_search).id, SEARCH_PLAN);
        assert_eq!(
            Target::check(rsya, &PlanPaidCheck::RsyaGoalCheck).id,
            rsya_check("goal_green")
        );
        let missing = PlanPaidCheck::RsyaGroup {
            number: 1,
            group_id: None,
        };
        assert_eq!(Target::check(rsya, &missing).id, Target::parent(rsya));
        assert!(Target::check(rsya, &missing).missing_group);
    }
}
