//! «Как выгрузить и импортировать отчёт»: the reports a tool's guide describes
//! and the text of each. Port of `export-guide.ts`.

use guru_contracts::{EvaluationCategory, EvaluationPlatform, EvaluationTool};

use crate::i18n::{Options, exists, t, ta, translate_value};

/// Where an export is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    Direct,
    DirectExport,
    DirectGroups,
    DirectLibrary,
    DirectQueries,
    DirectSites,
    Webmaster,
    Metrika,
    SearchConsole,
    SearchConsoleMetrics,
    Analytics,
    GoogleAds,
    Youtube,
    VkAds,
    VkContent,
    Meta,
    TelegramAds,
    TelegramContent,
    Email,
    Tilda,
    GoogleBusiness,
    YandexBusiness,
}

impl Source {
    /// The official service and its help page.
    const fn links(self) -> (&'static str, &'static str) {
        match self {
            Self::Direct => (
                "https://direct.yandex.ru/",
                "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard",
            ),
            Self::DirectExport => (
                "https://direct.yandex.ru/",
                "https://b2b.yandex.ru/adv/news/master-otchetov-minus-frazy-csv",
            ),
            Self::DirectGroups => (
                "https://direct.yandex.ru/",
                "https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/group-metrics",
            ),
            Self::DirectLibrary => (
                "https://direct.yandex.ru/",
                "https://yandex.ru/support/direct/ru/statistics/library",
            ),
            Self::DirectQueries => (
                "https://direct.yandex.ru/",
                "https://yandex.ru/support/direct/ru/statistics/library/search-queries",
            ),
            Self::DirectSites => (
                "https://direct.yandex.ru/",
                "https://yandex.ru/support/direct/ru/statistics/library/platforms-report",
            ),
            Self::Webmaster => (
                "https://webmaster.yandex.ru/",
                "https://yandex.ru/support/webmaster/ru/service/queries-export",
            ),
            Self::Metrika => (
                "https://metrika.yandex.ru/",
                "https://yandex.ru/support/metrica/ru/reports/report-general",
            ),
            Self::SearchConsole => (
                "https://search.google.com/search-console/",
                "https://support.google.com/webmasters/answer/12919797",
            ),
            Self::SearchConsoleMetrics => (
                "https://search.google.com/search-console/",
                "https://support.google.com/webmasters/answer/7576553?hl=ru",
            ),
            Self::Analytics => (
                "https://analytics.google.com/",
                "https://support.google.com/analytics/answer/9317657?hl=ru",
            ),
            Self::GoogleAds => (
                "https://ads.google.com/",
                "https://support.google.com/google-ads/answer/2404176",
            ),
            Self::Youtube => (
                "https://studio.youtube.com/",
                "https://support.google.com/youtube/answer/9717005?hl=ru",
            ),
            Self::VkAds => (
                "https://ads.vk.ru/",
                "https://ads.vk.ru/ru/help/statistics/report",
            ),
            Self::VkContent => ("https://vk.com/", "https://dev.vk.com/ru/method/stats.get"),
            Self::Meta => (
                "https://business.facebook.com/",
                "https://www.facebook.com/business/help",
            ),
            Self::TelegramAds => (
                "https://ads.telegram.org/",
                "https://ads.telegram.org/getting-started",
            ),
            Self::TelegramContent => (
                "https://web.telegram.org/",
                "https://core.telegram.org/api/stats",
            ),
            Self::Email => (
                "https://cp.unisender.com/",
                "https://www.unisender.com/ru/support/reports/kak-skachat-otchet-po-svodnoj-analitike/",
            ),
            Self::Tilda => ("https://tilda.cc/", "https://help-ru.tilda.cc/statistics"),
            Self::GoogleBusiness => (
                "https://business.google.com/",
                "https://support.google.com/business/answer/9918094?hl=ru",
            ),
            Self::YandexBusiness => (
                "https://business.yandex.ru/",
                "https://yandex.ru/support/business/ru/",
            ),
        }
    }
}

#[derive(Clone, Copy)]
enum Placement {
    Search,
    Networks,
}

/// A report of a guide; its texts are `evaluation.reports.<id>`.
#[derive(Clone, Copy)]
struct Report {
    id: &'static str,
    source: Option<Source>,
    /// The export of the service is not confirmed: one prepared file.
    unverified: bool,
    placement: Option<Placement>,
}

const fn verified(id: &'static str, source: Source) -> Report {
    Report {
        id,
        source: Some(source),
        unverified: false,
        placement: None,
    }
}

const fn placed(id: &'static str, source: Source, placement: Placement) -> Report {
    Report {
        placement: Some(placement),
        ..verified(id, source)
    }
}

const CAMPAIGNS: Report = verified("direct_campaigns", Source::DirectLibrary);
const ADS: Report = verified("direct_ads", Source::Direct);

/// «Поиск»: every report of «Директ» but «Площадки РСЯ»; «РСЯ»: campaigns, ads
/// and placements.
fn reports_of(tool: EvaluationTool) -> Vec<Report> {
    use EvaluationTool as T;
    let unverified = |source| {
        vec![Report {
            id: tool.as_str(),
            source,
            unverified: true,
            placement: None,
        }]
    };
    match tool {
        T::YandexSearch => vec![
            CAMPAIGNS,
            placed("direct_queries", Source::DirectQueries, Placement::Search),
            placed("direct_targetings", Source::DirectGroups, Placement::Search),
            ADS,
        ],
        T::YandexRsya => vec![
            CAMPAIGNS,
            ADS,
            placed("direct_sites", Source::DirectSites, Placement::Networks),
        ],
        T::YandexOrganic => vec![verified("seo", Source::Webmaster)],
        T::YandexMetrika => vec![verified("site_traffic", Source::Metrika)],
        T::GoogleOrganic => vec![
            verified("gsc_queries", Source::SearchConsole),
            verified("gsc_pages", Source::SearchConsoleMetrics),
        ],
        T::GoogleAnalytics => vec![verified("ga4", Source::Analytics)],
        T::GoogleSearch => vec![verified("search", Source::GoogleAds)],
        T::GoogleDisplay => vec![verified("display", Source::GoogleAds)],
        T::YoutubeContent => vec![verified("video", Source::Youtube)],
        T::YoutubeVideo => vec![verified("video_ads", Source::GoogleAds)],
        T::Email => vec![verified("mail_summary", Source::Email)],
        T::VkAds => unverified(Some(Source::VkAds)),
        T::VkContent => unverified(Some(Source::VkContent)),
        T::MetaAds | T::InstagramContent | T::FacebookContent => unverified(Some(Source::Meta)),
        T::TelegramAds => unverified(Some(Source::TelegramAds)),
        T::TelegramContent | T::TelegramSeeding => unverified(Some(Source::TelegramContent)),
        T::Site | T::ArticlesCases => unverified(Some(Source::Tilda)),
        T::YandexBusiness | T::ReviewCollection => unverified(Some(Source::YandexBusiness)),
        T::GoogleBusiness => unverified(Some(Source::GoogleBusiness)),
        T::AbandonedCart => unverified(Some(Source::Email)),
        T::OnlineChat | T::OnlinePayment | T::Referral | T::Loyalty | T::Pr => unverified(None),
    }
}

/// The line under the tool name: none for «Поиск», «РСЯ» and «Вебмастер»; the
/// title of an unconfirmed export, else the purpose of the first report.
pub fn tool_purpose(tool: EvaluationTool) -> Option<String> {
    if is_direct(tool) || tool == EvaluationTool::YandexOrganic {
        return None;
    }
    let first = *reports_of(tool).first()?;
    let text = if first.unverified { "title" } else { "purpose" };
    Some(t(&format!("evaluation.reports.{}.{text}", first.id)))
}

fn is_direct(tool: EvaluationTool) -> bool {
    matches!(
        tool,
        EvaluationTool::YandexSearch | EvaluationTool::YandexRsya
    )
}

/// Where the card is: its platform and category, none for the Yandex tools that
/// are listed on their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub platform: EvaluationPlatform,
    pub category: Option<EvaluationCategory>,
}

/// Whose guide: the company, by the project's name, or a product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideScope {
    pub name: String,
    pub product: Option<String>,
}

pub struct GuideReport {
    pub id: &'static str,
    pub title: String,
    pub what: [String; 2],
    /// The link above the steps; none without a confirmed service.
    pub service: Option<&'static str>,
    pub steps: Vec<String>,
    pub help: Vec<(&'static str, String)>,
    pub checks: Vec<String>,
}

pub struct Guide {
    pub context: String,
    pub reports: Vec<GuideReport>,
}

fn list(key: &str) -> Vec<String> {
    let value = translate_value(key, Options::default());
    let items = value.as_array().into_iter().flatten();
    items
        .filter_map(|item| item.as_str().map(str::to_owned))
        .collect()
}

fn optional(key: &str) -> Option<String> {
    exists(key).then(|| t(key)).filter(|text| !text.is_empty())
}

fn tg(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.guide.{key}"), args)
}

/// The guide of a tool with no campaign, cabinet or period chosen.
pub fn export_guide(tool: EvaluationTool, place: Place, scope: &GuideScope) -> Guide {
    let own = |field: &str| t(&format!("evaluation.tools.{}.{field}", tool.as_str()));
    let category = |name: &str| t(&format!("evaluation.categories.{name}"));
    let platform = t(&format!("evaluation.platforms.{}", place.platform.as_str()));
    let period = tg("periodNone", &[]);
    let label = own("label");
    let path = match place.category {
        _ if is_direct(tool) => vec![
            platform.clone(),
            category("ads"),
            t("evaluation.directFamily"),
            label,
        ],
        None => vec![label],
        Some(own) => vec![platform.clone(), category(own.as_str()), label],
    }
    .join(" → ");
    let object = match &scope.product {
        None => tg("scopeCompany", &[("name", &scope.name)]),
        Some(id) => tg("scopeProduct", &[("name", &scope.name), ("id", id)]),
    };
    let context = tg(
        "context",
        &[
            ("platform", &platform),
            ("tool", &own("name")),
            ("scope", &object),
            ("campaign", &tg("campaignNone", &[])),
            ("account", &tg("accountNone", &[])),
            ("period", &period),
        ],
    );
    let reports = reports_of(tool)
        .into_iter()
        .map(|report| guide_report(tool, report, scope, &path, &period))
        .collect();
    Guide { context, reports }
}

fn guide_report(
    tool: EvaluationTool,
    report: Report,
    scope: &GuideScope,
    path: &str,
    period: &str,
) -> GuideReport {
    let key = |field: &str| format!("evaluation.reports.{}.{field}", report.id);
    let step = |name: &str, args: &[(&str, &str)]| tg(&format!("steps.{name}"), args);
    let title = t(&key("title"));
    let columns = list(&key("columns")).join(", ");
    let columns = [("columns", columns.as_str())];
    let mut steps = Vec::new();
    if report.source.is_some() {
        steps.push(step("account", &[]));
    }
    if is_direct(tool) {
        let placement = match (report.placement, tool) {
            (Some(Placement::Search), _) | (None, EvaluationTool::YandexSearch) => "search",
            _ => "networks",
        };
        let placement = t(&format!("evaluation.placements.{placement}"));
        steps.extend([
            t(&key("path")),
            step("directCampaign", &[("period", period)]),
            step("directGroups", &[("group", &t(&key("group")))]),
            step("directPlacement", &[("placement", &placement)]),
            step("directSettings", &[]),
            step("directDownload", &[]),
        ]);
    } else if report.unverified {
        steps.push(step("unverified", &[]));
    } else {
        steps.extend(list(&key("steps")));
    }
    let level = scope.product.as_ref().map_or("company", |_| "product");
    let back = tg(&format!("scopePath.{level}"), &[]);
    steps.extend([step("downloads", &[]), step("columns", &columns)]);
    steps.extend(optional(&key("mapping")));
    steps.extend([
        step("sheets", &[]),
        step("back", &[("scope", &back), ("path", path)]),
        step("button", &[]),
        step("preview", &[("period", period)]),
        match &scope.product {
            Some(id) => step("ownerProduct", &[("id", id)]),
            None => step("ownerCompany", &[]),
        },
        step("repeat", &[]),
        step("confirm", &[]),
        step("results", &[]),
    ]);

    let (need, help) = if report.unverified {
        ("needUnverified", "helpUnverified")
    } else {
        ("need", "help")
    };
    let need = tg(need, &[("title", &title), columns[0]]);
    let purpose = if report.unverified {
        tg("unverifiedPurpose", &[])
    } else {
        t(&key("purpose"))
    };
    let help_sources = report
        .source
        .into_iter()
        .chain(is_direct(tool).then_some(Source::DirectExport));
    let mut checks: Vec<_> = optional(&key("limit")).into_iter().collect();
    checks.push(tg("checks.headers", &columns));
    checks.extend(
        ["units", "unrecognised", "loaded", "duplicate", "done"]
            .map(|name| tg(&format!("checks.{name}"), &[])),
    );
    GuideReport {
        id: report.id,
        what: [purpose, need],
        title: if report.unverified {
            title + &tg("unverifiedSuffix", &[])
        } else {
            title
        },
        service: report.source.map(|source| source.links().0),
        steps,
        help: help_sources
            .map(|source| (source.links().1, tg(help, &[])))
            .collect(),
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use EvaluationCategory as C;
    use EvaluationPlatform as P;
    use EvaluationTool as T;

    fn guide(tool: T, platform: P, category: Option<C>) -> Guide {
        let company = GuideScope {
            name: "test".into(),
            product: None,
        };
        export_guide(tool, Place { platform, category }, &company)
    }

    #[test]
    fn a_confirmed_export_of_the_company() {
        let guide = guide(T::GoogleAnalytics, P::Google, Some(C::Analytics));
        assert_eq!(
            guide.context,
            "Google → Google Analytics 4 · Компания: test · кампания: не выбрана · кабинет: определяется источником · период ещё не выбран: задайте его во внешнем сервисе и сверьте в предпросмотре GURU"
        );
        let [report] = &guide.reports[..] else {
            panic!("one report")
        };
        assert_eq!(report.title, "GA4: сеансы и выбранное событие");
        assert_eq!(
            report.what[1],
            "Нужен табличный отчёт: GA4: сеансы и выбранное событие. Показатели: URL, Сеансы. Результат — факты и применимые сравнения этого инструмента в Gate4."
        );
        assert_eq!(report.service, Some("https://analytics.google.com/"));
        assert_eq!(report.steps.len(), 16);
        assert_eq!(
            report.steps[9],
            "Вернитесь в Gate4 → Компания → Google → Аналитика → Google Analytics 4. Выбранный контекст уже передаётся общему импорту."
        );
        assert_eq!(
            report.steps[12],
            "Неатрибутированные данные оставьте компании. Не назначайте продукт по сходству названия кампании."
        );
        assert_eq!(
            report.help,
            [(
                "https://support.google.com/analytics/answer/9317657?hl=ru",
                "Официальная справка".to_owned()
            )]
        );
        assert_eq!(report.checks.len(), 7);
        assert!(report.checks[0].starts_with("PDF не импортируется."));
    }

    #[test]
    fn an_unconfirmed_export() {
        let guide = guide(T::MetaAds, P::Meta, Some(C::Ads));
        let report = &guide.reports[0];
        assert_eq!(
            report.title,
            "Meta Ads: рекламные кампании · экспорт не подтверждён"
        );
        assert_eq!(
            report.what[0],
            "Показать только фактически предоставленные показатели выбранного инструмента."
        );
        assert!(report.steps[1].starts_with("Путь внешнего экспорта требует проверки."));
        assert!(report.steps[5].contains("Компания → Meta → Реклама → Meta Ads."));
        assert_eq!(
            report.help[0].1,
            "Официальная справка · путь экспорта требует проверки"
        );
        assert_eq!(
            tool_purpose(T::MetaAds).as_deref(),
            Some("Meta Ads: рекламные кампании")
        );
    }

    #[test]
    fn the_reports_of_direct() {
        let ids = |tool| {
            let reports = reports_of(tool).into_iter();
            reports.map(|report| report.id).collect::<Vec<_>>()
        };
        assert_eq!(
            ids(T::YandexRsya),
            ["direct_campaigns", "direct_ads", "direct_sites"]
        );
        assert!(!ids(T::YandexSearch).contains(&"direct_sites"));
        let guide = guide(T::YandexRsya, P::Yandex, Some(C::Ads));
        assert!(
            guide
                .context
                .starts_with("Яндекс → Директ · РСЯ · Компания: test")
        );
        let campaigns = &guide.reports[0];
        assert!(campaigns.steps[4].contains("место показа «Сети»"));
        assert_eq!(
            campaigns.help.iter().map(|help| help.0).collect::<Vec<_>>(),
            [
                "https://yandex.ru/support/direct/ru/statistics/library",
                "https://b2b.yandex.ru/adv/news/master-otchetov-minus-frazy-csv",
            ]
        );
        let path = "Яндекс → Реклама → Яндекс Директ → РСЯ";
        assert!(campaigns.steps.iter().any(|step| step.contains(path)));
        assert_eq!(tool_purpose(T::YandexRsya), None);
    }

    #[test]
    fn a_product_and_a_tool_without_a_service() {
        let product = GuideScope {
            name: "Маргарита".into(),
            product: Some("p-1".into()),
        };
        let place = Place {
            platform: P::Yandex,
            category: None,
        };
        let own = export_guide(T::YandexMetrika, place, &product);
        assert!(
            own.context
                .contains("Продукт / Услуга: Маргарита · product_id: p-1")
        );
        let steps = &own.reports[0].steps;
        assert!(
            steps
                .iter()
                .any(|step| step.contains("Продукт / Услуга → Яндекс Метрика."))
        );
        assert!(
            steps
                .iter()
                .any(|step| step.starts_with("Проверьте подтверждённый product_id p-1:"))
        );
        let chat = guide(T::OnlineChat, P::Site, Some(C::Services));
        assert_eq!(chat.reports[0].service, None);
        assert!(chat.reports[0].help.is_empty());
    }
}
