//! Real typed Gate 4 journey: a Direct report previewed, imported, replaced and
//! removed, its campaign's landing and plan link, the change journal and the
//! confirmed business of the imported period.
use std::collections::BTreeMap;

use guru_api_client::{ApiClient, ApiError, contracts::*};

const CATALOG: &str = "https://shop.example/kollekcii";
const LANDING: &str = "https://shop.example/koza";
const SEARCH: EvaluationTool = EvaluationTool::YandexSearch;

#[track_caller]
fn assert_field<T: std::fmt::Debug>(result: Result<T, ApiError>, field: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

#[track_caller]
fn assert_status<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(status), "{error:?}");
}

fn day(day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 11, day).unwrap()
}

/// The Direct «Мастер отчётов» file of one group in a Search campaign, with its total.
fn sheets(spend: &str) -> Vec<EvalImportSheetInput> {
    let rows: [&[&str]; 11] = [
        &["Отчёт: Статистика по кампании · Размещение в поиске"],
        &["Клиент: ООО Лавка (synthetic-shop)"],
        &["Период: 01.11.2026 - 14.11.2026"],
        &["Часовой пояс: Europe/Moscow"],
        &["Атрибуция: Последний значимый переход"],
        &["Цель: Заявка"],
        &["НДС: без НДС"],
        &["Фильтры отчёта: API Директа, все кампании кабинета, Тип площадки = Поиск"],
        &[
            "№ Кампании",
            "Кампания",
            "№ Группы",
            "№ Объявления",
            "Тип площадки",
            "Показы",
            "Клики",
            "CTR, %",
            "Расход, ₽",
            "Конверсии",
            "CPA",
        ],
        &[
            "7123456",
            "Коза",
            "551",
            "9001",
            "Поиск",
            "1 200",
            "60",
            "5",
            spend,
            "3",
            "1000",
        ],
        &[
            "Итого",
            "",
            "",
            "",
            "",
            "1200",
            "60",
            "5",
            spend,
            "3",
            "1000",
        ],
    ];
    vec![EvalImportSheetInput {
        name: "Отчёт".into(),
        rows: rows
            .iter()
            .map(|row| row.iter().map(|cell| (*cell).into()).collect())
            .collect(),
    }]
}

fn import(spend: &str) -> EvalImportInput {
    EvalImportInput {
        entry: Some(EvalImportEntryInput {
            product_id: None,
            tool: SEARCH,
        }),
        file_name: "report.xlsx".into(),
        meta: None,
        mode: EvalImportMode::Skip,
        placement_confirmed: false,
        revision_confirmed: false,
        search_kind: None,
        sheets: sheets(spend),
    }
}

async fn register(api: &ApiClient, email: &str) -> Result<(), ApiError> {
    api.register(&RegisterRequest {
        email: email.into(),
        // Derived from the unique synthetic email at run time, not a literal.
        password: format!("passphrase-{email}"),
        name: "Synthetic G04 evaluation".into(),
    })
    .await?;
    Ok(())
}

pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(email.ends_with("@example.test"));
    register(&api, &email).await?;
    let project = CreateProjectRequest {
        name: "Synthetic G04 evaluation".into(),
    };
    let id = api.create_project(&project).await?.id;
    let product = ProductRequest {
        name: "Коза".into(),
        description: None,
        continuum: Some(Continuum::PureProduct),
        primary_category_id: None,
        additional_category_ids: vec![],
    };
    let product = api.create_product(id, &product).await?.id;
    let system = MarketingSystemRequest {
        platform: PlatformInput {
            fixed: BTreeMap::from([("catalog".into(), CATALOG.into())]),
            products: BTreeMap::from([(product, LANDING.into())]),
            ..Default::default()
        },
        infra: vec![],
        channels: vec![],
    };
    api.save_marketing_system(id, 0, &system).await?;

    let (old, report) = imports(&api, id).await?;
    search(&api).await?;
    let campaign = campaign(&api, id, product, old, report).await?;
    iterations(&api, id, campaign).await?;
    let target = business(&api, id, product, campaign, report).await?;
    visits(&api, id, product).await;
    // Removing an upload removes it from the history.
    api.delete_evaluation_import(id, old).await?;
    let history = api.get_evaluation_data(id, None).await?.history;
    assert!(history.iter().all(|upload| upload.id != old));
    assert_status(api.delete_evaluation_import(id, old).await, 404);

    api.logout().await?;
    assert_status(api.get_evaluation_tools(id, None).await, 401);
    register(&api, &format!("other-{email}")).await?;
    hidden(&api, id, product, &target).await;
    Ok(())
}

/// The replaced upload and the one that is current.
async fn imports(api: &ApiClient, id: Uuid) -> Result<(Uuid, Uuid), ApiError> {
    let tools = api.get_evaluation_tools(id, None).await?;
    assert!(!tools.company.groups.is_empty() && !tools.product.groups.is_empty());
    let empty = api.get_evaluation_data(id, None).await?;
    assert!(empty.history.is_empty() && empty.registry.is_empty());

    // A file without any known column is refused with its reason, not an error.
    let unknown = EvalImportInput {
        sheets: vec![EvalImportSheetInput {
            name: "Лист".into(),
            rows: vec![vec!["нет".into(), "данных".into()]],
        }],
        ..import("3 000,50")
    };
    let refused = api.preview_evaluation_import(id, &unknown).await?;
    assert!(refused.failure.is_some() && refused.report.is_none());

    let mut input = import("3 000,50");
    let preview = api.preview_evaluation_import(id, &input).await?;
    let shown = preview.report.unwrap();
    assert_eq!(shown.rows, 1);
    assert_eq!(shown.meta.period_start, Some(day(1)));
    assert_eq!(shown.meta.period_end, Some(day(14)));
    // Unconfirmed properties of the report are refused, too.
    let unconfirmed = api.commit_evaluation_import(id, &input).await?;
    assert!(unconfirmed.failure.is_some() && unconfirmed.outcome.is_none());
    input.meta = Some(EvalImportMeta {
        confirmed: true,
        ..shown.meta
    });
    let first = api.commit_evaluation_import(id, &input).await?;
    assert_eq!(first.outcome, Some(EvalImportOutcome::Imported));
    let old = first.import_id.unwrap();
    let again = api.commit_evaluation_import(id, &input).await?;
    assert_eq!(again.outcome, Some(EvalImportOutcome::Unchanged));

    input.sheets = sheets("2 000");
    input.mode = EvalImportMode::Update;
    input.revision_confirmed = true;
    let second = api.commit_evaluation_import(id, &input).await?;
    assert!(matches!(
        second.outcome,
        Some(EvalImportOutcome::Updated { .. })
    ));
    let current = second.import_id.unwrap();
    let data = api.get_evaluation_data(id, None).await?;
    assert_eq!(data.registry.len(), 1);
    assert_eq!(data.registry[0].external_id, "7123456");
    assert!(data.history.iter().any(|upload| upload.id == current));

    Ok((old, current))
}

/// The Search workspace keeps every revision of its upload readable.
async fn search(api: &ApiClient) -> Result<(), ApiError> {
    let project = CreateProjectRequest {
        name: "Synthetic G04 search".into(),
    };
    let id = api.create_project(&project).await?.id;
    let mut input = EvalImportInput {
        entry: None,
        search_kind: Some(EvalImportSearchKind::Search),
        ..import("3 000,50")
    };
    let first = api.commit_evaluation_import(id, &input).await?;
    assert_eq!(first.outcome, Some(EvalImportOutcome::Imported));
    let old = first.import_id.unwrap();
    input.sheets = sheets("2 000");
    input.mode = EvalImportMode::Update;
    let second = api.commit_evaluation_import(id, &input).await?;
    let updated = matches!(second.outcome, Some(EvalImportOutcome::Updated { .. }));
    assert!(updated, "{second:?}");
    let opened = api
        .get_evaluation_search_report(id, old, None, None)
        .await?;
    assert_eq!(opened.import.id, old);
    assert!(opened.import.superseded);
    assert_eq!(opened.rows.len(), 1);
    let unknown = api.get_evaluation_search_report(id, id, None, None).await;
    assert_status(unknown, 404);
    Ok(())
}

/// The registry campaign with one group's confirmed landing.
async fn campaign(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    old: Uuid,
    report: Uuid,
) -> Result<Uuid, ApiError> {
    let row = &api.get_evaluation_data(id, None).await?.registry[0];
    let campaign = row.id.unwrap();
    assert!(row.direct_placements.contains(&SEARCH));
    let read = api
        .get_campaign_landings(id, campaign, SEARCH, None)
        .await?;
    assert!(read.results.is_empty());
    let page_key = format!("product:{product}");
    let mut landing = EvalLandingInput {
        checked_url: Some(LANDING.into()),
        entity_id: "551".into(),
        level: EvalLandingLevel::Group,
        page_key: page_key.clone(),
        same_destination: Some(true),
    };
    let saved = api
        .confirm_campaign_landing(id, campaign, SEARCH, None, &landing)
        .await?;
    let group = saved.targets.iter().find(|target| target.id == "551");
    assert!(group.unwrap().confirmed.is_some());
    assert_eq!(saved.results[0].product_id, Some(product));
    let read = api
        .get_campaign_landings(id, campaign, SEARCH, Some(false))
        .await?;
    assert_eq!(read, saved);
    landing.entity_id = "999".into();
    let unknown = api
        .confirm_campaign_landing(id, campaign, SEARCH, None, &landing)
        .await;
    assert_status(unknown, 404);

    // Both revisions of the report can be opened with their exact scope.
    for (import, historical) in [(report, false), (old, true)] {
        let exact = api
            .get_exact_direct_report(
                id,
                import,
                campaign,
                Some(product),
                SEARCH,
                &page_key,
                day(1),
                day(14),
            )
            .await?;
        assert_eq!((exact.report_id, exact.historical), (import, historical));
        assert_eq!(exact.page.key, page_key);
        assert_eq!(exact.result.clicks.as_deref(), Some("60"));
    }
    let other = api
        .get_exact_direct_report(
            id,
            report,
            campaign,
            Some(product),
            SEARCH,
            &page_key,
            day(2),
            day(14),
        )
        .await;
    assert_status(other, 404);

    let rows = api
        .get_approved_comparisons(id, SEARCH, Some(product), None, None, Some(report))
        .await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].campaign_id, campaign);
    assert!(rows[0].versions.is_empty() && rows[0].linked_version_id.is_none());
    let company = api
        .get_approved_comparisons(id, SEARCH, None, Some(true), None, None)
        .await?;
    assert!(company.iter().all(|row| row.product_id.is_none()));
    // There is no Gate 3 plan to link; clearing the link is always possible.
    let mut link = EvalPlanLinkInput {
        approved_version_id: None,
        campaign_id: campaign,
        plan_key: Some("vk_target:x".into()),
        remove_approved: None,
        tool: SEARCH,
    };
    let refused = api.set_evaluation_plan_link(id, &link).await;
    assert_eq!(refused.unwrap_err().status(), Some(422));
    link.plan_key = None;
    api.set_evaluation_plan_link(id, &link).await?;
    Ok(campaign)
}

fn change(after: &str, check: u32) -> EvalIterationInput {
    EvalIterationInput {
        after: after.into(),
        before: "30 ₽".into(),
        campaign_id: None,
        change_date: day(15),
        check_date: Some(day(check)),
        hypothesis: "снизить CPA".into(),
        level: EvalIterationLevel::Bid,
        outcome: String::new(),
        product_id: None,
        reason: "CPA выше цели".into(),
        status: EvalIterationStatus::Applied,
        target_metric: Some(EvalIterationMetric::Cpa),
    }
}

async fn iterations(api: &ApiClient, id: Uuid, campaign: Uuid) -> Result<(), ApiError> {
    for wrong in [change("", 29), change("25 ₽", 1)] {
        let refused = api.add_evaluation_iteration(id, &wrong).await;
        assert_eq!(refused.unwrap_err().status(), Some(422));
    }
    let added = api
        .add_evaluation_iteration(id, &change("25 ₽", 29))
        .await?;
    assert_eq!(added.level, EvalIterationLevel::Bid);
    let edited = EvalIterationInput {
        campaign_id: Some(campaign),
        status: EvalIterationStatus::Worked,
        outcome: "CPA −12%".into(),
        ..change("20 ₽", 29)
    };
    let saved = api
        .update_evaluation_iteration(id, added.id, &edited)
        .await?;
    assert_eq!(saved.status, EvalIterationStatus::Worked);
    let data = api.get_evaluation_data(id, None).await?;
    assert!(data.journal.iter().any(|row| row.after == "20 ₽"));
    assert_eq!(data.iteration_comparisons.len(), 1);
    api.delete_evaluation_iteration(id, added.id).await?;
    let again = api.delete_evaluation_iteration(id, added.id).await;
    assert_status(again, 404);
    Ok(())
}

fn lead(target: &BusinessTarget, date: NaiveDate) -> BusinessInput {
    BusinessInput {
        lead: BusinessLead {
            closed_without_sale: true,
            customer_link: None,
            date,
            lead_id: "L1".into(),
            orders: vec![],
            qualification: Qualification::Qualified,
            record_kind: BusinessRecordKind::Lead,
            source: BusinessSource::Crm,
        },
        target: target.clone(),
    }
}

async fn business(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    campaign: Uuid,
    report: Uuid,
) -> Result<BusinessTarget, ApiError> {
    let read = async || api.get_business(id, Some(product), None).await;
    let period = read().await?.remove(0).period;
    let target = period.context.target;
    assert_eq!((target.campaign_id, target.report_id), (campaign, report));
    assert_eq!(period.metrics.qualified_leads, None);

    let outside = lead(&target, day(20));
    let refused = api.save_business(id, 0, Some(product), &outside).await;
    assert_field(refused, "date");
    let input = lead(&target, day(3));
    let saved = api.save_business(id, 0, Some(product), &input).await?;
    assert_eq!(
        (saved.version, &saved.lead.lead_id),
        (1, &input.lead.lead_id)
    );
    // The same lead again is no conflict; a changed one needs the read version.
    let again = api.save_business(id, 0, Some(product), &input).await?;
    assert_eq!(again, saved);
    let changed = lead(&target, day(4));
    let stale = api.save_business(id, 0, Some(product), &changed).await;
    assert_status(stale, 409);
    let period = read().await?.remove(0).period;
    assert_eq!(period.metrics.qualified_leads, Some(1));
    assert_eq!(period.records, [saved]);

    let mut close = BusinessCloseInput {
        basis: "outdated".into(),
        period_costs: "100".into(),
        previous_period_costs: None,
        target: target.clone(),
    };
    assert_status(api.close_business(id, Some(product), &close).await, 409);
    close.basis = period.profit_basis.unwrap();
    close.period_costs = "-1".into();
    let wrong = api.close_business(id, Some(product), &close).await;
    assert_field(wrong, "period_costs");
    close.period_costs = "100".into();
    api.close_business(id, Some(product), &close).await?;
    let period = read().await?.remove(0).period;
    assert_eq!(period.period_costs.as_deref(), Some("100.00"));
    assert!(period.net_profit.is_some());
    Ok(target)
}

/// The visits need a connected Metrika account; without one only the period and
/// the missing connection are checked.
async fn visits(api: &ApiClient, id: Uuid, product: Uuid) {
    let network = Some(EcommerceTraffic::Network);
    let turned = api.get_visits(id, product, day(14), day(1), network).await;
    assert_field(turned, "end");
    let unbound = api.get_visits(id, product, day(1), day(14), None).await;
    assert_status(unbound, 409);
}

/// Every operation answers a stranger with 404.
async fn hidden(api: &ApiClient, id: Uuid, product: Uuid, target: &BusinessTarget) {
    let (campaign, report) = (target.campaign_id, target.report_id);
    assert_status(api.get_evaluation_tools(id, None).await, 404);
    assert_status(api.get_evaluation_data(id, None).await, 404);
    let file = import("1");
    assert_status(api.preview_evaluation_import(id, &file).await, 404);
    assert_status(api.commit_evaluation_import(id, &file).await, 404);
    assert_status(api.delete_evaluation_import(id, report).await, 404);
    let read = api.get_evaluation_search_report(id, report, None, None);
    assert_status(read.await, 404);
    let read = api.get_campaign_landings(id, campaign, SEARCH, None);
    assert_status(read.await, 404);
    let landing = EvalLandingInput {
        checked_url: None,
        entity_id: "551".into(),
        level: EvalLandingLevel::Group,
        page_key: target.page_key.clone(),
        same_destination: None,
    };
    let saved = api.confirm_campaign_landing(id, campaign, SEARCH, None, &landing);
    assert_status(saved.await, 404);
    let key = &target.page_key;
    let exact =
        api.get_exact_direct_report(id, report, campaign, None, SEARCH, key, day(1), day(14));
    assert_status(exact.await, 404);
    let rows = api.get_approved_comparisons(id, SEARCH, None, None, None, None);
    assert_status(rows.await, 404);
    let link = EvalPlanLinkInput {
        approved_version_id: None,
        campaign_id: campaign,
        plan_key: None,
        remove_approved: None,
        tool: SEARCH,
    };
    assert_status(api.set_evaluation_plan_link(id, &link).await, 404);
    let input = change("25 ₽", 29);
    assert_status(api.add_evaluation_iteration(id, &input).await, 404);
    let edited = api.update_evaluation_iteration(id, campaign, &input);
    assert_status(edited.await, 404);
    let removed = api.delete_evaluation_iteration(id, campaign);
    assert_status(removed.await, 404);
    let input = lead(target, day(3));
    assert_status(api.save_business(id, 1, None, &input).await, 404);
    let close = BusinessCloseInput {
        basis: String::new(),
        period_costs: "1".into(),
        previous_period_costs: None,
        target: target.clone(),
    };
    assert_status(api.close_business(id, None, &close).await, 404);
    let read = api.get_visits(id, product, day(1), day(14), None);
    assert_status(read.await, 404);
}
