use utoipa::OpenApi;

use crate::error::{ErrorBody, ErrorDetail};
use crate::routes::{
    audience, auth, brand, comparison, demand, foundation, gates, goals, health, jtbd, keywords,
    legal_protection, marketing, offers, positioning, product_comparison, product_demand,
    product_description, product_foundation, product_goal, product_offers, product_selection,
    product_strategy, product_traffic, projects, segments, site_audit, site_images, spreadsheet,
    starting_point as sp, traffic_readiness, unit_economics, usp,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "GURU API", version = "0.1.0", description = "GURU marketing operating system API. Session cookie auth."),
    paths(
        health::healthz, health::readyz,
        gates::list_gates,
        auth::register, auth::login, auth::logout, auth::me,
        projects::list_projects, projects::create_project, projects::get_project, projects::update_project,
        sp::get_profile, sp::save_profile, sp::get_catalog, sp::get_status,
        sp::create_category, sp::rename_category, sp::delete_category,
        sp::create_product, sp::update_product, sp::delete_product,
        goals::list_goals, goals::create_goal, goals::update_goal, goals::make_primary, goals::archive_goal,
        goals::restore_goal, goals::get_economics, goals::save_economics,
        brand::get_brand_purpose, brand::save_brand_purpose,
        positioning::get_positioning, positioning::save_positioning,
        usp::get_usp, usp::save_usp, usp::archive_usp,
        offers::list_offers, offers::create_offer, offers::update_offer,
        keywords::get_keywords, keywords::generate_keywords, keywords::add_keyword, keywords::update_keyword,
        keywords::confirm_keyword, keywords::delete_keyword, keywords::import_keywords,
        keywords::get_product_keywords, keywords::generate_product_keywords, keywords::add_product_keyword,
        keywords::import_product_keywords, keywords::set_keyword_owner,
        marketing::get_marketing_system, marketing::save_marketing_system, foundation::get_company_foundation,
        demand::get_company_demand, demand::set_company_demand_metric, demand::add_company_demand_keyword, product_demand::get_product_demand, product_demand::set_product_demand_metric, product_demand::add_product_demand_phrase, product_demand::rename_product_demand_phrase, product_demand::remove_product_demand_phrase, product_demand::set_product_demand_assignment, product_demand::set_product_demand_relevance, product_comparison::get_product_comparison, product_comparison::add_product_competitor, product_comparison::update_product_competitor, product_comparison::delete_product_competitor, product_comparison::set_product_competitor_found, product_comparison::finish_product_phrase, product_comparison::set_product_phrase_selected, product_comparison::set_product_own_answer, unit_economics::get_unit_economics, unit_economics::get_product_unit_economics, unit_economics::save_product_unit_economics, traffic_readiness::get_traffic_readiness, traffic_readiness::set_service_step, traffic_readiness::run_site_check, traffic_readiness::get_step_guide, traffic_readiness::set_metrika_fields, traffic_readiness::set_vk_fields, product_traffic::get_product_traffic, product_traffic::set_product_step, product_traffic::set_product_route, product_traffic::set_product_outcome, product_traffic::set_product_event, product_traffic::set_product_yandex_review, product_traffic::set_product_yandex_values, legal_protection::set_legal_scope, legal_protection::set_legal_step, legal_protection::run_legal_check,
        demand::remove_company_demand_keyword, demand::import_company_demand, spreadsheet::spreadsheet_rows, site_images::upload_site_image, site_images::get_site_image,
        comparison::get_company_comparison, comparison::add_company_competitor, comparison::update_company_competitor,
        comparison::remove_company_competitor, comparison::set_company_competitor_found, comparison::set_company_search_phrase,
        comparison::finish_company_search,
        audience::get_target_audience, audience::add_audience_segment, audience::update_audience_segment,
        audience::duplicate_audience_segment, audience::remove_audience_segment, audience::link_audience_segment,
        audience::approve_audience_offer,
        site_audit::get_site_audit, site_audit::set_site_audit_decision, site_audit::set_site_audit_page_needed,
        site_audit::set_site_audit_field, site_audit::add_site_audit_case, site_audit::update_site_audit_case,
        site_audit::remove_site_audit_case, site_audit::set_site_audit_category_description,
        site_audit::move_site_audit_category, site_audit::approve_site_audit_cookie, site_audit::set_site_audit_links, site_audit::approve_site_audit_links,
        site_audit::set_site_tilda_codes, site_audit::set_page_semantics, site_audit::analyze_page_semantics, site_audit::preview_page_semantics_import, site_audit::import_page_semantics, site_audit::add_landing_page, site_audit::add_product_page, site_audit::set_product_page_field, site_audit::set_product_page_decision, site_audit::add_product_page_photos, site_audit::remove_product_page_photo, site_audit::set_product_page_main_photo, site_audit::add_product_page_condition, site_audit::set_product_page_condition, site_audit::remove_product_page_condition, site_audit::copy_product_page_block, site_audit::add_service_page, site_audit::set_service_page_needed, site_audit::set_service_page_field, site_audit::set_product_card_decision, site_audit::remove_landing_page, site_audit::rename_landing_page, site_audit::set_landing_page_needed, site_audit::set_landing_page_field, site_audit::add_category_page, site_audit::remove_category_page, site_audit::rename_category_page,
        site_audit::set_category_page_needed, site_audit::set_category_page_field, site_audit::edit_category_page_links,
        site_audit::move_category_product,
        jtbd::list_jtbd, jtbd::create_jtbd, jtbd::update_jtbd, jtbd::delete_jtbd,
        product_strategy::get_product_segments, product_strategy::save_product_segments,
        product_strategy::get_product_positioning, product_strategy::save_product_positioning, product_strategy::delete_product_positioning,
        product_strategy::get_product_usp, product_strategy::save_product_usp, product_strategy::delete_product_usp,
        product_offers::list_product_offers, product_offers::list_project_product_offers, product_offers::create_product_offer,
        product_offers::update_product_offer, product_offers::delete_product_offer,
        product_description::get_product_description, product_description::save_product_description,
        product_description::approve_product_description,
        product_goal::get_product_goal, product_goal::save_product_goal, product_foundation::get_product_foundation,
        product_selection::get_product_selection, product_selection::save_product_selection,
        segments::list_segments, segments::create_segment, segments::update_segment, segments::make_segment_primary,
        segments::archive_segment, segments::restore_segment,
    ),
    components(schemas(
        ErrorBody, ErrorDetail,
        guru_domain::GateDefinition, guru_domain::GateSlug,
        auth::RegisterRequest, auth::LoginRequest, auth::Me,
        projects::Project, projects::ProjectLifecycle, projects::CreateProjectRequest, projects::UpdateProjectRequest,
        sp::ProjectProfile, sp::SaveProfileRequest, sp::Catalog, sp::Category, sp::Product,
        sp::CategoryRequest, sp::ProductRequest, sp::Continuum, sp::BlockStatus, sp::GateBlock, sp::ProductBlockStatus, sp::StartingPointStatus,
        goals::GoalMetric, goals::CompanyGoal, goals::CompanyGoals, goals::GoalRequest, goals::ProjectEconomics,
        goals::EconomicsRequest, brand::BrandPurpose, brand::BrandPurposeRequest,
        positioning::CompanyPositioning, positioning::PositioningRequest,
        usp::CompanyUsp, usp::UspVariant, usp::UspState, usp::UspRequest,
        offers::CompanyOffer, offers::OfferRequest,
        keywords::Keyword, keywords::KeywordOverlap, keywords::KeywordOwnerRequest, keywords::KeywordFoundation, keywords::KeywordRequest, keywords::ImportRow,
        keywords::ImportMode, keywords::ImportRequest, keywords::ImportResult,
        marketing::ToolStatus, marketing::InfraItem, marketing::ChannelItem, marketing::RowSource, foundation::CompanyFoundation, demand::CompanyDemand, demand::DemandRow, product_demand::ProductDemand, product_demand::ProductDemandPhrase, product_demand::ProductDemandSource, product_demand::ProductDemandJtbd, product_demand::ProductDemandTotal, product_demand::ProductDemandSelection, product_demand::ProductDemandMetricInput, product_demand::ProductDemandPhraseInput, product_demand::ProductDemandRenameInput, product_demand::ProductDemandKeyInput, product_demand::ProductDemandAssignmentInput, product_demand::ProductDemandRelevanceInput, guru_domain::product_demand::Benchmark, guru_domain::product_demand::Level, product_comparison::ProductComparison, product_comparison::ProductComparisonCounts, product_comparison::ProductComparisonJtbd, product_comparison::ProductComparisonPhrase, product_comparison::ProductCompetitor, product_comparison::ProductComparisonOwn, product_comparison::ProductCriterion, product_comparison::ProductCriterionField, product_comparison::ProductComparisonKnown, product_comparison::ProductCompetitorInput, product_comparison::ProductCompetitorAdded, product_comparison::ProductCriterionText, product_comparison::ProductCompetitorField, product_comparison::ProductCompetitorPatch, product_comparison::ProductFoundInput, product_comparison::ProductPhraseInput, product_comparison::ProductSelectedInput, guru_domain::product_comparison::Kind, guru_domain::product_comparison::Source, guru_domain::product_comparison::Answer, guru_domain::product_comparison::Summary, traffic_readiness::TrafficReadiness, traffic_readiness::TrafficService, traffic_readiness::ServiceSection, traffic_readiness::ServiceStep, traffic_readiness::ServiceGuidePart, traffic_readiness::ServiceLink, traffic_readiness::ServiceGroup, traffic_readiness::ServiceStepInput, traffic_readiness::DomainService, traffic_readiness::ServiceSubsection, traffic_readiness::StepGuide, guru_domain::metrika_company::Fields, guru_domain::metrika_company::Field, guru_domain::metrika_company::YesNo, guru_domain::metrika_company::FilterMode, guru_domain::metrika_company::CounterCheck, guru_domain::vk_company::Fields, guru_domain::vk_company::Field, guru_domain::vk_company::CatalogUse, product_traffic::ProductTrafficReadiness, product_traffic::ProductService, product_traffic::ProductSection, product_traffic::ProductStep, product_traffic::ProductTechnical, product_traffic::ProductLink, product_traffic::ProductOutcome, product_traffic::ProductStepInput, product_traffic::ProductRouteInput, product_traffic::ProductOutcomeInput, product_traffic::ProductEventInput, product_traffic::ProductYandexGroup, product_traffic::ProductYandexService, product_traffic::ProductYandexStep, product_traffic::ProductYandexReview, product_traffic::ProductYandexReviewInput, product_traffic::ProductYandexValuesInput, guru_domain::product_yandex::Indexed, guru_domain::product_yandex::Review, guru_domain::product_yandex::Status, guru_domain::product_traffic::Route, guru_domain::product_traffic::Outcome, guru_domain::product_traffic::Extra, legal_protection::LegalService, legal_protection::LegalSection, legal_protection::LegalStep, legal_protection::LegalStepKind, legal_protection::LegalRequirement, legal_protection::LegalPageView, legal_protection::LegalPageCheckView, legal_protection::LegalScopeInput, legal_protection::LegalStepInput, guru_domain::legal_protection::Jurisdiction, guru_domain::legal_protection::Marker, guru_domain::legal_protection::PageState, guru_domain::traffic_services::Review, traffic_readiness::SiteCheckEntry, guru_domain::site_check::Observation, guru_domain::site_check::Certificate, guru_domain::site_check::UrlCertificate, guru_domain::site_check::Hop, guru_domain::site_check::Chain, guru_domain::site_check::Issue, guru_domain::site_check::Limits, guru_domain::site_check::Verdict, guru_domain::site_check::FailureCode, guru_domain::traffic_services::ServiceStatus, guru_domain::traffic_services::StepState, guru_domain::traffic_services::StepResult, unit_economics::UnitEconomics, unit_economics::UnitEconomicsDirection, unit_economics::UnitEconomicsProduct, unit_economics::UnitPlan, unit_economics::ProductUnitEconomics, guru_domain::unit_economics::Model, guru_domain::unit_economics::Material, guru_domain::unit_economics::Labor, guru_domain::unit_economics::Budget, guru_domain::unit_economics::BaseMaterial, guru_domain::unit_economics::Work, guru_domain::unit_economics::ExtraMaterial, guru_domain::unit_economics::Individual, guru_domain::unit_economics::Product, guru_domain::unit_economics::Pricing, guru_domain::unit_economics::Calc, guru_domain::unit_economics::MaterialResult, guru_domain::unit_economics::RowResult, guru_domain::unit_economics::PriceStatus, guru_domain::unit_economics::Status, guru_domain::unit_economics::Issue, guru_domain::unit_economics::IssueCode, guru_domain::unit_economics::Published, demand::DemandTotal, demand::DemandUnmatched, demand::DemandImport, demand::DemandMetricInput, demand::DemandKeywordInput, demand::DemandRemoveInput, demand::DemandImportInput, spreadsheet::SpreadsheetRows, site_images::UploadedImage, guru_domain::demand::Metric, guru_domain::demand::SkipReason, comparison::CompanyComparison, comparison::ComparisonPhrase, comparison::ComparisonCompetitor, comparison::ComparisonOwn, comparison::CompetitorAddInput, comparison::AddOutcome, comparison::CompetitorAdded, comparison::CompetitorUpdateInput, comparison::FoundInput, comparison::PhraseInput, comparison::FinishInput, guru_domain::comparison::Kind, guru_domain::comparison::Relevance, guru_domain::comparison::Field, guru_domain::comparison::Counts, audience::TargetAudience, audience::AudienceSource, audience::AudienceSegment, audience::AudienceOffer, audience::OfferVersion, audience::AudienceAddInput, audience::AudienceUpdateInput, audience::AudienceLinkInput, audience::AudienceApproveInput, guru_domain::audience::AudienceField, guru_domain::audience::OfferWording, site_audit::SiteAudit, site_audit::SiteAuditCard, site_audit::HomeAudit, site_audit::HomeCategory, site_audit::HomeSectionState, site_audit::HubAudit, site_audit::HubSectionState, site_audit::HubLink, site_audit::CategoriesAudit, site_audit::BlogAudit, site_audit::GenericPageAudit, site_audit::GenericSectionState, site_audit::LegalNotice, site_audit::LegalNoticeRule, site_audit::DeliveryAudit, site_audit::DeliveryAssessment, site_audit::DeliveryDocument, guru_domain::site_audit_delivery::Message, guru_domain::site_audit_delivery::Target, site_audit::CookieAudit, site_audit::HeaderAudit, site_audit::HeaderEntry, site_audit::HeaderChild, site_audit::FooterAudit, site_audit::FooterItem, site_audit::FooterLegalCard, site_audit::LandingAudit, site_audit::ProductPageAudit, site_audit::ProductPageSectionState, site_audit::ProductPageCrumb, site_audit::ProductPageSource, site_audit::ProductPhotosInput, site_audit::ProductPhotoInput, site_audit::ProductPageCopyInput, guru_domain::site_product_page::Condition, guru_domain::site_product_page::CopyBlock, guru_domain::site_product_page::Section, site_audit::ServicePageAudit, guru_domain::site_product_page::CardKind, site_audit::TildaBlock, site_audit::TildaInput, site_audit::PageSemantics, site_audit::SemanticKeyword, site_audit::SemanticsInput, site_audit::SemanticsPageInput, site_audit::SemanticsFile, site_audit::SemanticsPreview, site_audit::SemanticsImportMode, site_audit::SemanticsImport, guru_domain::site_audit_semantics::Metrics, guru_domain::site_audit::CtaChoice, guru_domain::site_audit::CtaRole, site_audit::LandingPageAudit, guru_domain::site_audit_footer::Reason, guru_domain::site_audit_footer::Group, guru_domain::site_audit_footer::SectionPage, site_audit::CookieAnswer, guru_domain::site_audit_cookie::Mode, guru_domain::site_audit_cookie::Zone, guru_domain::site_audit_cookie::T972, guru_domain::site_audit_cookie::Category, guru_domain::site_audit_cookie::Message, guru_domain::site_audit_cookie::Document, guru_domain::site_audit_cookie::DocumentKind, site_audit::BlogSectionState, guru_domain::site_audit_blog::BlogSection, guru_domain::site_audit_blog::BlogOptions, guru_domain::site_audit_blog::FeedMethod, site_audit::CategoryPageAudit, site_audit::CategorySectionState, site_audit::CategoryProduct, site_audit::CategoryPageNameInput, site_audit::CategoryLinkInput, site_audit::ProductMoveInput, guru_domain::site_audit_categories::CategorySection, guru_domain::site_audit_categories::UrlIssue, site_audit::SiteAuditLinksInput, guru_domain::site_audit::HubSection, guru_domain::site_audit::LinkSource, guru_domain::site_audit::LinkGroup, site_audit::SiteAuditDecisionInput, site_audit::SiteAuditNeededInput, site_audit::SiteAuditFieldInput, site_audit::SiteAuditCaseInput, site_audit::CategoryDescriptionInput, site_audit::CategoryMoveInput, site_audit::MoveDirection, guru_domain::site_audit::AuditCard, guru_domain::site_audit::Decision, guru_domain::site_audit::PageNeeded, guru_domain::site_audit::HomeSection, guru_domain::site_audit::Case, guru_domain::site_audit::CaseField, foundation::FoundationValue, foundation::FoundationGoal, foundation::FoundationSegment, foundation::FoundationOffer, marketing::MarketingSystem,
        marketing::InfraInput, marketing::ChannelInput, marketing::MarketingSystemRequest,
        marketing::PlatformState, marketing::PlatformInput, marketing::PageIntent, guru_domain::intent::Intent, guru_domain::intent::ManualIntent, marketing::LegalModel, marketing::LegalQuestion, marketing::LegalRow,
        marketing::CustomPage, marketing::PageGroup, marketing::PageType, marketing::LegalAnswers, marketing::DataBasis,
        marketing::Audience, marketing::SaleType, marketing::ContractKind, marketing::SiteFunctions, marketing::RulesPlacement,
        jtbd::ProductJtbd, jtbd::JtbdRequest,
        product_strategy::ProductSegments, product_strategy::ProductSegmentsRequest, product_strategy::ProductPositioning,
        product_offers::ProductOffer, product_offers::ProductOfferRequest,
        product_description::ProductDescription, product_description::ProductDescriptionRequest,
        product_goal::ProductGoal, product_goal::ProductGoalRequest, product_goal::ProductGoalDetail, product_goal::ProductGoalPlan, product_goal::GoalWeek, product_goal::GoalPlanError, guru_domain::product_goal::Metric, guru_domain::product_goal::Mode, guru_domain::product_goal::Field, guru_domain::product_goal::Problem, guru_domain::product_goal::Missing,
        product_foundation::ProductFoundation, product_foundation::FoundationJtbd, product_foundation::FoundationProductSegment, product_foundation::FoundationIntent, product_foundation::FoundationProductOffer, product_foundation::FoundationPositioning, product_selection::ProductSelection,
        marketing::Decision, marketing::LegalLabel, marketing::LegalPage, marketing::Question,
        segments::CompanySegment, segments::CompanySegments, segments::SegmentRequest,
    )),
    tags((name = "health"), (name = "gates"), (name = "auth"), (name = "projects"), (name = "starting-point"), (name = "analytics"), (name = "traffic-readiness"), (name = "files")),
)]
struct ApiDoc;

/// The OpenAPI document (served to Swagger UI at `/openapi.json`).
pub(crate) fn openapi() -> utoipa::openapi::OpenApi {
    ApiDoc::openapi()
}

/// The OpenAPI document as pretty JSON (source for `packages/api-client`).
pub fn openapi_json() -> String {
    openapi().to_pretty_json().expect("openapi serializes")
}
