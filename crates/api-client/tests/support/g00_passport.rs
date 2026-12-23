//! Real typed Gate 0 marketing system, passport metrics, Yandex source and
//! spreadsheet journey. The provider half uses a loopback Yandex stub.
use std::collections::BTreeMap;

use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::Value;

const WORKBOOK: &[u8] = include_bytes!("spreadsheet.xlsx");

fn assert_field<T: std::fmt::Debug>(result: Result<T, ApiError>, field: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

fn assert_status<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(status), "{error:?}");
}

fn assert_code<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16, code: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(status), "{error:?}");
    assert_eq!(error.code(), Some(code));
}

fn period(scope: &str, key: PassportPeriodKey, value: &str) -> PassportPeriodInput {
    PassportPeriodInput {
        scope: scope.into(),
        key,
        value: value.into(),
    }
}

fn fetch(source: YandexSource) -> PassportFetchInput {
    PassportFetchInput {
        source: source.as_str().into(),
    }
}

fn login(login: &str) -> YandexDirectAdvertiserInput {
    YandexDirectAdvertiserInput {
        login: login.into(),
    }
}

fn resource(resource_id: &str) -> YandexBindInput {
    YandexBindInput {
        resource_id: resource_id.into(),
    }
}

fn infra(key: Option<&str>, name: Option<&str>, status: Option<ToolStatus>) -> InfraInput {
    InfraInput {
        key: key.map(Into::into),
        name: name.map(Into::into),
        status,
        comment: None,
    }
}

fn system(platform: PlatformInput) -> MarketingSystemRequest {
    MarketingSystemRequest {
        platform,
        infra: vec![],
        channels: vec![],
    }
}

fn card(sources: &YandexSources, source: YandexSource) -> &YandexSourceView {
    sources.sources.iter().find(|s| s.source == source).unwrap()
}

fn row(scope: &PassportScope, metric: PassportMetric) -> &PassportMetricRow {
    scope.rows.iter().find(|r| r.metric == metric).unwrap()
}

async fn website(api: &ApiClient, id: Uuid, website: &str) -> Result<(), ApiError> {
    let profile = api.get_profile(id).await?;
    api.save_profile(
        id,
        profile.version,
        &SaveProfileRequest {
            website: Some(website.into()),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}

/// Everything that needs no provider grant, on a new account.
pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(email.ends_with("@example.test"));
    // Derived from the unique synthetic email at run time, not a literal.
    let password = format!("passphrase-{email}");
    api.register(&RegisterRequest {
        email: email.clone(),
        password: password.clone(),
        name: "Synthetic G00 passport".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G00 passport".into(),
        })
        .await?
        .id;
    let category = api
        .create_category(
            id,
            &CategoryRequest {
                name: "Кофе в зернах".into(),
            },
        )
        .await?
        .id;
    let product = api
        .create_product(
            id,
            &ProductRequest {
                name: "Эфиопия".into(),
                description: None,
                continuum: Some(Continuum::PureProduct),
                primary_category_id: Some(category),
                additional_category_ids: vec![],
            },
        )
        .await?
        .id;

    spreadsheet(&api).await?;
    marketing(&api, id, category, product).await?;
    passport(&api, id, category, product).await?;

    // Without a site no provider is asked; without a grant nothing is bound.
    use YandexSource::*;
    let sources = api.get_yandex_sources(id).await?;
    assert_eq!(sources.target, "");
    assert_eq!(
        sources.sources.iter().map(|s| s.source).collect::<Vec<_>>(),
        [Webmaster, Metrika, Wordstat, Direct]
    );
    assert_eq!(card(&sources, Metrika).note, YandexGuideNote::NoSite);
    assert_code(
        api.connect_yandex_source(id, Metrika, None).await,
        422,
        "invalid_site",
    );
    website(&api, id, "https://roastery.example.test/").await?;
    let sources = api.get_yandex_sources(id).await?;
    assert_eq!(sources.target, "https://roastery.example.test/");
    let metrika = card(&sources, Metrika);
    assert_eq!(metrika.state, YandexConnectionState::NotConnected);
    assert_eq!(metrika.note, YandexGuideNote::NeedsAccount);
    assert_eq!(metrika.account, None);
    assert_eq!(
        card(&sources, Wordstat).state,
        YandexConnectionState::NotConfigured
    );
    for result in [
        api.discover_yandex_resource(id, Metrika).await.map(drop),
        api.bind_yandex_resource(id, Metrika, &resource("1"))
            .await
            .map(drop),
        api.check_yandex_access(id, Webmaster).await.map(drop),
        api.set_direct_advertiser(id, &login("")).await.map(drop),
        api.start_direct_import(id).await.map(drop),
        api.get_webmaster_summary(id).await.map(drop),
    ] {
        assert_code(result, 409, "authorization_required");
    }
    assert_code(
        api.fetch_passport_metrics(id, &fetch(Metrika)).await,
        409,
        "binding_required",
    );
    let import = api.get_direct_import(id).await?;
    assert_eq!((import.job, import.updated_at), (None, None));
    // Disconnecting a source without a grant is already done.
    api.disconnect_yandex_source(id, Direct).await?;
    // Wordstat uses a server key: it has no OAuth actions and no passport fetch.
    for result in [
        api.connect_yandex_source(id, Wordstat, None)
            .await
            .map(drop),
        api.check_yandex_access(id, Wordstat).await.map(drop),
        api.disconnect_yandex_source(id, Wordstat).await,
        api.fetch_passport_metrics(id, &fetch(Wordstat))
            .await
            .map(drop),
    ] {
        assert_status(result, 404);
    }

    api.logout().await?;
    assert!(
        api.get_yandex_sources(id)
            .await
            .unwrap_err()
            .is_unauthenticated()
    );
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password,
        name: "Synthetic outsider".into(),
    })
    .await?;
    for result in [
        api.get_marketing_system(id).await.map(drop),
        api.save_marketing_system(id, 0, &system(PlatformInput::default()))
            .await
            .map(drop),
        api.get_passport_metrics(id).await.map(drop),
        api.set_passport_period(id, &period("", PassportPeriodKey::Auto, ""))
            .await
            .map(drop),
        api.fetch_passport_metrics(id, &fetch(Metrika))
            .await
            .map(drop),
        api.get_yandex_sources(id).await.map(drop),
        api.connect_yandex_source(id, Metrika, None).await.map(drop),
        api.discover_yandex_resource(id, Metrika).await.map(drop),
        api.bind_yandex_resource(id, Metrika, &resource("1"))
            .await
            .map(drop),
        api.check_yandex_access(id, Metrika).await.map(drop),
        api.disconnect_yandex_source(id, Metrika).await,
        api.set_direct_advertiser(id, &login("")).await.map(drop),
        api.get_direct_import(id).await.map(drop),
        api.start_direct_import(id).await.map(drop),
        api.get_webmaster_summary(id).await.map(drop),
    ] {
        assert_status(result, 404);
    }
    api.logout().await
}

async fn spreadsheet(api: &ApiClient) -> Result<(), ApiError> {
    let parsed = api.spreadsheet_rows(WORKBOOK.to_vec()).await?;
    assert_eq!(
        parsed.rows,
        [["Фраза", "Частота"], ["кофе в зернах", "120"]],
        "the blank row is dropped"
    );
    let sheets: Vec<_> = parsed.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(sheets, ["Фразы", "Метрики"]);
    // A sheet starts at its first filled column.
    assert_eq!(parsed.sheets[1].rows, [["Показы"], ["1500"]]);
    assert_field(
        api.spreadsheet_rows(b"not a workbook".to_vec()).await,
        "file",
    );
    Ok(())
}

async fn marketing(
    api: &ApiClient,
    id: Uuid,
    category: Uuid,
    product: Uuid,
) -> Result<(), ApiError> {
    let initial = api.get_marketing_system(id).await?;
    assert_eq!((initial.version, initial.updated_at), (0, None));
    assert_eq!(initial.platform.hub_name, "Каталог (Хаб)");
    let home = &initial.platform.page_intents["fixed:home"];
    assert_eq!(home.primary, Some(Intent::Navigational));
    assert!(!home.manual);

    let custom = Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001);
    let category_key = format!("category:{category}");
    let request = MarketingSystemRequest {
        platform: PlatformInput {
            hub_name: Some("  Магазин ".into()),
            fixed: BTreeMap::from([(
                "contacts".into(),
                "https://roastery.example.test/contacts".into(),
            )]),
            categories: BTreeMap::from([(category, "https://roastery.example.test/beans".into())]),
            products: BTreeMap::from([(product, "https://roastery.example.test/ethiopia".into())]),
            pages: vec![CustomPage {
                id: custom,
                name: "Подписка".into(),
                url: "https://roastery.example.test/subscribe".into(),
                group: PageGroup::Conversion,
                // The server keeps every conversion page a landing page.
                page_type: PageType::Other,
                category_id: None,
            }],
            legal: LegalAnswers {
                processes_personal_data: Some(true),
                data_basis: Some(DataBasis::Consent),
                audience: Some(Audience::B2c),
                ..Default::default()
            },
            intents: BTreeMap::from([(
                category_key.clone(),
                ManualIntent {
                    primary: Intent::Commercial,
                    secondary: vec![Intent::Informational],
                },
            )]),
        },
        infra: vec![
            infra(Some("utm"), None, Some(ToolStatus::Works)),
            infra(None, Some("Своя CRM"), Some(ToolStatus::NeedsImprovement)),
        ],
        channels: vec![
            ChannelInput {
                key: Some("direct-search".into()),
                status: Some(ToolStatus::NotNeeded),
                ..Default::default()
            },
            ChannelInput {
                channel: Some("Партнёры".into()),
                platform: Some("Кофейни".into()),
                kind: Some("Обмен".into()),
                materials: Some("листовки".into()),
                ..Default::default()
            },
        ],
    };
    let saved = api.save_marketing_system(id, 0, &request).await?;
    assert_eq!(saved.version, 1);
    assert!(saved.updated_at.is_some());
    let platform = &saved.platform;
    assert_eq!(platform.hub_name, "Магазин");
    assert_eq!(platform.categories, request.platform.categories);
    assert_eq!(platform.products, request.platform.products);
    assert_eq!(platform.pages[0].id, custom);
    assert_eq!(platform.pages[0].page_type, PageType::Landing);
    assert_eq!(platform.legal, request.platform.legal);
    assert_eq!(platform.intents, request.platform.intents);
    let chosen = &platform.page_intents[&category_key];
    assert!(chosen.manual);
    assert_eq!(chosen.primary, Some(Intent::Commercial));
    assert!(chosen.examples.contains_key(&Intent::Commercial));
    let privacy = platform
        .legal_model
        .rows
        .iter()
        .find(|r| r.page == LegalPage::Privacy)
        .unwrap();
    assert_eq!(
        (privacy.decision, privacy.label),
        (LegalDecision::Required, LegalLabel::Required)
    );
    assert!(privacy.needed);
    let utm = saved
        .infra
        .iter()
        .find(|r| r.key.as_deref() == Some("utm"))
        .unwrap();
    assert_eq!(utm.status, Some(ToolStatus::Works));
    assert!(saved.infra.iter().any(|r| r.name == "Своя CRM"));
    assert!(saved.channels.iter().any(|r| r.channel == "Партнёры"));
    assert_eq!(api.get_marketing_system(id).await?, saved);

    // A stale version returns the current state for the form to adopt.
    let conflict = api
        .save_marketing_system(id, 0, &request)
        .await
        .unwrap_err();
    assert_eq!(conflict.status(), Some(409));
    let current: MarketingSystem =
        serde_json::from_value(conflict.details().unwrap()["current"].clone()).unwrap();
    assert_eq!(current, saved);

    let mut unknown_row = system(PlatformInput::default());
    unknown_row.infra = vec![infra(Some("unknown"), None, None)];
    assert_field(api.save_marketing_system(id, 1, &unknown_row).await, "key");
    let page = CustomPage {
        id: custom,
        name: String::new(),
        url: String::new(),
        group: PageGroup::Commercial,
        page_type: PageType::Other,
        category_id: None,
    };
    for (platform, field) in [
        (
            PlatformInput {
                fixed: BTreeMap::from([("unknown".into(), String::new())]),
                ..Default::default()
            },
            "fixed",
        ),
        (
            PlatformInput {
                hub_name: Some("х".repeat(5000)),
                ..Default::default()
            },
            "hub_name",
        ),
        (
            PlatformInput {
                pages: vec![page; 51],
                ..Default::default()
            },
            "pages",
        ),
    ] {
        assert_field(
            api.save_marketing_system(id, 1, &system(platform)).await,
            field,
        );
    }
    assert_eq!(api.get_marketing_system(id).await?.version, 1);
    Ok(())
}

async fn passport(
    api: &ApiClient,
    id: Uuid,
    category: Uuid,
    product: Uuid,
) -> Result<(), ApiError> {
    use PassportPeriodKey::*;
    let initial = api.get_passport_metrics(id).await?;
    assert!(!initial.fetching);
    assert_eq!(initial.company.scope, "");
    assert_eq!(initial.company.status, PassportPeriodStatus::NotConfigured);
    assert_eq!(
        row(&initial.company, PassportMetric::Traffic).phase,
        Some(PassportMetricReason::NotConnected)
    );
    let category = format!("category:{category}");
    let product = product.to_string();
    let scopes: Vec<_> = initial.scopes.iter().map(|s| s.scope.as_str()).collect();
    assert!(scopes.contains(&category.as_str()) && scopes.contains(&product.as_str()));

    // A change date and a duration place both starts around the change day.
    api.set_passport_period(id, &period("", Change, "2026-03-10"))
        .await?;
    let set = api
        .set_passport_period(id, &period("", Duration, "7"))
        .await?;
    let settings = &set.company.settings;
    assert_eq!(settings.duration, PassportPeriodLength::Days7);
    assert_eq!(
        (settings.from.as_str(), settings.after.as_str()),
        ("2026-03-03", "2026-03-11")
    );
    let before = set.company.timing.before.as_ref().unwrap();
    assert_eq!(
        (before.start.as_str(), before.end.as_str()),
        ("2026-03-03", "2026-03-09")
    );
    assert!(!set.company.shifted);
    let moved = api
        .set_passport_period(id, &period("", From, "2026-03-01"))
        .await?;
    assert!(moved.company.shifted);
    let auto = api.set_passport_period(id, &period("", Auto, "")).await?;
    assert_eq!(auto.company.settings.from, "2026-03-03");
    api.set_passport_period(id, &period("", Duration, "custom"))
        .await?;
    let custom = api
        .set_passport_period(id, &period("", Custom, "3"))
        .await?;
    assert_eq!(
        custom.company.settings.duration,
        PassportPeriodLength::Custom
    );
    assert_eq!(custom.company.settings.after, "2026-03-11");
    assert_eq!(custom.company.settings.from, "2026-03-07");
    // Category and product scopes keep their own periods.
    for scope in [&category, &product] {
        let own = api
            .set_passport_period(id, &period(scope, Change, "2026-04-01"))
            .await?;
        let state = own.scopes.iter().find(|s| &s.scope == scope).unwrap();
        assert_eq!(state.settings.change, "2026-04-01");
        assert_eq!(own.company.settings.change, "2026-03-10");
    }
    for input in [
        period("", Duration, "30"),
        period("", Custom, "12345678901"),
        period("", After, "10.03.2026"),
    ] {
        assert_field(api.set_passport_period(id, &input).await, "value");
    }
    for scope in ["unknown", "category:00000000-0000-0000-0000-000000000000"] {
        assert_status(
            api.set_passport_period(id, &period(scope, Auto, "")).await,
            404,
        );
    }
    Ok(())
}

/// The provider half. The fixture's `setup` project has fresh grants and its
/// `reports` project finished imports; both are used up by one run.
pub async fn exercise_sources(origin: &str, fixture: Value) -> Result<(), ApiError> {
    use YandexSource::*;
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    let text = |key: &str| fixture[key].as_str().unwrap().to_owned();
    let uuid = |key: &str| text(key).parse::<Uuid>().unwrap();
    api.login(&LoginRequest {
        email: text("email"),
        password: text("password"),
    })
    .await?;
    let (setup, reports, site) = (uuid("setup"), uuid("reports"), text("setup_site"));

    let sources = api.get_yandex_sources(setup).await?;
    assert_eq!(sources.target, site);
    for source in [Webmaster, Metrika, Direct] {
        let view = card(&sources, source);
        assert_eq!(view.state, YandexConnectionState::Authorized);
        assert_eq!(view.resource, None);
    }
    assert_eq!(card(&sources, Metrika).metrika_read_scope, Some(true));
    assert_eq!(card(&sources, Webmaster).metrika_read_scope, None);
    assert_code(
        api.get_webmaster_summary(setup).await,
        409,
        "binding_required",
    );
    assert_code(
        api.start_direct_import(setup).await,
        409,
        "binding_required",
    );

    // One verified host is bound at once and gives the indexing summary.
    let found = api.discover_yandex_resource(setup, Webmaster).await?;
    assert_eq!((found.options.len(), found.error), (0, None));
    assert_eq!(found.view.state, YandexConnectionState::Connected);
    assert_eq!(found.view.resource.unwrap().site, site);
    let summary = api.get_webmaster_summary(setup).await?;
    assert_eq!(
        summary,
        YandexHostSummary {
            sqi: Some(30),
            searchable_pages: Some(48),
            excluded_pages: Some(2),
            fatal: Some(0),
            critical: Some(1),
            possible_problem: None,
            recommendation: None,
        }
    );

    // Two counters of the site: the user chooses, and only an offered one binds.
    let found = api.discover_yandex_resource(setup, Metrika).await?;
    let offered: Vec<_> = found.options.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(offered, ["2001", "2002"]);
    assert_eq!(found.view.state, YandexConnectionState::Authorized);
    let ambiguous = api.check_yandex_access(setup, Metrika).await?;
    assert_eq!(ambiguous.error.as_deref(), Some("binding_ambiguous"));
    assert_code(
        api.bind_yandex_resource(setup, Metrika, &resource("1001"))
            .await,
        409,
        "binding_proof_invalid",
    );
    let bound = api
        .bind_yandex_resource(setup, Metrika, &resource("2002"))
        .await?;
    assert_eq!(bound.state, YandexConnectionState::Connected);
    assert_eq!(bound.resource.unwrap().name, "Setup spare");
    let checked = api.check_yandex_access(setup, Metrika).await?;
    assert_eq!(checked.access.as_deref(), Some("available"));
    assert_eq!(
        (checked.error, checked.note),
        (None, YandexGuideNote::Confirmed)
    );

    // The own cabinet has no ads for this site; the managed advertiser has one.
    let found = api.discover_yandex_resource(setup, Direct).await?;
    assert_eq!(
        found.error.as_deref(),
        Some("direct_project_campaigns_not_found")
    );
    assert_code(
        api.set_direct_advertiser(setup, &login("не логин")).await,
        422,
        "advertiser_login_invalid",
    );
    let managed = text("managed_login");
    let found = api.set_direct_advertiser(setup, &login(&managed)).await?;
    assert_eq!(found.error, None);
    assert_eq!(found.view.advertiser, managed);
    let cabinet = found.view.resource.unwrap();
    assert_eq!(cabinet.client_login, managed);
    assert_eq!(cabinet.campaigns, ["7201"]);
    assert_eq!(cabinet.unverified_campaign_count, Some(1));

    // Typed connect returns the authorize URL; the write upgrade is Metrika's.
    let start = api.connect_yandex_source(setup, Webmaster, None).await?;
    assert!(start.url.contains("/authorize?response_type=code"));
    assert!(start.url.contains("scope=webmaster%3Ahostinfo"));
    let upgrade = api
        .connect_yandex_source(setup, Metrika, Some(true))
        .await?;
    assert!(upgrade.url.contains("metrika%3Awrite"));
    let plain = api
        .connect_yandex_source(setup, Metrika, Some(false))
        .await?;
    assert!(!plain.url.contains("metrika%3Awrite"));
    assert_field(
        api.connect_yandex_source(setup, Webmaster, Some(true))
            .await,
        "source",
    );

    // Finished statistics of the other project: facts, periods and the import.
    let metrics = api.get_passport_metrics(reports).await?;
    assert!(!metrics.fetching);
    let traffic = row(&metrics.company, PassportMetric::Traffic);
    let (left, right) = (traffic.left.as_ref(), traffic.right.as_ref());
    assert_eq!(left.unwrap().provider, PassportProvider::Metrika);
    // Four complete days after the change, against the last four before it.
    assert_eq!((left.unwrap().value, right.unwrap().value), (400.0, 400.0));
    let change = traffic.change.as_ref().unwrap();
    assert_eq!((change.n, change.trend), (4, PassportTrend::Same));
    let cost = row(&metrics.company, PassportMetric::Cost);
    assert_eq!(cost.right.as_ref().unwrap().currency, "RUB");
    let fetched = api.fetch_passport_metrics(reports, &fetch(Metrika)).await?;
    assert_eq!(fetched.company.settings, metrics.company.settings);

    let finished = api.get_direct_import(reports).await?;
    assert!(finished.updated_at.is_some() && finished.data_through.is_some());
    let job = finished.job.unwrap();
    assert_eq!((job.status.as_str(), job.error), ("done", None));
    assert_eq!(job.main_reports_ready, Some(true));
    assert!(job.finished_at.is_some());
    let window = job.window.unwrap();
    assert_eq!(finished.data_through, Some(window.to));
    assert!(job.imports.iter().any(|i| i.slice == "search_perf"
        && i.outcome.as_deref() == Some("imported")
        && !i.failed));
    let auxiliary = job.auxiliary.unwrap();
    assert!(auxiliary.iter().any(|a| a.kind == AuxiliaryKind::Gallery
        && a.placement == EvaluationTool::YandexSearch
        && a.status == AuxiliaryState::Received));
    let restarted = api.start_direct_import(reports).await?.job.unwrap();
    assert_ne!(restarted.id, job.id);

    // Disconnecting removes the grant; the other sources stay connected.
    api.disconnect_yandex_source(setup, Webmaster).await?;
    let sources = api.get_yandex_sources(setup).await?;
    assert_eq!(
        card(&sources, Webmaster).state,
        YandexConnectionState::NotConnected
    );
    assert_eq!(
        card(&sources, Direct).state,
        YandexConnectionState::Connected
    );
    assert_code(
        api.get_webmaster_summary(setup).await,
        409,
        "authorization_required",
    );
    api.logout().await
}
