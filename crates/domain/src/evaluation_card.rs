//! Gate 4 «Оценка и оптимизация» · the active tool card (docs/domain/02-gates-3-5.md «Active tool», «Navigator
//! block statuses»): the nine «Аналитические разделы» with their statuses, the finance checks and the Gate 3
//! company 5A tool a company evaluation tool comes from.
//!
//! The statuses read the evaluation's own data (imports, snapshots, links, iterations, decisions). None of it is
//! stored yet — the import pipeline is not ported — so the callers pass [`Facts::default`] and every block is
//! «Не начато».

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::evaluation_tools::{Scope, TOOLS, Tool, visible};
use crate::gate0::BlockStatus;
use crate::implementation_tools::Tool as Gate3Tool;

/// One of the nine «Аналитические разделы» (legacy `data-gate5-open`), in display order (0 … 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationBlock)]
pub enum Block {
    /// «0. Реестр кампаний».
    Registry,
    /// «1. Настройка отчётности».
    Setup,
    /// «2. Импорт данных и снимки периодов».
    Input,
    /// «3. Рекламная оценка».
    Ad,
    /// «4. Связка с бизнесом».
    Bridge,
    /// «5. Финансовая оценка».
    Finance,
    /// «6. Журнал изменений».
    Journal,
    /// «7. Сравнение до / после».
    Compare,
    /// «8. Финальное решение».
    Decision,
}

pub const BLOCKS: [Block; 9] = [
    Block::Registry,
    Block::Setup,
    Block::Input,
    Block::Ad,
    Block::Bridge,
    Block::Finance,
    Block::Journal,
    Block::Compare,
    Block::Decision,
];

/// The six blocks the sidebar counts (Реестр, Сравнение and Финальное решение are not counted).
pub fn counted(block: Block) -> bool {
    !matches!(block, Block::Registry | Block::Compare | Block::Decision)
}

/// What the scope's evaluation data holds (company, or one `product_id`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facts {
    /// Campaigns in the registry.
    pub campaigns: usize,
    /// Saved campaign, group or ad setup records.
    pub setup_records: usize,
    /// Imported perf, query or placement report rows.
    pub report_rows: usize,
    /// Period snapshots tied to a campaign.
    pub campaign_snapshots: usize,
    /// A saved business link (orders / revenue).
    pub business_link: bool,
    /// Leads are known.
    pub leads_known: bool,
    /// Spend is known and above zero.
    pub spend_known: bool,
    /// Spend, orders and revenue are all known (the financial result is complete).
    pub financial_complete: bool,
    /// Iterations in the change journal.
    pub iterations: usize,
    /// A campaign with comparable before / after snapshots.
    pub comparable_campaign: bool,
}

/// A block's status (02 «Navigator block statuses»).
pub fn status(block: Block, f: &Facts) -> BlockStatus {
    let ready_if = |ready: bool| {
        if ready {
            BlockStatus::Ready
        } else {
            BlockStatus::NotStarted
        }
    };
    match block {
        Block::Registry => ready_if(f.campaigns > 0),
        Block::Setup => ready_if(f.setup_records > 0),
        Block::Input => match (f.report_rows > 0, f.campaign_snapshots > 0) {
            (false, _) => BlockStatus::NotStarted,
            (true, true) => BlockStatus::Ready,
            (true, false) => BlockStatus::InProgress,
        },
        Block::Ad => ready_if(f.report_rows > 0),
        Block::Bridge if f.business_link => BlockStatus::Ready,
        Block::Bridge if f.leads_known => BlockStatus::InProgress,
        Block::Bridge => BlockStatus::NotStarted,
        Block::Finance if f.financial_complete => BlockStatus::Ready,
        Block::Finance if f.spend_known && f.leads_known => BlockStatus::InProgress,
        Block::Finance => BlockStatus::NotStarted,
        Block::Journal => ready_if(f.iterations > 0),
        Block::Compare => ready_if(f.comparable_campaign),
        // The active placement derives this from its final displayed recommendations.
        Block::Decision => BlockStatus::NotStarted,
    }
}

/// A line under «5. Финансовая оценка» (legacy `g5FinanceChecks`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = EvaluationFinanceCheck)]
pub enum FinanceCheck {
    /// «Нет загруженных рекламных отчётов.» (Не начато).
    NoAdReports,
    /// «Нет бизнес-данных: заказы и выручка не импортированы.» (В работе).
    NoBusinessData,
    /// «Критичных финансовых проблем не найдено.» (Готово).
    NoProblems,
}

/// The finance checks with their pills: no spend → «Не начато»; no business link → «В работе»; neither → «Готово».
pub fn finance_checks(f: &Facts) -> Vec<(BlockStatus, FinanceCheck)> {
    let mut out = Vec::new();
    if !f.spend_known {
        out.push((BlockStatus::NotStarted, FinanceCheck::NoAdReports));
    }
    if !f.business_link {
        out.push((BlockStatus::InProgress, FinanceCheck::NoBusinessData));
    }
    if out.is_empty() {
        out.push((BlockStatus::Ready, FinanceCheck::NoProblems));
    }
    out
}

/// The Gate 3 company 5A tool a company evaluation tool comes from, listed in its active card as
/// «<название> · <сервис> · источник Gate3» (legacy `g5EvalCatalog` `sourceIds`). The product scope has none.
pub fn gate3_source(scope: Scope, tool: Tool) -> Option<Gate3Tool> {
    if scope == Scope::Product {
        return None;
    }
    Some(match tool {
        Tool::Pr => Gate3Tool::PrPublications,
        Tool::ArticlesCases => Gate3Tool::ArticlesCases,
        Tool::YandexBusiness => Gate3Tool::YandexOrganization,
        Tool::GoogleBusiness => Gate3Tool::GoogleOrganization,
        Tool::OnlineChat => Gate3Tool::OnlineChat,
        Tool::OnlinePayment => Gate3Tool::OnlinePayment,
        Tool::AbandonedCart => Gate3Tool::AbandonedCart,
        Tool::Email => Gate3Tool::EmailCrm,
        Tool::ReviewCollection => Gate3Tool::ReviewCollection,
        Tool::Referral => Gate3Tool::Referral,
        Tool::Loyalty => Gate3Tool::Loyalty,
        _ => return None,
    })
}

/// The tool that becomes active when neither the saved choice nor «Яндекс Директ → Поиск» is available: the first
/// visible tool of the scope in catalogue order (legacy `renderGate5Integrated`).
pub fn first_tool(scope: Scope, disabled: &BTreeSet<String>) -> Option<Tool> {
    TOOLS
        .iter()
        .find(|d| (scope == Scope::Company || !d.company_only) && visible(d.tool, disabled))
        .map(|d| d.tool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockStatus::*;

    #[test]
    fn navigator_block_statuses_all_not_started_without_data() {
        let f = Facts::default();
        assert!(BLOCKS.iter().all(|&b| status(b, &f) == NotStarted));
        assert_eq!(BLOCKS.iter().filter(|&&b| counted(b)).count(), 6);
    }

    #[test]
    fn navigator_block_statuses_input_needs_snapshots_tied_to_a_campaign() {
        let rows = Facts {
            report_rows: 3,
            ..Facts::default()
        };
        assert_eq!(status(Block::Input, &rows), InProgress);
        assert_eq!(status(Block::Ad, &rows), Ready);
        let tied = Facts {
            campaign_snapshots: 1,
            ..rows
        };
        assert_eq!(status(Block::Input, &tied), Ready);
    }

    #[test]
    fn navigator_block_statuses_bridge_and_finance() {
        let leads = Facts {
            leads_known: true,
            ..Facts::default()
        };
        assert_eq!(status(Block::Bridge, &leads), InProgress);
        assert_eq!(status(Block::Finance, &leads), NotStarted);
        let spend = Facts {
            spend_known: true,
            ..leads
        };
        assert_eq!(status(Block::Finance, &spend), InProgress);
        let done = Facts {
            business_link: true,
            financial_complete: true,
            ..spend
        };
        assert_eq!(status(Block::Bridge, &done), Ready);
        assert_eq!(status(Block::Finance, &done), Ready);
    }

    #[test]
    fn navigator_block_statuses_uncounted_blocks() {
        let f = Facts {
            campaigns: 1,
            setup_records: 1,
            iterations: 1,
            comparable_campaign: true,
            ..Facts::default()
        };
        for b in [
            Block::Registry,
            Block::Setup,
            Block::Journal,
            Block::Compare,
        ] {
            assert_eq!(status(b, &f), Ready, "{b:?}");
        }
        assert_eq!(status(Block::Decision, &f), NotStarted);
        assert!(!counted(Block::Registry) && !counted(Block::Compare) && !counted(Block::Decision));
    }

    #[test]
    fn active_tool_finance_checks() {
        assert_eq!(
            finance_checks(&Facts::default()),
            [
                (NotStarted, FinanceCheck::NoAdReports),
                (InProgress, FinanceCheck::NoBusinessData)
            ]
        );
        let all = Facts {
            spend_known: true,
            business_link: true,
            ..Facts::default()
        };
        assert_eq!(finance_checks(&all), [(Ready, FinanceCheck::NoProblems)]);
    }

    #[test]
    fn active_tool_gate3_sources_company_only() {
        assert_eq!(
            gate3_source(Scope::Company, Tool::Pr),
            Some(Gate3Tool::PrPublications)
        );
        assert_eq!(
            gate3_source(Scope::Company, Tool::Email),
            Some(Gate3Tool::EmailCrm)
        );
        assert_eq!(
            gate3_source(Scope::Company, Tool::YandexBusiness),
            Some(Gate3Tool::YandexOrganization)
        );
        assert_eq!(gate3_source(Scope::Company, Tool::GoogleAnalytics), None);
        assert_eq!(gate3_source(Scope::Product, Tool::Pr), None);
    }

    #[test]
    fn active_tool_first_tool_in_catalogue_order() {
        let none = BTreeSet::new();
        assert_eq!(first_tool(Scope::Company, &none), Some(Tool::YandexMetrika));
        let off: BTreeSet<String> = ["yandex_metrika".to_owned()].into();
        assert_eq!(
            first_tool(Scope::Product, &off),
            Some(Tool::GoogleAnalytics)
        );
    }
}
