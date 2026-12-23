//! Real typed Gate 2 traffic readiness journey: the company and product
//! checklists on a new account, then the provider half on a loopback Yandex stub.
use std::{collections::BTreeMap, future::Future};

use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::Value;

/// Reserved by RFC 2606: no such host exists, so a site check ends inconclusive.
const SITE: &str = "https://roastery.example/";
const PRODUCT_URL: &str = "https://roastery.example/ethiopia";
const CUSTOM_STEP: &str = "custom_0123456789abcdef0123456789abcdef";
const CUSTOM_FIELD: &str = "field_0123456789abcdef0123456789abcdef";
const DIRECT: &str = "product-yandex-direct";
const METRIKA: &str = "product-yandex-metrika";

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

#[track_caller]
fn assert_code<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16, code: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(status), "{error:?}");
    assert_eq!(error.code(), Some(code));
}

/// The server allows one site check per project in 1.5 seconds.
async fn after_cooldown<T>(check: impl Future<Output = T>) -> T {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(1_600).await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(std::time::Duration::from_millis(1_600)).await;
    check.await
}

fn mark(result: impl Into<Option<StepResult>>) -> ServiceStepInput {
    ServiceStepInput {
        result: result.into(),
    }
}

fn legal_mark(result: impl Into<Option<StepResult>>) -> LegalStepInput {
    LegalStepInput {
        result: result.into(),
    }
}

fn service<'a>(state: &'a TrafficReadiness, id: &str) -> &'a TrafficService {
    state.services.iter().find(|s| s.id == id).unwrap()
}

fn step<'a>(state: &'a TrafficReadiness, id: &str, step: &str) -> &'a ServiceStep {
    let mut steps = service(state, id).sections.iter().flat_map(|s| &s.steps);
    steps.find(|s| s.id == step).unwrap()
}

fn legal_step<'a>(state: &'a TrafficReadiness, step: &str) -> &'a LegalStep {
    let mut steps = state.legal.sections.iter().flat_map(|s| &s.steps);
    steps.find(|s| s.id == step).unwrap()
}

fn webmaster_step<'a>(state: &'a TrafficReadiness, step: &str) -> &'a WebmasterStep {
    let mut steps = state.webmaster.sections.iter().flat_map(|s| &s.steps);
    steps.find(|s| s.id == step).unwrap()
}

fn product_service<'a>(state: &'a ProductTrafficReadiness, id: &str) -> &'a ProductService {
    state.services.iter().find(|s| s.id == id).unwrap()
}

fn yandex_service<'a>(state: &'a ProductTrafficReadiness, id: &str) -> &'a ProductYandexService {
    state.yandex.services.iter().find(|s| s.id == id).unwrap()
}

fn ecommerce(counter: &str) -> EcommerceItemInput {
    EcommerceItemInput {
        counter_id: counter.into(),
        confirm_items: None,
        expected_host: None,
        item_id: None,
        remove_item_id: None,
    }
}

fn selection(ids: &[&str]) -> EcommerceItemSelection {
    EcommerceItemSelection {
        item_ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        start: "2026-11-15".parse().unwrap(),
        end: "2026-12-15".parse().unwrap(),
    }
}

fn page_check(
    page: &CompanyRsyaPage,
    check: CompanyPageTrafficInputCheck,
) -> CompanyPageTrafficInput {
    CompanyPageTrafficInput {
        page_key: page.key.clone(),
        page_url: page.url.clone(),
        check,
    }
}

fn draft(name: &str, path: &str) -> PageGoalDraft {
    PageGoalDraft {
        name: name.into(),
        path: path.into(),
    }
}

fn recrawl(action: ProductWebmasterRecrawlAction, url: &str) -> ProductWebmasterRecrawlInput {
    ProductWebmasterRecrawlInput {
        action,
        url: url.into(),
    }
}

fn batch(action: CompanyRecrawlAction, urls: &[&str]) -> CompanyRecrawlInput {
    CompanyRecrawlInput {
        action,
        urls: urls.iter().map(|url| (*url).to_owned()).collect(),
    }
}

fn goal(id: &str) -> MetrikaPrimaryGoalInput {
    MetrikaPrimaryGoalInput {
        goal_id: id.into(),
        state: None,
    }
}

fn client(origin: &str) -> Result<ApiClient, ApiError> {
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    Ok(api)
}

/// Everything that needs no provider grant, on a new account.
pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let api = client(origin)?;
    assert!(email.ends_with("@example.test"));
    // Derived from the unique synthetic email at run time, not a literal.
    let password = format!("passphrase-{email}");
    api.register(&RegisterRequest {
        email: email.clone(),
        password: password.clone(),
        name: "Synthetic G02 traffic".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G02 traffic".into(),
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

    without_site(&api, id, product).await?;
    let profile = api.get_profile(id).await?;
    api.save_profile(
        id,
        profile.version,
        &SaveProfileRequest {
            website: Some(SITE.into()),
            ..Default::default()
        },
    )
    .await?;
    api.save_marketing_system(
        id,
        0,
        &MarketingSystemRequest {
            platform: PlatformInput {
                fixed: BTreeMap::from([("privacy".into(), format!("{SITE}privacy"))]),
                products: BTreeMap::from([(product, PRODUCT_URL.into())]),
                ..Default::default()
            },
            infra: vec![InfraInput {
                key: Some("crm".into()),
                name: None,
                status: None,
                comment: Some("Тестовая CRM".into()),
            }],
            channels: vec![],
        },
    )
    .await?;
    services(&api, id).await?;
    layout(&api, id).await?;
    metrika_and_vk(&api, id).await?;
    legal(&api, id).await?;
    site_and_webmaster(&api, id).await?;
    company_pages(&api, id).await?;
    product_services(&api, id, product).await?;
    product_yandex(&api, id, product).await?;
    without_grant(&api, id, product).await?;

    api.logout().await?;
    for error in [
        api.get_traffic_readiness(id).await.unwrap_err(),
        api.get_step_guide("company-vk", "s11").await.unwrap_err(),
    ] {
        assert!(error.is_unauthenticated());
    }
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password,
        name: "Synthetic outsider".into(),
    })
    .await?;
    outsider(&api, id, product).await;
    api.logout().await
}

async fn without_site(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let state = api.get_traffic_readiness(id).await?;
    assert_eq!((state.website.as_str(), state.crm.as_str()), ("", ""));
    assert_eq!(state.services.len(), 11);
    assert_eq!(state.domain.status, ServiceStatus::NotStarted);
    assert_eq!(state.domain.latest, None);
    assert_eq!(state.direct_passport.cabinet, DirectPassportStatus::Missing);
    assert_eq!(state.google.applicable, 3);
    assert_eq!(state.metrika, MetrikaFields::default());
    assert!(!state.webmaster.site_target);
    assert!(
        state
            .related
            .get("company-telegram-ads")
            .unwrap()
            .iter()
            .any(|row| row.source_gate == Some(GateSlug::StartingPoint))
    );
    assert_field(api.run_site_check(id).await, "website");
    assert_field(api.run_webmaster_audit(id).await, "website");
    assert_field(api.run_webmaster_pages(id).await, "website");
    assert_field(api.run_legal_check(id).await, "urls");
    assert_field(
        api.set_webmaster_step(id, "s11", &mark(StepResult::Done))
            .await,
        "result",
    );
    assert_eq!(
        api.get_metrika_control_view(id).await?.status,
        MetrikaControlStatus::SiteMissing
    );
    assert!(api.get_company_page_traffic(id).await?.is_empty());
    let catalog = api.get_comparison(id, "catalog").await?;
    assert_eq!((catalog.url.as_str(), catalog.latest), ("", None));
    assert_field(api.check_comparison(id, "catalog").await, "url");
    assert_status(api.get_comparison(id, "unknown").await, 404);

    let state = api.get_product_traffic(id, product).await?;
    assert_eq!((state.url.as_str(), state.ready, state.total), ("", 0, 6));
    assert_field(
        api.set_product_step(
            id,
            product,
            "product-landing",
            "meta",
            &ProductStepInput { done: true },
        )
        .await,
        "done",
    );
    assert_field(api.run_product_direct_utm_check(id, product).await, "url");
    assert_field(api.run_product_webmaster_check(id, product).await, "url");
    Ok(())
}

async fn services(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let gsc = "company-gsc";
    let set = async |service: &str, step: &str, result: Option<StepResult>| {
        api.set_service_step(id, service, step, &mark(result)).await
    };
    let state = set(gsc, "add", Some(StepResult::Done)).await?;
    assert_eq!(state.website, SITE);
    assert_eq!(state.crm, "Тестовая CRM");
    assert_eq!(service(&state, gsc).status, ServiceStatus::InProgress);
    assert_eq!(step(&state, gsc, "add").state, StepState::Ready);
    let state = set(gsc, "verify", Some(StepResult::Done)).await?;
    assert_eq!(service(&state, gsc).status, ServiceStatus::Ready);
    assert_eq!(state.google.ready, 1);
    let state = set(gsc, "verify", None).await?;
    assert_eq!(step(&state, gsc, "verify").result, None);
    // Only a result step can fail, and only a three-way step can wait for a check.
    assert_field(
        set("company-leads", "connect", Some(StepResult::Failed)).await,
        "result",
    );
    let state = set("company-leads", "receive", Some(StepResult::Failed)).await?;
    assert_eq!(
        service(&state, "company-leads").status,
        ServiceStatus::Problem
    );
    // A failed company intake would also hold back every product's lead check.
    set("company-leads", "receive", Some(StepResult::Done)).await?;
    let state = set("company-vk", "s11", Some(StepResult::Review)).await?;
    let review = step(&state, "company-vk", "s11");
    assert_eq!(
        (review.review, review.state),
        (Review::Three, StepState::Review)
    );
    let state = set("company-vk", "s32", Some(StepResult::NotNeeded)).await?;
    assert_eq!(
        step(&state, "company-vk", "s32").result,
        Some(StepResult::NotNeeded)
    );
    for result in [StepResult::Review, StepResult::NotNeeded] {
        assert_field(
            set("company-yandex-metrika", "s11", Some(result)).await,
            "result",
        );
    }
    for (service, step) in [("company-nope", "add"), (gsc, "nope")] {
        assert_status(set(service, step, Some(StepResult::Done)).await, 404);
    }
    let guide = api
        .get_step_guide("company-yandex-metrika", "s311")
        .await?
        .markdown;
    assert!(guide.starts_with("# 3.1.1."));
    assert_status(api.get_step_guide("company-vk", "nope").await, 404);
    Ok(())
}

async fn layout(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let telegram = "company-telegram-ads";
    let state = api
        .set_service_step(id, telegram, "channels", &mark(StepResult::Done))
        .await?;
    assert_eq!(service(&state, telegram).done, 1);
    let mut layout = service(&state, telegram).layout.clone().unwrap();
    let edit = |what: &str, source_url: &str, fields: Vec<TrafficCustomField>| TrafficStepEdit {
        what: what.into(),
        r#where: String::new(),
        check: String::new(),
        troubleshooting: String::new(),
        reconciliation: String::new(),
        source_url: source_url.into(),
        fields,
    };
    let field = TrafficCustomField {
        id: CUSTOM_FIELD.into(),
        label: " ".into(),
        kind: TrafficFieldKind::Digits,
    };
    layout.groups[0].steps = ["auth", "ad", "payment", CUSTOM_STEP]
        .map(str::to_owned)
        .to_vec();
    layout.added = vec![CUSTOM_STEP.into()];
    layout.edits = BTreeMap::from([
        (
            CUSTOM_STEP.into(),
            edit(" Проверьте модерацию ", "", vec![field]),
        ),
        (
            "auth".into(),
            edit("Войдите в кабинет", "https://ads.telegram.org/faq", vec![]),
        ),
    ]);
    let save = async |layout: TrafficLayout, restore: Option<TrafficStepRestore>| {
        api.set_service_layout(id, telegram, &TrafficLayoutInput { layout, restore })
            .await
    };
    let state = save(layout.clone(), None).await?;
    // The mark went with its step; the new step has the server's field name.
    assert_eq!(
        (
            service(&state, telegram).done,
            service(&state, telegram).total
        ),
        (0, 4)
    );
    let custom = step(&state, telegram, CUSTOM_STEP);
    assert!(custom.custom);
    assert_eq!(custom.what, "Проверьте модерацию");
    assert_eq!(custom.fields[0].label, "Поле");
    assert_status(
        api.set_service_step(id, telegram, "channels", &mark(StepResult::Done))
            .await,
        404,
    );
    let value = |value: &str| TrafficFieldInput {
        value: value.into(),
    };
    let state = api
        .set_step_field(id, telegram, CUSTOM_STEP, CUSTOM_FIELD, &value("42"))
        .await?;
    assert_eq!(
        step(&state, telegram, CUSTOM_STEP).fields[0].value.as_str(),
        "42"
    );
    assert_status(
        api.set_step_field(id, telegram, CUSTOM_STEP, "field_nope", &value("1"))
            .await,
        404,
    );
    assert_field(
        api.set_step_field(
            id,
            telegram,
            CUSTOM_STEP,
            CUSTOM_FIELD,
            &value(&"1".repeat(20_001)),
        )
        .await,
        "value",
    );
    // «Удалить», then «Отменить» with the mark and value.
    let mut without = layout.clone();
    without.groups[0].steps.pop();
    let state = save(without, None).await?;
    assert_eq!(service(&state, telegram).total, 3);
    let state = save(
        layout.clone(),
        Some(TrafficStepRestore {
            step_id: CUSTOM_STEP.into(),
            result: Some(StepResult::Done),
            values: BTreeMap::from([(CUSTOM_FIELD.into(), "42".into())]),
        }),
    )
    .await?;
    let custom = step(&state, telegram, CUSTOM_STEP);
    assert_eq!(custom.state, StepState::Ready);
    assert_eq!(custom.fields[0].value.as_str(), "42");
    layout.edits.insert("ad".into(), edit(" ", "", vec![]));
    assert_field(save(layout.clone(), None).await, "layout");
    layout
        .edits
        .insert("ad".into(), edit("Х", "ftp://x", vec![]));
    assert_field(save(layout.clone(), None).await, "layout");
    layout.edits.remove("ad");
    assert_status(
        api.set_service_layout(
            id,
            "company-yandex-direct",
            &TrafficLayoutInput {
                layout,
                restore: None,
            },
        )
        .await,
        404,
    );
    Ok(())
}

async fn metrika_and_vk(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let metrika = "company-yandex-metrika";
    let fields = |counter: &str| MetrikaFields {
        counter_id: Some(counter.into()),
        automatic_goals: Some(MetrikaYesNo::Yes),
        ..Default::default()
    };
    let state = api.set_metrika_fields(id, &fields(" 3001 ")).await?;
    assert_eq!(state.metrika, fields("3001"));
    let counter = step(&state, metrika, "s12");
    assert_eq!(counter.field, Some(MetrikaField::CounterId));
    assert_eq!(counter.state, StepState::Recheck);
    // Confirming step 1.4 also records the counter check.
    let state = api
        .set_service_step(id, metrika, "s14", &mark(StepResult::Done))
        .await?;
    assert_eq!(
        state.metrika.counter_check,
        Some(MetrikaCounterCheck::Found)
    );
    assert_field(
        api.set_service_step(id, metrika, "s23", &mark(StepResult::Done))
            .await,
        "result",
    );
    assert_field(
        api.set_metrika_fields(id, &fields(&"1".repeat(41))).await,
        "counter_id",
    );

    let ads = "company-vk-ads";
    let cabinet = "ads_cabinet_id_v2";
    assert_field(
        api.set_service_step(id, ads, cabinet, &mark(StepResult::Done))
            .await,
        "result",
    );
    let vk = VkFields {
        vk_account: Some("123".into()),
        pixel_id: Some("456".into()),
        catalog_use: Some(VkCatalogUse::No),
        catalog_reason: Some("Только услуги".into()),
        catalog_evidence: None,
    };
    let state = api.set_vk_fields(id, &vk).await?;
    assert_eq!(state.vk, vk);
    assert_eq!(
        step(&state, ads, cabinet).vk_field,
        Some(VkField::VkAccount)
    );
    assert_eq!(
        service(&state, "company-vk").sections[4].status,
        ServiceStatus::NotNeeded
    );
    let state = api
        .set_service_step(id, ads, cabinet, &mark(StepResult::Done))
        .await?;
    assert_eq!(step(&state, ads, cabinet).state, StepState::Ready);
    assert_field(
        api.set_vk_fields(
            id,
            &VkFields {
                vk_account: Some("1".repeat(5_000)),
                ..Default::default()
            },
        )
        .await,
        "vk",
    );
    Ok(())
}

async fn legal(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let initial = api.get_traffic_readiness(id).await?.legal;
    assert!(!initial.explicit);
    assert_eq!(initial.jurisdictions, [Jurisdiction::Ru]);
    assert_eq!(
        initial.pending_question,
        Some(Question::ProcessesPersonalData)
    );
    let state = api
        .set_legal_scope(
            id,
            &LegalScopeInput {
                jurisdictions: vec![Jurisdiction::Eu, Jurisdiction::Ru],
            },
        )
        .await?;
    assert_eq!(
        state.legal.jurisdictions,
        [Jurisdiction::Ru, Jurisdiction::Eu]
    );
    assert_eq!(legal_step(&state, "legal_eu_processors").result, None);
    assert_field(
        api.set_legal_scope(
            id,
            &LegalScopeInput {
                jurisdictions: vec![],
            },
        )
        .await,
        "jurisdictions",
    );
    let state = api
        .set_legal_step(id, "legal_rkn", &legal_mark(StepResult::Done))
        .await?;
    assert_eq!(legal_step(&state, "legal_rkn").state, StepState::Ready);
    let privacy = legal_step(&state, "legal_privacy");
    assert_eq!(privacy.kind, LegalStepKind::Page);
    assert_eq!(privacy.gate1_card, Some(AuditCard::Privacy));
    let page = privacy.page.as_ref().unwrap();
    assert_eq!((page.state, page.same_host), (PageState::Unchecked, true));
    assert!(page.markers.contains(&Marker::Pd));
    let state = api
        .set_legal_step(id, "test", &legal_mark(StepResult::Failed))
        .await?;
    assert_eq!(state.legal.status, ServiceStatus::Problem);
    let state = api.set_legal_step(id, "test", &legal_mark(None)).await?;
    assert_eq!(legal_step(&state, "test").result, None);
    assert_field(
        api.set_legal_step(id, "https", &legal_mark(StepResult::Done))
            .await,
        "result",
    );
    assert_status(
        api.set_legal_step(id, "nope", &legal_mark(StepResult::Done))
            .await,
        404,
    );
    // The reserved host has no answer: kept as an observation, not an error.
    let state = api.run_legal_check(id).await?;
    assert!(state.legal.checked_at.is_some());
    let page = legal_step(&state, "legal_privacy").page.as_ref().unwrap();
    assert_eq!(page.state, PageState::NoAnswer);
    assert!(!page.check.as_ref().unwrap().available);
    assert_code(api.run_legal_check(id).await, 429, "busy");
    Ok(())
}

async fn site_and_webmaster(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let state = after_cooldown(api.run_site_check(id)).await?;
    let domain = &state.domain;
    assert_eq!(
        (domain.address.as_str(), domain.history_count),
        ("roastery.example", 1)
    );
    let latest = domain.latest.as_ref().unwrap();
    assert_eq!(latest.target, SITE);
    assert_eq!(latest.chains.len(), 4);
    assert_ne!(latest.result, SiteCheckVerdict::Passed);
    assert_eq!(&domain.history[0].observation, latest);

    let webmaster = async |step: &str, result: Option<StepResult>| {
        api.set_webmaster_step(id, step, &mark(result)).await
    };
    let state = webmaster("s11", Some(StepResult::Done)).await?;
    assert_eq!(webmaster_step(&state, "s11").state, StepState::Ready);
    let state = webmaster("s11", None).await?;
    assert_eq!(webmaster_step(&state, "s11").result, None);
    let state = webmaster("s12", Some(StepResult::Review)).await?;
    assert_eq!(webmaster_step(&state, "s12").state, StepState::NeedsCheck);
    assert_field(webmaster("s12", None).await, "result");
    assert_field(webmaster("s21", Some(StepResult::Failed)).await, "step");
    assert_status(webmaster("s31", Some(StepResult::Failed)).await, 404);

    let state = api.run_webmaster_pages(id).await?;
    let pages = state.webmaster.pages.as_ref().unwrap();
    assert_eq!(pages.target, SITE);
    assert!(!pages.robots_readable);
    assert_eq!(pages.sitemap.files.len(), 1);
    // The audit also asks the provider, which has no grant here.
    let state = api.run_webmaster_audit(id).await?;
    let audit = state.webmaster.api.as_ref().unwrap();
    assert_eq!(audit.status, WebmasterApiStatus::Unavailable);
    assert_eq!(audit.error, "authorization_required");
    assert_eq!(audit.reports, None);
    Ok(())
}

async fn company_pages(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    use CompanyPageTrafficInputCheck::*;
    let pages = api.get_company_page_traffic(id).await?;
    let home = pages
        .iter()
        .find(|row| row.page.key == "fixed:home")
        .unwrap();
    assert_eq!(home.page.url, SITE);
    assert_eq!(home.counter_id.as_deref(), Some("3001"));
    let page = home.page.clone();
    let counter = |confirmed| Counter {
        confirmed,
        counter_id: "3001".into(),
    };
    let find = |rows: Vec<CompanyPageTrafficCheck>| {
        rows.into_iter()
            .find(|row| row.page.key == "fixed:home")
            .unwrap()
    };
    let checked = find(
        api.check_company_page_traffic(id, &page_check(&page, counter(true)))
            .await?,
    );
    assert_eq!(
        checked.counter_evidence.unwrap().source,
        CompanyPageEvidenceSource::Manual
    );
    let cleared = find(
        api.check_company_page_traffic(id, &page_check(&page, counter(false)))
            .await?,
    );
    assert_eq!(cleared.counter_evidence, None);
    let checked = find(
        api.check_company_page_traffic(id, &page_check(&page, Url))
            .await?,
    );
    let url = checked.url_check.unwrap();
    assert_eq!(url.product_url, SITE);
    assert_eq!(url.http_status, None);
    assert!(url.error.is_some());

    let action = Action {
        confirmed: true,
        counter_id: "3001".into(),
        goal_id: "1".into(),
    };
    let other_counter = Counter {
        confirmed: true,
        counter_id: "9".into(),
    };
    for check in [action, other_counter] {
        assert_status(
            api.check_company_page_traffic(id, &page_check(&page, check))
                .await,
            409,
        );
    }
    let mut moved = page_check(&page, counter(true));
    moved.page_url.push_str("moved");
    assert_status(api.check_company_page_traffic(id, &moved).await, 409);
    moved.page_key = "nope".into();
    assert_status(api.check_company_page_traffic(id, &moved).await, 404);
    let tracking = api.get_company_page_tracking(id, "fixed:home").await?;
    assert_eq!(tracking.state, ProductDirectTrackingState::NoCampaign);
    assert!(tracking.omissions.is_empty());
    assert_status(api.get_company_page_tracking(id, "nope").await, 404);
    Ok(())
}

async fn product_services(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let set = async |service: &str, step: &str, done| {
        api.set_product_step(id, product, service, step, &ProductStepInput { done })
            .await
    };
    let outcome = async |service: &str, outcome, metrika| {
        api.set_product_outcome(
            id,
            product,
            service,
            &ProductOutcomeInput { outcome, metrika },
        )
        .await
    };
    let route = async |service: &str, route| {
        api.set_product_route(id, product, service, &ProductRouteInput { route })
            .await
    };
    let event = async |service: &str, event: &str| {
        api.set_product_event(
            id,
            product,
            service,
            &ProductEventInput {
                event: event.into(),
            },
        )
        .await
    };

    let state = set("product-landing", "url", true).await?;
    assert_eq!(state.url, PRODUCT_URL);
    let landing = product_service(&state, "product-landing");
    assert_eq!(
        (landing.status, landing.route),
        (ServiceStatus::InProgress, Route::Website)
    );
    let marked = landing.sections[0]
        .steps
        .iter()
        .find(|s| s.id == "url")
        .unwrap();
    assert!(marked.marked && marked.ready && !marked.stale);
    assert!(
        landing
            .sections
            .iter()
            .flat_map(|s| &s.steps)
            .any(|s| s.technical.as_ref().is_some_and(|t| t.action.is_some()))
    );
    let state = route("product-landing", Route::Messenger).await?;
    assert_eq!(
        product_service(&state, "product-landing").route,
        Route::Messenger
    );
    assert_eq!(state.yandex.not_needed, 3);
    route("product-landing", Route::Website).await?;
    assert_status(route("product-lead", Route::Website).await, 404);
    assert_status(set("product-landing", "nope", true).await, 404);

    assert_field(
        outcome("product-lead", Outcome::Passed, None).await,
        "outcome",
    );
    let state = outcome("product-lead", Outcome::Failed, None).await?;
    let lead = product_service(&state, "product-lead");
    assert_eq!(lead.status, ServiceStatus::Problem);
    assert!(lead.outcome.as_ref().unwrap().current);
    for step in ["open", "action", "receive", "source", "compare"] {
        set("product-lead", step, true).await?;
    }
    // A proof of another page, counter or goal is refused.
    let proof = ProductLeadMetrikaProof {
        binding: "stale".into(),
        pageview: true,
        goal_reached: false,
    };
    assert_field(
        outcome("product-lead", Outcome::Passed, Some(proof)).await,
        "metrika",
    );
    let state = outcome("product-lead", Outcome::Passed, None).await?;
    assert!(state.yandex.lead_passed);
    assert_eq!(state.yandex.lead_metrika, None);
    assert_eq!(
        product_service(&state, "product-lead").status,
        ServiceStatus::Ready
    );
    assert_status(outcome("product-landing", Outcome::Failed, None).await, 404);

    let state = event("product-vk", " purchase ").await?;
    assert_eq!(state.vk_event, "purchase");
    assert_eq!(state.vk_account, "123");
    assert_eq!(event("product-vk", "").await?.vk_event, "");
    assert_field(event("product-vk", &"x".repeat(201)).await, "event");
    assert_status(event("product-lead", "purchase").await, 404);
    Ok(())
}

async fn product_yandex(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let review = async |service: &str, step: &str, result| {
        api.set_product_yandex_review(
            id,
            product,
            service,
            step,
            &ProductYandexReviewInput { result },
        )
        .await
    };
    let state = review(METRIKA, "counter", ProductReviewResult::Passed).await?;
    let counter = &yandex_service(&state, METRIKA).steps[0];
    assert_eq!(counter.status, ProductYandexStatus::Ready);
    assert!(counter.review.as_ref().unwrap().current);
    let direct = &yandex_service(&state, DIRECT).steps[0];
    assert_eq!(direct.missing, [ProductYandexMissing::Goal]);
    assert_field(
        review(DIRECT, "readiness", ProductReviewResult::Passed).await,
        "result",
    );
    let state = review(DIRECT, "readiness", ProductReviewResult::Failed).await?;
    assert_eq!(
        yandex_service(&state, DIRECT).status,
        ProductYandexStatus::Problem
    );
    assert_status(
        review(METRIKA, "nope", ProductReviewResult::Failed).await,
        404,
    );

    // An absent index answer keeps the saved one; an explicit null clears it.
    let values = async |indexed, note: &str| {
        api.set_product_yandex_values(
            id,
            product,
            &ProductYandexValuesInput {
                main_action: Some("Заказ".into()),
                indexed,
                checked_note: Some(note.into()),
            },
        )
        .await
    };
    let state = values(Some(Some(ProductIndexed::No)), "первая").await?;
    assert_eq!(state.yandex.indexed, Some(ProductIndexed::No));
    let state = values(None, "вторая").await?;
    assert_eq!(state.yandex.indexed, Some(ProductIndexed::No));
    assert_eq!(state.yandex.checked_note, "вторая");
    assert_eq!(state.yandex.main_action, "Заказ");
    let state = values(Some(None), "").await?;
    assert_eq!(state.yandex.indexed, None);
    assert_field(values(None, &"x".repeat(5_000)).await, "checked_note");

    let state = api.run_product_webmaster_check(id, product).await?;
    let technical = state.yandex.webmaster_technical.as_ref().unwrap();
    assert_eq!(technical.input, PRODUCT_URL);
    assert_eq!(technical.result, SiteCheckVerdict::Unknown);
    let state = after_cooldown(api.run_product_direct_utm_check(id, product)).await?;
    let utm = state.yandex.direct_utm_check.as_ref().unwrap();
    assert_eq!(utm.product_url, PRODUCT_URL);
    assert_eq!(utm.utm_preserved, None);
    let tracking = api.get_product_direct_tracking(id, product).await?;
    assert_eq!(tracking.state, ProductDirectTrackingState::NoCampaign);
    let content = api.get_comparison(id, &product.to_string()).await?;
    assert_eq!(content.url, PRODUCT_URL);
    let content = api.check_comparison(id, &product.to_string()).await?;
    assert_eq!(content.latest, None, "nothing was confirmed to compare");
    Ok(())
}

async fn without_grant(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let view = api.get_metrika_control_view(id).await?;
    assert_eq!(view.status, MetrikaControlStatus::AccessMissing);
    // Starting answers with what is missing instead of a refusal.
    let start = MetrikaControlInput::Start;
    assert_eq!(api.act_on_metrika_control_view(id, &start).await?, view);
    let item = api.get_item(id, product).await?;
    assert_eq!((item.counter_id, item.items.len()), (None, 0));
    let verify = EcommerceItemVerifyInput {
        counter_id: "3001".into(),
        selection: selection(&["SKU-1"]),
    };
    let goal_input = ProductYandexGoalInput {
        goal_id: "501".into(),
    };
    let preview = PageGoalAction::Preview {
        draft: draft("Каталог", "/catalog"),
    };
    let codes = [
        api.get_metrika_goals(id).await.map(drop),
        api.set_metrika_primary_goal(id, &goal("501"))
            .await
            .map(drop),
        api.set_product_yandex_goal(id, product, &goal_input)
            .await
            .map(drop),
        api.get_page_goals(id).await.map(drop),
        api.act_page_goal(id, &preview).await.map(drop),
        api.verify_items(id, product, &verify).await.map(drop),
        api.confirm_item(id, product, &ecommerce("3001"))
            .await
            .map(drop),
    ];
    for result in codes {
        assert_status(result, 409);
    }
    let send = batch(CompanyRecrawlAction::Send, &[SITE]);
    assert_code(
        api.act_on_company_webmaster_recrawl(id, &send).await,
        409,
        "authorization_required",
    );
    let send = recrawl(ProductWebmasterRecrawlAction::Send, PRODUCT_URL);
    assert_code(
        after_cooldown(api.act_on_product_webmaster_recrawl(id, product, &send)).await,
        409,
        "authorization_required",
    );
    assert_field(
        api.set_metrika_primary_goal(id, &goal("не число")).await,
        "goal_id",
    );
    // Clearing a goal needs no provider.
    let state = api.set_metrika_primary_goal(id, &goal("")).await?;
    assert_eq!(state.metrika.primary_goal, None);
    Ok(())
}

/// Every project operation answers another account as if the project did not exist.
async fn outsider(api: &ApiClient, id: Uuid, product: Uuid) {
    let done = mark(StepResult::Done);
    let page = CompanyRsyaPage {
        key: "fixed:home".into(),
        name: String::new(),
        url: SITE.into(),
    };
    let url_check = page_check(&page, CompanyPageTrafficInputCheck::Url);
    let layout = TrafficLayoutInput {
        layout: TrafficLayout {
            groups: vec![],
            edits: BTreeMap::new(),
            added: vec![],
            template_ids: vec![],
        },
        restore: None,
    };
    let field = TrafficFieldInput {
        value: String::new(),
    };
    let scope = LegalScopeInput {
        jurisdictions: vec![Jurisdiction::Ru],
    };
    let preview = PageGoalAction::Preview {
        draft: draft("Каталог", "/catalog"),
    };
    let send = batch(CompanyRecrawlAction::Send, &[SITE]);
    let telegram = "company-telegram-ads";
    for result in [
        api.get_traffic_readiness(id).await.map(drop),
        api.set_service_step(id, telegram, "auth", &done)
            .await
            .map(drop),
        api.set_service_layout(id, telegram, &layout)
            .await
            .map(drop),
        api.set_step_field(id, telegram, CUSTOM_STEP, CUSTOM_FIELD, &field)
            .await
            .map(drop),
        api.set_metrika_fields(id, &MetrikaFields::default())
            .await
            .map(drop),
        api.set_metrika_primary_goal(id, &goal("")).await.map(drop),
        api.get_metrika_goals(id).await.map(drop),
        api.get_metrika_control_view(id).await.map(drop),
        api.act_on_metrika_control_view(id, &MetrikaControlInput::Start)
            .await
            .map(drop),
        api.get_page_goals(id).await.map(drop),
        api.act_page_goal(id, &preview).await.map(drop),
        api.set_vk_fields(id, &VkFields::default()).await.map(drop),
        api.set_legal_scope(id, &scope).await.map(drop),
        api.set_legal_step(id, "test", &legal_mark(None))
            .await
            .map(drop),
        api.run_legal_check(id).await.map(drop),
        api.run_site_check(id).await.map(drop),
        api.set_webmaster_step(id, "s11", &done).await.map(drop),
        api.run_webmaster_audit(id).await.map(drop),
        api.run_webmaster_pages(id).await.map(drop),
        api.act_on_company_webmaster_recrawl(id, &send)
            .await
            .map(drop),
        api.get_company_page_traffic(id).await.map(drop),
        api.check_company_page_traffic(id, &url_check)
            .await
            .map(drop),
        api.get_company_page_tracking(id, "fixed:home")
            .await
            .map(drop),
        api.get_comparison(id, "catalog").await.map(drop),
        api.check_comparison(id, "catalog").await.map(drop),
    ] {
        assert_status(result, 404);
    }
    let landing = "product-landing";
    let send = recrawl(ProductWebmasterRecrawlAction::Send, PRODUCT_URL);
    let verify = EcommerceItemVerifyInput {
        counter_id: "3001".into(),
        selection: selection(&["SKU-1"]),
    };
    let route = ProductRouteInput {
        route: Route::Website,
    };
    let outcome = ProductOutcomeInput {
        outcome: Outcome::Failed,
        metrika: None,
    };
    let event = ProductEventInput {
        event: String::new(),
    };
    let review = ProductYandexReviewInput {
        result: ProductReviewResult::Failed,
    };
    let clear = ProductYandexGoalInput {
        goal_id: String::new(),
    };
    for result in [
        api.get_product_traffic(id, product).await.map(drop),
        api.set_product_step(
            id,
            product,
            landing,
            "url",
            &ProductStepInput { done: true },
        )
        .await
        .map(drop),
        api.set_product_route(id, product, landing, &route)
            .await
            .map(drop),
        api.set_product_outcome(id, product, "product-lead", &outcome)
            .await
            .map(drop),
        api.set_product_event(id, product, "product-vk", &event)
            .await
            .map(drop),
        api.set_product_yandex_review(id, product, METRIKA, "counter", &review)
            .await
            .map(drop),
        api.set_product_yandex_values(id, product, &ProductYandexValuesInput::default())
            .await
            .map(drop),
        api.set_product_yandex_goal(id, product, &clear)
            .await
            .map(drop),
        api.run_product_webmaster_check(id, product).await.map(drop),
        api.act_on_product_webmaster_recrawl(id, product, &send)
            .await
            .map(drop),
        api.get_product_direct_tracking(id, product).await.map(drop),
        api.run_product_direct_utm_check(id, product)
            .await
            .map(drop),
        api.get_item(id, product).await.map(drop),
        api.verify_items(id, product, &verify).await.map(drop),
        api.confirm_item(id, product, &ecommerce("3001"))
            .await
            .map(drop),
    ] {
        assert_status(result, 404);
    }
}

/// The provider half, on a project whose Webmaster, Metrika and Direct are
/// connected and whose Direct campaigns are confirmed for a page. Used once.
pub async fn exercise_sources(origin: &str, fixture: Value) -> Result<(), ApiError> {
    let api = client(origin)?;
    let text = |key: &str| fixture[key].as_str().unwrap().to_owned();
    let uuid = |key: &str| text(key).parse::<Uuid>().unwrap();
    api.login(&LoginRequest {
        email: text("email"),
        password: text("password"),
    })
    .await?;
    let (id, product) = (uuid("project"), uuid("product"));
    let (site, product_url) = (text("site"), text("product_url"));

    // The Webmaster audit decides steps 1.1 and 1.2 from the bound host.
    let state = api.run_webmaster_audit(id).await?;
    let audit = state.webmaster.api.as_ref().unwrap();
    assert_eq!(audit.status, WebmasterApiStatus::Connected);
    let reports = audit.reports.as_ref().unwrap();
    assert_eq!(reports.diagnostics.issues[0].code, "NO_SITEMAPS");
    assert_eq!(reports.sitemaps.files[0].errors, Some(2));
    assert_eq!(webmaster_step(&state, "s12").api, Some(StepState::Ready));
    // Without a passed crawl nothing may be sent, so the provider is not asked.
    let results = api
        .act_on_company_webmaster_recrawl(id, &batch(CompanyRecrawlAction::Send, &[&site]))
        .await?
        .results;
    assert_eq!(results[0].error.as_deref(), Some("recrawl_check_required"));
    let refreshed = api
        .act_on_company_webmaster_recrawl(id, &batch(CompanyRecrawlAction::Refresh, &[&site]))
        .await?
        .results;
    assert_eq!(
        refreshed[0].error.as_deref(),
        Some("recrawl_task_not_bound")
    );
    for urls in [&[][..], &["a", "b", "c", "d"]] {
        assert_field(
            api.act_on_company_webmaster_recrawl(id, &batch(CompanyRecrawlAction::Send, urls))
                .await,
            "urls",
        );
    }

    // Goals of the bound counter, for the company and the product.
    let state = api
        .set_metrika_fields(
            id,
            &MetrikaFields {
                counter_id: Some("3001".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(state.metrika.primary_goal, None);
    let list = api.get_metrika_goals(id).await?;
    assert_eq!(list.counter, "3001");
    let ids: Vec<_> = list.goals.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(ids, ["501", "502"], "the deleted goal is left out");
    assert_eq!(list.goals[0].criteria["conditions"][0]["url"], "/thanks");
    let state = api
        .set_metrika_primary_goal(
            id,
            &MetrikaPrimaryGoalInput {
                goal_id: "501".into(),
                state: Some(MetrikaGoalState::Works),
            },
        )
        .await?;
    let primary = state.metrika.primary_goal.unwrap();
    assert_eq!(
        (primary.name.as_str(), primary.state),
        ("Заказ", Some(MetrikaGoalState::Works))
    );
    assert_field(
        api.set_metrika_primary_goal(id, &goal("999")).await,
        "goal_id",
    );
    let product_goal = |goal_id: &str| ProductYandexGoalInput {
        goal_id: goal_id.into(),
    };
    let state = api
        .set_product_yandex_goal(id, product, &product_goal("502"))
        .await?;
    assert_eq!(state.yandex.goal.unwrap().counter, "3001");
    assert_field(
        api.set_product_yandex_goal(id, product, &product_goal("999"))
            .await,
        "goal_id",
    );

    lead_proof(&api, id, product).await?;

    control_view(&api, id, &site).await?;
    page_goals(&api, id).await?;
    items(&api, id, product).await?;
    tracking(&api, id, product).await?;

    // The page is not public, so it is refused before any recrawl request.
    let act = ProductWebmasterRecrawlAction::Send;
    let blocked = after_cooldown(api.act_on_product_webmaster_recrawl(
        id,
        product,
        &recrawl(act, &product_url),
    ))
    .await;
    assert_code(blocked, 422, "recrawl_page_blocked");
    let act = ProductWebmasterRecrawlAction::Refresh;
    assert_field(
        after_cooldown(api.act_on_product_webmaster_recrawl(
            id,
            product,
            &recrawl(act, &product_url),
        ))
        .await,
        "webmaster",
    );
    assert_field(
        after_cooldown(api.act_on_product_webmaster_recrawl(id, product, &recrawl(act, &site)))
            .await,
        "url",
    );
    api.logout().await
}

/// With a page, counter and goal the lead check offers a binding, and a pageview
/// proof saved with it also confirms the product's counter step.
async fn lead_proof(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    api.set_service_step(id, "company-yandex-metrika", "s14", &mark(StepResult::Done))
        .await?;
    let state = api
        .set_product_yandex_values(
            id,
            product,
            &ProductYandexValuesInput {
                main_action: Some("Заказ".into()),
                ..Default::default()
            },
        )
        .await?;
    let mut proof = state.yandex.lead_metrika.unwrap();
    assert!(!proof.pageview && !proof.goal_reached);
    proof.pageview = true;
    for step in ["open", "action", "receive", "source", "compare"] {
        let done = ProductStepInput { done: true };
        api.set_product_step(id, product, "product-lead", step, &done)
            .await?;
    }
    let outcome = ProductOutcomeInput {
        outcome: Outcome::Passed,
        metrika: Some(proof.clone()),
    };
    let state = api
        .set_product_outcome(id, product, "product-lead", &outcome)
        .await?;
    let lead = product_service(&state, "product-lead");
    assert_eq!(lead.outcome.as_ref().unwrap().outcome, Outcome::Passed);
    assert_eq!(state.yandex.lead_metrika, Some(proof));
    let counter = &yandex_service(&state, METRIKA).steps[0];
    let review = counter.review.as_ref().unwrap();
    assert_eq!((review.current, review.from_lead_test), (true, Some(true)));
    Ok(())
}

async fn control_view(api: &ApiClient, id: Uuid, site: &str) -> Result<(), ApiError> {
    use MetrikaControlInput::*;
    assert_eq!(
        api.get_metrika_control_view(id).await?.status,
        MetrikaControlStatus::Idle
    );
    let first = api.act_on_metrika_control_view(id, &Start).await?;
    assert_eq!(first.status, MetrikaControlStatus::Waiting);
    assert!(first.test_url.as_ref().unwrap().starts_with(site));
    assert_eq!(first.hit_at, None);
    let current = api.act_on_metrika_control_view(id, &Start).await?;
    let check = |view: &MetrikaControlView| Check {
        test_id: view.test_id.unwrap(),
    };
    assert_status(
        api.act_on_metrika_control_view(id, &check(&first)).await,
        409,
    );
    let confirmed = api
        .act_on_metrika_control_view(id, &check(&current))
        .await?;
    assert_eq!(confirmed.status, MetrikaControlStatus::Confirmed);
    // The counter's local time, without an offset.
    assert_eq!(confirmed.hit_at.as_deref(), Some("2026-12-21T20:59:00"));
    assert_eq!(api.get_metrika_control_view(id).await?, confirmed);

    // The confirmed view is the home page's counter evidence.
    let pages = api.get_company_page_traffic(id).await?;
    let home = pages.iter().find(|p| p.page.key == "fixed:home").unwrap();
    assert_eq!(
        home.counter_evidence.as_ref().unwrap().source,
        CompanyPageEvidenceSource::ControlView
    );
    let action = CompanyPageTrafficInputCheck::Action {
        confirmed: true,
        counter_id: "3001".into(),
        goal_id: "501".into(),
    };
    let pages = api
        .check_company_page_traffic(id, &page_check(&home.page, action))
        .await?;
    let home = pages.iter().find(|p| p.page.key == "fixed:home").unwrap();
    assert_eq!(
        home.action_evidence.as_ref().unwrap().source,
        CompanyPageEvidenceSource::Manual
    );
    Ok(())
}

/// Preview and later steps open the public page first, which a synthetic site
/// does not have: their answers are covered up to that refusal.
async fn page_goals(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let view = api.get_page_goals(id).await?;
    assert_eq!(view.counter, "3001");
    assert!(view.read && view.write_permission && !view.write_scope);
    assert_eq!(view.visit_timeout_seconds, Some(1800));
    assert_eq!((view.goals.len(), view.evidence.len()), (2, 0));
    let act = async |action| api.act_page_goal(id, &action).await;
    for (name, path, field) in [
        ("", "/catalog", "name"),
        ("Каталог", "catalog", "path"),
        ("Каталог", "/catalog", "path"),
    ] {
        let draft = draft(name, path);
        assert_field(act(PageGoalAction::Preview { draft }).await, field);
    }
    let create = PageGoalAction::Create {
        counter: "9".into(),
        draft: draft("Каталог", "/catalog"),
        expression: "^x$".into(),
    };
    assert_status(act(create).await, 409);
    let start = PageGoalAction::StartTest {
        goal_id: "501".into(),
        path: "/catalog".into(),
        positive: true,
    };
    assert_status(act(start).await, 404);
    let check = PageGoalAction::CheckTest {
        goal_id: "501".into(),
        test_id: Uuid::nil(),
    };
    assert_status(act(check).await, 404);
    Ok(())
}

async fn items(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let verify = async |counter: &str, ids: &[&str]| {
        let input = EcommerceItemVerifyInput {
            counter_id: counter.into(),
            selection: selection(ids),
        };
        api.verify_items(id, product, &input).await
    };
    let found = verify("3001", &["SKU-1", "SKU-9"]).await?;
    let host = found.host.clone();
    let candidates: Vec<_> = found
        .candidates
        .iter()
        .map(|c| (c.item_id.as_str(), c.observed, c.names.len()))
        .collect();
    assert_eq!(candidates, [("SKU-1", true, 1), ("SKU-9", false, 0)]);
    assert_status(verify("9", &["SKU-1"]).await, 409);
    assert_field(verify("3001", &[]).await, "item_ids");
    let confirm = async |input| api.confirm_item(id, product, &input).await;
    let group = |ids: &[&str], host: &str| EcommerceItemInput {
        confirm_items: Some(selection(ids)),
        expected_host: Some(host.into()),
        ..ecommerce("3001")
    };
    let single = |item: &str| EcommerceItemInput {
        item_id: Some(item.into()),
        ..ecommerce("3001")
    };
    let status = confirm(single("SKU-1")).await?;
    assert_eq!(status.item_id.as_deref(), Some("SKU-1"));
    let status = confirm(group(&["SKU-1", "SKU-2"], &host)).await?;
    // Two items: the single-item field is empty.
    assert_eq!((status.item_id, status.items.len()), (None, 2));
    let item = &status.items[0];
    assert!(item.current);
    assert_eq!(item.source_host.as_deref(), Some(host.as_str()));
    assert_eq!(item.source_end, Some(selection(&[]).end));
    assert_eq!(item.observed_names, ["Эфиопия 250 г"]);
    assert_status(confirm(group(&["SKU-1"], "other.example")).await, 409);
    assert_field(confirm(group(&["SKU-9"], &host)).await, "item_ids");
    let mut both = single("SKU-1");
    both.remove_item_id = Some("SKU-2".into());
    assert_field(confirm(both).await, "item_ids");
    let removed = confirm(EcommerceItemInput {
        remove_item_id: Some("SKU-2".into()),
        ..ecommerce("3001")
    })
    .await?;
    assert_eq!(removed.item_id.as_deref(), Some("SKU-1"));
    assert_eq!(api.get_item(id, product).await?, removed);
    assert!(confirm(ecommerce("3001")).await?.items.is_empty());
    Ok(())
}

async fn tracking(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    let checked = after_cooldown(api.get_product_direct_tracking(id, product)).await?;
    assert_eq!(checked.state, ProductDirectTrackingState::Checked);
    assert_eq!((checked.skipped, checked.omissions.len()), (0, 0));
    let campaign = &checked.campaigns[0];
    assert_eq!(campaign.campaign_id, "7301");
    assert_eq!(campaign.counter.state, TrackingMatch::Match);
    assert_eq!(campaign.goal.state, TrackingMatch::Mismatch);
    assert_eq!(campaign.goal.expected.as_deref(), Some("502"));
    assert_eq!(campaign.goal.actual, Some(vec!["501".into()]));
    let checked = after_cooldown(api.get_company_page_tracking(id, "fixed:home")).await?;
    let campaign = &checked.campaigns[0];
    assert_eq!(campaign.campaign_id, "7302");
    assert_eq!(campaign.counter.state, TrackingMatch::Mismatch);
    // An automatic strategy names no goal: the user compares it by hand.
    assert_eq!(campaign.goal.actual, None);
    assert_eq!(campaign.goal.state, TrackingMatch::Manual);
    Ok(())
}
