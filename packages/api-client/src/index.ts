// Typed client for the GURU API. Types in ./schema.d.ts are generated from the Rust OpenAPI
// document (`pnpm gen` at the repo root). Never edit schema.d.ts by hand.
import createClient from "openapi-fetch";
import type { components, paths } from "./schema";

export type { components, paths };
export type Schemas = components["schemas"];
export type Project = Schemas["Project"];
export type GateDefinition = Schemas["GateDefinition"];
export type GateSlug = Schemas["GateSlug"];
export type RowSource = Schemas["RowSource"];
export type CompanyFoundation = Schemas["CompanyFoundation"];
export type Me = Schemas["Me"];
export type ErrorBody = Schemas["ErrorBody"];
export type ProjectProfile = Schemas["ProjectProfile"];
export type Catalog = Schemas["Catalog"];
export type Category = Schemas["Category"];
export type Product = Schemas["Product"];
export type Continuum = Schemas["Continuum"];
export type BlockStatus = Schemas["BlockStatus"];
export type StartingPointStatus = Schemas["StartingPointStatus"];
export type SidebarGate = Schemas["SidebarGate"];
export type SidebarStep = Schemas["SidebarStep"];
export type CompanyGoal = Schemas["CompanyGoal"];
export type CompanyGoals = Schemas["CompanyGoals"];
export type GoalMetric = Schemas["GoalMetric"];
export type ProjectEconomics = Schemas["ProjectEconomics"];
export type BrandPurpose = Schemas["BrandPurpose"];
export type CompanyPositioning = Schemas["CompanyPositioning"];
export type CompanyUsp = Schemas["CompanyUsp"];
export type CompanyOffer = Schemas["CompanyOffer"];
export type Keyword = Schemas["Keyword"];
export type KeywordFoundation = Schemas["KeywordFoundation"];
export type MarketingSystem = Schemas["MarketingSystem"];
export type ToolStatus = Schemas["ToolStatus"];
export type LegalAnswers = Schemas["LegalAnswers"];
export type LegalModel = Schemas["LegalModel"];
export type CompanyDemand = Schemas["CompanyDemand"];
export type DemandMetric = Schemas["Metric"];
export type CompanyComparison = Schemas["CompanyComparison"];
export type ComparisonPhrase = Schemas["ComparisonPhrase"];
export type ComparisonCompetitor = Schemas["ComparisonCompetitor"];
export type CompetitorKind = Schemas["Kind"];
export type PhraseRelevance = Schemas["Relevance"];
export type CompetitorField = Schemas["Field"];
export type TargetAudience = Schemas["TargetAudience"];
export type AudienceSegment = Schemas["AudienceSegment"];
export type AudienceOffer = Schemas["AudienceOffer"];
export type OfferVersion = Schemas["OfferVersion"];
export type AudienceField = Schemas["AudienceField"];
export type OfferWording = Schemas["OfferWording"];
export type SiteAudit = Schemas["SiteAudit"];
export type SiteAuditCard = Schemas["SiteAuditCard"];
export type HomeAudit = Schemas["HomeAudit"];
export type HomeCategory = Schemas["HomeCategory"];
export type HomeSection = Schemas["HomeSection"];
export type AuditCard = Schemas["AuditCard"];
export type SiteDecision = Schemas["Decision"];
export type PageNeeded = Schemas["PageNeeded"];
export type SiteCase = Schemas["Case"];
export type CaseField = Schemas["CaseField"];
export type HubAudit = Schemas["HubAudit"];
export type HubSection = Schemas["HubSection"];
export type HubLink = Schemas["HubLink"];
export type LinkSource = Schemas["LinkSource"];
export type LinkGroup = Schemas["LinkGroup"];
export type CategoriesAudit = Schemas["CategoriesAudit"];
export type CategoryPageAudit = Schemas["CategoryPageAudit"];
export type CategorySection = Schemas["CategorySection"];
export type CategoryProduct = Schemas["CategoryProduct"];
export type BlogAudit = Schemas["BlogAudit"];
export type BlogSection = Schemas["BlogSection"];
export type GenericPageAudit = Schemas["GenericPageAudit"];
export type DeliveryAudit = Schemas["DeliveryAudit"];
export type CookieAudit = Schemas["CookieAudit"];
export type HeaderAudit = Schemas["HeaderAudit"];
export type FooterAudit = Schemas["FooterAudit"];
export type LandingAudit = Schemas["LandingAudit"];
export type CtaChoice = Schemas["CtaChoice"];
export type TildaBlock = Schemas["TildaBlock"];
export type PageSemantics = Schemas["PageSemantics"];
export type SemanticMetrics = Schemas["SemanticMetrics"];
export type SemanticsPreview = Schemas["SemanticsPreview"];
export type LandingPageAudit = Schemas["LandingPageAudit"];
export type ProductPageAudit = Schemas["ProductPageAudit"];
export type ProductPageSection = Schemas["ProductPageSection"];
export type DeliveryCondition = Schemas["DeliveryCondition"];
export type ServicePageAudit = Schemas["ServicePageAudit"];
export type ProductDemand = Schemas["ProductDemand"];
export type ProductDemandPhrase = Schemas["ProductDemandPhrase"];
export type ProductDemandJtbd = Schemas["ProductDemandJtbd"];
export type ProductComparison = Schemas["ProductComparison"];
export type ProductComparisonPhrase = Schemas["ProductComparisonPhrase"];
export type ProductCompetitor = Schemas["ProductCompetitor"];
export type ProductCompetitorKind = Schemas["ProductCompetitorKind"];
export type ProductCriterion = Schemas["ProductCriterion"];
export type ProductCriterionAnswer = Schemas["ProductCriterionAnswer"];
export type ProductComparisonOwn = Schemas["ProductComparisonOwn"];
export type ProductCompetitorPatch = Schemas["ProductCompetitorPatch"];
export type ProductCardKind = Schemas["ProductCardKind"];
export type TrafficReadiness = Schemas["TrafficReadiness"];
export type TrafficService = Schemas["TrafficService"];
export type TrafficServiceStep = Schemas["ServiceStep"];
export type TrafficServiceLink = Schemas["ServiceLink"];
export type TrafficServiceStatus = Schemas["ServiceStatus"];
export type TrafficStepState = Schemas["StepState"];
export type TrafficStepResult = Schemas["StepResult"];
export type TrafficStepReview = Schemas["Review"];
export type TrafficServiceSection = Schemas["ServiceSection"];
export type TrafficStepGuide = Schemas["StepGuide"];
export type MetrikaFields = Schemas["MetrikaFields"];
export type MetrikaField = Schemas["MetrikaField"];
export type VkFields = Schemas["VkFields"];
export type VkField = Schemas["VkField"];
export type WebmasterService = Schemas["WebmasterService"];
export type WebmasterSection = Schemas["WebmasterSection"];
export type WebmasterStep = Schemas["WebmasterStep"];
export type WebmasterPage = Schemas["WebmasterPage"];
export type ProductTrafficReadiness = Schemas["ProductTrafficReadiness"];
export type ProductTrafficService = Schemas["ProductService"];
export type ProductTrafficStep = Schemas["ProductStep"];
export type ProductTrafficRoute = Schemas["Route"];
export type ProductTrafficOutcome = Schemas["Outcome"];
export type ProductYandexGroup = Schemas["ProductYandexGroup"];
export type ProductYandexService = Schemas["ProductYandexService"];
export type ProductYandexStep = Schemas["ProductYandexStep"];
export type ProductYandexStatus = Schemas["ProductYandexStatus"];
export type ProductYandexIndexed = Schemas["ProductIndexed"];
export type PassportMetrics = Schemas["PassportMetrics"];
export type PassportSources = Schemas["PassportSources"];
export type PassportScope = Schemas["PassportScope"];
export type ImplementationMessage = Schemas["ImplementationMessage"];
export type MessageStageView = Schemas["MessageStageView"];
export type MessageStage = Schemas["MessageStage"];
export type CompanyTools = Schemas["CompanyTools"];
export type ImplementationToolView = Schemas["ImplementationToolView"];
export type ImplementationToolStatus = Schemas["ImplementationToolStatus"];
export type CompanyBlog = Schemas["CompanyBlog"];
export type BlogArticle = Schemas["BlogArticle"];
export type BlogBlock = Schemas["BlogBlock"];
export type BlogProduct = Schemas["BlogProduct"];
export type BlogEdit = Schemas["BlogEdit"];
export type BlogArticleField = Schemas["BlogArticleField"];
export type BlogBlockKind = Schemas["BlogBlockKind"];
export type BlogBlockField = Schemas["BlogBlockField"];
export type BlogFaqItem = Schemas["BlogFaqItem"];
export type BlogFaqPart = Schemas["BlogFaqPart"];
export type BlogMoveDirection = Schemas["BlogMoveDirection"];
export type BlogNode = Schemas["BlogNode"];
export type BlogNodeKind = Schemas["BlogNodeKind"];
export type BlogSpan = Schemas["BlogSpan"];
export type ImplementationToolGroup = Schemas["ImplementationToolGroup"];
export type ImplementationToolGroupView = Schemas["ImplementationToolGroupView"];
export type ContentPlan = Schemas["ContentPlan"];
export type PlanPeriodView = Schemas["PlanPeriodView"];
export type PlanTopicView = Schemas["PlanTopicView"];
export type PlanRowView = Schemas["PlanRowView"];
export type PlanActivityView = Schemas["PlanActivityView"];
export type PlanDirectionView = Schemas["PlanDirectionView"];
export type PlanDockView = Schemas["PlanDockView"];
export type PlanPeriodUnit = Schemas["PlanPeriodUnit"];
export type PlanPriority = Schemas["PlanPriority"];
export type PlanBaseFormat = Schemas["PlanBaseFormat"];
export type PlanBaseAd = Schemas["PlanBaseAd"];
export type PlanRow = Schemas["PlanRow"];
export type PlanActivityKind = Schemas["PlanActivityKind"];
export type PlanTopic = Schemas["PlanTopic"];
export type PlanPlatform = Schemas["PlanPlatform"];
export type PlanVolumeLine = Schemas["PlanVolumeLine"];
export type PlanVolumeText = Schemas["PlanVolumeText"];
export type PlanProgress = Schemas["PlanProgress"];
export type PlanProgressLine = Schemas["PlanProgressLine"];
export type MessageLabel = Schemas["MessageLabel"];
export type PassportPeriodKey = Schemas["PassportPeriodKey"];
export type PassportPeriodLength = Schemas["PassportPeriodLength"];
export type PassportTiming = Schemas["PassportTiming"];
export type PassportRange = Schemas["PassportRange"];
export type PassportMetricRow = Schemas["PassportMetricRow"];
export type ProductYandexResult = Schemas["ProductReviewResult"];
export type LegalService = Schemas["LegalService"];
export type LegalSection = Schemas["LegalSection"];
export type LegalStep = Schemas["LegalStep"];
export type LegalJurisdiction = Schemas["Jurisdiction"];
export type LegalMarker = Schemas["Marker"];
export type LegalPageState = Schemas["PageState"];
export type DomainService = Schemas["DomainService"];
export type SiteCheckObservation = Schemas["SiteCheckObservation"];
export type SiteCheckVerdict = Schemas["SiteCheckVerdict"];
export type SiteCheckCertificate = Schemas["SiteCheckCertificate"];
export type ProductUnitEconomics = Schemas["ProductUnitEconomics"];
export type UnitBaseMaterial = Schemas["UnitBaseMaterial"];
export type UnitBudget = Schemas["UnitBudget"];
export type UnitCalculation = Schemas["UnitCalculation"];
export type UnitEconomics = Schemas["UnitEconomics"];
export type UnitEconomicsDirection = Schemas["UnitEconomicsDirection"];
export type UnitEconomicsProduct = Schemas["UnitEconomicsProduct"];
export type UnitExtraMaterial = Schemas["UnitExtraMaterial"];
export type UnitIndividual = Schemas["UnitIndividual"];
export type UnitIssue = Schemas["UnitIssue"];
export type UnitIssueCode = Schemas["UnitIssueCode"];
export type UnitLabor = Schemas["UnitLabor"];
export type UnitMaterial = Schemas["UnitMaterial"];
export type UnitMaterialResult = Schemas["UnitMaterialResult"];
export type UnitModel = Schemas["UnitModel"];
export type UnitPlan = Schemas["UnitPlan"];
export type UnitPriceStatus = Schemas["UnitPriceStatus"];
export type UnitPricing = Schemas["UnitPricing"];
export type UnitProduct = Schemas["UnitProduct"];
export type UnitPublished = Schemas["UnitPublished"];
export type UnitRowResult = Schemas["UnitRowResult"];
export type UnitStatus = Schemas["UnitStatus"];
export type UnitWork = Schemas["UnitWork"];
export type Intent = Schemas["Intent"];
export type ManualIntent = Schemas["ManualIntent"];
export type PageIntent = Schemas["PageIntent"];
export type CustomPage = Schemas["CustomPage"];
export type Question = Schemas["Question"];
export type ProductJtbd = Schemas["ProductJtbd"];
export type ProductSegments = Schemas["ProductSegments"];
export type ProductPositioning = Schemas["ProductPositioning"];
export type ProductOffer = Schemas["ProductOffer"];
export type ProductDescription = Schemas["ProductDescription"];
export type ProductGoal = Schemas["ProductGoal"];
export type ProductGoalMetric = Schemas["ProductGoalMetric"];
export type ProductGoalMode = Schemas["ProductGoalMode"];
export type ProductFoundation = Schemas["ProductFoundation"];
export type ProductSelection = Schemas["ProductSelection"];
export type UspVariant = Schemas["UspVariant"];
export type CompanySegment = Schemas["CompanySegment"];
export type Journal = Schemas["Journal"];
export type JournalCreated = Schemas["JournalCreated"];
export type JournalExportRow = Schemas["JournalExportRow"];
export type JournalField = Schemas["JournalField"];
export type JournalSection = Schemas["JournalSection"];
export type JournalSectionView = Schemas["JournalSectionView"];
export type JournalStats = Schemas["JournalStats"];
export type JournalStatus = Schemas["JournalStatus"];
export type JournalTask = Schemas["JournalTask"];

export function createApiClient(baseUrl: string) {
  // Resolve fetch at call time so tests can stub globalThis.fetch.
  return createClient<paths>({ baseUrl, credentials: "include", fetch: (req) => globalThis.fetch(req) });
}

export type ApiClient = ReturnType<typeof createApiClient>;

/** Error thrown by `unwrap` with the API's error body. */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    public readonly body: ErrorBody | undefined,
  ) {
    super(body?.error.message ?? `HTTP ${status}`);
    this.name = "ApiError";
  }

  get code(): string | undefined {
    return this.body?.error.code;
  }
}

/** Turn an openapi-fetch result into data or a thrown ApiError. */
export async function unwrap<T>(promise: Promise<{ data?: T; error?: unknown; response: Response }>): Promise<T> {
  const { data, error, response } = await promise;
  if (!response.ok) {
    throw new ApiError(response.status, error as ErrorBody | undefined);
  }
  return data as T;
}
