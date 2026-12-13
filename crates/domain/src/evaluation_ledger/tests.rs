use super::*;
use crate::evaluation_import::{Sheet, parse};
use std::str::FromStr;

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn sheet(lines: &[&[&str]]) -> Vec<Sheet> {
    vec![Sheet {
        name: "Лист1".into(),
        rows: lines
            .iter()
            .map(|l| l.iter().map(|c| (*c).to_owned()).collect())
            .collect(),
    }]
}

/// A generic VK Реклама export: two campaigns, two days each.
fn vk() -> Report {
    parse(
        "vk.csv",
        &sheet(&[
            &[
                "Дата",
                "ID кампании",
                "Название кампании",
                "Показы",
                "Охват",
                "Клики",
                "Расход",
                "Лиды",
            ],
            &[
                "01.11.2026",
                "501",
                "Осень",
                "1000",
                "800",
                "20",
                "500",
                "2",
            ],
            &["02.11.2026", "501", "Осень", "1000", "700", "10", "300", ""],
            &["01.11.2026", "502", "Зима", "400", "300", "4", "100", "1"],
        ]),
    )
    .unwrap()
}

fn confirm(r: &mut Report) {
    r.meta.tool = Some(Tool::VkAds);
    r.meta.account_id = "cab-1".into();
    r.meta.currency = "RUB".into();
    r.meta.time_zone = "Europe/Moscow".into();
    r.meta.confirmed = true;
}

fn ctx() -> Context<'static> {
    Context {
        products: ["p1".to_owned()].into(),
        project_id: "project".into(),
        ..Context::default()
    }
}

/// docs/domain/02-gates-3-5.md «Import pipeline» · validation: tool + account, ISO currency with money, IANA time
/// zone, a valid period, a conversion definition, explicit confirmation.
#[test]
fn import_pipeline_validation_requires_confirmed_metadata() {
    let mut r = vk();
    let found = issues(&r, &ctx());
    for expected in [
        Issue::ToolRequired,
        Issue::AccountRequired,
        Issue::CurrencyRequired,
        Issue::TimeZoneRequired,
        Issue::NotConfirmed,
    ] {
        assert!(found.contains(&expected), "{expected:?} in {found:?}");
    }
    // «Лиды» is its own definition.
    assert!(!found.contains(&Issue::ConversionDefinitionRequired));
    confirm(&mut r);
    assert_eq!(issues(&r, &ctx()), []);
    r.meta.time_zone = "Moscow".into();
    r.meta.currency = "руб".into();
    r.meta.period_end = NaiveDate::from_ymd_opt(2026, 10, 1);
    assert_eq!(
        issues(&r, &ctx()),
        [
            Issue::CurrencyRequired,
            Issue::TimeZoneRequired,
            Issue::PeriodInvalid
        ]
    );
}

/// «Import pipeline» · validation: rows outside the period, product ownership via `product_id` (selecting a product
/// is not evidence), the tool of the card.
#[test]
fn import_pipeline_validation_entry_and_ownership() {
    let mut r = vk();
    confirm(&mut r);
    r.meta.period_end = NaiveDate::from_ymd_opt(2026, 11, 1);
    assert_eq!(issues(&r, &ctx()), [Issue::RowOutsidePeriod { row: 3 }]);
    let mut r = vk();
    let entry = Entry {
        tool: Tool::VkAds,
        scope: MetaScope::Product,
        product_id: "p1".into(),
    };
    let notes = apply_entry(&mut r, &entry, &Ledger::default());
    assert!(!notes.context_attribution);
    confirm(&mut r);
    let c = Context {
        entry: Some(&entry),
        ..ctx()
    };
    assert_eq!(issues(&r, &c), [Issue::ProductNotConfirmed]);
    // A unique registry link of every campaign under the same account proves the product.
    let ledger = Ledger {
        campaigns: ["501", "502"]
            .iter()
            .map(|id| RegisteredCampaign {
                external_id: (*id).into(),
                account_id: "cab-1".into(),
                tool: Tool::VkAds,
                product_id: "p1".into(),
            })
            .collect(),
        ..Ledger::default()
    };
    let mut r = vk();
    r.meta.account_id = "cab-1".into();
    assert!(apply_entry(&mut r, &entry, &ledger).context_attribution);
    assert_eq!(r.meta.scope, MetaScope::Product);
    // Another tool's card refuses the report.
    let mut r = vk();
    confirm(&mut r);
    let other = Entry {
        tool: Tool::TelegramAds,
        scope: MetaScope::Company,
        product_id: String::new(),
    };
    let c = Context {
        entry: Some(&other),
        ..ctx()
    };
    assert_eq!(issues(&r, &c), [Issue::ToolMismatch]);
}

/// «Snapshot model»: one snapshot per campaign with metric sums; a sum is unknown when a row's value is unknown;
/// reach only for single-row campaigns.
#[test]
fn snapshot_model_one_snapshot_per_campaign_with_null_sums() {
    let mut r = vk();
    confirm(&mut r);
    let plan = commit(&r, &ctx(), Mode::Skip, None).unwrap();
    assert_eq!(plan.outcome, Outcome::Imported);
    assert_eq!(plan.campaigns.len(), 2);
    assert!(plan.campaigns.iter().all(|c| !c.existing));
    assert_eq!(plan.campaigns[0].name, "Осень");
    let s501 = plan
        .snapshots
        .iter()
        .find(|s| s.external_id == "501")
        .unwrap();
    assert_eq!(s501.metrics.get(&Metric::Spend), Some(&dec("800")));
    assert_eq!(s501.metrics.get(&Metric::Impressions), Some(&dec("2000")));
    assert_eq!(s501.metrics.get(&Metric::Conversions), None);
    assert_eq!(s501.metrics.get(&Metric::Reach), None);
    let s502 = plan
        .snapshots
        .iter()
        .find(|s| s.external_id == "502")
        .unwrap();
    assert_eq!(s502.metrics.get(&Metric::Reach), Some(&dec("300")));
    assert_eq!(s502.report_type, ReportType::Perf);
    assert!(plan.links.is_empty());
}

/// «Snapshot model» · import axis and key: the same rows again → unchanged; changed rows → skipped unless the mode
/// is update, which supersedes the old import.
#[test]
fn snapshot_model_duplicates_and_updates() {
    let mut r = vk();
    confirm(&mut r);
    let first = commit(&r, &ctx(), Mode::Skip, None).unwrap();
    let ledger = Ledger {
        imports: vec![ActiveImport {
            id: "imp-1".into(),
            key: first.key.clone(),
            axis: first.axis.clone(),
            entity_ids: first.entity_ids.clone(),
            digest: first.digest.clone(),
            direct_digest: first.direct_digest.clone(),
            search: false,
        }],
        campaigns: first
            .campaigns
            .iter()
            .map(|c| RegisteredCampaign {
                external_id: c.external_id.clone(),
                account_id: c.account_id.clone(),
                tool: c.tool,
                product_id: c.product_id.clone(),
            })
            .collect(),
        sources: Vec::new(),
    };
    let c = Context { ledger, ..ctx() };
    assert_eq!(
        commit(&r, &c, Mode::Skip, None).unwrap().outcome,
        Outcome::Unchanged
    );
    let mut changed = r.clone();
    changed.records[0].metrics.insert(Metric::Clicks, dec("21"));
    assert_eq!(
        commit(&changed, &c, Mode::Skip, None).unwrap().outcome,
        Outcome::Skipped
    );
    let update = commit(&changed, &c, Mode::Update, None).unwrap();
    assert_eq!(
        update.outcome,
        Outcome::Updated {
            superseded: vec!["imp-1".into()]
        }
    );
    assert!(update.campaigns.iter().all(|c| c.existing));
    // Only one of the two campaigns: the id set partially overlaps the previous report.
    let mut part = r.clone();
    part.records.retain(|r| r.campaign_id == "501");
    assert!(issues(&part, &c).contains(&Issue::PartialOverlap));
}

/// «Snapshot model»: refuse to change a campaign's attribution, to mix currencies / time zones, or to keep two
/// different rows with the same identity.
#[test]
fn snapshot_model_refusals() {
    let mut r = vk();
    confirm(&mut r);
    let registered = |product: &str| Ledger {
        campaigns: vec![RegisteredCampaign {
            external_id: "501".into(),
            account_id: "cab-1".into(),
            tool: Tool::VkAds,
            product_id: product.into(),
        }],
        ..Ledger::default()
    };
    let c = Context {
        ledger: registered("p1"),
        ..ctx()
    };
    assert_eq!(
        commit(&r, &c, Mode::Skip, None),
        Err(CommitError::AttributionChange)
    );
    let mut ledger = registered("");
    ledger.sources.push(CampaignSource {
        external_id: "501".into(),
        account_id: "cab-1".into(),
        family: "vk_ads".into(),
        currency: "USD".into(),
        time_zone: "Europe/Moscow".into(),
    });
    let c = Context { ledger, ..ctx() };
    assert_eq!(
        commit(&r, &c, Mode::Skip, None),
        Err(CommitError::CurrencyOrTimeZone)
    );
    let mut dup = r.clone();
    let mut copy = dup.records[0].clone();
    copy.metrics.insert(Metric::Clicks, dec("99"));
    copy.source_row = 9;
    dup.records.push(copy);
    assert_eq!(
        commit(&dup, &ctx(), Mode::Skip, None),
        Err(CommitError::DuplicateRow)
    );
}

#[test]
fn direct_import_keeps_an_old_export_without_a_time_zone_separate() {
    use crate::evaluation_api::{DirectApiReport, DirectApiSource, direct_reports, direct_tsv};

    let rows = direct_tsv(
        "CampaignId\tCampaignName\tAdGroupId\tAdId\tAdNetworkType\tImpressions\tClicks\tCost\tConversions\n501\tSearch\t55\t90\tSEARCH\t100\t20\t50\t1\n",
        DirectApiReport::Perf,
    )
    .unwrap();
    let (_, report) = direct_reports(
        &rows,
        &[],
        &DirectApiSource {
            login: "advertiser".into(),
            currency: "RUB".into(),
            from: NaiveDate::from_ymd_opt(2026, 11, 1).unwrap(),
            to: NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(),
        },
    )
    .unwrap()
    .pop()
    .unwrap();
    let mut context = ctx();
    context.ledger.sources.push(CampaignSource {
        external_id: "501".into(),
        account_id: "advertiser".into(),
        family: "yandex_direct".into(),
        currency: "RUB".into(),
        time_zone: String::new(),
    });
    assert!(commit(&report, &context, Mode::Skip, None).is_ok());

    context.ledger.sources[0].time_zone = "Asia/Tbilisi".into();
    assert_eq!(
        commit(&report, &context, Mode::Skip, None),
        Err(CommitError::CurrencyOrTimeZone)
    );
}

/// «Snapshot model»: business files write links (orders, revenue, a single margin, leads), no snapshot.
#[test]
fn snapshot_model_business_links() {
    let mut r = parse(
        "crm.csv",
        &sheet(&[
            &["ID кампании", "Дата", "Лиды", "Заказы", "Выручка", "Маржа"],
            &["501", "01.11.2026", "3", "2", "9000", "40"],
            &["501", "02.11.2026", "1", "1", "1000", "40"],
        ]),
    )
    .unwrap();
    confirm(&mut r);
    r.meta.tool = Some(Tool::VkAds);
    let plan = commit(&r, &ctx(), Mode::Skip, None).unwrap();
    assert!(plan.snapshots.is_empty());
    assert_eq!(plan.links.len(), 1);
    let l = &plan.links[0];
    assert_eq!(
        (l.orders, l.revenue, l.margin, l.leads),
        (
            Some(dec("3")),
            Some(dec("10000")),
            Some(dec("40")),
            Some(dec("4"))
        )
    );
}

/// «Yandex Direct «Search» workspace»: one numeric campaign id, a Direct header, the right panel, Search only.
#[test]
fn search_workspace_template_checks() {
    let sheets = crate::evaluation_import::tests::direct_search();
    let mut r = parse("s.xlsx", &sheets).unwrap();
    assert_eq!(
        search_prepare(&mut r.clone(), SearchKind::Queries),
        Err(SearchError::WrongPanel {
            panel: SearchKind::Search
        })
    );
    assert_eq!(
        search_prepare(&mut r, SearchKind::Search),
        Ok(SearchProof::Xlsx)
    );
    assert!(r.evidence.company_analysis && r.meta.confirmed);
    assert_eq!(r.meta.tool, Some(Tool::YandexSearch));
    let c = Context {
        search: true,
        ..ctx()
    };
    let plan = commit(&r, &c, Mode::Skip, Some(SearchCommit::default())).unwrap();
    assert_eq!(plan.outcome, Outcome::Imported);
    assert_eq!(plan.campaigns[0].product_id, "");
    assert!(plan.links.is_empty());
    assert_eq!(plan.rows.len(), 2);

    let mut rsya = sheets.clone();
    rsya[0].rows[7][0] = "Фильтры отчёта: Тип площадки = РСЯ".into();
    let mut r = parse("r.xlsx", &rsya).unwrap();
    assert_eq!(
        search_prepare(&mut r, SearchKind::Search),
        Err(SearchError::NotSearch)
    );
    let generic = parse("g.csv", &sheet(&[&["ID кампании", "Показы"], &["1", "2"]])).unwrap();
    assert_eq!(
        search_prepare(&mut generic.clone(), SearchKind::Search),
        Err(SearchError::NoDirectHeader)
    );
}

/// «Nine blocks» 6: a structure import registers what changed against the previous structure of the campaign.
#[test]
fn nine_blocks_journal_structure_changes() {
    use crate::evaluation_import::{StructureCampaign, StructureCounts};
    let row = |group: &str, ad: &str, phrase: &str, title: &str| StructureRow {
        group_id: group.into(),
        group_name: String::new(),
        ad_id: ad.into(),
        ad_type: String::new(),
        title: title.into(),
        title2: String::new(),
        text: String::new(),
        phrase_id: phrase.into(),
        phrase: String::new(),
        landing: String::new(),
        region: String::new(),
        ad_status: String::new(),
        phrase_status: String::new(),
        group_negatives: String::new(),
    };
    let report = |records: Vec<StructureRow>, signature: &str| StructureReport {
        file_name: "c.xlsx".into(),
        campaign: StructureCampaign {
            id: "7123456".into(),
            name: "Кофе".into(),
            campaign_type: "ТГО".into(),
            currency: "RUB".into(),
        },
        counts: StructureCounts {
            groups: 1,
            ads: 1,
            phrases: 1,
            ..StructureCounts::default()
        },
        records,
        signature: signature.into(),
    };
    let first = report(vec![row("1", "10", "100", "Кофе")], "a");
    let events = structure_changes(None, None, &first);
    assert_eq!(
        events.iter().map(|e| e.change).collect::<Vec<_>>(),
        [Change::CampaignAdded, Change::StructureImported]
    );
    assert_eq!(events[0].after, "1:1:1");
    let second = report(
        vec![
            row("1", "10", "100", "Свежий кофе"),
            row("2", "20", "200", "Чай"),
        ],
        "b",
    );
    let changes: Vec<(Change, String, String)> =
        structure_changes(Some(&first.records), Some("a"), &second)
            .into_iter()
            .map(|e| (e.change, e.before, e.after))
            .collect();
    assert_eq!(
        changes,
        [
            (Change::GroupAdded, String::new(), "2".into()),
            (Change::AdAdded, String::new(), "20".into()),
            (Change::PhraseAdded, String::new(), "200".into()),
            (Change::TitleChanged, "Кофе".into(), "Свежий кофе".into()),
            (Change::StructureImported, String::new(), "c.xlsx".into()),
        ]
    );
    assert_eq!(
        structure_changes(Some(&first.records), Some("a"), &first).len(),
        1
    );
}
