#!/usr/bin/env python3
"""Generate the initial GURU Rust wire contracts and typed client methods.

The authoritative input is the checked-in Utoipa OpenAPI 3.1 document. This
small generator deliberately rejects unsupported constructs in its selected
operation closure, rather than silently emitting an untyped response.
"""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = ROOT / "packages/api-client/openapi.json"
MODELS = ROOT / "crates/contracts/src/generated.rs"
OPERATIONS = ROOT / "crates/api-client/src/operations.rs"
SELECTED = {
    "login", "logout", "me", "register", "list_gates", "list_projects",
    "create_project", "get_project", "update_project", "get_catalog",
    "create_category", "rename_category", "delete_category", "create_product",
    "update_product", "delete_product", "get_product_selection",
    "save_product_selection", "get_product_unit_economics",
    "save_product_unit_economics", "get_sidebar", "get_gate_product_readiness", "get_unit_economics",
    "get_profile", "save_profile", "get_navigator",
    "get_product_foundation", "get_lifecycle", "get_business",
    "get_journal", "add_journal_task", "export_gate", "export_project",
    "get_status", "get_company_foundation", "list_goals", "create_goal",
    "update_goal", "archive_goal", "make_primary", "restore_goal",
    "get_economics", "save_economics", "get_brand_purpose", "save_brand_purpose",
    "get_positioning", "save_positioning", "get_usp", "save_usp", "archive_usp",
    "list_segments", "create_segment", "update_segment", "archive_segment",
    "make_segment_primary", "restore_segment",
    "get_product_goal", "save_product_goal", "list_jtbd", "create_jtbd",
    "update_jtbd", "delete_jtbd", "get_product_segments", "save_product_segments",
    "get_product_positioning", "save_product_positioning", "delete_product_positioning",
    "get_product_description", "save_product_description", "approve_product_description",
    "get_product_usp", "save_product_usp", "delete_product_usp",
    "list_offers", "create_offer", "update_offer", "list_product_offers",
    "list_project_product_offers", "create_product_offer", "update_product_offer", "delete_product_offer",
    "get_keywords", "add_keyword", "generate_keywords", "import_keywords",
    "update_keyword", "confirm_keyword", "delete_keyword", "get_product_keywords",
    "add_product_keyword", "generate_product_keywords", "import_product_keywords", "set_keyword_owner",
    "get_company_demand", "set_company_wordstat", "set_company_demand_metric",
    "add_company_demand_keyword", "remove_company_demand_keyword", "import_company_demand",
    "get_product_demand", "set_product_wordstat", "set_product_demand_metric",
    "add_product_demand_phrase", "rename_product_demand_phrase",
    "move_product_demand_phrase_to_candidates", "set_product_demand_assignment",
    "set_product_demand_relevance", "add_product_demand_phrase_to_page",
    "set_product_demand_not_relevant", "remove_product_demand_phrase_from_page",
    "import_product_demand", "add_card_candidate", "generate_card_candidates",
    "import_card_candidates",
    "get_company_comparison", "add_company_competitor", "update_company_competitor",
    "remove_company_competitor", "finish_company_search", "set_company_competitor_found",
    "set_company_search_phrase", "get_product_comparison", "add_product_competitor",
    "delete_product_competitor", "update_product_competitor", "set_product_competitor_found",
    "finish_product_phrase", "set_product_own_answer", "set_product_phrase_selected",
    "get_target_audience", "add_audience_segment", "update_audience_segment",
    "approve_audience_offer", "duplicate_audience_segment", "link_audience_segment",
    "remove_audience_segment", "save_lifecycle", "get_market", "save_market",
    "get_site_audit", "set_product_card_decision", "add_product_page", "add_product_page_condition",
    "set_product_page_condition", "remove_product_page_condition", "copy_product_page_block",
    "set_product_page_field", "add_product_page_photos", "set_product_page_main_photo",
    "remove_product_page_photo", "set_product_page_decision", "add_service_page",
    "set_service_page_field", "set_service_page_needed", "set_page_semantics",
    "analyze_page_semantics", "import_page_semantics", "preview_page_semantics_import",
    "pick_page_semantic", "get_page_semantic_sources",
    "set_site_audit_decision", "set_site_audit_page_needed", "set_site_audit_field",
    "add_site_audit_case", "update_site_audit_case", "remove_site_audit_case",
    "set_site_audit_links", "approve_site_audit_links",
    "set_site_audit_category_description", "move_site_audit_category", "move_category_product",
    "add_category_page", "remove_category_page", "rename_category_page",
    "set_category_page_needed", "set_category_page_field", "edit_category_page_links",
    "add_landing_page", "remove_landing_page", "rename_landing_page",
    "set_landing_page_needed", "set_landing_page_field",
    "approve_site_audit_cookie", "set_site_tilda_codes", "upload_site_image",
    "spreadsheet_rows", "get_marketing_system", "save_marketing_system",
    "get_passport_metrics", "fetch_passport_metrics", "set_passport_period",
    "get_yandex_sources", "connect_yandex_source", "discover_yandex_resource",
    "bind_yandex_resource", "check_yandex_access", "disconnect_yandex_source",
    "set_direct_advertiser", "get_direct_import", "start_direct_import",
    "get_webmaster_summary",
    "get_item", "confirm_item", "verify_items", "get_product_traffic", "set_product_event",
    "set_product_outcome", "set_product_route", "set_product_step",
    "get_product_direct_tracking", "run_product_direct_utm_check",
    "set_product_yandex_goal", "set_product_yandex_values", "run_product_webmaster_check",
    "act_on_product_webmaster_recrawl", "set_product_yandex_review",
    "get_traffic_readiness", "get_company_page_traffic", "check_company_page_traffic",
    "get_company_page_tracking", "run_legal_check", "set_legal_scope", "set_legal_step",
    "set_metrika_fields", "get_metrika_control_view", "act_on_metrika_control_view",
    "get_metrika_goals", "get_page_goals", "act_page_goal", "set_metrika_primary_goal",
    "get_comparison", "check_comparison", "set_service_layout", "set_service_step",
    "set_step_field", "run_site_check", "set_vk_fields", "run_webmaster_audit",
    "run_webmaster_pages", "act_on_company_webmaster_recrawl", "set_webmaster_step",
    "get_step_guide",
    "get_company_message", "set_company_message_variant", "set_company_message_choice",
    "get_company_message_logic", "get_company_creative", "approve_company_creative",
    "get_product_message", "set_product_message_variant", "set_product_message_choice",
    "get_product_message_logic", "get_product_creative", "approve_product_creative",
    "get_content_plan", "set_plan_base", "set_plan_period", "set_plan_tool_dock",
    "add_plan_activity", "set_plan_activity_date", "delete_plan_activity",
    "bind_company_activity_creative", "set_plan_article_date", "get_company_materials",
    "save_company_material", "get_plan_visualization", "get_product_content_plan",
    "set_product_plan_base", "set_product_plan_period", "add_product_plan_activity",
    "set_product_plan_activity_date", "delete_product_plan_activity",
    "bind_product_activity_creative", "get_product_materials", "save_product_material",
    "get_product_plan_visualization", "get_company_blog", "add_blog_article",
    "edit_blog_article", "get_calendar", "add_calendar_event", "edit_calendar_event",
    "act_on_calendar_event", "set_calendar_note", "set_calendar_plan",
    "get_company_tools", "set_company_tool_service",
    "get_company_forecast", "set_company_forecast_period", "get_company_funnel",
    "get_company_aladdin", "confirm_company_recommendation", "reset_company_confirmations",
    "get_product_forecast", "set_product_forecast_period", "get_product_funnel",
    "get_product_aladdin", "confirm_product_recommendation", "reset_product_confirmations",
    "get_campaign_forecasts", "lock_campaign_forecast", "get_product_learning",
    "lock_product_forecast", "close_learning_cycle", "add_learning_journal",
    "get_evaluation_tools", "get_evaluation_data", "get_approved_comparisons",
    "get_exact_direct_report", "get_evaluation_search_report",
    "preview_evaluation_import", "commit_evaluation_import", "delete_evaluation_import",
    "add_evaluation_iteration", "update_evaluation_iteration", "delete_evaluation_iteration",
    "set_evaluation_plan_link", "get_campaign_landings", "confirm_campaign_landing",
    "save_business", "close_business", "get_visits",
    "get_company_launch", "save_company_launch", "company_direct_status",
    "get_company_plan", "approve_company_plan", "get_company_rsya",
    "create_company_rsya_group", "update_company_rsya_group", "get_company_search",
    "create_company_search_group", "update_company_search_group", "get_links",
    "save_link", "product_direct_status", "set_master_field", "set_master_segment",
    "get_product_paid_tools", "set_rsya_check", "set_rsya_field", "add_rsya_group",
    "edit_rsya_group", "delete_rsya_group", "duplicate_rsya_group",
    "set_rsya_group_fixed", "add_rsya_placement", "edit_rsya_placement",
    "delete_rsya_placement", "approve_rsya_plan", "get_rsya_plan_version",
    "set_search_check", "set_search_exclusion", "set_search_field", "add_search_group",
    "edit_search_group", "delete_search_group", "duplicate_search_group",
    "set_search_group_fixed", "set_search_group_phrase", "set_search_plan_period",
    "approve_search_plan", "get_search_plan_version", "set_search_segment",
    "get_vk_ads", "add_vk_creative", "edit_vk_creative", "delete_vk_creative",
    "set_vk_field", "set_vk_launch", "set_vk_plan", "set_vk_stage_status",
    "set_vk_target_field", "set_vk_target_segment",
    "get_project_report", "export_report_csv", "get_report_baseline",
    "capture_report_baseline", "link_forecast_change", "set_journal_field",
    "set_journal_status", "move_journal_task", "delete_journal_task",
    "export_journal_csv", "get_site_image", "healthz", "readyz",
}
# These types are re-exported from the exact production DTOs. Their backend
# serde behavior admits old backup values, aliases and semantic defaults not
# expressed by the OpenAPI schema alone.
SHARED = {
    "UnitBaseMaterial": "BaseMaterial", "UnitBudget": "Budget",
    "UnitExtraMaterial": "ExtraMaterial", "UnitIndividual": "Individual",
    "UnitLabor": "Labor", "UnitMaterial": "Material", "UnitModel": "Model",
    "UnitPricing": "Pricing", "UnitProduct": "Product", "UnitWork": "Work",
}
# Confirmed backend #[serde(default)] fields. Other optional non-null fields
# require an explicit mapping before generation can continue.
DEFAULT_FIELDS = {
    ("Case", "title"),
    ("Case", "result"),
    ("Case", "category"),
    ("ProductRequest", "additional_category_ids"), ("ProductSelection", "uncategorized"),
    ("BusinessLead", "closed_without_sale"), ("BusinessLead", "record_kind"),
    ("BusinessOrder", "items"), ("BusinessOrder", "items_complete"),
    ("JournalTaskInput", "task"), ("ProductGoalRequest", "mode"),
    ("ProductDemandRelevanceInput", "not_relevant"),
    ("ProductCompetitorInput", "without_landing"),
    ("ProductCompetitorInput", "title"),
    ("ProductCompetitorInput", "reviews"),
    ("ProductCompetitorInput", "rating"),
    ("ProductCompetitorInput", "product"),
    ("ProductCompetitorInput", "price"),
    ("ProductCompetitorInput", "name"),
    ("ProductCompetitorInput", "landing_url"),
    ("ProductCompetitorInput", "image"),
    ("ProductCompetitorInput", "description"),
    ("ProductCompetitorInput", "ctas"),
    ("CompetitorUpdateInput", "value"),
    ("CompetitorAddInput", "title"),
    ("CompetitorAddInput", "name"),
    ("AudienceApproveInput", "reason"),
    ("AuxiliaryReport", "retained"),
    ("CustomPage", "name"),
    ("CustomPage", "page_type"),
    ("CustomPage", "url"),
    ("ManualIntent", "secondary"),
    ("PassportPeriodInput", "value"),
    # Omitted by the server when a scope has no page-level sources.
    ("PassportScope", "source_coverage"),
    # Omitted by the server when every campaign was read.
    ("ProductDirectTracking", "omissions"),
    ("PlatformInput", "categories"),
    ("PlatformInput", "fixed"),
    ("PlatformInput", "intents"),
    ("PlatformInput", "legal"),
    ("PlatformInput", "pages"),
    ("PlatformInput", "products"),
    ("CalendarEventInput", "checked"),
    ("CalendarEventInput", "details"),
    ("CalendarEventInput", "format"),
    ("CalendarEventInput", "geography"),
    ("CalendarEventInput", "preparation"),
    ("CalendarEventInput", "product_ids"),
    ("CalendarEventInput", "source"),
    ("CalendarEventInput", "tool"),
    ("CalendarEventInput", "yearly"),
    ("CalendarPlanInput", "campaign"),
    ("CalendarPlanInput", "preparation"),
    ("MaterialInput", "bind_existing"),
    # Omitted by the server when empty or false.
    ("MarketingCalendar", "creative_material_ids"),
    ("MarketingCalendar", "plan_activity_ids"),
    ("PlanActivityView", "creative_stale"),
    ("PlanCalendarDay", "prepared_ads"),
    ("PlanCalendarDay", "publications"),
    ("PlanCalendarPublication", "creative_material"),
    ("ForecastPeriodInput", "value"),
    ("LearningCloseInput", "changed"),
    ("LearningLockInput", "decision_plan"),
    ("LearningJournalInput", "bounce"),
    ("LearningJournalInput", "clicks"),
    ("LearningJournalInput", "date"),
    ("LearningJournalInput", "external"),
    ("LearningJournalInput", "goal_ok"),
    ("LearningJournalInput", "impressions"),
    ("LearningJournalInput", "launch_date"),
    ("LearningJournalInput", "leads"),
    ("LearningJournalInput", "moderation"),
    ("LearningJournalInput", "note"),
    ("LearningJournalInput", "publications"),
    ("LearningJournalInput", "revenue"),
    ("LearningJournalInput", "sales"),
    ("LearningJournalInput", "spend"),
    ("LearningJournalInput", "test_lead_ok"),
    ("EvalHistoryItem", "direct_goals"),
    ("EvalImportEvidence", "direct_gallery"),
    ("EvalImportEvidence", "direct_goals"),
    ("EvalImportEvidence", "webmaster_query_file"),
    ("EvalImportFailure", "placement_not_confirmed"),
    ("EvalImportFailure", "structure_wrong_tool"),
    ("EvalImportFailure", "too_many_rows"),
    ("EvalImportInput", "mode"),
    ("EvalImportInput", "placement_confirmed"),
    ("EvalImportInput", "revision_confirmed"),
    ("EvalIterationInput", "before"),
    ("EvalIterationInput", "hypothesis"),
    ("EvalIterationInput", "outcome"),
    ("EvalIterationInput", "reason"),
    ("EvaluationDataView", "metrika_landings"),
    ("EvaluationDataView", "webmaster_landings"),
    ("WebmasterLandingImport", "queries"),
    ("CompanyPlanApproval", "comparison_confirmed"),
    ("RsyaPlanApprovalInput", "comparison_confirmed"),
    ("CompanySearchCreate", "moves"),
    ("CompanySearchUpdate", "moves"),
    # Omitted by the server when empty.
    ("DirectAdLinkView", "search_groups"),
    # Ads and audiences saved before these fields existed.
    ("RsyaAd", "callouts"),
    ("RsyaAd", "cta"),
    ("RsyaAd", "preview_image"),
    ("RsyaAd", "sitelinks"),
    ("RsyaAudience", "domains"),
    ("RsyaAudience", "exclude"),
    ("RsyaAudience", "include"),
    ("RsyaAudience", "segment"),
    ("RsyaImage", "height"),
    ("RsyaImage", "link"),
    ("RsyaImage", "mime"),
    ("RsyaImage", "size"),
    ("RsyaImage", "width"),
    # Omitted by the server when empty.
    ("ProjectReport", "campaign_comparisons"),
    ("ProjectReport", "page_facts"),
}
DEFAULT_ENUMS = {"BusinessRecordKind": "lead", "EvalImportMode": "skip", "PageType": "landing", "ProductGoalMode": "range", "RsyaCta": "none"}
# Wire values that are not Rust identifiers on their own.
VARIANT_NAMES = {
    ("PassportPeriodLength", "7"): "Days7",
    ("PassportPeriodLength", "14"): "Days14",
    ("PassportPeriodLength", "28"): "Days28",
}
# Map keys that Utoipa inlines although the backend type is a named enum. The
# inline values must stay equal to that enum's; it also derives an ordering.
MAP_KEY_ENUMS = {"PageIntent.examples": "Intent"}
# Path segments documented as plain strings whose values are a named enum. The
# server answers 404 for a member without the endpoint (Wordstat has no OAuth).
PATH_ENUMS = {"source": "YandexSource"}
SKIP_NONE_FIELDS = {
    ("ErrorDetail", "details"), ("BusinessLead", "customer_link"),
    ("BusinessPeriod", "clicks"), ("BusinessPeriod", "economics"),
    ("AladdinConfirmInput", "iteration_id"),
}
# Optional fields the server tells apart by presence: absent keeps the saved
# value, null clears it. The outer `None` is "absent".
PRESENCE_FIELDS = {("ProductYandexValuesInput", "indexed")}
# Path segments with server-defined text keys: checklist services, steps and
# fields, a page-content page and a row of the РСЯ placements. Unknown keys are answered with 404.
TEXT_PATHS = {"service_id", "step_id", "field_id", "page", "placement"}
# Schemas composed with `#[serde(flatten)]`: the name of the flattened field.
FLATTENED = {
    "BusinessPeriodView": "period", "SiteCheckUrlCertificate": "certificate",
    "CompanyPlanSnapshot": "source", "RsyaPlanSnapshot": "source",
    "CompanyRsyaUpdate": "draft", "DirectAdCandidate": "selection",
}
# Objects whose values the backend passes through from a provider or database.
OPEN_MAPS = {"EvalHistoryItem.error", "ExportTable.rows[]", "MetrikaGoalOption.criteria"}
# Answers that the server leaves out while they are empty.
DEFAULT_STRUCTS = {"WebmasterQueryEvidence"}
# Discriminators of internally tagged unions.
UNION_TAGS = ("kind", "action", "op", "status", "at")
# Optional view settings of a read, left out of the address when not set.
VIEW_QUERIES = {
    "get_content_plan": {"priority"},
    "get_product_content_plan": {"priority"},
    "get_plan_visualization": {"priority", "week"},
    "get_product_plan_visualization": {"priority", "week"},
    "get_calendar": {"scope", "product", "date", "range", "tool"},
    "get_campaign_forecasts": {"campaign_id"},
    "lock_campaign_forecast": {"campaign_id"},
    "get_approved_comparisons": {"company_only", "version_id", "report_id"},
    "get_campaign_landings": {"from_direct"},
    "confirm_campaign_landing": {"from_direct"},
    "get_evaluation_search_report": {"campaign_id"},
    "get_visits": {"traffic"},
    "get_project_report": {"product"},
    "export_report_csv": {"product"},
    "get_report_baseline": {"product"},
    "capture_report_baseline": {"product"},
}
# Raw request bodies: OpenAPI types them as a byte array, the wire is the file itself.
BINARY_BODIES = {"upload_site_image", "spreadsheet_rows"}
JSON_ATTACHMENTS = {"export_gate", "export_project"}
# Files answered as they are, by their documented media type. A site image is
# documented as WebP but keeps the type it was uploaded with.
FILE_RESPONSES = {
    "export_journal_csv": "text/csv", "export_report_csv": "text/csv",
    "get_site_image": "image/webp",
}
# Probes documented by their status alone; their short text is not a contract.
STATUS_ONLY = {"healthz", "readyz"}
PASSWORD_TYPES = {"LoginRequest", "RegisterRequest"}
RUST_KEYWORDS = {"as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "gen"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def rust_field(name):
    require(re.fullmatch(r"[a-zA-Z_][a-zA-Z_0-9]*", name), f"unsupported field {name}")
    return f"r#{name}" if name in RUST_KEYWORDS else name


def camel(value):
    require(re.fullmatch(r"[a-zA-Z][a-zA-Z_0-9-]*", value), f"unsupported enum value {value}")
    return "".join(token[:1].upper() + token[1:] for token in re.split(r"[-_]", value))


def variant_name(name, value):
    return VARIANT_NAMES.get((name, value)) or camel(value)


def ref_name(value):
    prefix = "#/components/schemas/"
    require(value.startswith(prefix), f"unsupported ref {value}")
    return value.removeprefix(prefix)


def collect_refs(value, schemas, selected):
    if isinstance(value, dict):
        if "$ref" in value:
            name = ref_name(value["$ref"])
            if name not in selected:
                selected.add(name)
                collect_refs(schemas[name], schemas, selected)
        for child in value.values():
            collect_refs(child, schemas, selected)
    elif isinstance(value, list):
        for child in value:
            collect_refs(child, schemas, selected)


def rust_type(schema, location):
    if "$ref" in schema:
        require(schema.keys() <= {"$ref", "description", "title"}, f"unsupported ref siblings at {location}")
        return ref_name(schema["$ref"])
    if "oneOf" in schema:
        branches = schema["oneOf"]
        require(len(branches) == 2 and sum(b.get("type") == "null" for b in branches) == 1, f"unsupported oneOf at {location}")
        branch = next(b for b in branches if b.get("type") != "null")
        return f"Option<{rust_type(branch, location)}>"
    require(not (schema.keys() & {"allOf", "anyOf", "enum"}), f"unsupported inline schema at {location}")
    kind = schema.get("type")
    if isinstance(kind, list):
        require(len(kind) == 2 and "null" in kind, f"unsupported type union at {location}")
        inner = {**schema, "type": next(k for k in kind if k != "null")}
        return f"Option<{rust_type(inner, location)}>"
    if kind == "string":
        formats = {None: "String", "uuid": "Uuid", "date": "NaiveDate", "date-time": "DateTime<Utc>"}
        require(schema.get("format") in formats, f"unsupported string format at {location}: {schema}")
        return formats[schema.get("format")]
    if kind == "integer":
        require(schema.get("format") in (None, "int32", "int64"), f"unsupported integer format at {location}")
        return ("u" if schema.get("minimum") == 0 else "i") + ("32" if schema.get("format") == "int32" else "64")
    if kind == "number":
        require(schema.get("format") in (None, "float", "double"), f"unsupported number format at {location}")
        return "f32" if schema.get("format") == "float" else "f64"
    if kind == "boolean":
        return "bool"
    if kind == "array":
        return f"Vec<{rust_type(schema['items'], location + '[]')}>"
    if kind == "object" and location == "ErrorDetail.details":
        return "serde_json::Value"  # intentionally arbitrary server error details
    if kind == "object" and location in OPEN_MAPS:
        return "serde_json::Map<String, serde_json::Value>"
    if kind == "object" and isinstance(schema.get("additionalProperties"), dict):
        names = schema.get("propertyNames", {"type": "string"})
        if location in MAP_KEY_ENUMS:
            key = MAP_KEY_ENUMS[location]
            require(names == {"type": "string", "enum": SCHEMAS[key]["enum"]}, f"map key enum mismatch at {location}")
        else:
            key = rust_type(names, location + " key")
        return f"std::collections::BTreeMap<{key}, {rust_type(schema['additionalProperties'], location + '{}')}>"
    raise ValueError(f"unsupported type at {location}: {schema}")


def field_type(name, field, schema, required):
    ty = rust_type(schema, f"{name}.{field}")
    if not required and not ty.startswith("Option<"):
        require((name, field) in DEFAULT_FIELDS, f"optional non-null {name}.{field} needs a default policy")
        return ty, True
    return ty, False


def doc(text, indent=""):
    if not text:
        return []
    return [indent + "/// " + line for line in text.splitlines()]


def structure(name, schema):
    if "allOf" in schema:
        require(name in FLATTENED, f"unsupported composed schema {name}")
        base, extension = schema["allOf"]
        require("$ref" in base and extension.get("type") == "object", f"unexpected flattened shape {name}")
        lines = doc(schema.get("description"))
        lines += ["#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]", f"pub struct {name} {{", "    #[serde(flatten)]", f"    pub {FLATTENED[name]}: {ref_name(base['$ref'])},"]
        for field, info in sorted(extension["properties"].items()):
            ty, default = field_type(name, field, info, field in extension.get("required", []))
            require(not default, f"unexpected default in flattened {name}.{field}")
            if ty.startswith("Option<"):
                lines.append('    #[serde(skip_serializing_if = "Option::is_none")]')
            lines.append(f"    pub {rust_field(field)}: {ty},")
        return lines + ["}"]
    require("anyOf" not in schema, f"unsupported composed schema {name}")
    if name in SHARED:
        return [f"pub use crate::unit_model::{SHARED[name]} as {name};"]
    lines = doc(schema.get("description"))
    if "enum" in schema:
        require(schema.get("type") == "string", f"unsupported enum {name}")
        default = DEFAULT_ENUMS.get(name)
        derive = ", Default" if default is not None else ""
        derive += ", PartialOrd, Ord" if name in MAP_KEY_ENUMS.values() else ""
        require(default is None or default in schema["enum"], f"unknown enum default {name}")
        lines += [f"#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize{derive})]", f"pub enum {name} {{"]
        for value in schema["enum"]:
            if value == default:
                lines.append("    #[default]")
            lines += [f'    #[serde(rename = {json.dumps(value)})]', f"    {variant_name(name, value)},"]
        lines.append("}")
        # Gate navigation and selectors use stable wire strings directly.
        lines += [f"impl {name} {{", "    pub const fn as_str(self) -> &'static str {", "        match self {"]
        for value in schema["enum"]:
            lines.append(f"            Self::{variant_name(name, value)} => {json.dumps(value)},")
        lines += ["        }", "    }", "}"]
        return lines
    if "oneOf" in schema:
        # Internally tagged unions only: every branch has the same required,
        # singleton string discriminator.
        tags = [tag for tag in UNION_TAGS if all(tag in branch.get("required", []) and len(branch.get("properties", {}).get(tag, {}).get("enum", [])) == 1 for branch in schema["oneOf"])]
        require(len(tags) == 1, f"unsupported union {name}")
        discriminator = tags[0]
        lines += ["#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]", f'#[serde(tag = "{discriminator}")]', f"pub enum {name} {{"]
        for branch in schema["oneOf"]:
            props = branch.get("properties", {})
            tag = props[discriminator]
            required = branch.get("required", [])
            require(branch.get("type") == "object" and tag.get("type") == "string", f"unsupported union {name}")
            value = tag["enum"][0]
            lines.extend(doc(branch.get("description"), "    "))
            lines.append(f'    #[serde(rename = {json.dumps(value)})]')
            fields = []
            for field, info in sorted(props.items()):
                if field == discriminator:
                    continue
                ty, default = field_type(name, field, info, field in required)
                require(not default, f"unsupported default in union {name}.{field}")
                fields.append(f"{rust_field(field)}: {ty}")
            variant = camel(value)
            lines.append(f"    {variant} {{ {', '.join(fields)} }}," if fields else f"    {variant},")
        return lines + ["}"]
    require(schema.get("type") == "object" and "properties" in schema, f"unsupported named schema {name}")
    required = schema.get("required", [])
    derives = ["Clone", "PartialEq", "Serialize", "Deserialize"]
    if name not in PASSWORD_TYPES:
        derives.insert(0, "Debug")
    if name in DEFAULT_STRUCTS or (not required):
        derives.append("Default")
    lines += [f"#[derive({', '.join(derives)})]", f"pub struct {name} {{"]
    for key, info in sorted(schema["properties"].items()):
        ty, default = field_type(name, key, info, key in required)
        lines.extend(doc(info.get("description"), "    "))
        if default:
            lines.append("    #[serde(default)]")
        if (name, key) in SKIP_NONE_FIELDS:
            require(ty.startswith("Option<"), f"invalid skip-none field {name}.{key}")
            lines.append('    #[serde(skip_serializing_if = "Option::is_none")]')
        if (name, key) in PRESENCE_FIELDS:
            require(ty.startswith("Option<"), f"invalid presence field {name}.{key}")
            lines.append('    #[serde(default, skip_serializing_if = "Option::is_none")]')
            ty = f"Option<{ty}>"
        lines.append(f"    pub {rust_field(key)}: {ty},")
    return lines + ["}"]


SCHEMAS = {}


def is_string_enum(schema):
    return schema.get("type") == "string" and isinstance(schema.get("enum"), list) and bool(schema["enum"])


def operation(path, method, op):
    args = ["&self"]
    headers, queries, params = [], [], {}
    for param in op.get("parameters", []):
        key = param["name"]
        ty = rust_type(param["schema"], op["operationId"] + "." + key)
        if param["in"] == "path":
            # A string enum path segment uses its generated exact wire value (`as_str`).
            if key in PATH_ENUMS and ty == "String":
                ty = PATH_ENUMS[key]
                require(is_string_enum(SCHEMAS[ty]), f"path enum {ty} is not a string enum")
                param = {**param, "schema": {"$ref": f"#/components/schemas/{ty}"}}
            if key in TEXT_PATHS and ty == "String":
                require(param["required"], f"unsupported path parameter {param}")
                args.append(f"{key}: &str")
                params[key] = key
                continue
            enum_ref = "$ref" in param["schema"] and is_string_enum(SCHEMAS[ref_name(param["schema"]["$ref"])])
            require(param["required"] and (ty in ("Uuid", "GateSlug") or enum_ref), f"unsupported path parameter {param}")
            field = rust_field(key)
            args.append(f"{field}: {ty}")
            params[key] = f"&{field}.to_string()" if ty == "Uuid" else f"{field}.as_str()"
        elif param["in"] == "query":
            if key == "include_archived" and ty == "bool" and not param["required"]:
                # The UI always sends a boolean.
                args.append(f"{key}: bool")
                queries.append(f'url.query_pairs_mut().append_pair("{key}", if {key} {{ "true" }} else {{ "false" }});')
            elif key == "product_id" and ty in ("Uuid", "Option<Uuid>") and not param["required"]:
                args.append("product_id: Option<Uuid>")
                queries.append('if let Some(product_id) = product_id { url.query_pairs_mut().append_pair("product_id", &product_id.to_string()); }')
            elif key in ("variants", "metrika_write", "from_direct") and ty in ("bool", "Option<bool>") and not param["required"]:
                args.append(f"{key}: Option<bool>")
                queries.append(f'if let Some({key}) = {key} {{ url.query_pairs_mut().append_pair("{key}", if {key} {{ "true" }} else {{ "false" }}); }}')
            elif key in ("page", "page_key") and ty == "String" and param["required"]:
                # A page key such as `product:<id>`, `service:<id>` or `category:<id>`.
                args.append(f"{key}: &str")
                queries.append(f'url.query_pairs_mut().append_pair("{key}", {key});')
            elif key == "name" and ty == "String" and op["operationId"] in BINARY_BODIES:
                # The UI always sends the uploaded file's name.
                args.append("name: &str")
                queries.append('url.query_pairs_mut().append_pair("name", name);')
            elif key in VIEW_QUERIES.get(op["operationId"], ()) and not param["required"]:
                # OpenAPI marks a plain enum optional only through `required`.
                ty = ty if ty.startswith("Option<") else f"Option<{ty}>"
                inner = ty.removeprefix("Option<").removesuffix(">")
                if inner == "String":
                    ty, value = "Option<&str>", key
                elif inner in ("Uuid", "NaiveDate"):
                    value = f"&{key}.to_string()"
                elif inner == "bool":
                    value = f'if {key} {{ "true" }} else {{ "false" }}'
                else:
                    require(is_string_enum(SCHEMAS.get(inner, {})), f"unsupported view query {param}")
                    value = f"{key}.as_str()"
                args.append(f"{key}: {ty}")
                queries.append(f'if let Some({key}) = {key} {{ url.query_pairs_mut().append_pair("{key}", {value}); }}')
            elif param["required"] and (ty in ("Uuid", "NaiveDate") or is_string_enum(SCHEMAS.get(ty, {}))):
                args.append(f"{key}: {ty}")
                value = f"&{key}.to_string()" if ty in ("Uuid", "NaiveDate") else f"{key}.as_str()"
                queries.append(f'url.query_pairs_mut().append_pair("{key}", {value});')
            else:
                raise ValueError(f"unsupported query {param}")
        elif param["in"] == "header":
            require(key == "If-Match" and ty in ("String", "i64") and param["required"], f"unsupported header {param}")
            args.append("version: i64")
            headers.append('.header("If-Match", version.to_string())')
        else:
            raise ValueError(f"unsupported parameter {param}")
    path_parts = []
    for segment in path.strip("/").split("/"):
        if segment.startswith("{") and segment.endswith("}"):
            name = segment[1:-1]
            path_parts.append(params.pop(name))
        else:
            path_parts.append(json.dumps(segment))
    require(not params, f"extra path parameters in {path}")
    body = op.get("requestBody")
    binary = op["operationId"] in BINARY_BODIES
    if binary:
        byte = {"type": "integer", "format": "int32", "minimum": 0}
        require(body and list(body["content"]) == ["application/octet-stream"] and body["content"]["application/octet-stream"]["schema"] == {"type": "array", "items": byte}, f"unsupported binary body {path}")
        args.append("body: Vec<u8>")
    elif body:
        require(body["required"] and list(body["content"]) == ["application/json"], f"unsupported body {path}")
        ty = rust_type(body["content"]["application/json"]["schema"], path + " body")
        args.append(f"body: &{ty}")
    success = [(code, r) for code, r in op["responses"].items() if code.startswith("2")]
    require(len(success) == 1, f"unsupported multiple success statuses {path}")
    code, response = success[0]
    require(re.fullmatch(r"2[0-9][0-9]", code), f"unsupported success status {code} at {path}")
    if code == "204":
        require(not response.get("content"), f"unexpected 204 content {path}")
        output = "()"
        send = "send_empty"
    elif op["operationId"] in STATUS_ONLY:
        require(not response.get("content"), f"unexpected documented content {path}")
        output = "()"
        send = "send_status"
    elif op["operationId"] in FILE_RESPONSES:
        require(list(response["content"]) == [FILE_RESPONSES[op["operationId"]]], f"unsupported file response {path}")
        output = "FileResponse"
        send = "send_file"
    else:
        require(list(response["content"]) == ["application/json"], f"unsupported response {path}")
        output = rust_type(response["content"]["application/json"]["schema"], path + " response")
        send = "send_json"
        if op["operationId"] in JSON_ATTACHMENTS:
            output = f"JsonAttachment<{output}>"
            send = "send_attachment"
    lines = doc(op.get("summary"), "    ")
    # Clippy's limit of seven, with `&self`.
    if len(args) > 7:
        lines.append("    #[allow(clippy::too_many_arguments)]")
    lines += [f"    pub async fn {op['operationId']}({', '.join(args)}) -> Result<{output}, ApiError> {{", f"        let {'mut ' if queries else ''}url = self.url(&[{', '.join(path_parts)}])?;"]
    lines += ["        " + query for query in queries]
    lines += [f"        let request = self.request(Method::{method.upper()}, url){''.join(headers)};"]
    if binary:
        lines.append("        let request = self.bytes_body(request, body);")
    elif body:
        lines.append("        let request = self.json_body(request, body)?;")
    lines += [f"        self.{send}(request, {code}).await", "    }"]
    return lines


def rustfmt(lines):
    return subprocess.run(["rustfmt", "--emit", "stdout", "--edition", "2024"], input="\n".join(lines) + "\n", text=True, capture_output=True, check=True).stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="compare generated output with tracked files")
    args = parser.parse_args()
    document = json.loads(SCHEMA.read_text())
    require(document["openapi"].startswith("3.1."), "expected OpenAPI 3.1")
    schemas = document["components"]["schemas"]
    SCHEMAS.update(schemas)
    all_ops = {}
    for path, methods in document["paths"].items():
        for method, op in methods.items():
            name = op["operationId"]
            require(name not in all_ops, f"duplicate operation ID {name}")
            all_ops[name] = (path, method, op)
    require(SELECTED <= all_ops.keys(), f"missing operations {SELECTED - all_ops.keys()}")
    selected_ops = {name: all_ops[name] for name in sorted(SELECTED)}
    closure = {"ErrorBody"}
    collect_refs(schemas["ErrorBody"], schemas, closure)
    for _, _, op in selected_ops.values():
        collect_refs(op, schemas, closure)
    # Detect changes to every selected operation/schema even if descriptions,
    # defaults or metadata don't alter generated Rust syntax.
    data = {"operations": selected_ops, "schemas": {name: schemas[name] for name in sorted(closure)}}
    digest = hashlib.sha256(json.dumps(data, sort_keys=True, ensure_ascii=False).encode()).hexdigest()
    header = ["// @generated by crates/contracts/generate.py. Do not edit.", f"// Selected schema fingerprint (SHA256): {digest}", ""]
    models = header + ["use chrono::{DateTime, NaiveDate, Utc};", "use serde::{Deserialize, Serialize};", "use uuid::Uuid;", ""]
    for name in sorted(closure):
        models.extend(structure(name, schemas[name]) + [""])
    ops = header + ["use crate::{ApiClient, ApiError, FileResponse, JsonAttachment};", "use guru_contracts::*;", "use reqwest::Method;", "", "impl ApiClient {"]
    for path, method, op in selected_ops.values():
        ops.extend(operation(path, method, op) + [""])
    ops.append("}")
    for target, content in [(MODELS, rustfmt(models)), (OPERATIONS, rustfmt(ops))]:
        if args.check:
            require(target.read_text() == content, f"stale generated file: {target.relative_to(ROOT)}")
        else:
            target.write_text(content)
    print(f"OpenAPI {document['openapi']}: {len(all_ops)} unique operations; {len(SELECTED)} implemented; {len(closure)} schemas ({len(SHARED)} shared)")
    print(f"All schemas: {sum('oneOf' in s for s in schemas.values())} top-level oneOf, {sum('allOf' in s for s in schemas.values())} top-level allOf")

if __name__ == "__main__":
    main()
