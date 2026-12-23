//! Real typed Gate 1 site audit journey: company page cards, cases, links,
//! categories, landing pages, the cookie banner, Tilda codes and image upload.
use guru_api_client::{ApiClient, ApiError, contracts::*};

fn assert_field<T: std::fmt::Debug>(result: Result<T, ApiError>, field: &str) {
    let error = result.unwrap_err();
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

fn assert_status<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16) {
    assert_eq!(result.unwrap_err().status(), Some(status));
}

fn field(key: &str, value: &str) -> SiteAuditFieldInput {
    SiteAuditFieldInput {
        key: key.into(),
        value: value.into(),
    }
}

fn decision(decision: Option<Decision>) -> SiteAuditDecisionInput {
    SiteAuditDecisionInput { decision }
}

fn needed(page_needed: PageNeeded) -> SiteAuditNeededInput {
    SiteAuditNeededInput { page_needed }
}

fn name(name: &str) -> CategoryPageNameInput {
    CategoryPageNameInput { name: name.into() }
}

fn links(keys: &[&str]) -> SiteAuditLinksInput {
    SiteAuditLinksInput {
        links: keys.iter().map(|key| (*key).to_owned()).collect(),
    }
}

fn link(key: &str, remove: bool) -> CategoryLinkInput {
    CategoryLinkInput {
        key: key.into(),
        remove,
    }
}

fn tilda(block: &str, rows: &[&str]) -> TildaInput {
    TildaInput {
        block: block.into(),
        rows: rows.iter().map(|row| (*row).to_owned()).collect(),
    }
}

fn card(audit: &SiteAudit, card: AuditCard) -> (BlockStatus, Option<Decision>) {
    let state = audit.cards.iter().find(|c| c.card == card).unwrap();
    (state.status, state.decision)
}

fn generic(audit: &SiteAudit, card: AuditCard) -> &GenericPageAudit {
    audit.pages.iter().find(|p| p.card == card).unwrap()
}

fn category(audit: &SiteAudit, id: Uuid) -> &CategoryPageAudit {
    audit.categories.pages.iter().find(|p| p.id == id).unwrap()
}

fn landing(audit: &SiteAudit, id: Uuid) -> &LandingPageAudit {
    audit.landing.pages.iter().find(|p| p.id == id).unwrap()
}

fn tilda_block<'a>(audit: &'a SiteAudit, block: &str) -> &'a TildaBlock {
    audit.tilda.iter().find(|t| t.block == block).unwrap()
}

fn category_order(audit: &SiteAudit) -> Vec<Uuid> {
    audit.home.categories.iter().map(|c| c.id).collect()
}

fn product_order(audit: &SiteAudit, id: Uuid) -> Vec<Uuid> {
    category(audit, id).products.iter().map(|p| p.id).collect()
}

async fn new_product(
    api: &ApiClient,
    project: Uuid,
    name: &str,
    category: Uuid,
) -> Result<Uuid, ApiError> {
    Ok(api
        .create_product(
            project,
            &ProductRequest {
                name: name.into(),
                description: None,
                continuum: Some(Continuum::PureProduct),
                primary_category_id: Some(category),
                additional_category_ids: vec![],
            },
        )
        .await?
        .id)
}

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
        password,
        name: "Synthetic G01 site pages".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G01 site pages".into(),
        })
        .await?
        .id;
    // The passport website is the only page URL here: «Главная» gets the path «/».
    let profile = api.get_profile(id).await?;
    api.save_profile(
        id,
        profile.version,
        &SaveProfileRequest {
            website: Some("https://roastery.example.test/".into()),
            ..Default::default()
        },
    )
    .await?;
    let beans = api
        .create_category(
            id,
            &CategoryRequest {
                name: "Кофе в зернах".into(),
            },
        )
        .await?
        .id;
    let drip = api
        .create_category(
            id,
            &CategoryRequest {
                name: "Дрип-пакеты".into(),
            },
        )
        .await?
        .id;
    let sidamo = new_product(&api, id, "Сидамо", beans).await?;
    let kenya = new_product(&api, id, "Кения", beans).await?;
    let unknown = Uuid::from_u128(0x6a1c_ffff_ffff_4fff_bfff_ffff_ffff_ffff);

    let audit = api.get_site_audit(id).await?;
    assert_eq!(category_order(&audit), [beans, drip]);
    assert_eq!(card(&audit, AuditCard::Blog).1, None);
    let excluded = audit.excluded;

    // Card confirmations: «Не учитывать», back to undecided, «Реализовано»; the
    // catalog's confirmation also stores its published snapshot.
    let audit = api
        .set_site_audit_decision(id, AuditCard::Blog, &decision(Some(Decision::Excluded)))
        .await?;
    assert_eq!(
        card(&audit, AuditCard::Blog),
        (BlockStatus::NotRequired, Some(Decision::Excluded))
    );
    assert_eq!(audit.excluded, excluded + 1);
    let audit = api
        .set_site_audit_decision(id, AuditCard::Blog, &decision(None))
        .await?;
    assert_eq!(card(&audit, AuditCard::Blog).1, None);
    for kind in [AuditCard::ThankYou, AuditCard::CatalogHub] {
        let audit = api
            .set_site_audit_decision(id, kind, &decision(Some(Decision::Implemented)))
            .await?;
        assert_eq!(
            card(&audit, kind),
            (BlockStatus::Ready, Some(Decision::Implemented))
        );
    }
    // The Gate 0 legal answers are open, so a legal page cannot be excluded.
    assert_field(
        api.set_site_audit_decision(
            id,
            AuditCard::LegalOffer,
            &decision(Some(Decision::Excluded)),
        )
        .await,
        "decision",
    );

    // «Использование страницы».
    let audit = api
        .set_site_audit_page_needed(id, AuditCard::NotFound, &needed(PageNeeded::NotNeeded))
        .await?;
    let page = generic(&audit, AuditCard::NotFound);
    assert_eq!(page.page_needed, PageNeeded::NotNeeded);
    assert_eq!(page.page_status, BlockStatus::NotRequired);
    assert_field(
        api.set_site_audit_page_needed(id, AuditCard::Categories, &needed(PageNeeded::Needed))
            .await,
        "card",
    );

    // Page texts, a field flag that keeps the text as its note, and errors.
    let audit = api
        .set_site_audit_field(id, AuditCard::Home, &field("h1", "Свежая обжарка"))
        .await?;
    assert_eq!(audit.home.fields["h1"], "Свежая обжарка");
    api.set_site_audit_field(
        id,
        AuditCard::About,
        &field("about_founder", "Основатель — обжарщик"),
    )
    .await?;
    let audit = api
        .set_site_audit_field(
            id,
            AuditCard::About,
            &field("about_founder__flag", "broken"),
        )
        .await?;
    let about = &generic(&audit, AuditCard::About).fields;
    assert_eq!(about["about_founder__flag"], "broken");
    assert_eq!(about["about_founder__flagNote"], "Основатель — обжарщик");
    for (kind, key, value, error) in [
        (AuditCard::Home, "price", "1".to_owned(), "key"),
        (AuditCard::Home, "h1", "я".repeat(2001), "value"),
        (
            AuditCard::CatalogHub,
            "trust_has_reviews",
            "maybe".to_owned(),
            "value",
        ),
        (
            AuditCard::About,
            "about_founder__flag",
            "nope".to_owned(),
            "value",
        ),
        (AuditCard::Cookie, "cookie_zone", "mars".to_owned(), "value"),
    ] {
        assert_field(
            api.set_site_audit_field(id, kind, &field(key, &value))
                .await,
            error,
        );
    }

    // «Загрузить фото»: the raw file is the body, its name comes back in the
    // value that an image field stores.
    let gif = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;".to_vec();
    let image = api
        .upload_site_image(id, "Фото & 1.gif", gif.clone())
        .await?
        .value;
    let prefix = format!("/api/projects/{id}/site-images/");
    let (reference, file) = image
        .strip_prefix(&prefix)
        .unwrap()
        .split_once('#')
        .unwrap();
    assert!(Uuid::parse_str(reference).is_ok());
    assert_eq!(file, "%D0%A4%D0%BE%D1%82%D0%BE%20%26%201.gif");
    let audit = api
        .set_site_audit_field(id, AuditCard::Home, &field("hero_image", &image))
        .await?;
    assert_eq!(audit.home.fields["hero_image"], image);
    let mut large = gif.clone();
    large.resize(900 * 1024 + 1, 0);
    for body in [b"not an image".to_vec(), large] {
        assert_field(api.upload_site_image(id, "bad.gif", body).await, "file");
    }

    // «Кейсы» of «Главная».
    let audit = api.add_site_audit_case(id, AuditCard::Home).await?;
    assert_eq!(audit.home.cases.len(), 1);
    let case = audit.home.cases[0].id;
    assert_eq!(audit.home.cases[0].title, "");
    let edit = |field: CaseField, value: &str| SiteAuditCaseInput {
        field,
        value: value.into(),
    };
    for (part, value) in [
        (CaseField::Title, "Кофейня «Север»"),
        (CaseField::Category, "HoReCa"),
        (CaseField::Result, "+30 % повторных заказов"),
    ] {
        api.update_site_audit_case(id, AuditCard::Home, case, &edit(part, value))
            .await?;
    }
    let audit = api.get_site_audit(id).await?;
    let stored = &audit.home.cases[0];
    assert_eq!(
        (
            stored.title.as_str(),
            stored.category.as_str(),
            stored.result.as_str()
        ),
        ("Кофейня «Север»", "HoReCa", "+30 % повторных заказов")
    );
    assert_field(api.add_site_audit_case(id, AuditCard::Blog).await, "card");
    assert_status(
        api.update_site_audit_case(id, AuditCard::Home, unknown, &edit(CaseField::Title, "Нет"))
            .await,
        404,
    );
    let audit = api
        .remove_site_audit_case(id, AuditCard::Home, case)
        .await?;
    assert!(audit.home.cases.is_empty());
    assert_status(
        api.remove_site_audit_case(id, AuditCard::Home, case).await,
        404,
    );

    // «Пагинация + перелинковка» of «Каталог (хаб)».
    let hub = AuditCard::CatalogHub;
    let home_source = audit
        .hub
        .sources
        .iter()
        .find(|s| s.key == "fixed:home")
        .unwrap();
    assert_eq!(
        (home_source.path.as_str(), home_source.group),
        ("/", LinkGroup::Company)
    );
    assert_field(api.approve_site_audit_links(id, hub).await, "links");
    let audit = api
        .set_site_audit_links(id, hub, &links(&["fixed:home"]))
        .await?;
    assert_eq!(audit.hub.links.len(), 1);
    assert!(audit.hub.links[0].available && !audit.hub.links_approved);
    let audit = api.approve_site_audit_links(id, hub).await?;
    assert!(audit.hub.links_approved);
    // Another selection drops the confirmation; a page without URL blocks a new one.
    let audit = api
        .set_site_audit_links(id, hub, &links(&["fixed:about", "fixed:home"]))
        .await?;
    let keys: Vec<_> = audit.hub.links.iter().map(|l| l.key.as_str()).collect();
    assert_eq!(keys, ["fixed:about", "fixed:home"]);
    assert!(!audit.hub.links_approved);
    assert_field(api.approve_site_audit_links(id, hub).await, "links");
    for keys in [
        ["fixed:home", "fixed:home"],
        ["fixed:home", "fixed:nowhere"],
    ] {
        assert_field(
            api.set_site_audit_links(id, hub, &links(&keys)).await,
            "links",
        );
    }
    assert_field(
        api.set_site_audit_links(id, AuditCard::Blog, &links(&[]))
            .await,
        "card",
    );

    // Registry categories: the shared description, their order and the order of
    // their products. A move at the edge changes nothing.
    let description = |value: String| CategoryDescriptionInput { value };
    let audit = api
        .set_site_audit_category_description(id, beans, &description("Зерно недели".into()))
        .await?;
    assert_eq!(audit.home.categories[0].description, "Зерно недели");
    assert_eq!(category(&audit, beans).description, "Зерно недели");
    assert_field(
        api.set_site_audit_category_description(id, beans, &description("я".repeat(2001)))
            .await,
        "value",
    );
    assert_status(
        api.set_site_audit_category_description(id, unknown, &description("Нет".into()))
            .await,
        404,
    );
    let up = CategoryMoveInput {
        direction: MoveDirection::Up,
    };
    for _ in 0..2 {
        let audit = api.move_site_audit_category(id, drip, &up).await?;
        assert_eq!(category_order(&audit), [drip, beans]);
    }
    assert_status(api.move_site_audit_category(id, unknown, &up).await, 404);
    let down = ProductMoveInput {
        direction: MoveDirection::Down,
    };
    let before = product_order(&api.get_site_audit(id).await?, beans);
    assert_eq!(before.len(), 2);
    assert!(before.contains(&sidamo) && before.contains(&kenya));
    for _ in 0..2 {
        let audit = api
            .move_category_product(id, beans, before[0], &down)
            .await?;
        assert_eq!(product_order(&audit, beans), [before[1], before[0]]);
    }
    assert_status(
        api.move_category_product(id, drip, sidamo, &down).await,
        404,
    );

    // «Категории»: registry pages and a page added by hand.
    let audit = api.add_category_page(id).await?;
    assert_eq!(audit.categories.pages.len(), 3);
    let own = audit.categories.pages[2].id;
    assert_eq!(audit.categories.pages[2].category_id, None);
    let audit = api
        .rename_category_page(id, own, &name("  Подарочные наборы "))
        .await?;
    assert_eq!(category(&audit, own).name, "Подарочные наборы");
    assert_field(
        api.rename_category_page(id, beans, &name("Зерно")).await,
        "name",
    );
    assert_status(
        api.rename_category_page(id, unknown, &name("Нет")).await,
        404,
    );
    let audit = api
        .set_category_page_needed(id, own, &needed(PageNeeded::NotNeeded))
        .await?;
    assert_eq!(category(&audit, own).page_status, BlockStatus::NotRequired);
    assert_status(
        api.set_category_page_needed(id, unknown, &needed(PageNeeded::Needed))
            .await,
        404,
    );
    let price = format!("product:{sidamo}:price");
    api.set_category_page_field(id, beans, &field("h1", "Кофе в зернах"))
        .await?;
    let audit = api
        .set_category_page_field(id, beans, &field(&price, "от 690 ₽"))
        .await?;
    let page = category(&audit, beans);
    assert_eq!(page.category_id, Some(beans));
    assert_eq!(page.fields["h1"], "Кофе в зернах");
    let product = page.products.iter().find(|p| p.id == sidamo).unwrap();
    assert_eq!(product.price, "от 690 ₽");
    assert_eq!(product.url_issue, UrlIssue::Missing);
    for (key, value, error) in [
        ("review4_name", "Анна", "key"),
        ("trust_has_reviews", "maybe", "value"),
    ] {
        assert_field(
            api.set_category_page_field(id, beans, &field(key, value))
                .await,
            error,
        );
    }
    assert_status(
        api.set_category_page_field(id, unknown, &field("h1", "Нет"))
            .await,
        404,
    );
    assert_eq!(page.choices, ["fixed:home"]);
    let audit = api
        .edit_category_page_links(id, beans, &link("fixed:home", false))
        .await?;
    let page = category(&audit, beans);
    assert_eq!(page.links.len(), 1);
    assert_eq!(page.links[0].key, "fixed:home");
    assert!(page.choices.is_empty());
    let audit = api
        .edit_category_page_links(id, beans, &link("fixed:home", true))
        .await?;
    let page = category(&audit, beans);
    assert!(page.links.is_empty());
    assert_eq!(page.choices, ["fixed:home"]);
    for (page, remove, error) in [(beans, true, "key"), (own, false, "page")] {
        assert_field(
            api.edit_category_page_links(id, page, &link("fixed:home", remove))
                .await,
            error,
        );
    }
    let audit = api.remove_category_page(id, own).await?;
    assert_eq!(audit.categories.pages.len(), 2);
    // Neither a removed page nor a registry category's page can be removed.
    for page in [own, beans] {
        assert_status(api.remove_category_page(id, page).await, 404);
    }

    // «Лендинг»: the default page (nil id) becomes a stored page on its first edit.
    assert_eq!(audit.landing.pages.len(), 1);
    assert_eq!(audit.landing.pages[0].id, Uuid::nil());
    let audit = api
        .set_landing_page_field(id, Uuid::nil(), &field("h1", "Кофе по подписке"))
        .await?;
    assert_eq!(audit.landing.pages.len(), 1);
    let first = audit.landing.pages[0].id;
    assert_ne!(first, Uuid::nil());
    assert_eq!(landing(&audit, first).fields["h1"], "Кофе по подписке");
    assert!(!landing(&audit, first).linked);
    let audit = api
        .rename_landing_page(id, first, &name("Подписка"))
        .await?;
    assert_eq!(landing(&audit, first).name, "Подписка");
    let audit = api
        .set_landing_page_needed(id, first, &needed(PageNeeded::Undecided))
        .await?;
    assert_eq!(landing(&audit, first).page_needed, PageNeeded::Undecided);
    for (key, value, error) in [("price", "1", "key"), ("h1__flag", "nope", "value")] {
        assert_field(
            api.set_landing_page_field(id, first, &field(key, value))
                .await,
            error,
        );
    }
    assert_field(
        api.rename_landing_page(id, first, &name(&"я".repeat(201)))
            .await,
        "name",
    );
    assert_status(
        api.set_landing_page_field(id, unknown, &field("h1", "Нет"))
            .await,
        404,
    );
    assert_status(
        api.set_landing_page_needed(id, unknown, &needed(PageNeeded::Needed))
            .await,
        404,
    );
    assert_field(api.remove_landing_page(id, first).await, "page");
    let audit = api.add_landing_page(id).await?;
    assert_eq!(audit.landing.pages.len(), 2);
    let second = audit.landing.pages[1].id;
    let audit = api.remove_landing_page(id, second).await?;
    assert_eq!(audit.landing.pages.len(), 1);
    assert_status(api.remove_landing_page(id, second).await, 404);

    // «Cookie-баннер»: the open Gate 0 answer blocks the approval until the zone
    // is chosen by hand; a later edit asks for a new approval.
    assert!(matches!(
        audit.cookie.message,
        CookieMessage::Clarify { .. }
    ));
    assert_field(api.approve_site_audit_cookie(id).await, "cookie");
    api.set_site_audit_field(id, AuditCard::Cookie, &field("cookie_zone", "eu"))
        .await?;
    let audit = api
        .set_site_audit_field(
            id,
            AuditCard::Cookie,
            &field("cookie_category_analytics", "yes"),
        )
        .await?;
    assert_eq!(audit.cookie.zone, Some(CookieZone::Eu));
    assert_eq!(audit.cookie.mode, CookieMode::AcceptRejectSettings);
    assert_eq!(audit.cookie.message, CookieMessage::Approve);
    let audit = api.approve_site_audit_cookie(id).await?;
    assert!(audit.cookie.approved);
    assert_eq!(audit.cookie.message, CookieMessage::Approved);
    assert_eq!(card(&audit, AuditCard::Cookie).0, BlockStatus::Ready);
    let audit = api
        .set_site_audit_field(
            id,
            AuditCard::Cookie,
            &field("legal_cookie_banner_accept", "Согласен"),
        )
        .await?;
    assert!(!audit.cookie.approved);
    assert_eq!(audit.cookie.message, CookieMessage::Changed);

    // «Блоки Tilda»: valid codes are saved; an invalid one is kept as a draft
    // over the saved codes until the rows are valid again.
    let audit = api
        .set_site_tilda_codes(id, &tilda("home:hero", &["cr01 / cr01a", "", "BF101+cr01"]))
        .await?;
    let codes = Some(vec!["CR01".to_owned(), "CR01A".into(), "BF101".into()]);
    let block = tilda_block(&audit, "home:hero");
    assert_eq!((&block.codes, &block.draft), (&codes, &None));
    let audit = api
        .set_site_tilda_codes(id, &tilda("home:hero", &["CR02", "Т183"]))
        .await?;
    let block = tilda_block(&audit, "home:hero");
    assert_eq!(block.codes, codes);
    assert_eq!(block.draft, Some(vec!["CR02".into(), "Т183".into()]));
    assert_eq!(block.invalid.as_deref(), Some("Т183"));
    let audit = api
        .set_site_tilda_codes(id, &tilda("home:hero", &["CR02"]))
        .await?;
    let block = tilda_block(&audit, "home:hero");
    assert_eq!(block.codes, Some(vec!["CR02".into()]));
    assert_eq!((&block.draft, &block.invalid), (&None, &None));
    let long = "A".repeat(33);
    for (block, row, error) in [
        ("nowhere:hero", "CR01", "block"),
        ("home:hero", long.as_str(), "rows"),
    ] {
        assert_field(
            api.set_site_tilda_codes(id, &tilda(block, &[row])).await,
            error,
        );
    }

    // Membership: anonymous gets 401, another account sees no project.
    api.logout().await?;
    assert_status(api.add_category_page(id).await, 401);
    let other = ApiClient::new(origin)?;
    let other_email = email.replace('@', "-other@");
    let other_password = format!("passphrase-{other_email}");
    other
        .register(&RegisterRequest {
            email: other_email,
            password: other_password,
            name: "Synthetic G01 site pages outsider".into(),
        })
        .await?;
    assert_status(
        other
            .set_site_audit_field(id, AuditCard::Home, &field("h1", "Чужой"))
            .await,
        404,
    );
    assert_status(other.add_category_page(id).await, 404);
    assert_status(other.add_landing_page(id).await, 404);
    assert_status(other.approve_site_audit_cookie(id).await, 404);
    assert_status(
        other
            .set_site_tilda_codes(id, &tilda("home:hero", &["CR01"]))
            .await,
        404,
    );
    assert_status(other.upload_site_image(id, "a.gif", gif).await, 404);
    Ok(())
}
