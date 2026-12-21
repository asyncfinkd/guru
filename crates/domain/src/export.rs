//! Gate header exports «Экспорт структуры и контента» and «Экспорт всего проекта»
//! (docs/domain/03-calendar-reports-tools.md «Gate header exports»).
//!
//! Which stored table belongs to which part of a file, how a table reaches its project, which columns are left out,
//! and the file names. The database crate reads the rows; this module only describes them.

use crate::GateSlug;

/// The part of the project a table belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// The project passport (name, profile, catalog, evaluation periods): in every gate file, like the legacy
    /// `project` content key.
    Project,
    /// One gate's own data.
    Gate(GateSlug),
}

/// How a table's rows are tied to the exported project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The `projects` row itself (`id` = the project).
    ProjectRow,
    /// A `project_id` column.
    ProjectId,
    /// No `project_id`: `column` references `parent.id`, and `parent` has a `project_id`.
    Parent {
        column: &'static str,
        parent: &'static str,
    },
}

/// One exported table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Table {
    pub name: &'static str,
    pub section: Section,
    pub scope: Scope,
    /// Columns left out of the file (internal ids of other tenants' objects, binary payloads).
    pub omit: &'static [&'static str],
}

const fn t(name: &'static str, section: Section) -> Table {
    Table {
        name,
        section,
        scope: Scope::ProjectId,
        omit: &[],
    }
}

const fn via(
    name: &'static str,
    section: Section,
    column: &'static str,
    parent: &'static str,
) -> Table {
    Table {
        name,
        section,
        scope: Scope::Parent { column, parent },
        omit: &[],
    }
}

const P: Section = Section::Project;
const G0: Section = Section::Gate(GateSlug::StartingPoint);
const G1: Section = Section::Gate(GateSlug::Analytics);
const G2: Section = Section::Gate(GateSlug::TrafficReadiness);
const G3: Section = Section::Gate(GateSlug::Implementation);
const G4: Section = Section::Gate(GateSlug::Evaluation);
const G5: Section = Section::Gate(GateSlug::Forecasting);
const G6: Section = Section::Gate(GateSlug::Reports);

/// Every exported table in file order: the project first, then the gates in navigation order. The marketing
/// calendar is shown inside «Реализация», so its tables are Implementation's.
pub const TABLES: &[Table] = &[
    // Project passport.
    Table {
        name: "projects",
        section: P,
        scope: Scope::ProjectRow,
        omit: &["organization_id", "created_by"],
    },
    t("project_profiles", P),
    t("categories", P),
    t("products", P),
    via("product_categories", P, "product_id", "products"),
    t("passport_periods", P),
    // 0. Точка отсчёта.
    t("company_goals", G0),
    t("project_economics", G0),
    t("project_brand_purpose", G0),
    t("company_segments", G0),
    t("project_positioning", G0),
    t("company_usp", G0),
    t("company_offers", G0),
    via("company_offer_versions", G0, "offer_id", "company_offers"),
    t("project_keyword_foundation", G0),
    t("company_keywords", G0),
    t("keyword_ownership", G0),
    t("company_marketing_system", G0),
    t("product_goals", G0),
    via("product_goal_details", G0, "product_id", "products"),
    t("product_jtbd", G0),
    t("product_segment_selection", G0),
    t("product_positioning", G0),
    t("product_usp", G0),
    t("product_offers", G0),
    t("product_description", G0),
    t("product_keyword_foundation", G0),
    // 1. Аналитика.
    t("company_demand_imports", G1),
    t("company_demand_metrics", G1),
    t("market_assessments", G1),
    t("customer_lifecycle_research", G1),
    t("company_competitors", G1),
    t("company_search_phrases", G1),
    t("audience_segments", G1),
    t("site_audit_cards", G1),
    t("site_audit_pages", G1),
    t("site_audit_category_pages", G1),
    t("site_audit_landing_pages", G1),
    t("site_product_pages", G1),
    t("published_content_confirmations", G1),
    t("site_service_pages", G1),
    t("site_page_semantics", G1),
    t("site_tilda_blocks", G1),
    Table {
        name: "site_images",
        section: G1,
        scope: Scope::ProjectId,
        omit: &["bytes"],
    },
    t("product_card_keyword_foundation", G1),
    t("product_demand_imports", G1),
    t("product_demand_rows", G1),
    t("product_keyword_relevance", G1),
    t("product_phrase_not_relevant", G1),
    t("product_competitors", G1),
    t("product_comparison_phrases", G1),
    t("product_comparison_own", G1),
    t("product_unit_economics", G1),
    // 2. Готовность к трафику.
    t("company_service_steps", G2),
    t("traffic_step_layouts", G2),
    t("site_checks", G2),
    t("published_content_checks", G2),
    t("legal_page_checks", G2),
    t("webmaster_checks", G2),
    t("metrika_company", G2),
    t("company_page_traffic_checks", G2),
    Table {
        omit: &["test_id"],
        ..t("company_metrika_control_views", G2)
    },
    t("vk_company", G2),
    t("product_services", G2),
    t("product_service_steps", G2),
    t("product_yandex", G2),
    t("product_ecommerce_items", G2),
    t("product_yandex_reviews", G2),
    // 3. Реализация (with the marketing calendar).
    t("implementation_messages", G3),
    t("implementation_creative_versions", G3),
    t("implementation_tools", G3),
    t("blog_articles", G3),
    via("blog_article_fields", G3, "article_id", "blog_articles"),
    via("blog_article_blocks", G3, "article_id", "blog_articles"),
    via("blog_article_products", G3, "article_id", "blog_articles"),
    t("content_plans", G3),
    t("content_plan_activities", G3),
    via(
        "content_plan_creative_links",
        G3,
        "activity_id",
        "content_plan_activities",
    ),
    t("content_plan_article_dates", G3),
    t("content_plan_tool_docks", G3),
    t("company_search_groups", G3),
    t("company_search_group_phrases", G3),
    t("company_rsya_groups", G3),
    t("company_group_launch", G3),
    t("product_search_builds", G3),
    t("product_search_groups", G3),
    t("product_rsya_builds", G3),
    t("product_rsya_groups", G3),
    t("product_paid_plan_versions", G3),
    t("direct_ad_links", G3),
    t("direct_search_group_observations", G3),
    t("product_master_campaigns", G3),
    t("product_vk_workspaces", G3),
    t("product_vk_creatives", G3),
    t("product_vk_targets", G3),
    t("calendar_settings", G3),
    t("calendar_events", G3),
    via(
        "calendar_creative_materials",
        G3,
        "event_id",
        "calendar_events",
    ),
    via("calendar_event_products", G3, "event_id", "calendar_events"),
    via("calendar_event_runs", G3, "event_id", "calendar_events"),
    t("calendar_template_plans", G3),
    // 4. Оценка и оптимизация (report imports, migration 20270136).
    t("evaluation_campaigns", G4),
    via(
        "evaluation_campaign_landings",
        G4,
        "campaign_id",
        "evaluation_campaigns",
    ),
    t("evaluation_imports", G4),
    t("evaluation_rows", G4),
    t("evaluation_snapshots", G4),
    t("evaluation_links", G4),
    t("evaluation_business_leads", G4),
    t("evaluation_business_closures", G4),
    t("evaluation_structure_rows", G4),
    t("evaluation_journal", G4),
    t("evaluation_plan_links", G4),
    t("evaluation_iterations", G4),
    // 5. Стратегия и прогнозирование.
    t("forecast_periods", G5),
    t("forecast_plan_goal_bindings", G5),
    t("forecast_recommendation_confirmations", G5),
    t("forecast_recommendation_changes", G5),
    t("forecast_learning_locks", G5),
    via(
        "forecast_learning_journal",
        G5,
        "lock_id",
        "forecast_learning_locks",
    ),
    via(
        "forecast_learning_reviews",
        G5,
        "lock_id",
        "forecast_learning_locks",
    ),
    // 6. Отчёты и журнал выполнения.
    t("journal_tasks", G6),
    t("report_events", G6),
    t("report_checkpoints", G6),
    t("forecast_report_changes", G6),
];

/// Tables that are never exported: accounts and sessions (not project data), the per-user product selection (UI
/// state), the migration ledger, the Yandex OAuth grants and states (secrets).
pub const NOT_EXPORTED: &[&str] = &[
    "users",
    "sessions",
    "organizations",
    "memberships",
    "product_selection",
    "_sqlx_migrations",
    // Yandex grants: encrypted tokens and OAuth states are secrets, never exported.
    "oauth_accounts",
    "oauth_states",
    // Background jobs (TECH.md): runtime state of the worker, not project content.
    "jobs",
    // Passport fetch (docs/integrations/yandex.md): provider statistics of the bound resources, fetched again.
    "passport_metric_facts",
    // Import receipts and recrawl handles are operational provider state.
    "direct_import_receipts",
    "company_webmaster_recrawls",
];

/// The gates with a header export, in navigation order (the calendar has no page of its own).
pub fn exported_gates() -> Vec<GateSlug> {
    GateSlug::ALL
        .into_iter()
        .filter(|g| g.definition().in_navigation)
        .collect()
}

/// The tables of «Экспорт структуры и контента» of one gate: the project tables, then the gate's own.
pub fn gate_tables(gate: GateSlug) -> Vec<&'static Table> {
    TABLES
        .iter()
        .filter(|t| t.section == Section::Project || t.section == Section::Gate(gate))
        .collect()
}

/// The names of a gate's own tables (the `content_tables` of a gate in «Экспорт всего проекта»).
pub fn own_table_names(gate: GateSlug) -> Vec<&'static str> {
    TABLES
        .iter()
        .filter(|t| t.section == Section::Gate(gate))
        .map(|t| t.name)
        .collect()
}

/// The names of the project tables (in every gate file).
pub fn project_table_names() -> Vec<&'static str> {
    TABLES
        .iter()
        .filter(|t| t.section == Section::Project)
        .map(|t| t.name)
        .collect()
}

/// The legacy file-name slug: lower case, Russian letters transliterated, every other run of non `[a-z0-9]`
/// characters one `-`, trimmed, at most 80 characters, `block` when empty.
pub fn file_slug(value: &str) -> String {
    let mut out = String::new();
    for ch in value.to_lowercase().chars() {
        let mapped: &str = match ch {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "g",
            'д' => "d",
            'е' | 'ё' => "e",
            'ж' => "zh",
            'з' => "z",
            'и' => "i",
            'й' => "y",
            'к' => "k",
            'л' => "l",
            'м' => "m",
            'н' => "n",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => "u",
            'ф' => "f",
            'х' => "h",
            'ц' => "c",
            'ч' => "ch",
            'ш' => "sh",
            'щ' => "sch",
            'ъ' | 'ь' => "",
            'ы' => "y",
            'э' => "e",
            'ю' => "yu",
            'я' => "ya",
            c if c.is_ascii_lowercase() || c.is_ascii_digit() => {
                out.push(c);
                continue;
            }
            _ => "-",
        };
        out.push_str(mapped);
    }
    let mut collapsed = String::with_capacity(out.len());
    for c in out.chars() {
        if c == '-' && collapsed.ends_with('-') {
            continue;
        }
        collapsed.push(c);
    }
    let trimmed: String = collapsed.trim_matches('-').chars().take(80).collect();
    if trimmed.is_empty() {
        "block".to_owned()
    } else {
        trimmed
    }
}

/// «Экспорт структуры и контента»: `<gate-slug>.json` (legacy `<legacy gate id>.json`, e.g. `gate-0.json`).
pub fn gate_file_name(gate: GateSlug) -> String {
    format!("{}.json", gate.as_str())
}

/// «Экспорт всего проекта»: `guru-project-<slug of the project name>-all.json`; an unnamed project uses its id.
pub fn project_file_name(name: &str, id: &str) -> String {
    let source = if name.trim().is_empty() { id } else { name };
    format!("guru-project-{}-all.json", file_slug(source))
}

/// The `format` of a gate file.
pub const GATE_FORMAT: &str = "guru-gate-export-v1";
/// The `format` of a project file.
pub const PROJECT_FORMAT: &str = "guru-project-export-v1";

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn doc_03_gate_header_exports_every_table_once() {
        let mut seen = HashSet::new();
        for t in TABLES {
            assert!(seen.insert(t.name), "{} twice", t.name);
            assert!(!NOT_EXPORTED.contains(&t.name), "{} excluded", t.name);
        }
    }

    #[test]
    fn doc_03_gate_header_exports_parents_have_project_id() {
        for t in TABLES {
            if let Scope::Parent { parent, .. } = t.scope {
                let p = TABLES.iter().find(|x| x.name == parent).expect(parent);
                assert_eq!(p.scope, Scope::ProjectId, "{}", t.name);
            }
        }
    }

    #[test]
    fn doc_03_gate_header_exports_file_order_project_then_gates() {
        let rank = |s: Section| match s {
            Section::Project => 0,
            Section::Gate(g) => 1 + GateSlug::ALL.iter().position(|x| *x == g).unwrap(),
        };
        let ranks: Vec<usize> = TABLES.iter().map(|t| rank(t.section)).collect();
        assert!(ranks.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(TABLES[0].name, "projects");
    }

    #[test]
    fn doc_03_gate_header_exports_gate_file_has_project_and_own_tables() {
        let names: Vec<&str> = gate_tables(GateSlug::Reports)
            .iter()
            .map(|t| t.name)
            .collect();
        assert_eq!(
            names,
            [
                "projects",
                "project_profiles",
                "categories",
                "products",
                "product_categories",
                "passport_periods",
                "journal_tasks",
                "report_events",
                "report_checkpoints",
                "forecast_report_changes"
            ]
        );
        assert!(own_table_names(GateSlug::Evaluation).contains(&"evaluation_imports"));
        assert!(own_table_names(GateSlug::Evaluation).contains(&"evaluation_campaign_landings"));
        assert!(own_table_names(GateSlug::Calendar).is_empty());
        assert!(own_table_names(GateSlug::Implementation).contains(&"company_group_launch"));
        assert!(own_table_names(GateSlug::Implementation).contains(&"product_paid_plan_versions"));
        assert!(own_table_names(GateSlug::Implementation).contains(&"calendar_events"));
    }

    #[test]
    fn doc_03_gate_header_exports_seven_gates_in_navigation_order() {
        assert_eq!(
            exported_gates(),
            [
                GateSlug::StartingPoint,
                GateSlug::Analytics,
                GateSlug::TrafficReadiness,
                GateSlug::Implementation,
                GateSlug::Evaluation,
                GateSlug::Forecasting,
                GateSlug::Reports,
            ]
        );
    }

    #[test]
    fn doc_03_gate_header_exports_secrets_and_blobs_omitted() {
        let find = |n: &str| TABLES.iter().find(|t| t.name == n).unwrap();
        assert_eq!(find("site_images").omit, ["bytes"]);
        assert_eq!(find("projects").omit, ["organization_id", "created_by"]);
    }

    #[test]
    fn doc_03_gate_header_exports_file_names() {
        assert_eq!(file_slug("Кофейня «Утро» 2"), "kofeynya-utro-2");
        assert_eq!(file_slug("  Щука & Ёж  "), "schuka-ezh");
        assert_eq!(file_slug("test"), "test");
        assert_eq!(file_slug("—"), "block");
        assert_eq!(file_slug(&"а".repeat(100)).len(), 80);
        assert_eq!(
            gate_file_name(GateSlug::StartingPoint),
            "starting-point.json"
        );
        assert_eq!(project_file_name("test", "x"), "guru-project-test-all.json");
        assert_eq!(
            project_file_name(" ", "0190-ab"),
            "guru-project-0190-ab-all.json"
        );
    }
}
