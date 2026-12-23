//! Real typed Gate 1 site audit journey: product and service pages, their
//! confirmations and «Семантика страницы».
use guru_api_client::{ApiClient, ApiError, contracts::*};

fn assert_field(error: ApiError, field: &str) {
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

fn assert_status<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16) {
    assert_eq!(result.unwrap_err().status(), Some(status));
}

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells
        .iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

fn field(key: &str, value: &str) -> SiteAuditFieldInput {
    SiteAuditFieldInput {
        key: key.into(),
        value: value.into(),
    }
}

/// A project image reference as `POST …/site-images` returns it. The product
/// page photo operations accept the reference form; uploading bytes is a
/// separate binary operation outside this slice.
fn image(project: Uuid, n: u128, name: &str) -> String {
    format!(
        "/api/projects/{project}/site-images/{}#{name}",
        Uuid::from_u128(0x6a1b_0000_0000_4000_8000_0000_0000_0000 | n)
    )
}

fn product(audit: &SiteAudit, id: Uuid) -> &ProductPageAudit {
    audit.products.iter().find(|p| p.product_id == id).unwrap()
}

fn section(page: &ProductPageAudit, section: ProductPageSection) -> Option<Decision> {
    page.sections
        .iter()
        .find(|s| s.section == section)
        .unwrap()
        .decision
}

fn keywords(audit: &SiteAudit, page: &str) -> Vec<String> {
    audit
        .semantics
        .iter()
        .find(|p| p.page == page)
        .map(|p| p.keywords.iter().map(|k| k.value.clone()).collect())
        .unwrap_or_default()
}

async fn new_product(
    api: &ApiClient,
    project: Uuid,
    name: &str,
    continuum: Continuum,
) -> Result<Uuid, ApiError> {
    Ok(api
        .create_product(
            project,
            &ProductRequest {
                name: name.into(),
                description: None,
                continuum: Some(continuum),
                primary_category_id: None,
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
    let password = password.as_str();
    api.register(&RegisterRequest {
        email: email.clone(),
        password: password.into(),
        name: "Synthetic G01 site audit".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G01 site audit".into(),
        })
        .await?
        .id;
    let a = new_product(&api, id, "Эфиопия", Continuum::PureProduct).await?;
    let c = new_product(&api, id, "Кения", Continuum::PureProduct).await?;
    let s = new_product(&api, id, "Обжарка на заказ", Continuum::PureService).await?;
    let unknown = Uuid::from_u128(0x6a1b_ffff_ffff_4fff_bfff_ffff_ffff_ffff);
    let page_a = format!("product:{a}");

    // The full audit read: which products get which product page.
    let audit = api.get_site_audit(id).await?;
    assert!(audit.products.is_empty() && audit.services.is_empty());
    assert!(audit.semantics.is_empty());
    assert!(audit.product_card_products.contains(&a) && audit.product_card_products.contains(&c));
    assert!(!audit.product_card_products.contains(&s));
    assert_eq!(audit.service_page_products, vec![s]);
    assert!(!audit.cards.is_empty());
    assert_eq!(audit.product_card_decision, None);
    assert_status(api.add_product_page(id, s).await, 404);
    assert_status(api.add_service_page(id, a).await, 404);

    // «Карточка товара»: a new page starts with the final CTA and two conditions.
    let audit = api.add_product_page(id, a).await?;
    let page = product(&audit, a);
    assert_eq!(page.name, "Эфиопия");
    assert_eq!(page.fields["final_cta_button"], "Отправить заявку");
    assert_eq!(page.conditions.len(), 2);
    assert!(page.photos.is_empty() && page.main_photo.is_none());
    let audit = api
        .set_product_page_field(id, a, &field("h1", "Эфиопия Сидамо в зернах"))
        .await?;
    assert_eq!(product(&audit, a).fields["h1"], "Эфиопия Сидамо в зернах");
    let audit = api
        .set_product_page_field(id, a, &field("reviews_has_cases", "yes"))
        .await?;
    assert_eq!(product(&audit, a).fields["reviews_has_cases"], "yes");
    assert_field(
        api.set_product_page_field(id, a, &field("name", "Сидамо"))
            .await
            .unwrap_err(),
        "key",
    );
    assert_field(
        api.set_product_page_field(id, a, &field("reviews_has_cases", "maybe"))
            .await
            .unwrap_err(),
        "value",
    );
    assert_field(
        api.set_product_page_field(
            id,
            a,
            &field("meaning_photo", "https://images.example/sidamo.webp"),
        )
        .await
        .unwrap_err(),
        "value",
    );
    let meaning = image(id, 1, "meaning.webp");
    let audit = api
        .set_product_page_field(id, a, &field("meaning_photo", &meaning))
        .await?;
    assert_eq!(product(&audit, a).fields["meaning_photo"], meaning);
    assert_status(
        api.set_product_page_field(id, unknown, &field("h1", "Нет"))
            .await,
        404,
    );

    // «Галерея изделия»: at most four photos, the first is the main one.
    let (one, two) = (image(id, 2, "sidamo-1.webp"), image(id, 3, "sidamo-2.webp"));
    let audit = api
        .add_product_page_photos(
            id,
            a,
            &ProductPhotosInput {
                values: vec![one.clone(), two.clone()],
            },
        )
        .await?;
    let page = product(&audit, a);
    assert_eq!(page.photos, vec![one.clone(), two.clone()]);
    assert_eq!(page.main_photo.as_deref(), Some(one.as_str()));
    assert_field(
        api.add_product_page_photos(
            id,
            a,
            &ProductPhotosInput {
                values: vec!["https://images.example/x.webp".into()],
            },
        )
        .await
        .unwrap_err(),
        "value",
    );
    assert_field(
        api.add_product_page_photos(
            id,
            a,
            &ProductPhotosInput {
                values: (4..7).map(|n| image(id, n, "more.webp")).collect(),
            },
        )
        .await
        .unwrap_err(),
        "values",
    );
    let audit = api
        .set_product_page_main_photo(id, a, &ProductPhotoInput { value: two.clone() })
        .await?;
    assert_eq!(product(&audit, a).main_photo.as_deref(), Some(two.as_str()));
    assert_status(
        api.set_product_page_main_photo(
            id,
            a,
            &ProductPhotoInput {
                value: image(id, 9, "absent.webp"),
            },
        )
        .await,
        404,
    );
    let audit = api
        .remove_product_page_photo(id, a, &ProductPhotoInput { value: two.clone() })
        .await?;
    let page = product(&audit, a);
    assert_eq!(page.photos, vec![one.clone()]);
    assert_eq!(page.main_photo.as_deref(), Some(one.as_str()));
    assert_status(
        api.remove_product_page_photo(id, a, &ProductPhotoInput { value: two })
            .await,
        404,
    );

    // «Доставка / оплата / гарантия» conditions.
    let audit = api.add_product_page_condition(id, a).await?;
    let conditions = &product(&audit, a).conditions;
    assert_eq!(conditions.len(), 3);
    let condition = conditions[2].id;
    let audit = api
        .set_product_page_condition(id, a, condition, &field("title", "Доставка за сутки"))
        .await?;
    let audit_condition = |audit: &SiteAudit| {
        product(audit, a)
            .conditions
            .iter()
            .find(|x| x.id == condition)
            .cloned()
    };
    assert_eq!(audit_condition(&audit).unwrap().title, "Доставка за сутки");
    let audit = api
        .set_product_page_condition(id, a, condition, &field("description", "По Москве"))
        .await?;
    assert_eq!(audit_condition(&audit).unwrap().description, "По Москве");
    assert_field(
        api.set_product_page_condition(id, a, condition, &field("price", "0"))
            .await
            .unwrap_err(),
        "key",
    );
    assert_status(
        api.set_product_page_condition(id, a, unknown, &field("title", "Нет"))
            .await,
        404,
    );
    let audit = api.remove_product_page_condition(id, a, condition).await?;
    assert!(audit_condition(&audit).is_none());
    assert_eq!(product(&audit, a).conditions.len(), 2);
    assert_status(
        api.remove_product_page_condition(id, a, condition).await,
        404,
    );

    // «Скопировать из карточки» another product's block.
    api.add_product_page(id, c).await?;
    api.set_product_page_field(id, c, &field("delivery_title", "Доставка и оплата"))
        .await?;
    let audit = api
        .copy_product_page_block(
            id,
            a,
            &ProductPageCopyInput {
                block: ProductPageCopyBlock::Delivery,
                from: c,
            },
        )
        .await?;
    let page = product(&audit, a);
    assert_eq!(page.fields["delivery_title"], "Доставка и оплата");
    assert!(page.delivery_filled);
    for (block, from, field) in [
        (ProductPageCopyBlock::Delivery, a, "from"),
        (ProductPageCopyBlock::Meaning, c, "from"),
    ] {
        assert_field(
            api.copy_product_page_block(id, a, &ProductPageCopyInput { block, from })
                .await
                .unwrap_err(),
            field,
        );
    }
    assert_status(
        api.copy_product_page_block(
            id,
            a,
            &ProductPageCopyInput {
                block: ProductPageCopyBlock::Delivery,
                from: unknown,
            },
        )
        .await,
        404,
    );

    // Section confirmations: «Не учитывать», «Реализовано» (a published
    // snapshot of the section) and back to undecided.
    let excluded = SiteAuditDecisionInput {
        decision: Some(Decision::Excluded),
    };
    let implemented = SiteAuditDecisionInput {
        decision: Some(Decision::Implemented),
    };
    let undecided = SiteAuditDecisionInput { decision: None };
    let audit = api
        .set_product_page_decision(id, a, ProductPageSection::Reviews, &excluded)
        .await?;
    assert_eq!(
        section(product(&audit, a), ProductPageSection::Reviews),
        Some(Decision::Excluded)
    );
    let audit = api
        .set_product_page_decision(id, a, ProductPageSection::Delivery, &implemented)
        .await?;
    assert_eq!(
        section(product(&audit, a), ProductPageSection::Delivery),
        Some(Decision::Implemented)
    );
    let audit = api
        .set_product_page_decision(id, a, ProductPageSection::Reviews, &undecided)
        .await?;
    assert_eq!(
        section(product(&audit, a), ProductPageSection::Reviews),
        None
    );
    assert_status(
        api.set_product_page_decision(id, unknown, ProductPageSection::Hero, &excluded)
            .await,
        404,
    );
    let audit = api
        .set_product_card_decision(id, ProductCardKind::ProductCard, &excluded)
        .await?;
    assert_eq!(audit.product_card_decision, Some(Decision::Excluded));
    let audit = api
        .set_product_card_decision(id, ProductCardKind::ProductCard, &undecided)
        .await?;
    assert_eq!(audit.product_card_decision, None);

    // «Страница услуги».
    let audit = api.add_service_page(id, s).await?;
    let service = audit.services.iter().find(|p| p.product_id == s).unwrap();
    assert_eq!(service.name, "Обжарка на заказ");
    let audit = api
        .set_service_page_needed(
            id,
            s,
            &SiteAuditNeededInput {
                page_needed: PageNeeded::Needed,
            },
        )
        .await?;
    assert_eq!(audit.services[0].page_needed, PageNeeded::Needed);
    let audit = api
        .set_service_page_field(id, s, &field("h1", "Обжарка кофе под ваш вкус"))
        .await?;
    assert_eq!(audit.services[0].fields["h1"], "Обжарка кофе под ваш вкус");
    assert_field(
        api.set_service_page_field(id, s, &field("price", "1"))
            .await
            .unwrap_err(),
        "key",
    );
    assert_status(
        api.set_service_page_field(id, unknown, &field("h1", "Нет"))
            .await,
        404,
    );
    assert_status(
        api.set_service_page_needed(
            id,
            unknown,
            &SiteAuditNeededInput {
                page_needed: PageNeeded::NotNeeded,
            },
        )
        .await,
        404,
    );
    let audit = api
        .set_product_card_decision(id, ProductCardKind::ServicePage, &implemented)
        .await?;
    assert_eq!(audit.service_page_decision, Some(Decision::Implemented));

    // «Семантика страницы»: edits drop blanks and repeats.
    let audit = api
        .set_page_semantics(
            id,
            &SemanticsInput {
                page: page_a.clone(),
                keywords: vec![
                    "сидамо зерно".into(),
                    String::new(),
                    "Сидамо зерно".into(),
                    "эфиопия кофе".into(),
                ],
            },
        )
        .await?;
    assert_eq!(keywords(&audit, &page_a), ["сидамо зерно", "эфиопия кофе"]);
    assert_field(
        api.set_page_semantics(
            id,
            &SemanticsInput {
                page: "nowhere".into(),
                keywords: vec![],
            },
        )
        .await
        .unwrap_err(),
        "page",
    );
    assert_status(
        api.set_page_semantics(
            id,
            &SemanticsInput {
                page: format!("product:{unknown}"),
                keywords: vec!["нет".into()],
            },
        )
        .await,
        404,
    );
    let preview = api
        .preview_page_semantics_import(
            id,
            &SemanticsFile {
                rows: rows(&[
                    &["сидамо 250 г"],
                    &["сидамо 1 кг"],
                    &["сидамо 250 г"],
                    &[""],
                ]),
            },
        )
        .await?;
    assert_eq!((preview.count, preview.guru_format), (2, false));
    let preview = api
        .preview_page_semantics_import(
            id,
            &SemanticsFile {
                rows: rows(&[
                    &["phrase", "source", "status"],
                    &["сидамо дрип", "manual", "confirmed"],
                ]),
            },
        )
        .await?;
    assert_eq!((preview.count, preview.guru_format), (1, true));
    let audit = api
        .import_page_semantics(
            id,
            &SemanticsImport {
                page: page_a.clone(),
                mode: SemanticsImportMode::Add,
                rows: rows(&[&["сидамо 250 г"], &["сидамо 1 кг"], &["сидамо зерно"]]),
            },
        )
        .await?;
    assert_eq!(
        keywords(&audit, &page_a),
        [
            "сидамо зерно",
            "эфиопия кофе",
            "сидамо 250 г",
            "сидамо 1 кг"
        ]
    );
    let audit = api
        .import_page_semantics(
            id,
            &SemanticsImport {
                page: page_a.clone(),
                mode: SemanticsImportMode::Replace,
                rows: rows(&[&["сидамо дрип"]]),
            },
        )
        .await?;
    assert_eq!(keywords(&audit, &page_a), ["сидамо дрип"]);
    assert_field(
        api.import_page_semantics(
            id,
            &SemanticsImport {
                page: page_a.clone(),
                mode: SemanticsImportMode::Add,
                rows: rows(&[&[""]]),
            },
        )
        .await
        .unwrap_err(),
        "rows",
    );
    let audit = api
        .analyze_page_semantics(
            id,
            &SemanticsPageInput {
                page: page_a.clone(),
            },
        )
        .await?;
    let analyzed = keywords(&audit, &page_a);
    assert_eq!(analyzed[0], "сидамо дрип");
    assert!(analyzed.len() > 1, "{analyzed:?}");
    assert_status(
        api.analyze_page_semantics(
            id,
            &SemanticsPageInput {
                page: format!("service:{unknown}"),
            },
        )
        .await,
        404,
    );

    // Picks from «Семантика и спрос» of the product: a rated phrase is offered,
    // a phrase marked «Не релевантна» is not.
    for value in ["сидамо купить", "сидамо дешево"] {
        api.add_product_demand_phrase(
            id,
            a,
            &ProductDemandPhraseInput {
                value: value.into(),
            },
        )
        .await?;
    }
    api.set_product_demand_relevance(
        id,
        a,
        &ProductDemandRelevanceInput {
            key: "сидамо купить".into(),
            relevance: Some(Relevance::High),
            not_relevant: false,
        },
    )
    .await?;
    api.set_product_demand_relevance(
        id,
        a,
        &ProductDemandRelevanceInput {
            key: "сидамо дешево".into(),
            relevance: None,
            not_relevant: true,
        },
    )
    .await?;
    let sources = api.get_page_semantic_sources(id, &page_a).await?;
    assert_eq!(
        (sources.page.as_str(), sources.product_id),
        (page_a.as_str(), a)
    );
    assert_eq!(sources.not_relevant, 1);
    let offer = sources
        .offers
        .iter()
        .find(|o| o.key == "сидамо купить")
        .unwrap();
    assert_eq!(offer.relevance, Relevance::High);
    assert!(offer.recommended && offer.stored);
    assert_eq!(offer.on_page, SemanticOnPage::Absent);
    assert!(sources.links.is_empty());
    assert_field(
        api.get_page_semantic_sources(id, "home").await.unwrap_err(),
        "page",
    );
    let pick = |key: &str| SemanticPickInput {
        page: page_a.clone(),
        key: key.into(),
    };
    let audit = api.pick_page_semantic(id, &pick("сидамо купить")).await?;
    let picked = audit
        .semantics
        .iter()
        .find(|p| p.page == page_a)
        .unwrap()
        .keywords
        .iter()
        .find(|k| k.key == "сидамо купить")
        .unwrap();
    let link = picked.link.as_ref().unwrap();
    assert_eq!((link.product_id, link.relevance), (a, Relevance::High));
    // Picking again keeps a single row.
    let audit = api.pick_page_semantic(id, &pick("сидамо купить")).await?;
    assert_eq!(
        keywords(&audit, &page_a)
            .iter()
            .filter(|v| *v == "сидамо купить")
            .count(),
        1
    );
    let sources = api.get_page_semantic_sources(id, &page_a).await?;
    let offer = sources
        .offers
        .iter()
        .find(|o| o.key == "сидамо купить")
        .unwrap();
    assert_eq!(offer.on_page, SemanticOnPage::Linked);
    assert_eq!(sources.links.len(), 1);
    assert_eq!(sources.links[0].status, SemanticLinkStatus::Current);
    for key in ["сидамо дешево", "нет такой фразы"] {
        assert_field(
            api.pick_page_semantic(id, &pick(key)).await.unwrap_err(),
            "key",
        );
    }

    // Membership: anonymous gets 401, another account sees no project.
    api.logout().await?;
    assert_status(api.get_site_audit(id).await, 401);
    let other = ApiClient::new(origin)?;
    let other_email = email.replace('@', "-other@");
    let other_password = format!("passphrase-{other_email}");
    other
        .register(&RegisterRequest {
            email: other_email,
            password: other_password,
            name: "Synthetic G01 site audit outsider".into(),
        })
        .await?;
    assert_status(other.get_site_audit(id).await, 404);
    assert_status(other.add_product_page(id, a).await, 404);
    assert_status(
        other
            .set_page_semantics(
                id,
                &SemanticsInput {
                    page: page_a.clone(),
                    keywords: vec![],
                },
            )
            .await,
        404,
    );
    assert_status(other.get_page_semantic_sources(id, &page_a).await, 404);
    Ok(())
}
