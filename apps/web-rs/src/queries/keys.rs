//! Typed session / project / product query identities.
use guru_contracts::{
    CalendarRange, CalendarScope, CompanyLaunchPlacement, EcommerceTraffic, EvaluationTool,
    NaiveDate, PlanPriority, Uuid,
};
use std::{fmt::Debug, hash::Hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AuthEpoch(pub(crate) u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionKey {
    pub(crate) epoch: AuthEpoch,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectsKey {
    pub session: SessionKey,
    pub include_archived: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProjectKey {
    pub session: SessionKey,
    pub project_id: Uuid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProductKey {
    pub project: ProjectKey,
    pub product_id: Uuid,
}

/// Company and product observations have distinct cached data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CompanyProductKey {
    pub project: ProjectKey,
    pub product_id: Option<Uuid>,
}

pub type NavigatorKey = CompanyProductKey;
pub type LifecycleKey = CompanyProductKey;
pub type MarketKey = CompanyProductKey;
/// Canonical and historical report variants are distinct cache entries.
pub type BusinessKey = FeatureKey<CompanyProductKey, bool>;

/// Published page content: the catalog (no product) or one product page.
pub type PublishedContentKey = CompanyProductKey;
/// A product's page with its queries: `product:<id>` or `service:<id>`.
pub type PageSourcesKey = FeatureKey<ProductKey, String>;
/// Service and step IDs of one «Как сделать» guide.
pub type StepGuideKey = FeatureKey<SessionKey, (String, String)>;
/// The control view belongs to the counter that the panel shows.
pub type ControlViewKey = FeatureKey<ProjectKey, String>;
/// A product's Direct tracking (no page key) or that of a company page.
pub type DirectTrackingKey = FeatureKey<CompanyProductKey, DirectTrackingParams>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DirectTrackingParams {
    pub company_page: Option<String>,
    /// The shown page, counter and goal: an answer for older values is not reused.
    pub context: String,
}

/// A company's or a product's content plan at one «Приоритеты продвижения».
pub type ContentPlanKey = FeatureKey<CompanyProductKey, PlanPriority>;
/// The plan's visualization, also at one week (`None`: the current one).
pub type VisualizationKey = FeatureKey<CompanyProductKey, (PlanPriority, Option<NaiveDate>)>;
/// The campaign locks of a scope, with the candidate of the campaign the user picked.
pub type CampaignForecastKey = FeatureKey<CompanyProductKey, Option<Uuid>>;
/// The approved plans that a scope's campaigns can be compared with.
pub type ApprovedComparisonsKey = FeatureKey<CompanyProductKey, ApprovedComparisonsParams>;
/// The landing pages of one registry campaign.
pub type CampaignLandingsKey = FeatureKey<ProjectKey, CampaignLandingsParams>;
/// One upload of «История загрузок», with the campaign it is limited to.
pub type SearchReportKey = FeatureKey<CompanyProductKey, (Uuid, Option<Uuid>)>;
/// The Direct report that a link to Gate 4 names.
pub type ExactDirectReportKey = FeatureKey<CompanyProductKey, ExactDirectReportParams>;
/// A product's Ecommerce visits: the shown counter and items belong to the key.
pub type EcommerceVisitsKey = FeatureKey<ProductKey, EcommerceVisitsParams>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApprovedComparisonsParams {
    pub placement: EvaluationTool,
    /// Only the company's own pages, not those of its products.
    pub company_only: bool,
    pub version: Option<Uuid>,
    pub report: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CampaignLandingsParams {
    pub campaign: Uuid,
    pub placement: EvaluationTool,
    /// The groups and ads read from Direct instead of the report.
    pub from_direct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExactDirectReportParams {
    pub report: Uuid,
    pub campaign: Uuid,
    pub placement: EvaluationTool,
    pub page_key: String,
    pub start: NaiveDate,
    pub end: NaiveDate,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EcommerceVisitsParams {
    pub counter: String,
    pub items: Vec<String>,
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub traffic: EcommerceTraffic,
}

/// The marketing calendar as the page shows it.
pub type CalendarKey = FeatureKey<ProjectKey, CalendarParams>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CalendarParams {
    pub scope: CalendarScope,
    pub range: CalendarRange,
    /// Remembered in every scope, sent only in the product scope.
    pub product: Option<Uuid>,
    pub tool: Option<String>,
    /// Only a day the user chose.
    pub date: Option<String>,
}

/// One ad group of a paid placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AdGroup {
    pub placement: CompanyLaunchPlacement,
    pub id: Uuid,
}

/// What Gate 3 knows of one ad group, the company's or a product's. A refresh can
/// reach a single group, as React's key prefix does.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AdGroupKey<P> {
    pub scope: CompanyProductKey,
    pub group: AdGroup,
    /// The state of the group that the answer belongs to: an answer for an older
    /// one is not reused.
    pub params: P,
}

/// The campaigns that Direct has for a company group or a product's placement.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DirectStatusKey {
    pub project: ProjectKey,
    pub placement: CompanyLaunchPlacement,
    pub owner: DirectStatusOwner,
    /// The shown page's key and address.
    pub page: (Option<String>, Option<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DirectStatusOwner {
    CompanyGroup(Uuid),
    Product(Uuid),
}

/// Additional feature inputs (period, priority, filters) form part of the key.
/// The project/product identity remains available for targeted invalidation.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FeatureKey<S, P> {
    pub scope: S,
    pub params: P,
}

pub trait QueryKey: Clone + Debug + Eq + Hash + 'static {
    fn epoch(&self) -> Option<AuthEpoch> {
        None
    }
    fn project_id(&self) -> Option<Uuid> {
        None
    }
    fn product_id(&self) -> Option<Uuid> {
        None
    }
    fn ad_group(&self) -> Option<AdGroup> {
        None
    }
}

impl<P: Clone + Debug + Eq + Hash + 'static> QueryKey for AdGroupKey<P> {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.scope.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        self.scope.project_id()
    }
    fn product_id(&self) -> Option<Uuid> {
        self.scope.product_id()
    }
    fn ad_group(&self) -> Option<AdGroup> {
        Some(self.group)
    }
}
impl QueryKey for DirectStatusKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.project.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        self.project.project_id()
    }
    fn product_id(&self) -> Option<Uuid> {
        match self.owner {
            DirectStatusOwner::Product(id) => Some(id),
            DirectStatusOwner::CompanyGroup(_) => None,
        }
    }
    fn ad_group(&self) -> Option<AdGroup> {
        let placement = self.placement;
        match self.owner {
            DirectStatusOwner::CompanyGroup(id) => Some(AdGroup { placement, id }),
            DirectStatusOwner::Product(_) => None,
        }
    }
}
impl QueryKey for () {}
impl QueryKey for AuthEpoch {
    fn epoch(&self) -> Option<AuthEpoch> {
        Some(*self)
    }
}
impl QueryKey for SessionKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        Some(self.epoch)
    }
}
impl QueryKey for ProjectsKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.session.epoch()
    }
}
impl QueryKey for ProjectKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.session.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        Some(self.project_id)
    }
}
impl QueryKey for ProductKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.project.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        self.project.project_id()
    }
    fn product_id(&self) -> Option<Uuid> {
        Some(self.product_id)
    }
}
impl QueryKey for CompanyProductKey {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.project.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        self.project.project_id()
    }
    fn product_id(&self) -> Option<Uuid> {
        self.product_id
    }
}
impl<S: QueryKey, P: Clone + Debug + Eq + Hash + 'static> QueryKey for FeatureKey<S, P> {
    fn epoch(&self) -> Option<AuthEpoch> {
        self.scope.epoch()
    }
    fn project_id(&self) -> Option<Uuid> {
        self.scope.project_id()
    }
    fn product_id(&self) -> Option<Uuid> {
        self.scope.product_id()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QueryFamily {
    Me,
    Gates,
    Projects,
    Project,
    Profile,
    Catalog,
    Sidebar,
    ProductSelection,
    Navigator,
    UnitEconomics,
    ProductUnitEconomics,
    ProductFoundation,
    CompanyFoundation,
    StartingPointStatus,
    Goals,
    Economics,
    BrandPurpose,
    Positioning,
    Usp,
    Segments,
    Lifecycle,
    ProductGoal,
    Jtbd,
    ProductSegments,
    ProductPositioning,
    ProductDescription,
    ProductUsp,
    Offers,
    ProductOffers,
    ProjectProductOffers,
    CompanyKeywords,
    ProductKeywords,
    CompanyDemand,
    ProductDemand,
    CompanyComparison,
    ProductComparison,
    TargetAudience,
    Market,
    SiteAudit,
    PageSemanticSources,
    MarketingSystem,
    PassportMetrics,
    YandexSources,
    DirectImport,
    WebmasterSummary,
    TrafficReadiness,
    CompanyPageTraffic,
    StepGuide,
    ProductTraffic,
    MetrikaControlView,
    MetrikaGoals,
    MetrikaPageGoals,
    DirectTracking,
    EcommerceItem,
    PublishedContent,
    EvaluationTools,
    EvaluationData,
    Business,
    ApprovedComparisons,
    CampaignLandings,
    SearchReport,
    ExactDirectReport,
    EcommerceVisits,
    Forecast,
    ForecastFunnel,
    ForecastAladdin,
    ForecastLearning,
    CampaignForecasts,
    PaidTools,
    Calendar,
    Journal,
    ReportBaseline,
    ReportSections,
    ContentPlan,
    Visualization,
    CreativeMaterials,
    Message,
    MessageLogic,
    Creative,
    CompanyBlog,
    CompanyTools,
    VkAds,
    CompanyRsya,
    CompanySearch,
    CompanyLaunch,
    CompanyPaidPlan,
    DirectAdLinks,
    /// The Direct facts of the linked Search groups, from the same endpoint.
    DirectGroupFacts,
    DirectLaunchStatus,
}

impl QueryFamily {
    /// The reads that share React's `['project', id, 'yandex', …]` key prefix.
    pub const YANDEX: [Self; 3] = [
        Self::YandexSources,
        Self::DirectImport,
        Self::WebmasterSummary,
    ];
    /// The reads under React's `['project', id, 'traffic-readiness', …]` prefix.
    pub const TRAFFIC: [Self; 2] = [Self::TrafficReadiness, Self::CompanyPageTraffic];
    /// The reads under React's `[…, 'implementation', 'plan', …]` prefix of one plan.
    pub const PLAN: [Self; 3] = [
        Self::ContentPlan,
        Self::Visualization,
        Self::CreativeMaterials,
    ];
    /// The reads under React's `['project', id, 'evaluation', …]` prefix.
    pub const EVALUATION: [Self; 6] = [
        Self::EvaluationTools,
        Self::EvaluationData,
        Self::Business,
        Self::ApprovedComparisons,
        Self::CampaignLandings,
        Self::SearchReport,
    ];
    /// The reads under React's `['project', id, 'forecast', …]` prefix.
    pub const FORECAST: [Self; 5] = [
        Self::Forecast,
        Self::ForecastFunnel,
        Self::ForecastAladdin,
        Self::ForecastLearning,
        Self::CampaignForecasts,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Invalidation {
    Family(QueryFamily),
    Project(Uuid),
    ProjectFamily(Uuid, QueryFamily),
    /// Every query of the project but these: the one which already has the answer
    /// and those the write does not change.
    ProjectExcept(Uuid, &'static [QueryFamily]),
    ProductFamily(Uuid, Uuid, QueryFamily),
    /// The company's own queries (`None`) or only one product's.
    ScopeFamily(Uuid, Option<Uuid>, QueryFamily),
    /// The company's and this product's queries, not those of other products.
    CompanyAndProductFamily(Uuid, Uuid, QueryFamily),
    /// One ad group of the company (`None`) or of a product, in every state.
    AdGroupFamily(Uuid, Option<Uuid>, AdGroup, QueryFamily),
}
impl Invalidation {
    pub(crate) fn matches(self, family: QueryFamily, key: &impl QueryKey) -> bool {
        match self {
            Self::Family(wanted) => wanted == family,
            Self::Project(project) => key.project_id() == Some(project),
            Self::ProjectFamily(project, wanted) => {
                key.project_id() == Some(project) && wanted == family
            }
            Self::ProjectExcept(project, saved) => {
                key.project_id() == Some(project) && !saved.contains(&family)
            }
            Self::ProductFamily(project, product, wanted) => {
                key.project_id() == Some(project)
                    && key.product_id() == Some(product)
                    && wanted == family
            }
            Self::ScopeFamily(project, product, wanted) => {
                key.project_id() == Some(project) && key.product_id() == product && wanted == family
            }
            Self::CompanyAndProductFamily(project, product, wanted) => {
                key.project_id() == Some(project)
                    && key.product_id().is_none_or(|id| id == product)
                    && wanted == family
            }
            Self::AdGroupFamily(project, product, group, wanted) => {
                key.project_id() == Some(project)
                    && key.product_id() == product
                    && key.ad_group() == Some(group)
                    && wanted == family
            }
        }
    }
}
