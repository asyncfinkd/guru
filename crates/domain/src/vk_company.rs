//! Gate 2 «VK» group: the values saved with the steps, what a confirmation was made for and which earlier steps it
//! needs (legacy `gate2-vk-company.js`: `g2VkFingerprint`, `g2VkExtraFingerprint`, `g2VkCanPass`,
//! `g2VkCatalogPassBlocker`, `g2VkPixelNotNeeded`, `g2VkStepStatus`).
//! Rules: docs/domain/01-gates-0-2.md «VK».

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::text::{self, TextError};
use crate::traffic_services::{StepResult, StepState};

pub const COMMUNITY_ID: &str = "company-vk";
pub const ADS_ID: &str = "company-vk-ads";
pub const ACCOUNT_MAX_CHARS: usize = 100;
pub const PIXEL_MAX_CHARS: usize = 40;
pub const REASON_MAX_CHARS: usize = 500;
pub const EVIDENCE_MAX_CHARS: usize = 4000;

/// «Каталог Tilda → VK нужен?»: «Да» / «Не требуется» (none = «Требует решения»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkCatalogUse)]
pub enum CatalogUse {
    Yes,
    No,
}

impl CatalogUse {
    pub fn key(self) -> &'static str {
        match self {
            CatalogUse::Yes => "yes",
            CatalogUse::No => "no",
        }
    }

    pub fn from_key(k: &str) -> Option<Self> {
        [CatalogUse::Yes, CatalogUse::No]
            .into_iter()
            .find(|v| v.key() == k)
    }
}

/// The saved values of the group (legacy `record.values`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = VkFields)]
pub struct Fields {
    /// «Название или ID кабинета» (1.1 of the ads); only digits let 1.1 be confirmed.
    pub vk_account: Option<String>,
    /// «ID пикселя / Top.Mail.ru» (3.1 «Пиксель сайта»).
    pub pixel_id: Option<String>,
    /// «Каталог Tilda → VK нужен?».
    pub catalog_use: Option<CatalogUse>,
    /// «Причина «Не требуется»».
    pub catalog_reason: Option<String>,
    /// «Результат проверки каталога (необязательно)».
    pub catalog_evidence: Option<String>,
}

/// Which value a step shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = VkField)]
pub enum Field {
    VkAccount,
    PixelId,
    CatalogEvidence,
}

pub fn field(step_id: &str) -> Option<Field> {
    match step_id {
        "ads_cabinet_id_v2" => Some(Field::VkAccount),
        "ads_pixel_v2" => Some(Field::PixelId),
        "sync_ready" => Some(Field::CatalogEvidence),
        _ => None,
    }
}

/// Trims every value (empty → none).
pub fn normalize(mut f: Fields) -> Result<Fields, TextError> {
    f.vk_account = text::optional_text(f.vk_account.as_deref(), ACCOUNT_MAX_CHARS)?;
    f.pixel_id = text::optional_text(f.pixel_id.as_deref(), PIXEL_MAX_CHARS)?;
    f.catalog_reason = text::optional_text(f.catalog_reason.as_deref(), REASON_MAX_CHARS)?;
    f.catalog_evidence = text::optional_text(f.catalog_evidence.as_deref(), EVIDENCE_MAX_CHARS)?;
    Ok(f)
}

/// The catalog steps in order (section 5 «Синхронизация товаров»).
pub const CATALOG_STEPS: [&str; 4] = ["sync_admin", "sync_goods", "sync_source", "sync_ready"];
/// The steps of the shared site pixel (legacy `G2_VK_PIXEL_IDS`).
pub const PIXEL_STEPS: [&str; 7] = [
    "ads_pixel_v2",
    "ads_pixel_reuse_v3",
    "ads_pixel_id_v3",
    "ads_pixel_install_v3",
    "ads_pixel_publish_v3",
    "ads_pixel_visit_v3",
    "ads_pixel_install_v2",
];
/// The first ads steps, confirmed one after another (legacy `G2_VK_ADS_V2_IDS`).
const ADS_V2: [&str; 6] = [
    "ads_cabinet_id_v2",
    "ads_rights_v2",
    "ads_requisites_v2",
    "ads_payment_v2",
    "ads_pixel_v2",
    "ads_pixel_install_v2",
];
/// Steps that the pixel being not needed takes along (legacy `g2VkStepStatus`).
const PIXEL_CHECKS: [&str; 3] = ["ads_cookie_v3", "ads_duplicate_v3", "ads_second_page_v3"];
const COMMUNITY_STEPS: [&str; 6] = ["s11", "s12", "s21", "s22", "s31", "s32"];

fn digits(v: Option<&str>) -> bool {
    v.is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

/// What the group's checks depend on.
#[derive(Debug, Clone)]
pub struct Context<'a> {
    pub project_id: &'a str,
    pub project_name: &'a str,
    /// The site of the checks (Gate 0 «Платформа» home page, else the passport website).
    pub site: &'a str,
    pub fields: &'a Fields,
    /// Every product with its «Куда ведёт трафик» (empty = not chosen).
    pub routes: &'a [(String, String)],
}

/// The shared pixel is not needed when every product leads to a messenger or a native lead form
/// (legacy `g2VkPixelNotNeeded`; VK use from Gate 0 is the service rule).
pub fn pixel_not_needed(routes: &[(String, String)]) -> bool {
    !routes.is_empty()
        && routes
            .iter()
            .all(|(_, r)| r == "messenger" || r == "lead_form")
}

fn json(v: &serde_json::Value) -> String {
    serde_json::to_string(v).expect("values serialize")
}

/// What a confirmation of the step is made for (legacy `g2VkFingerprint`). The community candidate and the company
/// profile are not ported and count as empty.
pub fn fingerprint(step_id: &str, c: &Context) -> String {
    use serde_json::json as j;
    let f = c.fields;
    let s = |v: &Option<String>| v.clone().unwrap_or_default();
    let community = || j!([c.project_name, c.site, ""]);
    let pixel = || {
        j!([
            c.project_id,
            c.project_name,
            s(&f.vk_account),
            c.site,
            s(&f.pixel_id),
            c.routes.iter().map(|(p, r)| j!([p, r])).collect::<Vec<_>>()
        ])
    };
    if let Some(i) = CATALOG_STEPS.iter().position(|x| *x == step_id) {
        let values = j!([
            "",
            f.catalog_use.map_or("", CatalogUse::key),
            s(&f.catalog_reason),
            if i == 3 {
                s(&f.catalog_evidence)
            } else {
                String::new()
            }
        ]);
        let base = json(&j!(["vk-company-v3", json(&community()), values]));
        return if i == 3 {
            json(&j!(["vk-catalog-v1", base]))
        } else {
            base
        };
    }
    if ADS_V2.contains(&step_id) {
        return json(&if step_id.starts_with("ads_pixel_") {
            pixel()
        } else {
            j!([c.project_id, c.project_name, s(&f.vk_account)])
        });
    }
    if step_id.starts_with("ads_") {
        return json(&j!(["vk-company-v3", json(&pixel()), ""]));
    }
    json(&community())
}

/// The reason «Готово» of a catalog step is not possible yet (legacy `g2VkCatalogPassBlocker`).
pub fn catalog_blocker(
    step_id: &str,
    c: &Context,
    states: &HashMap<&str, StepState>,
) -> Option<String> {
    if c.fields.catalog_use == Some(CatalogUse::No) {
        return Some("Выберите «Да», чтобы отмечать шаги каталога.".into());
    }
    if step_id == "sync_ready" {
        return None;
    }
    let ready = |id: &str| states.get(id) == Some(&StepState::Ready);
    let i = CATALOG_STEPS.iter().position(|x| *x == step_id)?;
    if i > 0 && !ready(CATALOG_STEPS[i - 1]) {
        return Some(format!("Сначала отметьте шаг 5.{i}."));
    }
    if !ready("s11") {
        return Some("Сначала подтвердите сообщество в шаге 1.1.".into());
    }
    if !ready("s12") {
        return Some("Сначала подтвердите права в шаге 1.2.".into());
    }
    None
}

/// «Готово» is possible (legacy `g2VkCanPass`), given the states of the steps before it.
pub fn can_pass(step_id: &str, c: &Context, states: &HashMap<&str, StepState>) -> bool {
    let ready = |id: &str| states.get(id) == Some(&StepState::Ready);
    let info = || ready("s11") && ready("s12");
    if CATALOG_STEPS.contains(&step_id) {
        return catalog_blocker(step_id, c, states).is_none();
    }
    if PIXEL_STEPS.contains(&step_id) {
        return !pixel_not_needed(c.routes);
    }
    match step_id {
        "ads_cabinet_id_v2" => digits(c.fields.vk_account.as_deref()),
        "ads_rights_v2" => ready("ads_cabinet_id_v2"),
        "ads_requisites_v2" => ready("ads_rights_v2"),
        "ads_payment_v2" => ready("ads_requisites_v2"),
        "ads_result_v3" => true,
        id if id.starts_with("ads_") => ready("ads_cabinet_id_v2"),
        "s11" => true,
        "s12" => ready("s11"),
        "s21" | "s32" => info(),
        "s22" => info() && ready("s21"),
        "s31" => info() && !c.site.is_empty(),
        _ => true,
    }
}

/// The order a step's prerequisites are known in: community first, then the ads chain, then the rest.
fn order() -> Vec<&'static str> {
    let mut ids: Vec<&str> = COMMUNITY_STEPS.to_vec();
    ids.extend(CATALOG_STEPS);
    ids.extend([
        "ads_cabinet_id_v2",
        "ads_rights_v2",
        "ads_requisites_v2",
        "ads_payment_v2",
        "ads_route_v3",
    ]);
    ids.extend(PIXEL_STEPS);
    ids.extend(PIXEL_CHECKS);
    ids.push("ads_result_v3");
    ids
}

/// The states of the group's steps (legacy `g2VkStepStatus`) from the saved results and what they were made for.
pub fn states<'s>(
    c: &Context,
    saved: impl Fn(&str) -> Option<(StepResult, &'s str)>,
) -> HashMap<&'static str, StepState> {
    let mut out: HashMap<&'static str, StepState> = HashMap::new();
    let pixel_off = pixel_not_needed(c.routes);
    for id in order() {
        let state = if CATALOG_STEPS.contains(&id) && c.fields.catalog_use == Some(CatalogUse::No) {
            if c.fields.catalog_reason.is_some() {
                StepState::NotNeeded
            } else {
                StepState::Review
            }
        } else if pixel_off && (PIXEL_STEPS.contains(&id) || PIXEL_CHECKS.contains(&id)) {
            StepState::NotNeeded
        } else {
            match saved(id) {
                None if id == "ads_pixel_v2" && c.fields.pixel_id.is_some() => StepState::Review,
                None => StepState::NotStarted,
                Some((_, fp)) if fp != fingerprint(id, c) => StepState::Recheck,
                Some((StepResult::Done, _)) if !can_pass(id, c, &out) => StepState::Recheck,
                Some((StepResult::Done, _)) => StepState::Ready,
                Some((StepResult::Review, _)) => StepState::Review,
                Some((StepResult::Failed, _)) => StepState::Problem,
                Some((StepResult::NotNeeded, _))
                    if id == "s32" && !(out.get("s11") == Some(&StepState::Ready)) =>
                {
                    StepState::Recheck
                }
                Some((StepResult::NotNeeded, _)) => StepState::NotNeeded,
            }
        };
        out.insert(id, state);
    }
    out
}

/// The hint under the catalog buttons (legacy `g2VkCatalogPassHint`).
pub fn catalog_hint(
    step_id: &str,
    c: &Context,
    states: &HashMap<&str, StepState>,
) -> Option<String> {
    let status = states.get(step_id).copied();
    if status == Some(StepState::NotNeeded)
        || (step_id != "sync_admin" && c.fields.catalog_use == Some(CatalogUse::No))
    {
        return None;
    }
    catalog_blocker(step_id, c, states)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx<'a>(f: &'a Fields, routes: &'a [(String, String)]) -> Context<'a> {
        Context {
            project_id: "p",
            project_name: "Пицца",
            site: "https://example.ru",
            fields: f,
            routes,
        }
    }

    /// docs/domain/01-gates-0-2.md «VK» — values: the ads chain needs a numeric cabinet ID and each step before it.
    #[test]
    fn vk_values_ads_chain() {
        let f = Fields {
            vk_account: Some("12345".into()),
            ..Fields::default()
        };
        let c = ctx(&f, &[]);
        let fp: HashMap<&str, String> = order()
            .into_iter()
            .map(|id| (id, fingerprint(id, &c)))
            .collect();
        let st = states(&c, |id| {
            ["ads_cabinet_id_v2", "ads_requisites_v2"]
                .contains(&id)
                .then(|| (StepResult::Done, fp[id].as_str()))
        });
        assert_eq!(st["ads_cabinet_id_v2"], StepState::Ready);
        // Requisites without rights: the confirmation waits.
        assert_eq!(st["ads_requisites_v2"], StepState::Recheck);
        assert!(can_pass("ads_rights_v2", &c, &st));
        assert!(!can_pass("ads_payment_v2", &c, &st));

        let text = Fields {
            vk_account: Some("Кабинет".into()),
            ..Fields::default()
        };
        assert!(!can_pass(
            "ads_cabinet_id_v2",
            &ctx(&text, &[]),
            &HashMap::new()
        ));
    }

    /// docs/domain/01-gates-0-2.md «VK» — values: a changed cabinet ID or pixel ID asks for a new check.
    #[test]
    fn vk_values_fingerprint() {
        let a = Fields {
            vk_account: Some("1".into()),
            pixel_id: Some("2".into()),
            ..Fields::default()
        };
        let b = Fields {
            pixel_id: Some("3".into()),
            ..a.clone()
        };
        let routes = [("x".to_owned(), "website".to_owned())];
        assert_ne!(
            fingerprint("ads_pixel_v2", &ctx(&a, &routes)),
            fingerprint("ads_pixel_v2", &ctx(&b, &routes))
        );
        assert_eq!(
            fingerprint("ads_rights_v2", &ctx(&a, &routes)),
            fingerprint("ads_rights_v2", &ctx(&b, &routes))
        );
        assert_ne!(
            fingerprint("ads_cookie_v3", &ctx(&a, &routes)),
            fingerprint("ads_cookie_v3", &ctx(&b, &routes))
        );
    }

    /// docs/domain/01-gates-0-2.md «VK» — values: no product leads to the site → the pixel steps are not needed.
    #[test]
    fn vk_values_pixel_not_needed() {
        let f = Fields::default();
        let routes = [
            ("a".to_owned(), "messenger".to_owned()),
            ("b".to_owned(), "lead_form".to_owned()),
        ];
        let st = states(&ctx(&f, &routes), |_| None);
        assert_eq!(st["ads_pixel_v2"], StepState::NotNeeded);
        assert_eq!(st["ads_cookie_v3"], StepState::NotNeeded);
        assert_eq!(st["ads_route_v3"], StepState::NotStarted);
        assert!(!pixel_not_needed(&[]));
        // A saved pixel ID without a confirmation asks for a check.
        let with = Fields {
            pixel_id: Some("7".into()),
            ..Fields::default()
        };
        assert_eq!(
            states(&ctx(&with, &[]), |_| None)["ads_pixel_v2"],
            StepState::Review
        );
    }

    /// docs/domain/01-gates-0-2.md «VK» — values: the catalog decision and the order of the catalog steps.
    #[test]
    fn vk_values_catalog() {
        let no = Fields {
            catalog_use: Some(CatalogUse::No),
            ..Fields::default()
        };
        assert_eq!(
            states(&ctx(&no, &[]), |_| None)["sync_goods"],
            StepState::Review
        );
        let reason = Fields {
            catalog_reason: Some("Только услуги".into()),
            ..no.clone()
        };
        let c = ctx(&reason, &[]);
        let st = states(&c, |_| None);
        assert_eq!(st["sync_ready"], StepState::NotNeeded);
        assert_eq!(catalog_hint("sync_goods", &c, &st), None);
        assert_eq!(catalog_hint("sync_admin", &c, &st), None);
        // Without the reason 5.1 asks for the decision.
        let c = ctx(&no, &[]);
        let st = states(&c, |_| None);
        assert_eq!(
            catalog_hint("sync_admin", &c, &st).as_deref(),
            Some("Выберите «Да», чтобы отмечать шаги каталога.")
        );

        let open = Fields::default();
        let c = ctx(&open, &[]);
        let st = states(&c, |_| None);
        assert_eq!(
            catalog_blocker("sync_goods", &c, &st).as_deref(),
            Some("Сначала отметьте шаг 5.1.")
        );
        assert_eq!(
            catalog_blocker("sync_admin", &c, &st).as_deref(),
            Some("Сначала подтвердите сообщество в шаге 1.1.")
        );
        assert_eq!(catalog_blocker("sync_ready", &c, &st), None);
    }
}
