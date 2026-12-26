use std::collections::{HashMap, HashSet};

use guru_contracts::{ForecastCampaignPlan, Uuid};
use url::Url;

fn page_url(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value.starts_with('/') {
        return None;
    }
    let url = if value.contains("://") {
        Url::parse(value)
    } else {
        Url::parse(&format!("https://{value}"))
    }
    .ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    Some(format!("{}{}", url.host_str()?, url.path()))
}

fn same_choices(plans: &[ForecastCampaignPlan], labels: &[String]) -> Vec<Vec<usize>> {
    let mut groups = HashMap::<_, Vec<usize>>::new();
    for (index, (plan, label)) in plans.iter().zip(labels).enumerate() {
        groups
            .entry((label, plan.tool, plan.period.start, plan.period.end))
            .or_default()
            .push(index);
    }
    groups
        .into_values()
        .filter(|group| group.len() > 1)
        .collect()
}

/// Keep the saved version as the key. Add identifying details only when two
/// versions show the same page, placement and period in the picker.
pub(super) fn plan_page_labels(
    plans: &[ForecastCampaignPlan],
    unknown_page: &str,
) -> HashMap<Uuid, String> {
    let mut labels: Vec<_> = plans
        .iter()
        .map(|plan| {
            let name = plan.page_name.trim();
            if !name.is_empty() {
                return name.to_owned();
            }
            page_url(&plan.page_url).unwrap_or_else(|| {
                let key = plan.page_key.trim();
                if key.is_empty() { unknown_page } else { key }.to_owned()
            })
        })
        .collect();

    for group in same_choices(plans, &labels) {
        let urls: Vec<_> = group
            .iter()
            .map(|&index| page_url(&plans[index].page_url))
            .collect();
        if urls.windows(2).all(|pair| pair[0] == pair[1]) {
            continue;
        }
        for (index, url) in group.into_iter().zip(urls) {
            if !plans[index].page_name.trim().is_empty()
                && let Some(url) = url
                && url != labels[index]
            {
                labels[index].push_str(&format!(" · {url}"));
            }
        }
    }
    for group in same_choices(plans, &labels) {
        for index in group {
            if let Some(campaign) = &plans[index].campaign
                && !campaign.external_id.trim().is_empty()
            {
                labels[index].push_str(&format!(" · № {}", campaign.external_id.trim()));
            }
        }
    }
    for group in same_choices(plans, &labels) {
        let versions: Vec<_> = group
            .iter()
            .map(|&index| plans[index].version.to_string())
            .collect();
        let tails: Vec<_> = versions
            .iter()
            .map(|version| &version[version.len() - 8..])
            .collect();
        let unique_tails = tails.iter().copied().collect::<HashSet<_>>().len() == group.len();
        for ((index, version), tail) in group.into_iter().zip(&versions).zip(tails) {
            let id = if unique_tails { tail } else { version };
            labels[index].push_str(&format!(" · {id}"));
        }
    }

    plans.iter().map(|plan| plan.version).zip(labels).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{DateTime, NaiveDate};
    use guru_contracts::{EvaluationTool, ForecastCampaignBinding, ReportFactPeriod};

    fn plan(version: Uuid) -> ForecastCampaignPlan {
        ForecastCampaignPlan {
            approved_at: DateTime::UNIX_EPOCH,
            budget: None,
            campaign: None,
            currency: "RUB".into(),
            order_economics: None,
            page_key: "goat".into(),
            page_name: " \t ".into(),
            page_url: "  https://k-apple.ru:8080/simvol-2027-koza?ref=hidden#top  ".into(),
            period: ReportFactPeriod {
                start: NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
                end: NaiveDate::from_ymd_opt(2026, 12, 29).unwrap(),
            },
            tool: EvaluationTool::YandexRsya,
            vat: String::new(),
            version,
        }
    }

    #[test]
    fn uses_trimmed_name_url_key_and_unknown_in_order() {
        let id = Uuid::from_u128(1);
        let mut sample = plan(id);
        let label = |plan| {
            plan_page_labels(&[plan], "Страница не определена")
                .remove(&id)
                .unwrap()
        };
        assert_eq!(label(sample.clone()), "k-apple.ru/simvol-2027-koza");
        sample.page_name.clear();
        sample.page_url = " k-apple.ru/another?ref=hidden#top ".into();
        assert_eq!(label(sample.clone()), "k-apple.ru/another");
        sample.page_name = " Индивидуальный заказ ".into();
        assert_eq!(label(sample.clone()), "Индивидуальный заказ");
        sample.page_name.clear();
        sample.page_url = " /relative-only ".into();
        sample.page_key = " goat ".into();
        assert_eq!(label(sample.clone()), "goat");
        sample.page_url = "ftp://k-apple.ru/file".into();
        sample.page_key = " \t ".into();
        assert_eq!(label(sample), "Страница не определена");
    }

    #[test]
    fn differentiates_shared_names_with_addresses_without_renaming_history() {
        let mut first = plan(Uuid::from_u128(1));
        first.page_name = " Коза ".into();
        let mut second = first.clone();
        second.version = Uuid::from_u128(2);
        second.page_url = "https://k-apple.ru/another-goat".into();
        let mut historic = first.clone();
        historic.version = Uuid::from_u128(3);
        historic.period.start = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        historic.period.end = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();

        let labels = plan_page_labels(&[first, second, historic], "unknown");
        assert_eq!(
            labels[&Uuid::from_u128(1)],
            "Коза · k-apple.ru/simvol-2027-koza"
        );
        assert_eq!(
            labels[&Uuid::from_u128(2)],
            "Коза · k-apple.ru/another-goat"
        );
        assert_eq!(labels[&Uuid::from_u128(3)], "Коза");
    }

    #[test]
    fn distinguishes_campaigns_and_stably_resolves_colliding_version_suffixes() {
        let first = plan(Uuid::from_u128(1));
        let mut second = first.clone();
        second.version = Uuid::from_u128((1 << 64) | 1);
        second.campaign = Some(ForecastCampaignBinding {
            account: "fixture".into(),
            external_id: " 55 ".into(),
            id: Uuid::from_u128(2),
            name: "Fixture".into(),
        });
        let labels = plan_page_labels(&[first.clone(), second.clone()], "unknown");
        assert_eq!(labels[&first.version], "k-apple.ru/simvol-2027-koza");
        assert_eq!(
            labels[&second.version],
            "k-apple.ru/simvol-2027-koza · № 55"
        );

        second.campaign = None;
        let ordered = plan_page_labels(&[first.clone(), second.clone()], "unknown");
        let reversed = plan_page_labels(&[second.clone(), first.clone()], "unknown");
        assert_eq!(ordered, reversed);
        for plan in [first, second] {
            assert!(ordered[&plan.version].ends_with(&plan.version.to_string()));
        }
    }
}
