//! The initial typed API queries and shared cache entry points for the Rust SPA.
mod cache;
mod keys;

pub use cache::{QueryCache, QueryPolicy, QueryRecord, QueryView, TypedQuery};
pub use keys::*;

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::*;
use leptos::prelude::*;

#[derive(Clone)]
pub struct ApiQueries {
    pub cache: QueryCache,
    api: ApiClient,
    pub me: TypedQuery<AuthEpoch, Me>,
    pub gates: TypedQuery<(), Vec<GateDefinition>>,
    pub projects: TypedQuery<ProjectsKey, Vec<Project>>,
    pub project: TypedQuery<ProjectKey, Project>,
    pub profile: TypedQuery<ProjectKey, ProjectProfile>,
    pub catalog: TypedQuery<ProjectKey, Catalog>,
    pub sidebar: TypedQuery<ProjectKey, Vec<SidebarGate>>,
    pub gate_product_readiness: TypedQuery<GateProductReadinessKey, Vec<GateProductReadiness>>,
    pub selection: TypedQuery<ProjectKey, ProductSelection>,
    pub navigator: TypedQuery<NavigatorKey, Navigator>,
    pub unit_economics: TypedQuery<ProjectKey, UnitEconomics>,
    pub product_unit_economics: TypedQuery<ProductKey, ProductUnitEconomics>,
    pub product_foundation: TypedQuery<ProductKey, ProductFoundation>,
    pub lifecycle: TypedQuery<LifecycleKey, LifecycleView>,
    pub business: TypedQuery<BusinessKey, Vec<BusinessPeriodView>>,
    pub journal: TypedQuery<ProjectKey, Journal>,
    pub report_baseline: TypedQuery<CompanyProductKey, ReportBaseline>,
    pub report_sections: TypedQuery<CompanyProductKey, ProjectReport>,
    pub company_foundation: TypedQuery<ProjectKey, CompanyFoundation>,
    pub starting_point_status: TypedQuery<ProjectKey, StartingPointStatus>,
    pub goals: TypedQuery<ProjectKey, CompanyGoals>,
    pub economics: TypedQuery<ProjectKey, ProjectEconomics>,
    pub brand_purpose: TypedQuery<ProjectKey, BrandPurpose>,
    pub positioning: TypedQuery<ProjectKey, CompanyPositioning>,
    pub usp: TypedQuery<ProjectKey, UspState>,
    pub segments: TypedQuery<ProjectKey, CompanySegments>,
    pub product_goal: TypedQuery<ProductKey, ProductGoal>,
    pub jtbd: TypedQuery<ProductKey, Vec<ProductJtbd>>,
    pub product_segments: TypedQuery<ProductKey, ProductSegments>,
    pub product_positioning: TypedQuery<ProductKey, ProductPositioning>,
    pub product_description: TypedQuery<ProductKey, ProductDescription>,
    pub product_usp: TypedQuery<ProductKey, CompanyUsp>,
    pub offers: TypedQuery<ProjectKey, Vec<CompanyOffer>>,
    pub product_offers: TypedQuery<ProductKey, Vec<ProductOffer>>,
    pub project_product_offers: TypedQuery<ProjectKey, Vec<ProductOffer>>,
    pub company_keywords: TypedQuery<ProjectKey, KeywordFoundation>,
    pub product_keywords: TypedQuery<ProductKey, KeywordFoundation>,
    pub company_demand: TypedQuery<ProjectKey, CompanyDemand>,
    pub product_demand: TypedQuery<ProductKey, ProductDemand>,
    pub company_comparison: TypedQuery<ProjectKey, CompanyComparison>,
    pub product_comparison: TypedQuery<ProductKey, ProductComparison>,
    pub target_audience: TypedQuery<ProjectKey, TargetAudience>,
    pub market: TypedQuery<MarketKey, MarketView>,
    pub site_audit: TypedQuery<ProjectKey, SiteAudit>,
    pub page_semantic_sources: TypedQuery<PageSourcesKey, PageSemanticSources>,
    pub marketing_system: TypedQuery<ProjectKey, MarketingSystem>,
    /// Polled by the panel every 3 s while `fetching`.
    pub passport_metrics: TypedQuery<ProjectKey, PassportMetrics>,
    pub yandex_sources: TypedQuery<ProjectKey, YandexSources>,
    /// Polled by the card every 2 s while its job is queued or running.
    pub direct_import: TypedQuery<ProjectKey, DirectImportStatus>,
    pub webmaster_summary: TypedQuery<ProjectKey, YandexHostSummary>,
    pub traffic_readiness: TypedQuery<ProjectKey, TrafficReadiness>,
    pub company_page_traffic: TypedQuery<ProjectKey, Vec<CompanyPageTrafficCheck>>,
    pub step_guide: TypedQuery<StepGuideKey, StepGuide>,
    /// Polled by the panel every 2.5 s while its Webmaster index state is `checking`.
    pub product_traffic: TypedQuery<ProductKey, ProductTrafficReadiness>,
    pub metrika_control_view: TypedQuery<ControlViewKey, MetrikaControlView>,
    pub metrika_goals: TypedQuery<ProjectKey, MetrikaGoalList>,
    pub metrika_page_goals: TypedQuery<ProjectKey, PageGoalView>,
    pub direct_tracking: TypedQuery<DirectTrackingKey, ProductDirectTracking>,
    pub ecommerce_item: TypedQuery<ProductKey, EcommerceItemStatus>,
    pub published_content: TypedQuery<PublishedContentKey, ContentComparison>,
    pub message: TypedQuery<CompanyProductKey, ImplementationMessage>,
    pub message_logic: TypedQuery<CompanyProductKey, MessageLogic>,
    pub creative: TypedQuery<CompanyProductKey, CreativeView>,
    pub creative_materials: TypedQuery<CompanyProductKey, MaterialPlan>,
    pub evaluation_tools: TypedQuery<CompanyProductKey, EvaluationTools>,
    pub evaluation_data: TypedQuery<CompanyProductKey, EvaluationDataView>,
    pub approved_comparisons: TypedQuery<ApprovedComparisonsKey, Vec<EvalApprovedComparison>>,
    pub campaign_landings: TypedQuery<CampaignLandingsKey, EvalCampaignLandings>,
    pub search_report: TypedQuery<SearchReportKey, EvalSearchCurrent>,
    pub exact_direct_report: TypedQuery<ExactDirectReportKey, EvalExactDirectReport>,
    pub ecommerce_visits: TypedQuery<EcommerceVisitsKey, EcommerceVisitTotals>,
    pub forecast: TypedQuery<CompanyProductKey, CompanyForecast>,
    pub forecast_funnel: TypedQuery<CompanyProductKey, CompanyFunnel>,
    pub forecast_aladdin: TypedQuery<CompanyProductKey, CompanyAladdin>,
    pub forecast_learning: TypedQuery<ProductKey, ProductLearning>,
    pub campaign_forecasts: TypedQuery<CampaignForecastKey, CampaignForecasts>,
    /// Keep the shown plan while another priority is loading.
    pub content_plan: TypedQuery<ContentPlanKey, ContentPlan>,
    pub visualization: TypedQuery<VisualizationKey, PlanVisualization>,
    pub company_blog: TypedQuery<ProjectKey, CompanyBlog>,
    pub calendar: TypedQuery<CalendarKey, MarketingCalendar>,
    pub company_tools: TypedQuery<ProjectKey, CompanyTools>,
    /// Search, РСЯ and «Мастер кампаний» of a product.
    pub paid_tools: TypedQuery<ProductKey, ProductPaidTools>,
    pub vk_ads: TypedQuery<ProductKey, VkAds>,
    pub company_rsya: TypedQuery<ProjectKey, CompanyRsya>,
    pub company_search: TypedQuery<ProjectKey, CompanySearch>,
    pub company_launch: TypedQuery<AdGroupKey<()>, CompanyLaunch>,
    /// The params are the launch version, page and goal that the plan was made for.
    pub company_paid_plan: TypedQuery<AdGroupKey<String>, CompanyPlanView>,
    /// The params are the local ads and landing that the links are compared with.
    pub direct_ad_links: TypedQuery<AdGroupKey<String>, DirectAdLinkView>,
    pub direct_group_facts: TypedQuery<AdGroupKey<()>, DirectAdLinkView>,
    pub direct_launch_status: TypedQuery<DirectStatusKey, DirectLaunchView>,
}

/// What a Metrika save changed.
#[derive(Clone, Copy)]
pub enum MetrikaChange {
    Setting,
    Counter,
    PrimaryGoal,
}

impl ApiQueries {
    pub fn new(cache: QueryCache, origin: &str) -> Result<Self, ApiError> {
        let api = ApiClient::new(origin)?;
        let default = QueryPolicy::default();
        let me = TypedQuery::new(cache, QueryFamily::Me, QueryPolicy::me(), None, {
            let api = api.clone();
            move |_key| {
                let api = api.clone();
                async move { api.me().await }
            }
        });
        let gates = TypedQuery::new(cache, QueryFamily::Gates, QueryPolicy::gates(), None, {
            let api = api.clone();
            move |()| {
                let api = api.clone();
                async move { api.list_gates().await }
            }
        });
        let projects = TypedQuery::new(cache, QueryFamily::Projects, default, None, {
            let api = api.clone();
            move |key: ProjectsKey| {
                let api = api.clone();
                async move { api.list_projects(key.include_archived).await }
            }
        });
        let project = TypedQuery::new(
            cache,
            QueryFamily::Project,
            default,
            Some(|value: &Project| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_project(key.project_id).await }
                }
            },
        );
        let profile = TypedQuery::new(
            cache,
            QueryFamily::Profile,
            default,
            Some(|value: &ProjectProfile| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_profile(key.project_id).await }
                }
            },
        );
        let catalog = TypedQuery::new(cache, QueryFamily::Catalog, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_catalog(key.project_id).await }
            }
        });
        let sidebar = TypedQuery::new(cache, QueryFamily::Sidebar, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_sidebar(key.project_id).await }
            }
        });
        let gate_product_readiness =
            TypedQuery::new(cache, QueryFamily::GateProductReadiness, default, None, {
                let api = api.clone();
                move |key: GateProductReadinessKey| {
                    let api = api.clone();
                    async move {
                        api.get_gate_product_readiness(key.scope.project_id, key.params)
                            .await
                    }
                }
            });
        let selection = TypedQuery::new(cache, QueryFamily::ProductSelection, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_product_selection(key.project_id).await }
            }
        });
        let navigator = TypedQuery::new(cache, QueryFamily::Navigator, default, None, {
            let api = api.clone();
            move |key: NavigatorKey| {
                let api = api.clone();
                async move {
                    api.get_navigator(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let unit_economics = TypedQuery::new(cache, QueryFamily::UnitEconomics, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_unit_economics(key.project_id).await }
            }
        });
        let product_unit_economics = TypedQuery::new(
            cache,
            QueryFamily::ProductUnitEconomics,
            default,
            Some(|value: &ProductUnitEconomics| value.version),
            {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_unit_economics(key.project.project_id, key.product_id)
                            .await
                    }
                }
            },
        );
        let product_foundation =
            TypedQuery::new(cache, QueryFamily::ProductFoundation, default, None, {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_foundation(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let lifecycle = TypedQuery::new(cache, QueryFamily::Lifecycle, default, None, {
            let api = api.clone();
            move |key: LifecycleKey| {
                let api = api.clone();
                async move {
                    api.get_lifecycle(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let business = TypedQuery::new(cache, QueryFamily::Business, default, None, {
            let api = api.clone();
            move |key: BusinessKey| {
                let api = api.clone();
                async move {
                    api.get_business(
                        key.scope.project.project_id,
                        key.scope.product_id,
                        key.params.then_some(true),
                    )
                    .await
                }
            }
        });
        let report_baseline = TypedQuery::new(cache, QueryFamily::ReportBaseline, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    api.get_report_baseline(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let report_sections = TypedQuery::new(cache, QueryFamily::ReportSections, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    api.get_project_report(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let journal = TypedQuery::new(cache, QueryFamily::Journal, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_journal(key.project_id).await }
            }
        });
        let company_foundation =
            TypedQuery::new(cache, QueryFamily::CompanyFoundation, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_company_foundation(key.project_id).await }
                }
            });
        let starting_point_status =
            TypedQuery::new(cache, QueryFamily::StartingPointStatus, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_status(key.project_id).await }
                }
            });
        let goals = TypedQuery::new(cache, QueryFamily::Goals, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.list_goals(key.project_id).await }
            }
        });
        let economics = TypedQuery::new(
            cache,
            QueryFamily::Economics,
            default,
            Some(|value: &ProjectEconomics| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_economics(key.project_id).await }
                }
            },
        );
        let brand_purpose = TypedQuery::new(
            cache,
            QueryFamily::BrandPurpose,
            default,
            Some(|value: &BrandPurpose| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_brand_purpose(key.project_id).await }
                }
            },
        );
        let positioning = TypedQuery::new(
            cache,
            QueryFamily::Positioning,
            default,
            Some(|value: &CompanyPositioning| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_positioning(key.project_id).await }
                }
            },
        );
        let usp = TypedQuery::new(cache, QueryFamily::Usp, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_usp(key.project_id).await }
            }
        });
        let segments = TypedQuery::new(cache, QueryFamily::Segments, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.list_segments(key.project_id).await }
            }
        });
        let product_goal = TypedQuery::new(
            cache,
            QueryFamily::ProductGoal,
            default,
            Some(|value: &ProductGoal| value.version),
            {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_goal(key.project.project_id, key.product_id)
                            .await
                    }
                }
            },
        );
        let jtbd = TypedQuery::new(cache, QueryFamily::Jtbd, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move { api.list_jtbd(key.project.project_id, key.product_id).await }
            }
        });
        let product_segments = TypedQuery::new(
            cache,
            QueryFamily::ProductSegments,
            default,
            Some(|value: &ProductSegments| value.version),
            {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_segments(key.project.project_id, key.product_id)
                            .await
                    }
                }
            },
        );
        let product_positioning =
            TypedQuery::new(cache, QueryFamily::ProductPositioning, default, None, {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_positioning(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let product_description = TypedQuery::new(
            cache,
            QueryFamily::ProductDescription,
            default,
            Some(|value: &ProductDescription| value.version),
            {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_description(key.project.project_id, key.product_id)
                            .await
                    }
                }
            },
        );
        let product_usp = TypedQuery::new(cache, QueryFamily::ProductUsp, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move {
                    api.get_product_usp(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let offers = TypedQuery::new(cache, QueryFamily::Offers, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.list_offers(key.project_id).await }
            }
        });
        let product_offers = TypedQuery::new(cache, QueryFamily::ProductOffers, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move {
                    api.list_product_offers(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let project_product_offers =
            TypedQuery::new(cache, QueryFamily::ProjectProductOffers, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.list_project_product_offers(key.project_id).await }
                }
            });
        let company_keywords =
            TypedQuery::new(cache, QueryFamily::CompanyKeywords, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_keywords(key.project_id).await }
                }
            });
        let product_keywords =
            TypedQuery::new(cache, QueryFamily::ProductKeywords, default, None, {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_keywords(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let company_demand = TypedQuery::new(cache, QueryFamily::CompanyDemand, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_company_demand(key.project_id).await }
            }
        });
        let product_demand = TypedQuery::new(cache, QueryFamily::ProductDemand, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move {
                    api.get_product_demand(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let company_comparison =
            TypedQuery::new(cache, QueryFamily::CompanyComparison, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_company_comparison(key.project_id).await }
                }
            });
        let product_comparison =
            TypedQuery::new(cache, QueryFamily::ProductComparison, default, None, {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_comparison(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let target_audience = TypedQuery::new(cache, QueryFamily::TargetAudience, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_target_audience(key.project_id).await }
            }
        });
        let market = TypedQuery::new(cache, QueryFamily::Market, default, None, {
            let api = api.clone();
            move |key: MarketKey| {
                let api = api.clone();
                async move { api.get_market(key.project.project_id, key.product_id).await }
            }
        });
        let site_audit = TypedQuery::new(cache, QueryFamily::SiteAudit, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_site_audit(key.project_id).await }
            }
        });
        let page_semantic_sources =
            TypedQuery::new(cache, QueryFamily::PageSemanticSources, default, None, {
                let api = api.clone();
                move |key: PageSourcesKey| {
                    let api = api.clone();
                    async move {
                        let project = key.scope.project.project_id;
                        api.get_page_semantic_sources(project, &key.params).await
                    }
                }
            });
        let marketing_system = TypedQuery::new(
            cache,
            QueryFamily::MarketingSystem,
            default,
            Some(|value: &MarketingSystem| value.version),
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_marketing_system(key.project_id).await }
                }
            },
        );
        let passport_metrics =
            TypedQuery::new(cache, QueryFamily::PassportMetrics, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_passport_metrics(key.project_id).await }
                }
            });
        let yandex_sources = TypedQuery::new(cache, QueryFamily::YandexSources, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_yandex_sources(key.project_id).await }
            }
        });
        let direct_import = TypedQuery::new(cache, QueryFamily::DirectImport, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_direct_import(key.project_id).await }
            }
        });
        let webmaster_summary = TypedQuery::new(
            cache,
            QueryFamily::WebmasterSummary,
            QueryPolicy::provider_read(),
            None,
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_webmaster_summary(key.project_id).await }
                }
            },
        );
        let traffic_readiness =
            TypedQuery::new(cache, QueryFamily::TrafficReadiness, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_traffic_readiness(key.project_id).await }
                }
            });
        let company_page_traffic =
            TypedQuery::new(cache, QueryFamily::CompanyPageTraffic, default, None, {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_company_page_traffic(key.project_id).await }
                }
            });
        let step_guide =
            TypedQuery::new(cache, QueryFamily::StepGuide, QueryPolicy::guide(), None, {
                let api = api.clone();
                move |key: StepGuideKey| {
                    let api = api.clone();
                    async move {
                        let (service, step) = &key.params;
                        api.get_step_guide(service, step).await
                    }
                }
            });
        let product_traffic = TypedQuery::new(cache, QueryFamily::ProductTraffic, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move {
                    api.get_product_traffic(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let metrika_control_view =
            TypedQuery::new(cache, QueryFamily::MetrikaControlView, default, None, {
                let api = api.clone();
                move |key: ControlViewKey| {
                    let api = api.clone();
                    async move { api.get_metrika_control_view(key.scope.project_id).await }
                }
            });
        let metrika_goals = TypedQuery::new(
            cache,
            QueryFamily::MetrikaGoals,
            QueryPolicy::goal_list(),
            None,
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_metrika_goals(key.project_id).await }
                }
            },
        );
        let metrika_page_goals = TypedQuery::new(
            cache,
            QueryFamily::MetrikaPageGoals,
            QueryPolicy::provider_read(),
            None,
            {
                let api = api.clone();
                move |key: ProjectKey| {
                    let api = api.clone();
                    async move { api.get_page_goals(key.project_id).await }
                }
            },
        );
        let direct_tracking = TypedQuery::new(
            cache,
            QueryFamily::DirectTracking,
            QueryPolicy::provider_check(),
            None,
            {
                let api = api.clone();
                move |key: DirectTrackingKey| {
                    let api = api.clone();
                    async move {
                        let project = key.scope.project.project_id;
                        match (key.scope.product_id, key.params.company_page) {
                            (Some(product), _) => {
                                api.get_product_direct_tracking(project, product).await
                            }
                            (None, page) => {
                                api.get_company_page_tracking(project, &page.unwrap_or_default())
                                    .await
                            }
                        }
                    }
                }
            },
        );
        let ecommerce_item = TypedQuery::new(cache, QueryFamily::EcommerceItem, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move { api.get_item(key.project.project_id, key.product_id).await }
            }
        });
        let message = TypedQuery::new(cache, QueryFamily::Message, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    let project = key.project.project_id;
                    match key.product_id {
                        Some(product) => api.get_product_message(project, product).await,
                        None => api.get_company_message(project).await,
                    }
                }
            }
        });
        let message_logic = TypedQuery::new(cache, QueryFamily::MessageLogic, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    let project = key.project.project_id;
                    match key.product_id {
                        Some(product) => api.get_product_message_logic(project, product).await,
                        None => api.get_company_message_logic(project).await,
                    }
                }
            }
        });
        let creative = TypedQuery::new(cache, QueryFamily::Creative, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    let project = key.project.project_id;
                    match key.product_id {
                        Some(product) => api.get_product_creative(project, product).await,
                        None => api.get_company_creative(project).await,
                    }
                }
            }
        });
        let creative_materials =
            TypedQuery::new(cache, QueryFamily::CreativeMaterials, default, None, {
                let api = api.clone();
                move |key: CompanyProductKey| {
                    let api = api.clone();
                    async move {
                        let project = key.project.project_id;
                        match key.product_id {
                            Some(product) => api.get_product_materials(project, product).await,
                            None => api.get_company_materials(project).await,
                        }
                    }
                }
            });
        let evaluation_tools =
            TypedQuery::new(cache, QueryFamily::EvaluationTools, default, None, {
                let api = api.clone();
                move |key: CompanyProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_evaluation_tools(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let evaluation_data = TypedQuery::new(cache, QueryFamily::EvaluationData, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    api.get_evaluation_data(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let approved_comparisons =
            TypedQuery::new(cache, QueryFamily::ApprovedComparisons, default, None, {
                let api = api.clone();
                move |key: ApprovedComparisonsKey| {
                    let api = api.clone();
                    async move {
                        let (scope, params) = (key.scope, key.params);
                        api.get_approved_comparisons(
                            scope.project.project_id,
                            params.placement,
                            scope.product_id,
                            params.company_only.then_some(true),
                            params.version,
                            params.report,
                        )
                        .await
                    }
                }
            });
        let campaign_landings =
            TypedQuery::new(cache, QueryFamily::CampaignLandings, default, None, {
                let api = api.clone();
                move |key: CampaignLandingsKey| {
                    let api = api.clone();
                    async move {
                        let params = key.params;
                        api.get_campaign_landings(
                            key.scope.project_id,
                            params.campaign,
                            params.placement,
                            params.from_direct.then_some(true),
                        )
                        .await
                    }
                }
            });
        let search_report = TypedQuery::new(cache, QueryFamily::SearchReport, default, None, {
            let api = api.clone();
            move |key: SearchReportKey| {
                let api = api.clone();
                async move {
                    let (import, campaign) = key.params;
                    api.get_evaluation_search_report(
                        key.scope.project.project_id,
                        import,
                        key.scope.product_id,
                        campaign,
                    )
                    .await
                }
            }
        });
        let exact_direct_report = TypedQuery::new(
            cache,
            QueryFamily::ExactDirectReport,
            QueryPolicy::provider_check(),
            None,
            {
                let api = api.clone();
                move |key: ExactDirectReportKey| {
                    let api = api.clone();
                    async move {
                        let (scope, target) = (key.scope, key.params);
                        api.get_exact_direct_report(
                            scope.project.project_id,
                            target.report,
                            target.campaign,
                            scope.product_id,
                            target.placement,
                            &target.page_key,
                            target.start,
                            target.end,
                        )
                        .await
                    }
                }
            },
        );
        let ecommerce_visits = TypedQuery::new(
            cache,
            QueryFamily::EcommerceVisits,
            QueryPolicy::visits(),
            None,
            {
                let api = api.clone();
                move |key: EcommerceVisitsKey| {
                    let api = api.clone();
                    async move {
                        let (scope, shown) = (key.scope, key.params);
                        api.get_visits(
                            scope.project.project_id,
                            scope.product_id,
                            shown.start,
                            shown.end,
                            Some(shown.traffic),
                        )
                        .await
                    }
                }
            },
        );
        let forecast = TypedQuery::new(cache, QueryFamily::Forecast, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    let project = key.project.project_id;
                    match key.product_id {
                        Some(product) => api.get_product_forecast(project, product).await,
                        None => api.get_company_forecast(project).await,
                    }
                }
            }
        });
        let forecast_funnel = TypedQuery::new(cache, QueryFamily::ForecastFunnel, default, None, {
            let api = api.clone();
            move |key: CompanyProductKey| {
                let api = api.clone();
                async move {
                    let project = key.project.project_id;
                    match key.product_id {
                        Some(product) => api.get_product_funnel(project, product).await,
                        None => api.get_company_funnel(project).await,
                    }
                }
            }
        });
        let forecast_aladdin =
            TypedQuery::new(cache, QueryFamily::ForecastAladdin, default, None, {
                let api = api.clone();
                move |key: CompanyProductKey| {
                    let api = api.clone();
                    async move {
                        let project = key.project.project_id;
                        match key.product_id {
                            Some(product) => api.get_product_aladdin(project, product).await,
                            None => api.get_company_aladdin(project).await,
                        }
                    }
                }
            });
        let forecast_learning =
            TypedQuery::new(cache, QueryFamily::ForecastLearning, default, None, {
                let api = api.clone();
                move |key: ProductKey| {
                    let api = api.clone();
                    async move {
                        api.get_product_learning(key.project.project_id, key.product_id)
                            .await
                    }
                }
            });
        let campaign_forecasts =
            TypedQuery::new(cache, QueryFamily::CampaignForecasts, default, None, {
                let api = api.clone();
                move |key: CampaignForecastKey| {
                    let api = api.clone();
                    async move {
                        let scope = key.scope;
                        api.get_campaign_forecasts(
                            scope.project.project_id,
                            scope.product_id,
                            key.params,
                        )
                        .await
                    }
                }
            });
        let content_plan = TypedQuery::new(cache, QueryFamily::ContentPlan, default, None, {
            let api = api.clone();
            move |key: ContentPlanKey| {
                let api = api.clone();
                async move {
                    let project = key.scope.project.project_id;
                    let priority = Some(key.params);
                    match key.scope.product_id {
                        Some(product) => {
                            api.get_product_content_plan(project, product, priority)
                                .await
                        }
                        None => api.get_content_plan(project, priority).await,
                    }
                }
            }
        });
        let visualization = TypedQuery::new(cache, QueryFamily::Visualization, default, None, {
            let api = api.clone();
            move |key: VisualizationKey| {
                let api = api.clone();
                async move {
                    let project = key.scope.project.project_id;
                    let (priority, week) = (Some(key.params.0), key.params.1);
                    match key.scope.product_id {
                        Some(product) => {
                            api.get_product_plan_visualization(project, product, priority, week)
                                .await
                        }
                        None => api.get_plan_visualization(project, priority, week).await,
                    }
                }
            }
        });
        let company_blog = TypedQuery::new(cache, QueryFamily::CompanyBlog, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_company_blog(key.project_id).await }
            }
        });
        let company_tools = TypedQuery::new(cache, QueryFamily::CompanyTools, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_company_tools(key.project_id).await }
            }
        });
        let calendar = TypedQuery::new(cache, QueryFamily::Calendar, default, None, {
            let api = api.clone();
            move |key: CalendarKey| {
                let api = api.clone();
                async move {
                    let view = key.params;
                    let product = view
                        .product
                        .filter(|_| view.scope == CalendarScope::Product);
                    let tool = view.tool.as_deref().filter(|tool| !tool.is_empty());
                    let (scope, range) = (Some(view.scope), Some(view.range));
                    api.get_calendar(
                        key.scope.project_id,
                        scope,
                        product,
                        view.date.as_deref(),
                        range,
                        tool,
                    )
                    .await
                }
            }
        });
        let paid_tools = TypedQuery::new(cache, QueryFamily::PaidTools, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move {
                    api.get_product_paid_tools(key.project.project_id, key.product_id)
                        .await
                }
            }
        });
        let vk_ads = TypedQuery::new(cache, QueryFamily::VkAds, default, None, {
            let api = api.clone();
            move |key: ProductKey| {
                let api = api.clone();
                async move { api.get_vk_ads(key.project.project_id, key.product_id).await }
            }
        });
        let company_rsya = TypedQuery::new(cache, QueryFamily::CompanyRsya, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_company_rsya(key.project_id).await }
            }
        });
        let company_search = TypedQuery::new(cache, QueryFamily::CompanySearch, default, None, {
            let api = api.clone();
            move |key: ProjectKey| {
                let api = api.clone();
                async move { api.get_company_search(key.project_id).await }
            }
        });
        let company_launch = TypedQuery::new(
            cache,
            QueryFamily::CompanyLaunch,
            QueryPolicy::always_stale(),
            None,
            {
                let api = api.clone();
                move |key: AdGroupKey<()>| {
                    let api = api.clone();
                    async move {
                        api.get_company_launch(
                            key.scope.project.project_id,
                            key.group.placement,
                            key.group.id,
                        )
                        .await
                    }
                }
            },
        );
        let company_paid_plan =
            TypedQuery::new(cache, QueryFamily::CompanyPaidPlan, default, None, {
                let api = api.clone();
                move |key: AdGroupKey<String>| {
                    let api = api.clone();
                    async move {
                        api.get_company_plan(
                            key.scope.project.project_id,
                            key.group.placement,
                            key.group.id,
                        )
                        .await
                    }
                }
            });
        let direct_ad_links = TypedQuery::new(cache, QueryFamily::DirectAdLinks, default, None, {
            let api = api.clone();
            move |key: AdGroupKey<String>| {
                let api = api.clone();
                async move {
                    api.get_links(
                        key.scope.project.project_id,
                        key.group.placement,
                        key.group.id,
                        key.scope.product_id,
                        None,
                    )
                    .await
                }
            }
        });
        let direct_group_facts =
            TypedQuery::new(cache, QueryFamily::DirectGroupFacts, default, None, {
                let api = api.clone();
                move |key: AdGroupKey<()>| {
                    let api = api.clone();
                    async move {
                        api.get_links(
                            key.scope.project.project_id,
                            key.group.placement,
                            key.group.id,
                            key.scope.product_id,
                            None,
                        )
                        .await
                    }
                }
            });
        let direct_launch_status =
            TypedQuery::new(cache, QueryFamily::DirectLaunchStatus, default, None, {
                let api = api.clone();
                move |key: DirectStatusKey| {
                    let api = api.clone();
                    async move {
                        let project = key.project.project_id;
                        match key.owner {
                            DirectStatusOwner::Product(product) => {
                                api.product_direct_status(project, product, key.placement)
                                    .await
                            }
                            DirectStatusOwner::CompanyGroup(group) => {
                                api.company_direct_status(project, key.placement, group)
                                    .await
                            }
                        }
                    }
                }
            });
        let published_content = TypedQuery::new(
            cache,
            QueryFamily::PublishedContent,
            QueryPolicy::always_stale(),
            None,
            {
                let api = api.clone();
                move |key: PublishedContentKey| {
                    let api = api.clone();
                    async move {
                        let page = key
                            .product_id
                            .map_or_else(|| "catalog".to_owned(), |id| id.to_string());
                        api.get_comparison(key.project.project_id, &page).await
                    }
                }
            },
        );
        Ok(Self {
            cache,
            api,
            me,
            gates,
            projects,
            project,
            profile,
            catalog,
            sidebar,
            gate_product_readiness,
            selection,
            navigator,
            unit_economics,
            product_unit_economics,
            product_foundation,
            lifecycle,
            business,
            journal,
            report_baseline,
            report_sections,
            company_foundation,
            starting_point_status,
            goals,
            economics,
            brand_purpose,
            positioning,
            usp,
            segments,
            product_goal,
            jtbd,
            product_segments,
            product_positioning,
            product_description,
            product_usp,
            offers,
            product_offers,
            project_product_offers,
            company_keywords,
            product_keywords,
            company_demand,
            product_demand,
            company_comparison,
            product_comparison,
            target_audience,
            market,
            site_audit,
            page_semantic_sources,
            marketing_system,
            passport_metrics,
            yandex_sources,
            direct_import,
            webmaster_summary,
            traffic_readiness,
            company_page_traffic,
            step_guide,
            product_traffic,
            metrika_control_view,
            metrika_goals,
            metrika_page_goals,
            direct_tracking,
            ecommerce_item,
            published_content,
            message,
            message_logic,
            creative,
            creative_materials,
            evaluation_tools,
            evaluation_data,
            approved_comparisons,
            campaign_landings,
            search_report,
            exact_direct_report,
            ecommerce_visits,
            forecast,
            forecast_funnel,
            forecast_aladdin,
            forecast_learning,
            campaign_forecasts,
            content_plan,
            visualization,
            company_blog,
            calendar,
            company_tools,
            paid_tools,
            vk_ads,
            company_rsya,
            company_search,
            company_launch,
            company_paid_plan,
            direct_ad_links,
            direct_group_facts,
            direct_launch_status,
        })
    }

    pub fn api(&self) -> ApiClient {
        self.api.clone()
    }

    /// Apply a successful `/me`, login or registration only if its originating
    /// auth generation is still current. The route guard can use the result to
    /// avoid navigating on a stale auth response.
    pub fn accept_me(&self, epoch: AuthEpoch, me: Me) -> bool {
        if !self.cache.is_current(epoch) {
            return false;
        }
        let epoch = if self.cache.session_user_untracked() == Some(me.id) {
            epoch
        } else {
            self.cache.replace_session(Some(me.id))
        };
        if !self
            .me
            .cached(&epoch)
            .is_some_and(|record| record.error.is_none() && record.data.as_ref() == Some(&me))
        {
            self.me.set_saved(epoch, me);
        }
        true
    }

    /// Called by the auth flow after logout or confirmed loss of the session.
    pub fn clear_session(&self, epoch: AuthEpoch) -> bool {
        if !self.cache.is_current(epoch) {
            return false;
        }
        self.cache.replace_session(None);
        true
    }

    /// Handle an unauthenticated `/me` result without repeatedly resetting an
    /// already anonymous session and refetching the same unauthenticated query.
    pub fn reject_me(&self, epoch: AuthEpoch) -> bool {
        if !self.cache.is_current(epoch) {
            return false;
        }
        if self.cache.session_user_untracked().is_some() {
            self.cache.replace_session(None);
        }
        true
    }

    /// Gate 0's serial forms refresh the whole current project after a save
    /// attempt, including version conflicts.
    pub fn invalidate_project(&self, key: ProjectKey) {
        if self.cache.is_current(key.session.epoch) {
            self.cache
                .invalidate(&[Invalidation::Project(key.project_id)]);
        }
    }

    /// The answer of every company demand write is the whole block; the other
    /// blocks of the project (Gate 0 keywords, statuses) are read again.
    pub fn company_demand_saved(&self, key: ProjectKey, saved: CompanyDemand) {
        self.company_demand.set_saved(key, saved);
        if self.cache.is_current(key.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProjectExcept(
                key.project_id,
                &[QueryFamily::CompanyDemand],
            )]);
        }
    }

    /// The answer of every site audit write is the whole block; the Gate 0 catalog
    /// (category order and descriptions) and the statuses are read again.
    pub fn site_audit_saved(&self, key: ProjectKey, saved: SiteAudit) {
        self.site_audit.set_saved(key, saved);
        if self.cache.is_current(key.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProjectExcept(
                key.project_id,
                &[QueryFamily::SiteAudit],
            )]);
        }
    }

    /// The answer of every product demand write is the whole block; the other
    /// blocks of the project (Gate 0 keywords and JTBD, company demand) are read
    /// again.
    pub fn product_demand_saved(&self, key: ProductKey, saved: ProductDemand) {
        let project = key.project;
        self.product_demand.set_saved(key, saved);
        if self.cache.is_current(project.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProjectExcept(
                project.project_id,
                &[QueryFamily::ProductDemand],
            )]);
        }
    }

    /// Every write of the company comparison answers with the whole block. The
    /// demand block does not depend on it.
    pub fn company_comparison_saved(&self, key: ProjectKey, saved: CompanyComparison) {
        self.company_comparison.set_saved(key, saved);
        if self.cache.is_current(key.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProjectExcept(
                key.project_id,
                &[QueryFamily::CompanyComparison, QueryFamily::CompanyDemand],
            )]);
        }
    }

    /// Every write of the target audience answers with the whole block; Gate 0
    /// offers and the statuses are read again.
    pub fn target_audience_saved(&self, key: ProjectKey, saved: TargetAudience) {
        self.target_audience.set_saved(key, saved);
        if self.cache.is_current(key.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProjectExcept(
                key.project_id,
                &[QueryFamily::TargetAudience],
            )]);
        }
    }

    /// Every Yandex source action, including a refused one, refreshes the cards,
    /// the Direct import and the Webmaster summary.
    pub fn yandex_changed(&self, key: ProjectKey) {
        self.invalidate_families(key, &QueryFamily::YANDEX);
    }

    /// A saved Metrika value replaces the checklist. The company page checks follow
    /// the counter and the primary goal, the passport metrics the goal.
    pub fn metrika_saved(&self, key: ProjectKey, saved: TrafficReadiness, change: MetrikaChange) {
        self.traffic_readiness.set_saved(key, saved);
        match change {
            MetrikaChange::Setting => {}
            MetrikaChange::Counter => {
                self.invalidate_families(key, &[QueryFamily::CompanyPageTraffic]);
            }
            MetrikaChange::PrimaryGoal => self.invalidate_families(
                key,
                &[
                    QueryFamily::CompanyPageTraffic,
                    QueryFamily::PassportMetrics,
                ],
            ),
        }
    }

    /// A control view step replaces the view and refreshes the company page checks,
    /// which take a confirmed view as their counter evidence.
    pub fn control_view_changed(&self, key: ControlViewKey, view: MetrikaControlView) {
        let project = key.scope;
        self.metrika_control_view.set_saved(key, view);
        self.invalidate_families(project, &[QueryFamily::CompanyPageTraffic]);
    }

    /// After creating page goals, including partial failures.
    /// The page goals themselves have been read by then.
    pub fn page_goals_changed(&self, key: ProjectKey) {
        self.invalidate_families(key, &[QueryFamily::MetrikaGoals]);
    }

    /// After a company recrawl batch, also a refused one.
    pub fn traffic_changed(&self, key: ProjectKey) {
        self.invalidate_families(key, &QueryFamily::TRAFFIC);
    }

    /// A passport fetch replaces the metrics; one of Webmaster also moves the
    /// evaluation and every product's index evidence. The sidebar is not refreshed.
    pub fn passport_fetched(&self, key: ProjectKey, saved: PassportMetrics, source: YandexSource) {
        self.passport_metrics.set_saved(key, saved);
        if source == YandexSource::Webmaster {
            self.invalidate_families(
                key,
                &[&QueryFamily::EVALUATION[..], &[QueryFamily::ProductTraffic]].concat(),
            );
        }
    }

    fn invalidate_families(&self, key: ProjectKey, families: &[QueryFamily]) {
        if self.cache.is_current(key.session.epoch) {
            let effects: Vec<_> = families
                .iter()
                .map(|family| Invalidation::ProjectFamily(key.project_id, *family))
                .collect();
            self.cache.invalidate(&effects);
        }
    }

    /// A quick or added task: the journal with it, and the reports that read it.
    pub fn journal_created(&self, key: ProjectKey, created: JournalCreated) {
        self.journal_saved(key, created.journal);
    }

    /// Every journal write answers with the whole journal; the company's and the
    /// products' report sections read it.
    pub fn journal_saved(&self, key: ProjectKey, saved: Journal) {
        self.journal.set_saved(key, saved);
        self.report_changed(key);
    }

    /// A captured checkpoint, also when nothing had changed; the history of the
    /// reports lists it.
    pub fn report_captured(&self, key: CompanyProductKey, captured: ReportCapture) {
        self.report_baseline.set_saved(key, captured.baseline);
        self.report_changed(key.project);
    }

    /// A write that only the report sections of every scope show, such as a
    /// change linked to a campaign forecast.
    pub fn report_changed(&self, key: ProjectKey) {
        self.cache.mutation_succeeded(
            key.session.epoch,
            &[Invalidation::ProjectFamily(
                key.project_id,
                QueryFamily::ReportSections,
            )],
        );
    }

    /// The product goal save's cache update. Only a new version refreshes the
    /// data computed from it: forecasts (the company's use product budgets),
    /// unit economics and this product's report. The sidebar is not refreshed.
    pub fn product_goal_saved(&self, key: ProductKey, saved: ProductGoal, changed: bool) {
        self.product_goal.set_saved(key, saved);
        if !changed || !self.cache.is_current(key.project.session.epoch) {
            return;
        }
        let (project, product) = (key.project.project_id, key.product_id);
        let mut effects = vec![
            Invalidation::ProjectFamily(project, QueryFamily::UnitEconomics),
            Invalidation::ProductFamily(project, product, QueryFamily::ProductUnitEconomics),
            Invalidation::ProductFamily(project, product, QueryFamily::ReportBaseline),
            Invalidation::ProductFamily(project, product, QueryFamily::ReportSections),
        ];
        effects.extend(
            QueryFamily::FORECAST
                .map(|family| Invalidation::CompanyAndProductFamily(project, product, family)),
        );
        self.cache.invalidate(&effects);
    }

    /// A market assessment save: the forecasts are limited by it.
    pub fn market_saved(&self, key: MarketKey, saved: MarketView) {
        self.forecast_source_saved(key, |queries, key| queries.market.set_saved(key, saved));
    }

    /// A lifecycle research save: the forecasts and the message logic of every
    /// scope use it.
    pub fn lifecycle_saved(&self, key: LifecycleKey, saved: LifecycleView) {
        let project = key.project;
        self.lifecycle.set_saved(key, saved);
        self.families_changed(
            project,
            &[&QueryFamily::FORECAST[..], &[QueryFamily::MessageLogic]].concat(),
        );
    }

    /// «Применить вариант» and «Выбрать»: the plan of the same scope shows the
    /// chosen message.
    pub fn message_saved(&self, key: CompanyProductKey, saved: ImplementationMessage) {
        self.message.set_saved(key, saved);
        self.scope_changed(key, &QueryFamily::PLAN, &[]);
    }

    /// An approved creative also moves the message block with its logic.
    pub fn creative_saved(&self, key: CompanyProductKey, saved: CreativeView) {
        self.creative.set_saved(key, saved);
        let message = [QueryFamily::Message, QueryFamily::MessageLogic];
        self.scope_changed(key, &[&message[..], &QueryFamily::PLAN].concat(), &[]);
    }

    pub fn material_saved(&self, key: CompanyProductKey, saved: MaterialPlan) {
        self.creative_materials.set_saved(key, saved);
        self.plan_changed(key);
    }

    /// Every change of a plan answers 204: it is read again at all priorities,
    /// with its visualization, materials and the calendar.
    pub fn plan_changed(&self, key: CompanyProductKey) {
        self.scope_changed(key, &QueryFamily::PLAN, &[QueryFamily::Calendar]);
    }

    /// The company's plan counts and places the articles.
    pub fn blog_saved(&self, key: ProjectKey, saved: CompanyBlog) {
        self.company_blog.set_saved(key, saved);
        self.article_dated(key);
    }

    /// «День активности» of a blog article. The calendar is not read.
    pub fn article_dated(&self, project: ProjectKey) {
        let company = CompanyProductKey {
            project,
            product_id: None,
        };
        self.scope_changed(company, &QueryFamily::PLAN, &[]);
    }

    /// Every change of the calendar, whose events appear in the plans of all scopes.
    pub fn calendar_changed(&self, project: ProjectKey) {
        self.families_changed(
            project,
            &[
                &QueryFamily::FORECAST[..],
                &[
                    QueryFamily::Calendar,
                    QueryFamily::Visualization,
                    QueryFamily::CreativeMaterials,
                    QueryFamily::Journal,
                ],
            ]
            .concat(),
        );
    }

    /// Every Search and РСЯ save answers with all of the product's tools; the
    /// product's visualization places their campaigns.
    pub fn paid_tools_saved(&self, key: ProductKey, saved: ProductPaidTools) {
        self.paid_tools.set_saved(key, saved);
        let scope = CompanyProductKey {
            project: key.project,
            product_id: Some(key.product_id),
        };
        self.scope_changed(scope, &[QueryFamily::Visualization], &[]);
    }

    /// «Мастер кампаний» is not placed in the visualization.
    pub fn master_saved(&self, key: ProductKey, saved: ProductPaidTools) {
        self.paid_tools.set_saved(key, saved);
        self.families_changed(key.project, &[]);
    }

    pub fn vk_saved(&self, key: ProductKey, saved: VkAds) {
        self.vk_ads.set_saved(key, saved);
        self.families_changed(key.project, &[]);
    }

    pub fn company_rsya_saved(&self, key: ProjectKey, saved: CompanyRsya) {
        self.company_rsya.set_saved(key, saved);
        self.families_changed(key, &[]);
    }

    pub fn company_search_saved(&self, key: ProjectKey, saved: CompanySearch) {
        self.company_search.set_saved(key, saved);
        self.families_changed(key, &[]);
    }

    pub fn company_launch_saved(&self, key: AdGroupKey<()>, saved: CompanyLaunch) {
        let project = key.scope.project;
        self.company_launch.set_saved(key, saved);
        self.families_changed(project, &[]);
    }

    /// An approved budget is compared with the campaigns that Direct has.
    pub fn company_plan_approved(&self, key: AdGroupKey<String>, saved: CompanyPlanView) {
        let (scope, group) = (key.scope, key.group);
        self.company_paid_plan.set_saved(key, saved);
        self.ad_group_changed(scope, group, QueryFamily::DirectLaunchStatus);
    }

    /// A linked ad, or the links read from Direct anew.
    pub fn ad_links_saved(&self, key: AdGroupKey<String>, saved: DirectAdLinkView) {
        let (scope, group) = (key.scope, key.group);
        self.direct_ad_links.set_saved(key, saved);
        self.ad_group_changed(scope, group, QueryFamily::DirectGroupFacts);
    }

    /// The facts of the linked groups read from Direct anew.
    pub fn group_facts_read(&self, key: AdGroupKey<()>, saved: DirectAdLinkView) {
        let (scope, group) = (key.scope, key.group);
        self.direct_group_facts.set_saved(key, saved);
        self.ad_group_changed(scope, group, QueryFamily::DirectAdLinks);
    }

    fn ad_group_changed(&self, scope: CompanyProductKey, group: AdGroup, family: QueryFamily) {
        let project = scope.project.project_id;
        self.cache.mutation_succeeded(
            scope.project.session.epoch,
            &[Invalidation::AdGroupFamily(
                project,
                scope.product_id,
                group,
                family,
            )],
        );
    }

    fn families_changed(&self, key: ProjectKey, families: &[QueryFamily]) {
        let effects: Vec<_> = families
            .iter()
            .map(|family| Invalidation::ProjectFamily(key.project_id, *family))
            .collect();
        self.cache.mutation_succeeded(key.session.epoch, &effects);
    }

    /// `own` of this scope only, `shared` of the whole project.
    fn scope_changed(&self, key: CompanyProductKey, own: &[QueryFamily], shared: &[QueryFamily]) {
        let project = key.project.project_id;
        let own = own
            .iter()
            .map(|family| Invalidation::ScopeFamily(project, key.product_id, *family));
        let shared = shared
            .iter()
            .map(|family| Invalidation::ProjectFamily(project, *family));
        let effects: Vec<_> = own.chain(shared).collect();
        self.cache
            .mutation_succeeded(key.project.session.epoch, &effects);
    }

    fn forecast_source_saved(
        &self,
        key: CompanyProductKey,
        save: impl FnOnce(&Self, CompanyProductKey),
    ) {
        let project = key.project;
        save(self, key);
        self.families_changed(project, &QueryFamily::FORECAST);
    }

    /// The Unit Economics save's exact cache update and dependent invalidation
    /// including the global sidebar refresh.
    pub fn unit_economics_saved(&self, key: ProductKey, saved: ProductUnitEconomics) {
        self.product_unit_economics.set_saved(key, saved);
        let project = key.project.project_id;
        let mut effects = vec![
            Invalidation::ProjectFamily(project, QueryFamily::UnitEconomics),
            Invalidation::ProductFamily(project, key.product_id, QueryFamily::ProductGoal),
            Invalidation::ProductFamily(project, key.product_id, QueryFamily::PaidTools),
        ];
        effects.extend(
            [&QueryFamily::EVALUATION[..], &QueryFamily::FORECAST]
                .concat()
                .into_iter()
                .map(|family| Invalidation::ProjectFamily(project, family)),
        );
        self.cache
            .mutation_succeeded(key.project.session.epoch, &effects);
    }

    /// A refused import is listed only in history. Refresh the sidebar explicitly.
    pub fn evaluation_imported(&self, key: ProjectKey, result: &EvalImportResult) {
        let mut families = QueryFamily::EVALUATION.to_vec();
        if result.import_id.is_some() && result.failure.is_none() {
            families.extend(QueryFamily::FORECAST);
            families.extend([QueryFamily::Sidebar, QueryFamily::Navigator]);
        }
        self.invalidate_families(key, &families);
    }

    /// A removed import, a journal entry or a campaign's plan link.
    pub fn evaluation_changed(&self, key: ProjectKey) {
        self.invalidate_families(key, &QueryFamily::EVALUATION);
    }

    /// «Подтвердить» of an approved plan.
    pub fn approved_plan_linked(&self, key: ProjectKey) {
        self.families_changed(key, &QueryFamily::EVALUATION);
    }

    /// A confirmed landing decides which leads belong to a page.
    pub fn campaign_landing_saved(&self, key: CampaignLandingsKey, saved: EvalCampaignLandings) {
        let project = key.scope;
        self.campaign_landings.set_saved(key, saved);
        self.families_changed(project, &[QueryFamily::Business]);
    }

    /// A saved lead with its orders: the evaluation, the forecasts and the
    /// lifecycle facts, which the message logic shows.
    pub fn business_saved(&self, key: ProjectKey) {
        self.families_changed(
            key,
            &[
                &QueryFamily::EVALUATION[..],
                &QueryFamily::FORECAST,
                &[
                    QueryFamily::Lifecycle,
                    QueryFamily::MessageLogic,
                    QueryFamily::PassportMetrics,
                ],
            ]
            .concat(),
        );
    }

    /// The period's profit is confirmed.
    pub fn business_closed(&self, key: ProjectKey) {
        self.families_changed(key, &[QueryFamily::Business, QueryFamily::PassportMetrics]);
    }

    /// A refused lead or profit: someone else may have changed the records.
    pub fn business_refused(&self, key: ProjectKey) {
        self.invalidate_families(key, &[QueryFamily::Business, QueryFamily::PassportMetrics]);
    }

    /// The product's items on its counter; the visits are counted by them.
    /// `Save` refreshes the sidebar.
    pub fn ecommerce_item_saved(&self, key: ProductKey, saved: EcommerceItemStatus) {
        self.ecommerce_item.set_saved(key, saved);
        if self.cache.is_current(key.project.session.epoch) {
            self.cache.invalidate(&[Invalidation::ProductFamily(
                key.project.project_id,
                key.product_id,
                QueryFamily::EcommerceVisits,
            )]);
        }
    }

    /// A forecast period: the recommendations, their confirmations, the campaign
    /// locks and the learning loop follow it. The company's budget sums the
    /// products', so a product's period refreshes all of the company's reads; the
    /// funnel of the same scope is not read again.
    pub fn forecast_period_saved(&self, key: CompanyProductKey, saved: CompanyForecast) {
        self.forecast.set_saved(key, saved);
        let project = key.project.project_id;
        let mut effects = vec![
            Invalidation::ScopeFamily(project, key.product_id, QueryFamily::ForecastAladdin),
            Invalidation::ScopeFamily(project, key.product_id, QueryFamily::CampaignForecasts),
        ];
        if let Some(product) = key.product_id {
            effects.push(Invalidation::ProductFamily(
                project,
                product,
                QueryFamily::ForecastLearning,
            ));
            effects.extend(
                QueryFamily::FORECAST
                    .map(|family| Invalidation::ScopeFamily(project, None, family)),
            );
        }
        self.cache
            .mutation_succeeded(key.project.session.epoch, &effects);
    }

    /// «Подтвердить» and «Сброс подтверждений» answer with the whole block.
    pub fn forecast_aladdin_saved(&self, key: CompanyProductKey, saved: CompanyAladdin) {
        self.forecast_aladdin.set_saved(key, saved);
        self.scope_changed(key, &[], &[]);
    }

    /// Every step of the learning loop answers with the whole loop.
    pub fn forecast_learning_saved(&self, key: ProductKey, saved: ProductLearning) {
        self.forecast_learning.set_saved(key, saved);
        self.families_changed(key.project, &[]);
    }

    /// A locked campaign forecast: the locks of this scope at every picked campaign.
    pub fn campaign_forecast_locked(&self, key: CompanyProductKey) {
        self.scope_changed(key, &[QueryFamily::CampaignForecasts], &[]);
    }
}

/// One context initialized by App from its configured API origin. The local
/// storage handle can also be accessed from Leptos contexts requiring Send/Sync.
pub type ApiQueryContext = StoredValue<Result<ApiQueries, ApiError>, LocalStorage>;
pub fn use_api_queries() -> Result<ApiQueries, ApiError> {
    expect_context::<ApiQueryContext>().get_value()
}
