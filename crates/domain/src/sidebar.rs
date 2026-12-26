//! The sidebar gate list: «N. Название · K блоков, прогресс X%» and the block list behind each gate's disclosure
//! (docs/domain/00-gates-overview.md «Gate progress in the sidebar», «Sidebar block lists»).
//!
//! Two different things per gate, as on the live site (legacy `now-guide.js`):
//! - the **counted units** (both scopes, the selected product's units included): K and X% come from them;
//! - the **steps** listed under the disclosure: the navigator's path for the Компания scope, i.e. the counted units
//!   owned by the company (units of mixed ownership, «Вне расчёта», are counted but never listed), plus the
//!   company-only steps some gates add (Forecasting).

use crate::gate::GateSlug;
use crate::gate0::{self, BlockStatus};
use crate::implementation_tools::{Status as ToolStatus, Tool};
use crate::site_audit::AuditCard;
use crate::traffic_services::ServiceStatus;

/// Who a unit belongs to in the navigator (legacy `nowGuideItemOwner`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    Company,
    Product,
    /// Mixed or ambiguous ownership («Вне расчёта»): counted in the gate, listed in no scope.
    Mixed,
}

/// One counted unit of a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub key: String,
    pub owner: Owner,
    pub status: BlockStatus,
}

impl Unit {
    pub fn new(key: impl Into<String>, owner: Owner, status: BlockStatus) -> Self {
        Unit {
            key: key.into(),
            owner,
            status,
        }
    }
}

/// One step under a gate's disclosure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub key: String,
    pub status: BlockStatus,
}

/// «K блоков, прогресс X%».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub blocks: usize,
    pub progress: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateList {
    pub slug: GateSlug,
    /// `None`: the gate's blocks are not ported yet, so no «K блоков» line.
    pub summary: Option<Summary>,
    /// Empty → no disclosure.
    pub steps: Vec<Step>,
}

/// K and X% over the counted units (the shared formula, `gate0::percent`).
pub fn summary(units: &[Unit]) -> Summary {
    let statuses: Vec<BlockStatus> = units.iter().map(|u| u.status).collect();
    Summary {
        blocks: units.len(),
        progress: gate0::percent(&statuses),
    }
}

/// The company-owned units, in order.
pub fn company_steps(units: &[Unit]) -> Vec<Step> {
    units
        .iter()
        .filter(|u| u.owner == Owner::Company)
        .map(|u| Step {
            key: u.key.clone(),
            status: u.status,
        })
        .collect()
}

/// A gate whose list is exactly its company-owned counted units.
pub fn from_units(slug: GateSlug, units: &[Unit]) -> GateList {
    GateList {
        slug,
        summary: Some(summary(units)),
        steps: company_steps(units),
    }
}

/// Status normalisation of a Gate 2 service (00 «Gate progress in the sidebar»: `not_needed` → not_required;
/// `needs_attention` / «Требует повторной проверки» → in_progress, legacy `g2s4ReadinessStatus`).
pub fn service_status(s: ServiceStatus) -> BlockStatus {
    match s {
        ServiceStatus::NotStarted => BlockStatus::NotStarted,
        ServiceStatus::InProgress | ServiceStatus::Recheck => BlockStatus::InProgress,
        ServiceStatus::Ready => BlockStatus::Ready,
        ServiceStatus::Problem => BlockStatus::Problem,
        ServiceStatus::NotNeeded => BlockStatus::NotRequired,
    }
}

// ---------- Gate 0 ----------

/// Gate 0: the 9 counted blocks. «Текущее состояние маркетинговой системы» (legacy `card-7`) has mixed ownership;
/// the product block belongs to the selected product. The USP block is not counted.
pub fn starting_point(statuses: &[(gate0::Block, BlockStatus)]) -> Vec<Unit> {
    statuses
        .iter()
        .filter(|(b, _)| b.counted())
        .map(|(b, s)| {
            let owner = match b {
                gate0::Block::MarketingSystem => Owner::Mixed,
                gate0::Block::Product => Owner::Product,
                _ => Owner::Company,
            };
            Unit::new(b.key(), owner, *s)
        })
        .collect()
}

// ---------- Gate 1 ----------

/// «Категории», «Страница блога» and the three legal cards with their own rules have mixed ownership.
pub fn audit_owner(card: AuditCard) -> Owner {
    match card {
        AuditCard::Categories
        | AuditCard::Blog
        | AuditCard::LegalOffer
        | AuditCard::LegalUserAgreement
        | AuditCard::LegalReturns => Owner::Mixed,
        _ => Owner::Company,
    }
}

/// The selected product's page in Gate 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductPage {
    /// «Карточка товара» with its page added: one unit per counted section not marked «Не учитывать».
    CardSections(Vec<(&'static str, BlockStatus)>),
    /// «Карточка товара» without a page for this product.
    Card(BlockStatus),
    /// «Страница услуги» (a service that gets no product card).
    ServicePage(BlockStatus),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyticsProduct {
    pub page: ProductPage,
    pub demand: BlockStatus,
    pub comparison: BlockStatus,
    pub unit_economics: BlockStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Analytics {
    pub demand: BlockStatus,
    /// «Сравнение проектов · Компания»: `None` while it has no answers to give (not counted).
    pub comparison: Option<BlockStatus>,
    pub audience: BlockStatus,
    /// Site-audit cards in live order (an excluded card is already «Не требуется»).
    pub audit: Vec<(AuditCard, BlockStatus)>,
    pub product: Option<AnalyticsProduct>,
}

/// Gate 1 units in the live registry order (legacy `nowGuideGate1Items`).
pub fn analytics(a: &Analytics) -> Vec<Unit> {
    let mut units = vec![Unit::new("company-demand", Owner::Company, a.demand)];
    if let Some(s) = a.comparison {
        units.push(Unit::new("company-comparison", Owner::Company, s));
    }
    units.push(Unit::new("target-audience", Owner::Company, a.audience));
    units.extend(
        a.audit.iter().map(|(card, s)| {
            Unit::new(format!("site-audit:{}", card.key()), audit_owner(*card), *s)
        }),
    );
    if let Some(product) = &a.product {
        units.extend(analytics_product_units(product));
    }
    units
}

pub fn analytics_product_units(product: &AnalyticsProduct) -> Vec<Unit> {
    let mut units = match &product.page {
        ProductPage::CardSections(sections) => sections
            .iter()
            .map(|(key, status)| Unit::new(format!("product-card:{key}"), Owner::Product, *status))
            .collect(),
        ProductPage::Card(status) => vec![Unit::new("product-card", Owner::Product, *status)],
        ProductPage::ServicePage(status) => {
            vec![Unit::new("service-page", Owner::Product, *status)]
        }
    };
    units.extend([
        Unit::new("product-demand", Owner::Product, product.demand),
        Unit::new("product-comparison", Owner::Product, product.comparison),
        Unit::new("unit-economics", Owner::Product, product.unit_economics),
    ]);
    units
}

/// A picker can summarize only the product's own counted units.
pub fn product_readiness(units: &[Unit]) -> Option<BlockStatus> {
    if units.is_empty() {
        return None;
    }
    Some(match summary(units).progress {
        100 => BlockStatus::Ready,
        0 => BlockStatus::NotStarted,
        _ if units.iter().any(|unit| unit.status == BlockStatus::Problem) => BlockStatus::Problem,
        _ => BlockStatus::InProgress,
    })
}

// ---------- Gate 2 ----------

/// Company units in live order (legacy `g2s4Units`), keyed by the rewrite's service ids. «Яндекс Метрика · Компания»
/// is the two live units «счётчик» (`company-counter`) and «конверсионная цель» (`company-goal`)
/// (`metrika_company::unit_statuses`); the two «VK» services are the one live unit «VK».
pub const TRAFFIC_COMPANY_ORDER: [&str; 14] = [
    "company-domain",
    "company-counter",
    "company-goal",
    "company-webmaster",
    "company-yandex-business",
    "company-yandex-direct",
    "company-vk",
    "company-telegram-ads",
    "company-meta-ads",
    "company-ga4",
    "company-gsc",
    "company-google-ads",
    "company-leads",
    "company-safety",
];

/// The «VK» group status over its services (all «Не требуется» → not required; a problem wins; all done → ready;
/// anything started → in progress).
pub fn vk_status(statuses: &[ServiceStatus]) -> ServiceStatus {
    let done = |s: &ServiceStatus| matches!(s, ServiceStatus::Ready | ServiceStatus::NotNeeded);
    if !statuses.is_empty() && statuses.iter().all(|s| *s == ServiceStatus::NotNeeded) {
        ServiceStatus::NotNeeded
    } else if statuses.contains(&ServiceStatus::Problem) {
        ServiceStatus::Problem
    } else if statuses.iter().all(done) {
        ServiceStatus::Ready
    } else if statuses
        .iter()
        .any(|s| !matches!(s, ServiceStatus::NotStarted | ServiceStatus::NotNeeded))
    {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    }
}

/// Gate 2 units: `company` holds (service id, status) for every ported company service (any order; the VK
/// services are `company-vk` and `company-vk-ads`); `product` the selected product's services in live order.
pub fn traffic(
    company: &[(&str, ServiceStatus)],
    product: &[(String, ServiceStatus)],
) -> Vec<Unit> {
    let find = |id: &str| company.iter().find(|(k, _)| *k == id).map(|(_, s)| *s);
    let mut units = Vec::new();
    for id in TRAFFIC_COMPANY_ORDER {
        let status = if id == "company-vk" {
            let vk: Vec<ServiceStatus> = ["company-vk", "company-vk-ads"]
                .into_iter()
                .filter_map(find)
                .collect();
            (!vk.is_empty()).then(|| vk_status(&vk))
        } else {
            find(id)
        };
        if let Some(s) = status {
            units.push(Unit::new(id, Owner::Company, service_status(s)));
        }
    }
    units.extend(
        product
            .iter()
            .map(|(id, s)| Unit::new(id.clone(), Owner::Product, service_status(*s))),
    );
    units
}

// ---------- Gate 3 ----------

/// The company 5A tools in the order live lists them as units (the plan-docked groups first, then «Рекомендации по
/// работе с инструментами»; live 2.3.526 `nowGuideGate4Items`). «Блог · Компания» follows «Статьи / кейсы».
pub const IMPLEMENTATION_TOOL_ORDER: [Tool; 11] = [
    Tool::PrPublications,
    Tool::AbandonedCart,
    Tool::EmailCrm,
    Tool::Referral,
    Tool::Loyalty,
    Tool::ArticlesCases,
    Tool::YandexOrganization,
    Tool::GoogleOrganization,
    Tool::OnlineChat,
    Tool::OnlinePayment,
    Tool::ReviewCollection,
];

/// The selected product's paid campaigns in the order live lists them (the paid-reach row РСЯ, Мастер кампаний; VK
/// Реклама; Поиск; then the static «Ретаргетинг · VK Реклама»), keyed by the paid channel keys.
pub const IMPLEMENTATION_CAMPAIGNS: [&str; 5] = [
    "direct-rsya",
    "direct-master",
    "vk-target",
    "direct-search",
    "vk-retargeting",
];

/// Gate 3 inputs: the statuses of the blocks live counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implementation {
    /// «Что мы доносим до клиента · Компания».
    pub message: BlockStatus,
    /// The visible company tools (Gate 0 did not switch them off), any order.
    pub tools: Vec<(Tool, ToolStatus)>,
    /// «Блог · Компания».
    pub blog: BlockStatus,
    pub product: Option<ImplementationProduct>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImplementationProduct {
    /// «Что мы доносим до клиента · Продукт/Услуга».
    pub message: BlockStatus,
    /// (campaign key, status) of the campaigns shown (a channel «Не требуется» in Gate 0 hides its card), any order.
    pub campaigns: Vec<(&'static str, BlockStatus)>,
}

/// A tool card's status as a unit status: «Нет реализации» counts as not started, «Не требуется» as not required.
pub fn tool_status(s: ToolStatus) -> BlockStatus {
    match s {
        ToolStatus::NoImplementation | ToolStatus::NotStarted => BlockStatus::NotStarted,
        ToolStatus::Ready => BlockStatus::Ready,
        ToolStatus::NotNeeded => BlockStatus::NotRequired,
    }
}

/// The unit key of a company tool (`tool:pr_publications`).
pub fn tool_unit(tool: Tool) -> String {
    format!("tool:{}", crate::implementation_tools::def_of(tool).id)
}

/// Gate 3 units in live order (00 «Gate progress in the sidebar»): the company message, the company tools with «Блог
/// · Компания» after «Статьи / кейсы», then the selected product's message and campaigns.
pub fn implementation_units(i: &Implementation) -> Vec<Unit> {
    let mut units = vec![Unit::new("message", Owner::Company, i.message)];
    for tool in IMPLEMENTATION_TOOL_ORDER {
        if let Some((_, s)) = i.tools.iter().find(|(t, _)| *t == tool) {
            units.push(Unit::new(tool_unit(tool), Owner::Company, tool_status(*s)));
        }
        if tool == Tool::ArticlesCases {
            units.push(Unit::new("blog", Owner::Company, i.blog));
        }
    }
    if let Some(product) = &i.product {
        units.extend(implementation_product_units(product));
    }
    units
}

pub fn implementation_product_units(product: &ImplementationProduct) -> Vec<Unit> {
    let mut units = vec![Unit::new(
        "product-message",
        Owner::Product,
        product.message,
    )];
    for key in IMPLEMENTATION_CAMPAIGNS {
        if let Some((_, status)) = product
            .campaigns
            .iter()
            .find(|(campaign, _)| *campaign == key)
        {
            units.push(Unit::new(key, Owner::Product, *status));
        }
    }
    units
}

/// Gate 3 «Реализация»: K and X% over the company and the selected product's units (live counts both); the list is
/// the company units.
pub fn implementation(units: &[Unit]) -> GateList {
    from_units(GateSlug::Implementation, units)
}

// ---------- Gate 4 ----------

/// Gate 4 «Оценка и оптимизация»: exactly 6 units (the counted blocks of 02 «Navigator block statuses»).
pub const EVALUATION_BLOCKS: [&str; 6] = ["setup", "input", "ad", "bridge", "finance", "journal"];

/// Gate 4 from the six block statuses of the **selected product's** evaluation data (legacy `getGate5BlockStatus`
/// runs inside the selected product's projection; without a selected product every block is «Не начато»). The
/// caller passes `None` without a selected product.
pub fn evaluation(product: Option<[BlockStatus; 6]>) -> GateList {
    let statuses = product.unwrap_or([BlockStatus::NotStarted; 6]);
    let units: Vec<Unit> = EVALUATION_BLOCKS
        .into_iter()
        .zip(statuses)
        .map(|(k, s)| Unit::new(k, Owner::Company, s))
        .collect();
    from_units(GateSlug::Evaluation, &units)
}

// ---------- Gates without ported blocks ----------

/// The 5A stages in order.
pub const STAGES: [&str; 5] = ["aware", "appeal", "ask", "act", "advocate"];

/// Gate 5 «Стратегия и прогнозирование»: the 5 stages of the selected product's journey are counted (no cell is
/// stored yet → «Проблема» each, so 50%); no product → 0 units. The company list is the 5 company stages of
/// «Маркетинговая воронка 5A» (complete → «Готово», else «В работе»; `crate::forecasting_funnel`) and «Прогноз»
/// («Не начато»).
pub fn forecasting(product_selected: bool, company_complete: [bool; 5]) -> GateList {
    let units: Vec<Unit> = if product_selected {
        STAGES
            .into_iter()
            .map(|k| Unit::new(k, Owner::Product, BlockStatus::Problem))
            .collect()
    } else {
        Vec::new()
    };
    let mut steps: Vec<Step> = STAGES
        .into_iter()
        .zip(company_complete)
        .map(|(k, complete)| Step {
            key: k.to_owned(),
            status: if complete {
                BlockStatus::Ready
            } else {
                BlockStatus::InProgress
            },
        })
        .collect();
    steps.push(Step {
        key: "forecast".to_owned(),
        status: BlockStatus::NotStarted,
    });
    GateList {
        slug: GateSlug::Forecasting,
        summary: Some(summary(&units)),
        steps,
    }
}

/// Gate 6 «Отчёты и журнал выполнения»: one unit per journal task (`journal::sidebar_units`); all are company tasks.
pub fn reports(units: &[Unit]) -> GateList {
    from_units(GateSlug::Reports, units)
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockStatus::*;

    fn keys(steps: &[Step]) -> Vec<&str> {
        steps.iter().map(|s| s.key.as_str()).collect()
    }

    /// 00 «Gate progress in the sidebar»: the shared formula, `problem` counts as half done.
    #[test]
    fn gate_progress_in_the_sidebar_formula() {
        let units = vec![
            Unit::new("a", Owner::Company, Ready),
            Unit::new("b", Owner::Company, NotRequired),
            Unit::new("c", Owner::Company, Problem),
            Unit::new("d", Owner::Mixed, NotStarted),
        ];
        assert_eq!(
            summary(&units),
            Summary {
                blocks: 4,
                progress: 63
            }
        );
        assert_eq!(
            summary(&[]),
            Summary {
                blocks: 0,
                progress: 0
            }
        );
    }

    #[test]
    fn product_readiness_uses_all_counted_units_for_each_product_type() {
        let mut product = AnalyticsProduct {
            page: ProductPage::CardSections(vec![("price", Ready), ("description", Ready)]),
            demand: Ready,
            comparison: Ready,
            unit_economics: NotStarted,
        };
        assert_eq!(
            product_readiness(&analytics_product_units(&product)),
            Some(InProgress)
        );
        product.unit_economics = Ready;
        assert_eq!(
            product_readiness(&analytics_product_units(&product)),
            Some(Ready)
        );
        product.page = ProductPage::ServicePage(NotRequired);
        assert_eq!(
            product_readiness(&analytics_product_units(&product)),
            Some(Ready)
        );
        assert_eq!(product_readiness(&[]), None);
    }

    /// 00 «Sidebar block lists»: Gate 0 counts 9 blocks and lists the 7 company blocks (no USP, no «card-7»).
    #[test]
    fn sidebar_block_lists_gate0() {
        let statuses = gate0::block_statuses(
            gate0::BasicFacts {
                name: true,
                ..Default::default()
            },
            gate0::Computed {
                keyword_foundation: Ready,
                ..Default::default()
            },
        );
        let units = starting_point(&statuses);
        let list = from_units(GateSlug::StartingPoint, &units);
        // live: «9 блоков, прогресс 17%» with basic info in progress and keywords ready.
        assert_eq!(
            list.summary,
            Some(Summary {
                blocks: 9,
                progress: 17
            })
        );
        assert_eq!(
            keys(&list.steps),
            [
                "basic-info",
                "project-goal",
                "brand-purpose",
                "segmentation",
                "positioning",
                "offer",
                "keyword-foundation"
            ]
        );
    }

    /// 00 «Sidebar block lists»: Gate 1 counts 24 units on the live test project and lists 15 company steps.
    #[test]
    fn sidebar_block_lists_gate1() {
        let a = Analytics {
            demand: InProgress,
            comparison: None,
            audience: NotStarted,
            audit: AuditCard::ALL
                .into_iter()
                .map(|c| (c, NotStarted))
                .collect(),
            product: Some(AnalyticsProduct {
                page: ProductPage::Card(NotStarted),
                demand: NotStarted,
                comparison: NotStarted,
                unit_economics: NotStarted,
            }),
        };
        let units = analytics(&a);
        assert_eq!(units.len(), 24);
        let list = from_units(GateSlug::Analytics, &units);
        assert_eq!(list.steps.len(), 15);
        assert_eq!(list.steps[0].key, "company-demand");
        assert_eq!(list.steps[1].key, "target-audience");
        assert_eq!(list.steps[2].key, "site-audit:home");
        assert_eq!(list.steps[14].key, "site-audit:landing");
        assert!(!keys(&list.steps).contains(&"site-audit:categories"));
        // The company comparison is counted and listed only once it has answers to give.
        let with = Analytics {
            comparison: Some(Ready),
            ..a
        };
        let units = analytics(&with);
        assert_eq!(units.len(), 25);
        assert_eq!(units[1].key, "company-comparison");
    }

    /// 00 «Sidebar block lists»: Gate 2 orders the company units as on live and merges the two VK services.
    #[test]
    fn sidebar_block_lists_gate2() {
        let company = [
            ("company-safety", ServiceStatus::NotStarted),
            ("company-vk-ads", ServiceStatus::Ready),
            ("company-vk", ServiceStatus::NotNeeded),
            ("company-domain", ServiceStatus::Recheck),
            ("company-goal", ServiceStatus::Ready),
            ("company-counter", ServiceStatus::NotNeeded),
            ("company-webmaster", ServiceStatus::Problem),
        ];
        let product = vec![("product-landing".to_owned(), ServiceStatus::Problem)];
        let units = traffic(&company, &product);
        let got: Vec<(&str, BlockStatus)> =
            units.iter().map(|u| (u.key.as_str(), u.status)).collect();
        assert_eq!(
            got,
            [
                ("company-domain", InProgress),
                ("company-counter", NotRequired),
                ("company-goal", Ready),
                ("company-webmaster", Problem),
                ("company-vk", Ready),
                ("company-safety", NotStarted),
                ("product-landing", Problem),
            ]
        );
        assert_eq!(company_steps(&units).len(), 6);
    }

    /// 00 «Sidebar block lists»: the VK group rule.
    #[test]
    fn sidebar_block_lists_vk_group() {
        use ServiceStatus as S;
        assert_eq!(vk_status(&[S::NotNeeded, S::NotNeeded]), S::NotNeeded);
        assert_eq!(vk_status(&[S::Ready, S::Problem]), S::Problem);
        assert_eq!(vk_status(&[S::Ready, S::NotNeeded]), S::Ready);
        assert_eq!(vk_status(&[S::Recheck, S::NotStarted]), S::InProgress);
        assert_eq!(vk_status(&[S::NotStarted, S::NotNeeded]), S::NotStarted);
    }

    /// 00 «Gate progress in the sidebar»: Evaluation 6 / 0% without a product and counted from the product's data
    /// with one, Forecasting 5 / 50% with a product, Reports 0 / 0%.
    #[test]
    fn gate_progress_in_the_sidebar_unported_gates() {
        let e = evaluation(None);
        assert_eq!(
            e.summary,
            Some(Summary {
                blocks: 6,
                progress: 0
            })
        );
        assert_eq!(e.steps.len(), 6);
        use BlockStatus as B;
        let p = evaluation(Some([
            B::Ready,
            B::Ready,
            B::Ready,
            B::NotStarted,
            B::InProgress,
            B::Ready,
        ]));
        assert_eq!(p.summary.map(|s| s.blocks), Some(6));
        assert_eq!(
            p.summary.map(|s| s.progress),
            Some(gate0::percent(&[
                B::Ready,
                B::Ready,
                B::Ready,
                B::NotStarted,
                B::InProgress,
                B::Ready
            ]))
        );
        assert_eq!(p.steps[0].status, B::Ready);
        let f = forecasting(true, [false; 5]);
        assert_eq!(
            f.summary,
            Some(Summary {
                blocks: 5,
                progress: 50
            })
        );
        assert_eq!(
            keys(&f.steps),
            ["aware", "appeal", "ask", "act", "advocate", "forecast"]
        );
        assert_eq!(f.steps[0].status, BlockStatus::InProgress);
        // A complete company 5A stage is «Готово».
        let f = forecasting(false, [false, false, false, true, false]);
        assert_eq!(f.summary.unwrap().blocks, 0);
        assert_eq!(f.steps[3].status, BlockStatus::Ready);
        let r = reports(&[]);
        assert_eq!(r.summary.unwrap().blocks, 0);
        assert!(r.steps.is_empty());
    }

    /// 00 «Gate progress in the sidebar» · Gate 3: live 2.3.526 counts 13 company and 6 product units (19 on the test
    /// project) and lists the 13 company ones in its order.
    #[test]
    fn sidebar_block_lists_gate3() {
        use crate::implementation_tools::Status as T;
        let all = Implementation {
            message: NotStarted,
            tools: IMPLEMENTATION_TOOL_ORDER
                .iter()
                .rev()
                .map(|t| (*t, T::NoImplementation))
                .collect(),
            blog: NotStarted,
            product: Some(ImplementationProduct {
                message: NotStarted,
                campaigns: IMPLEMENTATION_CAMPAIGNS
                    .iter()
                    .rev()
                    .map(|k| (*k, NotStarted))
                    .collect(),
            }),
        };
        let units = implementation_units(&all);
        let list = implementation(&units);
        assert_eq!(
            list.summary,
            Some(Summary {
                blocks: 19,
                progress: 0
            })
        );
        assert_eq!(
            keys(&list.steps),
            [
                "message",
                "tool:pr_publications",
                "tool:abandoned_cart",
                "tool:email_crm",
                "tool:referral",
                "tool:loyalty",
                "tool:articles_cases",
                "blog",
                "tool:yandex_organization",
                "tool:google_organization",
                "tool:online_chat",
                "tool:online_payment",
                "tool:review_collection",
            ]
        );
        let product: Vec<&str> = units
            .iter()
            .filter(|u| u.owner == Owner::Product)
            .map(|u| u.key.as_str())
            .collect();
        assert_eq!(
            product,
            [
                "product-message",
                "direct-rsya",
                "direct-master",
                "vk-target",
                "direct-search",
                "vk-retargeting"
            ]
        );
        // A tool switched off in Gate 0 is not a unit; «Не требуется» is not required; no product → company only.
        let some = Implementation {
            tools: vec![(Tool::PrPublications, T::NotNeeded)],
            product: None,
            ..all
        };
        let units = implementation_units(&some);
        assert_eq!(
            units.iter().map(|u| u.key.as_str()).collect::<Vec<_>>(),
            ["message", "tool:pr_publications", "blog"]
        );
        assert_eq!(units[1].status, NotRequired);
    }

    /// 02 «Navigator block statuses»: the six counted Gate 4 units carry their statuses.
    #[test]
    fn gate_progress_in_the_sidebar_evaluation() {
        let e = evaluation(Some([
            Ready, InProgress, NotStarted, NotStarted, NotStarted, NotStarted,
        ]));
        assert_eq!(
            e.summary,
            Some(Summary {
                blocks: 6,
                progress: 25
            })
        );
        assert_eq!(keys(&e.steps), EVALUATION_BLOCKS);
    }
}
