//! Gate 4 · the Yandex Direct API report import (docs/domain/02-gates-3-5.md «Import pipeline» → «API import»,
//! docs/integrations/yandex.md «Direct report import»): the 30 completed Moscow days before today (legacy
//! `window30`), the two TSV reports legacy reads (`AD_PERFORMANCE_REPORT` split by network, and
//! `SEARCH_QUERY_PERFORMANCE_REPORT`), their validation (legacy `directTsv`), and the [`Report`]s they become.
//!
//! The reports are built as the sheet of a Direct export — preamble «Отчёт:», «Клиент: … (login)», «Период:»,
//! settings, then the header and the rows — and read by the same [`evaluation_import::parse`] a file upload goes
//! through, so the API import and a file share one model: the same tool detection, axis, key, snapshots and
//! registry. The job then commits them through the same `evaluation_ledger::commit` with `source = 'api'`.

use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::evaluation_import::{self as import, Report, Sheet};
use crate::evaluation_ledger::{Ledger, digest, family};

/// Direct reports read their days in Moscow time (legacy `window30(now, 'Europe/Moscow')`).
pub const DIRECT_TIME_ZONE: &str = "Europe/Moscow";
pub const DIRECT_REPORT_INCLUDE_VAT: &str = "NO";
pub const DIRECT_REPORT_VAT: &str = "без НДС";
/// Legacy refuses a report with more lines (`directTsv`).
pub const MAX_LINES: usize = 12_000;

/// One of the two reports of an API import.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectApiReport {
    /// `AD_PERFORMANCE_REPORT`: campaign / group / ad by network (Поиск and РСЯ).
    Perf,
    /// `SEARCH_QUERY_PERFORMANCE_REPORT`: the search queries.
    Queries,
}

const PERF_FIELDS: [&str; 9] = [
    "CampaignId",
    "CampaignName",
    "AdGroupId",
    "AdId",
    "AdNetworkType",
    "Impressions",
    "Clicks",
    "Cost",
    "Conversions",
];
const QUERY_FIELDS: [&str; 8] = [
    "CampaignId",
    "CampaignName",
    "AdGroupId",
    "Query",
    "Impressions",
    "Clicks",
    "Cost",
    "Conversions",
];

impl DirectApiReport {
    pub const ALL: [Self; 2] = [Self::Perf, Self::Queries];

    pub fn report_type(self) -> &'static str {
        match self {
            Self::Perf => "AD_PERFORMANCE_REPORT",
            Self::Queries => "SEARCH_QUERY_PERFORMANCE_REPORT",
        }
    }

    pub fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Perf => &PERF_FIELDS,
            Self::Queries => &QUERY_FIELDS,
        }
    }

    /// The report name Direct caches the report under: the same request always has the same name, so asking
    /// again while Direct builds it (201/202) returns the same report (legacy `'GURU_' + hash(…)`).
    pub fn name(self, client_id: &str, from: NaiveDate, to: NaiveDate) -> String {
        let tag = match self {
            Self::Perf => "P",
            Self::Queries => "Q",
        };
        let hash = digest(&(client_id, self, from.to_string(), to.to_string()));
        format!("GURU_{tag}_{hash}")
    }
}

/// The 30 completed days before today in Moscow (legacy `window30`): `(today − 30, today − 1)`.
pub fn direct_window(now: DateTime<Utc>) -> (NaiveDate, NaiveDate) {
    let tz: chrono_tz::Tz = DIRECT_TIME_ZONE.parse().expect("static zone");
    let today = now.with_timezone(&tz).date_naive();
    let end = today - Days::new(1);
    (end - Days::new(29), end)
}

/// Requested passport dates and the part that has ended in Moscow.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, utoipa::ToSchema)]
pub struct DirectImportWindow {
    pub from: NaiveDate,
    /// End of the available range. It precedes `from` when the period has no completed days.
    pub to: NaiveDate,
    #[serde(default)]
    pub requested_to: Option<NaiveDate>,
}

impl DirectImportWindow {
    pub fn new(now: DateTime<Utc>, timing: &crate::passport_metrics::Timing) -> Self {
        let (from, to) = direct_window(now);
        if timing.planned
            && let Some(range) = &timing.after
            && let (Some(start), Some(end)) = (
                crate::passport_metrics::date(&range.start),
                crate::passport_metrics::date(&range.end),
            )
        {
            return Self {
                from: start,
                to: end.min(to),
                requested_to: Some(end),
            };
        }
        Self {
            from,
            to,
            requested_to: None,
        }
    }

    /// Scope-specific completed evaluation and baseline windows; the company fallback is handled separately.
    pub fn scoped(now: DateTime<Utc>, timing: &crate::passport_metrics::Timing) -> Vec<Self> {
        let today = crate::passport_metrics::control_day(now);
        let Some(plan) = crate::passport_assessment::fetch_plan(timing, today) else {
            return Vec::new();
        };
        let current = Self::new(now, timing);
        let mut windows = vec![current];
        let mut baseline = vec![plan.baseline.clone()];
        if let Some((before, _)) = plan.pair(current.to)
            && before != plan.baseline
        {
            baseline.push(before);
        }
        for period in baseline {
            if let (Some(from), Some(to)) = (
                crate::passport_metrics::date(&period.start),
                crate::passport_metrics::date(&period.end),
            ) {
                windows.push(Self {
                    from,
                    to,
                    requested_to: Some(to),
                });
            }
        }
        windows
    }

    pub fn partial_end(self) -> Option<NaiveDate> {
        self.requested_to.filter(|end| *end > self.to)
    }
}

/// A report Direct returned that does not have the requested shape (legacy `api_schema`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DirectApiError {
    #[error("api_schema")]
    Schema,
    #[error("response_too_large")]
    TooManyRows,
}

impl DirectApiError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Schema => "api_schema",
            Self::TooManyRows => "response_too_large",
        }
    }
}

/// A validated TSV row; an unknown value («--») is empty.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DirectRow {
    pub campaign_id: String,
    pub campaign_name: String,
    pub group_id: String,
    pub ad_id: String,
    /// `SEARCH` or `AD_NETWORK` (perf only).
    pub network: String,
    pub query: String,
    pub impressions: String,
    pub clicks: String,
    pub cost: String,
    pub conversions: String,
}

fn is_id(v: &str) -> bool {
    (1..=20).contains(&v.len()) && !v.starts_with('0') && v.bytes().all(|b| b.is_ascii_digit())
}

fn is_metric(v: &str) -> bool {
    let mut parts = v.splitn(2, '.');
    let int = parts.next().unwrap_or_default();
    let frac = parts.next();
    !int.is_empty()
        && int.bytes().all(|b| b.is_ascii_digit())
        && frac.is_none_or(|f| !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()))
}

/// Reads a TSV report with `skipReportHeader` / `skipReportSummary` (legacy `directTsv`): the first line is exactly
/// the requested fields; every row has them all; ids are positive integers (a group or ad may be «--»); perf rows
/// are `SEARCH` or `AD_NETWORK`; queries are non-empty and at most 512 characters; metrics are non-negative numbers
/// or «--» (unknown, never zero).
pub fn direct_tsv(text: &str, kind: DirectApiReport) -> Result<Vec<DirectRow>, DirectApiError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).trim_end();
    let mut lines = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
    let fields = kind.fields();
    if lines.next() != Some(fields.join("\t").as_str()) {
        return Err(DirectApiError::Schema);
    }
    let lines: Vec<&str> = lines.collect();
    if lines.len() > MAX_LINES {
        return Err(DirectApiError::TooManyRows);
    }
    lines
        .into_iter()
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            if cells.len() != fields.len() {
                return Err(DirectApiError::Schema);
            }
            let get = |name: &str| {
                fields
                    .iter()
                    .position(|f| *f == name)
                    .map(|i| cells[i].to_owned())
                    .unwrap_or_default()
            };
            let optional_id = |v: String| -> Result<String, DirectApiError> {
                match v.as_str() {
                    "--" => Ok(String::new()),
                    s if is_id(s) => Ok(v),
                    _ => Err(DirectApiError::Schema),
                }
            };
            let metric = |v: String| -> Result<String, DirectApiError> {
                match v.as_str() {
                    "--" => Ok(String::new()),
                    s if is_metric(s) => Ok(v),
                    _ => Err(DirectApiError::Schema),
                }
            };
            let campaign_id = get("CampaignId");
            if !is_id(&campaign_id) {
                return Err(DirectApiError::Schema);
            }
            let name = get("CampaignName");
            let row = DirectRow {
                campaign_id,
                campaign_name: if name == "--" || name.chars().count() > 256 {
                    String::new()
                } else {
                    name
                },
                group_id: optional_id(get("AdGroupId"))?,
                ad_id: match kind {
                    DirectApiReport::Perf => optional_id(get("AdId"))?,
                    DirectApiReport::Queries => String::new(),
                },
                network: get("AdNetworkType"),
                query: get("Query"),
                impressions: metric(get("Impressions"))?,
                clicks: metric(get("Clicks"))?,
                cost: metric(get("Cost"))?,
                conversions: metric(get("Conversions"))?,
            };
            match kind {
                DirectApiReport::Perf
                    if !matches!(row.network.as_str(), "SEARCH" | "AD_NETWORK") =>
                {
                    Err(DirectApiError::Schema)
                }
                DirectApiReport::Queries
                    if row.query.is_empty()
                        || row.query == "--"
                        || row.query.chars().count() > 512 =>
                {
                    Err(DirectApiError::Schema)
                }
                _ => Ok(row),
            }
        })
        .collect()
}

/// What the import knows about the source besides the rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectApiSource {
    /// The advertiser login (the account id of Direct reports, as in a file export).
    pub login: String,
    /// The account currency (`Clients.get`).
    pub currency: String,
    pub from: NaiveDate,
    pub to: NaiveDate,
}

/// Which slice of the API reports a [`Report`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectApiSlice {
    /// Perf rows on Search → «Поиск».
    SearchPerf,
    /// Perf rows in the ad network → «РСЯ».
    RsyaPerf,
    /// Search queries → «Поиск».
    SearchQueries,
}

impl DirectApiSlice {
    fn title(self) -> &'static str {
        match self {
            Self::SearchPerf => "API Директа · Эффективность · Размещение в поиске",
            Self::RsyaPerf => "API Директа · Эффективность · РСЯ",
            Self::SearchQueries => "API Директа · Поисковые запросы",
        }
    }

    pub fn coverage(self) -> &'static str {
        match self {
            Self::SearchPerf => "API Директа, все кампании кабинета, Тип площадки = Поиск",
            Self::RsyaPerf => "API Директа, все кампании кабинета, Тип площадки = Сети",
            Self::SearchQueries => "API Директа, все кампании кабинета, поисковые запросы",
        }
    }

    fn file_label(self) -> &'static str {
        match self {
            Self::SearchPerf => "API Директа · Поиск · Эффективность",
            Self::RsyaPerf => "API Директа · РСЯ · Эффективность",
            Self::SearchQueries => "API Директа · Поиск · Поисковые запросы",
        }
    }
}

/// The sheet of a Direct export the rows would be (preamble, Russian headers the alias table reads, rows).
fn sheet(slice: DirectApiSlice, src: &DirectApiSource, rows: &[&DirectRow]) -> Sheet {
    let queries = slice == DirectApiSlice::SearchQueries;
    let one = |s: String| vec![s];
    let mut out = vec![
        one(format!("Отчёт: {}", slice.title())),
        one(format!("Клиент: {login} ({login})", login = src.login)),
        one(format!("Период: {} - {}", src.from, src.to)),
        one(format!("Часовой пояс: {DIRECT_TIME_ZONE}")),
        one("Атрибуция: модель по умолчанию API Директа".into()),
        one("Цель: все цели (API Директа, цели не заданы)".into()),
        one(format!("НДС: {DIRECT_REPORT_VAT}")),
        one(format!("Фильтры отчёта: {}", slice.coverage())),
    ];
    let mut header: Vec<String> = ["№ Кампании", "Кампания", "№ Группы"]
        .map(String::from)
        .to_vec();
    header.push(
        if queries {
            "Поисковый запрос"
        } else {
            "№ Объявления"
        }
        .into(),
    );
    header.extend(["Показы", "Клики", "Расход", "Конверсии"].map(String::from));
    out.push(header);
    for r in rows {
        out.push(vec![
            r.campaign_id.clone(),
            r.campaign_name.clone(),
            r.group_id.clone(),
            if queries {
                r.query.clone()
            } else {
                r.ad_id.clone()
            },
            r.impressions.clone(),
            r.clicks.clone(),
            r.cost.clone(),
            r.conversions.clone(),
        ]);
    }
    Sheet {
        name: slice.file_label().into(),
        rows: out,
    }
}

/// The reports of one API import, each read by [`import::parse`] like a file: Search perf, РСЯ perf and Search
/// queries (an empty slice is left out). The metadata is confirmed by the request itself (account, currency, time
/// zone, period), so `confirmed` is set.
pub fn direct_reports(
    perf: &[DirectRow],
    queries: &[DirectRow],
    src: &DirectApiSource,
) -> Result<Vec<(DirectApiSlice, Report)>, DirectApiError> {
    let slices = [
        (
            DirectApiSlice::SearchPerf,
            perf.iter()
                .filter(|r| r.network == "SEARCH")
                .collect::<Vec<_>>(),
        ),
        (
            DirectApiSlice::RsyaPerf,
            perf.iter().filter(|r| r.network == "AD_NETWORK").collect(),
        ),
        (DirectApiSlice::SearchQueries, queries.iter().collect()),
    ];
    let mut out = Vec::new();
    for (slice, rows) in slices {
        if rows.is_empty() {
            continue;
        }
        let file_name = format!("{} · {} — {}", slice.file_label(), src.from, src.to);
        let mut report = import::parse(&file_name, &[sheet(slice, src, &rows)])
            .map_err(|_| DirectApiError::Schema)?;
        report.meta.currency = src.currency.clone();
        report.meta.confirmed = true;
        out.push((slice, report));
    }
    Ok(out)
}

/// Rows of campaigns the registry already ties to a product keep that product: the registry link is the proof of
/// ownership (02 «Validation»), so a company-level API import does not change a campaign's attribution.
pub fn attribute_registered(report: &mut Report, ledger: &Ledger) {
    let Some(tool) = report.meta.tool else {
        return;
    };
    let account = report.meta.account_id.clone();
    for r in report
        .records
        .iter_mut()
        .filter(|r| r.product_id.is_empty())
    {
        if let Some(c) = ledger.campaigns.iter().find(|c| {
            c.external_id == r.campaign_id
                && c.account_id == account
                && family(c.tool) == family(tool)
        }) {
            r.product_id = c.product_id.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluation_import::{DirectKind, MetaScope, Metric, ReportType};
    use crate::evaluation_ledger::{
        self as ledger, Context, Entry, Mode, Outcome, RegisteredCampaign,
    };
    use crate::evaluation_tools::Tool;
    use chrono::TimeZone;
    use rust_decimal::Decimal;

    const PERF: &str = "CampaignId\tCampaignName\tAdGroupId\tAdId\tAdNetworkType\tImpressions\tClicks\tCost\tConversions\n\
        72057594037927937\tПицца · Поиск\t551\t9001\tSEARCH\t1200\t60\t3000.50\t3\n\
        72057594037927937\tПицца · Поиск\t552\t9002\tSEARCH\t800\t20\t1500\t--\n\
        7200\tПицца · ЕПК\t553\t--\tAD_NETWORK\t5000\t25\t700.25\t1\n";
    const QUERIES: &str = "CampaignId\tCampaignName\tAdGroupId\tQuery\tImpressions\tClicks\tCost\tConversions\n\
        72057594037927937\tПицца · Поиск\t551\tпицца доставка\t900\t50\t2500\t3\n";

    fn src() -> DirectApiSource {
        DirectApiSource {
            login: "pizza-ads".into(),
            currency: "RUB".into(),
            from: NaiveDate::from_ymd_opt(2026, 11, 5).unwrap(),
            to: NaiveDate::from_ymd_opt(2026, 12, 4).unwrap(),
        }
    }

    #[test]
    fn doc_02_api_import_window_is_30_completed_moscow_days() {
        // 2026-12-04 22:30 UTC is already 5 December in Moscow.
        let now = Utc.with_ymd_and_hms(2026, 12, 4, 22, 30, 0).unwrap();
        let (from, to) = direct_window(now);
        assert_eq!(to, NaiveDate::from_ymd_opt(2026, 12, 4).unwrap());
        assert_eq!(from, NaiveDate::from_ymd_opt(2026, 11, 5).unwrap());
        assert_eq!((to - from).num_days(), 29);
    }

    #[test]
    fn passport_import_cuts_off_today_in_moscow() {
        use crate::passport_metrics::{PeriodLength, Settings, control_day, plan};
        let now = Utc.with_ymd_and_hms(2026, 12, 11, 22, 30, 0).unwrap();
        let settings = Settings {
            change: "2026-12-06".into(),
            from: "2026-11-29".into(),
            after: "2026-12-07".into(),
            duration: PeriodLength::D7,
            ..Default::default()
        };
        let current = DirectImportWindow::new(now, &plan(&settings, control_day(now)));
        assert_eq!(current.from.to_string(), "2026-12-07");
        assert_eq!(current.to.to_string(), "2026-12-11");
        assert_eq!(current.partial_end().unwrap().to_string(), "2026-12-13");

        let later = Utc.with_ymd_and_hms(2026, 12, 15, 8, 0, 0).unwrap();
        let complete = DirectImportWindow::new(later, &plan(&settings, control_day(later)));
        assert_eq!(complete.to.to_string(), "2026-12-13");
        assert_eq!(complete.partial_end(), None);
    }

    #[test]
    fn scoped_import_windows_preserve_independent_completed_periods() {
        use crate::passport_metrics::{PeriodLength, Settings, control_day, plan};
        let now = Utc.with_ymd_and_hms(2026, 12, 22, 10, 0, 0).unwrap();
        let settings = Settings {
            change: "2026-12-06".into(),
            from: "2026-11-13".into(),
            after: "2026-12-07".into(),
            duration: PeriodLength::Custom,
            custom: "23".into(),
            ..Default::default()
        };
        let windows = DirectImportWindow::scoped(now, &plan(&settings, control_day(now)));
        let dates = windows
            .iter()
            .map(|w| (w.from.to_string(), w.to.to_string()))
            .collect::<Vec<_>>();
        assert_eq!(
            dates,
            vec![
                ("2026-12-07".into(), "2026-12-21".into()),
                ("2026-11-13".into(), "2026-12-05".into()),
                ("2026-11-21".into(), "2026-12-05".into()),
            ]
        );
        assert_eq!((windows[0].to - windows[0].from).num_days() + 1, 15);
        assert_eq!(windows[0].partial_end().unwrap().to_string(), "2026-12-29");
        assert!(
            DirectImportWindow::scoped(now, &plan(&Settings::default(), control_day(now)))
                .is_empty()
        );
    }

    #[test]
    fn doc_02_api_import_report_names_are_stable_per_request() {
        let (a, b) = (src().from, src().to);
        let n = DirectApiReport::Perf.name("1", a, b);
        assert!(n.starts_with("GURU_P_") && n.len() == 23, "{n}");
        assert_eq!(n, DirectApiReport::Perf.name("1", a, b));
        assert_ne!(n, DirectApiReport::Perf.name("2", a, b));
        assert!(
            DirectApiReport::Queries
                .name("1", a, b)
                .starts_with("GURU_Q_")
        );
    }

    #[test]
    fn doc_02_api_import_tsv_validation() {
        let rows = direct_tsv(PERF, DirectApiReport::Perf).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(
            rows[0].campaign_id, "72057594037927937",
            "int64 ids stay strings"
        );
        assert_eq!(rows[1].conversions, "", "«--» is unknown, never zero");
        assert_eq!(rows[2].ad_id, "");
        let q = direct_tsv(
            &format!("\u{feff}{}", QUERIES.replace('\n', "\r\n")),
            DirectApiReport::Queries,
        )
        .unwrap();
        assert_eq!(q[0].query, "пицца доставка");

        let bad = |text: &str, kind| {
            assert_eq!(
                direct_tsv(text, kind),
                Err(DirectApiError::Schema),
                "{text}"
            )
        };
        bad("CampaignId\tImpressions\n1\t2\n", DirectApiReport::Perf);
        let header = PERF.lines().next().unwrap();
        bad(
            &format!("{header}\n0123\tx\t1\t1\tSEARCH\t1\t1\t1\t1"),
            DirectApiReport::Perf,
        );
        bad(
            &format!("{header}\n1\tx\t1\t1\tMOBILE\t1\t1\t1\t1"),
            DirectApiReport::Perf,
        );
        bad(
            &format!("{header}\n1\tx\t1\t1\tSEARCH\t-1\t1\t1\t1"),
            DirectApiReport::Perf,
        );
        bad(
            &format!("{header}\n1\tx\t1\t1\tSEARCH\t1\t1\t1"),
            DirectApiReport::Perf,
        );
        bad(
            &format!("{header}\n1\tx\tabc\t1\tSEARCH\t1\t1\t1\t1"),
            DirectApiReport::Perf,
        );
        let qh = QUERIES.lines().next().unwrap();
        bad(
            &format!("{qh}\n1\tx\t1\t--\t1\t1\t1\t1"),
            DirectApiReport::Queries,
        );
        let many: String = std::iter::once(header.to_owned())
            .chain((0..=MAX_LINES).map(|_| "1\tx\t1\t1\tSEARCH\t1\t1\t1\t1".to_owned()))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            direct_tsv(&many, DirectApiReport::Perf),
            Err(DirectApiError::TooManyRows)
        );
        assert_eq!(direct_tsv(header, DirectApiReport::Perf), Ok(Vec::new()));
    }

    fn reports() -> Vec<(DirectApiSlice, Report)> {
        let perf = direct_tsv(PERF, DirectApiReport::Perf).unwrap();
        let queries = direct_tsv(QUERIES, DirectApiReport::Queries).unwrap();
        direct_reports(&perf, &queries, &src()).unwrap()
    }

    #[test]
    fn doc_02_api_import_reports_read_like_a_direct_export() {
        let r = reports();
        let slices: Vec<_> = r.iter().map(|(s, _)| *s).collect();
        assert_eq!(
            slices,
            [
                DirectApiSlice::SearchPerf,
                DirectApiSlice::RsyaPerf,
                DirectApiSlice::SearchQueries
            ]
        );
        let (_, search) = &r[0];
        assert_eq!(search.meta.tool, Some(Tool::YandexSearch));
        assert_eq!(search.report_type, ReportType::Perf);
        assert_eq!(search.direct.as_ref().unwrap().kind, DirectKind::Search);
        assert_eq!(search.meta.account_id, "pizza-ads");
        assert_eq!(search.meta.currency, "RUB");
        assert_eq!(search.meta.time_zone, "Europe/Moscow");
        assert_eq!(search.meta.vat, "без НДС");
        assert!(search.meta.coverage.contains("Поиск"));
        assert_eq!(search.meta.period_start, Some(src().from));
        assert_eq!(search.meta.period_end, Some(src().to));
        assert!(search.meta.confirmed);
        assert_eq!(search.records.len(), 2);
        assert_eq!(
            search.records[0].metric(Metric::Spend),
            Some(Decimal::new(30005, 1))
        );
        assert_eq!(search.records[1].metric(Metric::Conversions), None);
        assert!(
            search
                .file_name
                .starts_with("API Директа · Поиск · Эффективность")
        );

        let (_, rsya) = &r[1];
        assert_eq!(rsya.meta.tool, Some(Tool::YandexRsya));
        assert_eq!(rsya.direct.as_ref().unwrap().kind, DirectKind::Rsya);
        assert_eq!(rsya.records[0].ad_id, "");

        let (_, queries) = &r[2];
        assert_eq!(queries.meta.tool, Some(Tool::YandexSearch));
        assert_eq!(queries.report_type, ReportType::Query);
        assert_eq!(queries.records[0].query, "пицца доставка");

        let empty = direct_reports(&[], &[], &src()).unwrap();
        assert!(empty.is_empty(), "no rows, no reports");
    }

    #[test]
    fn doc_02_api_import_commits_through_the_file_pipeline() {
        for (slice, report) in reports() {
            let tool = report.meta.tool.unwrap();
            let entry = Entry {
                tool,
                scope: MetaScope::Company,
                product_id: String::new(),
            };
            let ctx = Context {
                entry: Some(&entry),
                project_id: "p".into(),
                ..Context::default()
            };
            assert!(
                ledger::issues(&report, &ctx).is_empty(),
                "{slice:?}: {:?}",
                ledger::issues(&report, &ctx)
            );
            let plan = ledger::commit(&report, &ctx, Mode::Update, None).unwrap();
            assert_eq!(plan.outcome, Outcome::Imported);
            assert!(!plan.snapshots.is_empty());
        }
    }

    #[test]
    fn doc_02_api_import_keeps_registered_product_attribution() {
        let (_, mut report) = reports().remove(0);
        let ledger = Ledger {
            campaigns: vec![RegisteredCampaign {
                external_id: "72057594037927937".into(),
                account_id: "pizza-ads".into(),
                tool: Tool::YandexRsya,
                product_id: "prod-1".into(),
            }],
            ..Ledger::default()
        };
        attribute_registered(&mut report, &ledger);
        assert!(
            report.records.iter().all(|r| r.product_id == "prod-1"),
            "same family, same account"
        );
        let entry = Entry {
            tool: Tool::YandexSearch,
            scope: MetaScope::Company,
            product_id: String::new(),
        };
        let ctx = Context {
            entry: Some(&entry),
            products: ["prod-1".to_owned()].into(),
            project_id: "p".into(),
            ledger,
            search: false,
        };
        let plan = ledger::commit(&report, &ctx, Mode::Update, None).unwrap();
        assert!(
            plan.campaigns
                .iter()
                .all(|c| c.existing && c.product_id == "prod-1")
        );
    }
}
