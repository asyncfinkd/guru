//! Gate 2 «Яндекс Вебмастер · Компания» (legacy `gate2-webmaster-unified.js`: `G2WM_SECTIONS`, `g2wmStepStatus`,
//! `g2wmAggregate`, `g2wmFingerprintValue`, `g2wmManualAvailable`, `g2wmIndexingPages`).
//! Rules: docs/domain/01-gates-0-2.md «Яндекс Вебмастер · Компания».
//!
//! Live shows five steps in three sections. 1.1 and 1.2 are decided by the Webmaster API read when there is one,
//! else by the user's observation in the service: «Подтвердить успешную проверку в сервисе», «В сервисе обнаружена
//! ошибка», «Данных пока нет». 2.1, 2.2 and 3.4 are automatic checks of the published pages and Sitemap
//! (`crate::webmaster_audit`); before the first run they stay «Не начато».

use std::collections::{BTreeMap, BTreeSet};

use url::Url;

use crate::marketing::{ChannelRow, InfraRow, ToolStatus};
use crate::platform::{PageType, Platform};
use crate::product_yandex::{normalized_webmaster_url, webmaster_page};
use crate::site_check::Verdict;
use crate::traffic_services::{ServiceStatus, StepResult, StepState};

pub const SERVICE_ID: &str = "company-webmaster";

/// A step of the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    pub number: &'static str,
    /// Checked by the user in the service (1.1, 1.2); otherwise an automatic check.
    pub manual: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Section {
    pub number: &'static str,
    pub steps: &'static [Step],
}

const fn step(id: &'static str, number: &'static str, manual: bool) -> Step {
    Step { id, number, manual }
}

/// «1. Подключение сайта», «2. Доступность для индексирования», «3. Подготовка к индексации» (live omits 3.1–3.3,
/// which moved to the Gate 4 monitoring).
pub const SECTIONS: [Section; 3] = [
    Section {
        number: "1",
        steps: &[step("s11", "1.1", true), step("s12", "1.2", true)],
    },
    Section {
        number: "2",
        steps: &[step("s21", "2.1", false), step("s22", "2.2", false)],
    },
    Section {
        number: "3",
        steps: &[step("s34", "3.4", false)],
    },
];

pub fn step_by_id(id: &str) -> Option<&'static Step> {
    SECTIONS
        .iter()
        .flat_map(|s| s.steps.iter())
        .find(|s| s.id == id)
}

/// Gate 0 asks for the block (legacy `g2c2Applicability("webmaster")`): not when the «Яндекс Вебмастер»
/// infrastructure row or the «SEO · Страницы сайта» channel is «Не требуется».
pub fn needed(infra: &[InfraRow], channels: &[ChannelRow]) -> bool {
    let off = |s: Option<ToolStatus>| s == Some(ToolStatus::NotNeeded);
    let infra_off = infra
        .iter()
        .find(|r| r.name == "Яндекс Вебмастер")
        .is_some_and(|r| off(r.status));
    let seo_off = channels
        .iter()
        .find(|c| c.platform == "SEO" && c.kind == "Страницы сайта")
        .is_some_and(|c| off(c.status));
    !infra_off && !seo_off
}

/// What a mark of 1.1 / 1.2 was made for (legacy `g2wmFingerprintValue`): the main address and the Gate 2
/// platform (not ported, always empty).
pub fn fingerprint(step_id: &str, address: &str) -> String {
    let deps: Vec<&str> = match step_id {
        "s11" | "s12" => vec![address.trim(), ""],
        _ => vec![],
    };
    serde_json::to_string(&deps).expect("strings serialize")
}

/// The inputs of a step's status.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub needed: bool,
    /// The main address: the Gate 0 «Платформа» home page, else the passport website (legacy `g2wmMainAddress`).
    pub address: &'a str,
    /// The site the checks address exists (legacy `g2AutoSiteTarget`: a usable passport website); without it the
    /// user cannot confirm 1.1 / 1.2 (`g2wmManualAvailable`).
    pub site_target: bool,
}

/// The state of a step from its saved mark (result, what it was made for; legacy `g2wmStepStatus`):
/// a mark for other inputs → «Требует повторной проверки»; «В сервисе обнаружена ошибка» → «Проблема»;
/// «Данных пока нет» → «Требует проверки»; a confirmation of 1.1 without an https address → «В работе», without a
/// site to check → «Требует проверки», else «Готово». `automatic` (`webmaster_audit::automatic`) decides first;
/// without it the automatic steps stay «Не начато».
pub fn step_state(
    step: &Step,
    ctx: &Context<'_>,
    saved: Option<(StepResult, &str)>,
    automatic: Option<StepState>,
) -> StepState {
    if !ctx.needed {
        return StepState::NotNeeded;
    }
    if let Some(state) = automatic {
        return state;
    }
    if !step.manual {
        return StepState::NotStarted;
    }
    let Some((result, made_for)) = saved else {
        return StepState::NotStarted;
    };
    if made_for != fingerprint(step.id, ctx.address) {
        return StepState::Recheck;
    }
    match result {
        StepResult::Failed => StepState::Problem,
        StepResult::Review => StepState::NeedsCheck,
        StepResult::Done if step.id == "s11" && !is_https(ctx.address) => StepState::InProgress,
        StepResult::Done if ctx.site_target => StepState::Ready,
        StepResult::Done => StepState::NeedsCheck,
        StepResult::NotNeeded => StepState::NotStarted,
    }
}

fn is_https(address: &str) -> bool {
    address
        .get(..8)
        .is_some_and(|p| p.eq_ignore_ascii_case("https://"))
}

/// Status of steps (a section or the block; legacy `g2wmAggregate`): all «Не требуется» → «Не требуется»; a problem
/// wins; all ready → «Готово»; anything ready, in progress or waiting for a check → «В работе»; else «Не начато».
pub fn aggregate(states: &[StepState]) -> ServiceStatus {
    if !states.is_empty() && states.iter().all(|s| *s == StepState::NotNeeded) {
        ServiceStatus::NotNeeded
    } else if states.contains(&StepState::Problem) {
        ServiceStatus::Problem
    } else if !states.is_empty() && states.iter().all(|s| *s == StepState::Ready) {
        ServiceStatus::Ready
    } else if states.iter().any(|s| {
        matches!(
            s,
            StepState::Ready | StepState::InProgress | StepState::NeedsCheck | StepState::Recheck
        )
    }) {
        ServiceStatus::InProgress
    } else {
        ServiceStatus::NotStarted
    }
}

/// A page of Gate 0 «Платформа» with its URL: key `fixed:<id>`, `category:<id>`, `product:<id>` or `custom:<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitePage {
    pub key: String,
    pub name: String,
    pub url: String,
}

/// Fixed pages whose missing URL is reported (legacy `g2wmIndexingPages`).
const LISTED_FIXED: [&str; 6] = ["home", "catalog", "contacts", "delivery", "about", "blog"];
/// Service and legal pages: their indexing limits are expected, so they are never reported.
pub const TECHNICAL: [&str; 8] = [
    "not_found",
    "thank_you",
    "privacy",
    "data_consent",
    "offer",
    "returns",
    "company_details",
    "user_agreement",
];

/// The name of a fixed page in this block (live «Доставка и оплата»; the hub keeps its own name).
pub fn fixed_name(id: &str) -> Option<&'static str> {
    Some(match id {
        "home" => "Главная страница",
        "contacts" => "Контакты",
        "delivery" => "Доставка и оплата",
        "about" => "О нас / история бренда",
        "blog" => "СТРАНИЦА БЛОГА",
        _ => return None,
    })
}

/// A published address: an absolute http(s) URL outside the Tilda editor (legacy `publicUrl`), and whether it
/// points at a part of a page (`#…`).
fn published(url: &str) -> (bool, bool) {
    let Ok(u) = Url::parse(url.trim()) else {
        return (false, false);
    };
    let anchor = u.fragment().is_some_and(|f| !f.is_empty());
    let editor = matches!(u.host_str(), Some("tilda.cc" | "www.tilda.cc"));
    (matches!(u.scheme(), "http" | "https") && !editor, anchor)
}

/// «Страницы без опубликованного URL» (legacy `g2wmIndexingPages` without `publicUrl`): the listed fixed pages,
/// categories, products and added pages that have no published address; service and legal pages and parts of
/// pages are left out. Fixed pages come first in the live order (home, hub, contacts, delivery, about, blog).
pub fn unpublished(pages: &[SitePage]) -> Vec<&SitePage> {
    let rank = |p: &SitePage| match p.key.strip_prefix("fixed:") {
        Some(id) => LISTED_FIXED
            .iter()
            .position(|f| *f == id)
            .unwrap_or(LISTED_FIXED.len()),
        None => LISTED_FIXED.len() + 1,
    };
    let mut out: Vec<&SitePage> = pages
        .iter()
        .filter(|p| {
            if let Some(id) = p.key.strip_prefix("fixed:")
                && (TECHNICAL.contains(&id)
                    || p.url.trim().is_empty() && !LISTED_FIXED.contains(&id))
            {
                return false;
            }
            let (public, anchor) = published(&p.url);
            !public && !anchor
        })
        .collect();
    out.sort_by_key(|p| rank(p));
    out
}

/// The published Gate 0 pages the crawl knows (legacy `g2wmDiagnosticInputs`): a public URL without an anchor;
/// the 404 role excludes that URL from page checks, even if it is listed in a Sitemap.
pub fn known_pages(pages: &[SitePage]) -> Vec<crate::webmaster_audit::KnownPage> {
    pages
        .iter()
        .filter(|p| {
            let (public, anchor) = published(&p.url);
            public && !anchor
        })
        .map(|p| crate::webmaster_audit::KnownPage {
            url: p.url.trim().to_owned(),
            name: p.name.clone(),
            service_404: p.key == "fixed:not_found",
            indexable: !p
                .key
                .strip_prefix("fixed:")
                .is_some_and(|id| TECHNICAL.contains(&id)),
        })
        .collect()
}

/// Company URLs with current evidence that they are indexable. The count is for
/// published company URLs whose technical checks are still missing or inconclusive.
pub fn recrawl_pages(
    pages: &[SitePage],
    platform: &Platform,
    target: &str,
    checked: &[crate::webmaster_audit::PageResult],
) -> (Vec<SitePage>, usize) {
    let excluded_keys: BTreeSet<_> = platform
        .pages
        .iter()
        .filter(|p| p.page_type == PageType::Product)
        .map(|p| format!("custom:{}", p.id))
        .collect();
    let excluded = |p: &SitePage| {
        p.key.starts_with("product:")
            || excluded_keys.contains(&p.key)
            || p.key
                .strip_prefix("fixed:")
                .is_some_and(|id| TECHNICAL.contains(&id))
    };
    let excluded_urls: BTreeSet<_> = pages
        .iter()
        .filter(|p| excluded(p))
        .filter_map(|p| normalized_webmaster_url(&p.url))
        .collect();
    let checked: BTreeMap<_, _> = checked.iter().map(|p| (p.input.as_str(), p)).collect();
    let mut selected = Vec::new();
    let mut seen = BTreeSet::new();
    let mut unchecked = 0;
    for p in pages
        .iter()
        .filter(|p| !excluded(p) && published(&p.url) == (true, false))
    {
        let Some(url) = normalized_webmaster_url(&p.url).filter(|url| url.starts_with(target))
        else {
            continue;
        };
        if target.is_empty() || excluded_urls.contains(&url) || !seen.insert(url.clone()) {
            continue;
        }
        match checked.get(url.as_str()) {
            None => unchecked += 1,
            Some(p) if p.result == Verdict::Unknown => unchecked += 1,
            Some(evidence)
                if evidence.result == Verdict::Passed
                    && !excluded_urls.contains(&evidence.url)
                    && webmaster_page((*evidence).clone()).result == Verdict::Passed =>
            {
                selected.push(SitePage { url, ..p.clone() });
            }
            _ => {}
        }
    }
    (selected, unchecked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::marketing::{ChannelRow, InfraRow};

    #[test]
    fn recrawl_lists_only_verified_company_pages() {
        let target = "https://shop.ru/";
        let page = |key: &str, path: &str| SitePage {
            key: key.to_owned(),
            url: format!("{target}{path}"),
            name: key.to_owned(),
        };
        let pages = [
            page("fixed:home", ""),
            page("fixed:catalog", "collections"),
            page("fixed:about", "collections"),
            page("category:1", "shirts"),
            page("category:2", "unchecked"),
            page("product:1", "product"),
            page("custom:duplicate-product", "product"),
            page("fixed:not_found", "missing"),
            page("custom:technical", "missing"),
            page("custom:anchor", "collections#anchor"),
        ];
        let checked = pages
            .iter()
            .filter(|p| p.key != "category:2")
            .map(|p| crate::webmaster_audit::PageResult {
                input: p.url.clone(),
                url: p.url.clone(),
                name: p.name.clone(),
                code: Some(200),
                available: true,
                rule: String::new(),
                canonical: String::new(),
                result: if p.key == "category:1" {
                    Verdict::Failed
                } else {
                    Verdict::Passed
                },
                issues: if p.key == "category:1" {
                    vec!["noindex".into()]
                } else {
                    vec![]
                },
                not_started: None,
            })
            .collect::<Vec<_>>();
        let (eligible, unchecked) = recrawl_pages(&pages, &Platform::default(), target, &checked);
        assert_eq!(
            eligible.iter().map(|p| p.key.as_str()).collect::<Vec<_>>(),
            ["fixed:home", "fixed:catalog"]
        );
        assert_eq!(unchecked, 1);
        assert!(
            recrawl_pages(&pages, &Platform::default(), target, &[])
                .0
                .is_empty()
        );
    }

    fn ctx(address: &str) -> Context<'_> {
        Context {
            needed: true,
            address,
            site_target: true,
        }
    }

    /// «Яндекс Вебмастер · Компания»: five steps in three sections, 1.1 and 1.2 checked by hand.
    #[test]
    fn webmaster_company_sections() {
        let ids: Vec<&str> = SECTIONS
            .iter()
            .flat_map(|s| s.steps.iter().map(|x| x.number))
            .collect();
        assert_eq!(ids, ["1.1", "1.2", "2.1", "2.2", "3.4"]);
        assert!(step_by_id("s12").unwrap().manual);
        assert!(!step_by_id("s34").unwrap().manual);
        assert!(step_by_id("s31").is_none());
    }

    /// «Яндекс Вебмастер · Компания»: «Не требуется» from Gate 0.
    #[test]
    fn webmaster_company_not_needed() {
        let infra = |status| InfraRow {
            key: Some("yandex-webmaster"),
            name: "Яндекс Вебмастер".into(),
            hint: None,
            group: None,
            status,
            comment: None,
        };
        let seo = |status| ChannelRow {
            key: Some("seo"),
            channel: "SEO".into(),
            platform: "SEO".into(),
            kind: "Страницы сайта".into(),
            materials: String::new(),
            status,
        };
        assert!(needed(&[infra(None)], &[seo(Some(ToolStatus::Works))]));
        assert!(!needed(&[infra(Some(ToolStatus::NotNeeded))], &[]));
        assert!(!needed(&[], &[seo(Some(ToolStatus::NotNeeded))]));
    }

    /// «Яндекс Вебмастер · Компания»: what a mark was made for and the step states.
    #[test]
    fn webmaster_company_step_state() {
        let s11 = step_by_id("s11").unwrap();
        let s12 = step_by_id("s12").unwrap();
        let s21 = step_by_id("s21").unwrap();
        let https = "https://a.ru";
        let fp = fingerprint("s11", https);
        assert_eq!(fp, r#"["https://a.ru",""]"#);
        assert_eq!(fingerprint("s21", https), "[]");
        let c = ctx(https);
        let done = |f: &str| Some((StepResult::Done, f.to_owned()));
        let st = |s: &Step, c: &Context<'_>, saved: Option<(StepResult, String)>| {
            step_state(s, c, saved.as_ref().map(|(r, f)| (*r, f.as_str())), None)
        };
        assert_eq!(st(s11, &c, None), StepState::NotStarted);
        assert_eq!(st(s11, &c, done(&fp)), StepState::Ready);
        assert_eq!(st(s12, &c, done(&fp)), StepState::Ready);
        // Another address: the mark needs a recheck.
        assert_eq!(st(s11, &ctx("https://b.ru"), done(&fp)), StepState::Recheck);
        assert_eq!(
            st(s11, &c, Some((StepResult::Failed, fp.clone()))),
            StepState::Problem
        );
        assert_eq!(
            st(s12, &c, Some((StepResult::Review, fp.clone()))),
            StepState::NeedsCheck
        );
        // 1.1 needs an https main address; without a site to check a confirmation does not count.
        let http = "http://a.ru";
        let fp_http = fingerprint("s11", http);
        assert_eq!(st(s11, &ctx(http), done(&fp_http)), StepState::InProgress);
        assert_eq!(st(s12, &ctx(http), done(&fp_http)), StepState::Ready);
        let no_site = Context {
            site_target: false,
            ..c
        };
        assert_eq!(st(s12, &no_site, done(&fp)), StepState::NeedsCheck);
        // Automatic steps wait for their first run; an automatic state wins over a mark, «Не требуется» over all.
        assert_eq!(st(s21, &c, done("[]")), StepState::NotStarted);
        assert_eq!(
            step_state(s21, &c, None, Some(StepState::Problem)),
            StepState::Problem
        );
        assert_eq!(
            step_state(
                s11,
                &c,
                Some((StepResult::Failed, fp.as_str())),
                Some(StepState::Ready)
            ),
            StepState::Ready
        );
        let off = Context { needed: false, ..c };
        assert_eq!(st(s21, &off, None), StepState::NotNeeded);
        assert_eq!(
            step_state(s21, &off, None, Some(StepState::Ready)),
            StepState::NotNeeded
        );
    }

    /// «Яндекс Вебмастер · Компания»: section and block status (legacy `g2wmAggregate`).
    #[test]
    fn webmaster_company_aggregate() {
        use StepState as S;
        assert_eq!(
            aggregate(&[S::NotNeeded, S::NotNeeded]),
            ServiceStatus::NotNeeded
        );
        assert_eq!(aggregate(&[S::Ready, S::Problem]), ServiceStatus::Problem);
        assert_eq!(aggregate(&[S::Ready, S::Ready]), ServiceStatus::Ready);
        assert_eq!(
            aggregate(&[S::Recheck, S::NotStarted]),
            ServiceStatus::InProgress
        );
        assert_eq!(aggregate(&[S::NeedsCheck]), ServiceStatus::InProgress);
        assert_eq!(
            aggregate(&[S::NotStarted, S::NotStarted]),
            ServiceStatus::NotStarted
        );
    }

    /// «Яндекс Вебмастер · Компания» → «Страницы без опубликованного URL».
    #[test]
    fn webmaster_company_unpublished_pages() {
        let page = |key: &str, url: &str| SitePage {
            key: key.into(),
            name: key.into(),
            url: url.into(),
        };
        let pages = [
            page("product:0", ""),
            page("fixed:blog", ""),
            page("fixed:home", ""),
            page("fixed:catalog", "https://a.ru/catalog"),
            page("fixed:payment", ""),
            page("fixed:payment2", "a.ru/pay"),
            page("fixed:privacy", ""),
            page("fixed:offer", "nope"),
            page("category:1", "https://tilda.cc/page1.html"),
            page("product:2", ""),
            page("custom:3", "https://a.ru/#form"),
            page("custom:4", "ftp://a.ru/x"),
        ];
        let keys: Vec<&str> = unpublished(&pages).iter().map(|p| p.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "fixed:home",
                "fixed:blog",
                "fixed:payment2",
                "product:0",
                "category:1",
                "product:2",
                "custom:4"
            ]
        );
        assert_eq!(fixed_name("delivery"), Some("Доставка и оплата"));
        assert_eq!(fixed_name("payment"), None);
    }
}
