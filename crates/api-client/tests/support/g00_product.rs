//! Real typed Gate 0 product strategy, keywords and offers journey.
use guru_api_client::{ApiClient, ApiError, contracts::*};

fn assert_conflict(error: ApiError, version: i64) {
    assert_eq!(error.status(), Some(409));
    assert_eq!(error.code(), Some("version_conflict"));
    assert_eq!(error.details().unwrap()["current"]["version"], version);
}

fn assert_field(error: ApiError, field: &str) {
    assert_eq!(error.status(), Some(422));
    assert_eq!(error.details().unwrap()["field"], field);
}

pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(email.ends_with("@example.test"));
    let password = "synthetic-g00-product-passphrase";
    api.register(&RegisterRequest {
        email: email.clone(),
        password: password.into(),
        name: "Synthetic G00 products".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G00 products".into(),
        })
        .await?
        .id;
    let product = api
        .create_product(
            id,
            &ProductRequest {
                name: "Эфиопия".into(),
                description: Some("Зерно из Сидамо.".into()),
                continuum: Some(Continuum::PureProduct),
                primary_category_id: None,
                additional_category_ids: vec![],
            },
        )
        .await?;
    let a = product.id;
    let b = api
        .create_product(
            id,
            &ProductRequest {
                name: "Бразилия".into(),
                continuum: None,
                description: None,
                primary_category_id: None,
                additional_category_ids: vec![],
            },
        )
        .await?
        .id;

    let company_position = api
        .save_positioning(
            id,
            0,
            &PositioningRequest {
                unified: Some("Авторская одежда для детей из винтажных тканей".into()),
                ..Default::default()
            },
        )
        .await?;
    let segment_a = api
        .create_segment(
            id,
            &SegmentRequest {
                name: Some("Частные покупатели".into()),
                unified: Some("Горожане".into()),
                ..Default::default()
            },
        )
        .await?
        .id;
    let segment_b = api
        .create_segment(
            id,
            &SegmentRequest {
                name: Some("Бизнес".into()),
                unified: Some("Компании".into()),
                ..Default::default()
            },
        )
        .await?
        .id;
    api.save_usp(
        id,
        0,
        &UspRequest {
            unified: Some("Компания".into()),
            ..Default::default()
        },
    )
    .await?;

    assert!(api.list_offers(id).await?.is_empty());
    let offer = api.create_offer(id).await?;
    let offer = api
        .update_offer(
            id,
            offer.id,
            offer.version,
            &OfferRequest {
                segment_id: Some(segment_a),
                rational: Some("доставка".into()),
                irrational: Some("уверенность".into()),
                social: Some("отзывы".into()),
                unified: Some(" Гарантия — или вернём деньги ".into()),
                cta_primary: Some("Купить".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(
        offer.unified.as_deref(),
        Some("Гарантия — или вернём деньги")
    );
    assert_eq!(api.list_offers(id).await?, vec![offer]);

    assert!(api.get_keywords(id).await?.keywords.is_empty());
    let generated = api.generate_keywords(id).await?;
    assert!(!generated.keywords.is_empty());
    let generated_keyword = &generated.keywords[0];
    assert_eq!(generated_keyword.source, "generated");
    assert_eq!(generated_keyword.status, "draft");
    assert_eq!(
        api.confirm_keyword(id, generated_keyword.id).await?.status,
        "confirmed"
    );
    let manual = api.add_keyword(id).await?;
    let edited = api
        .update_keyword(
            id,
            manual.id,
            manual.version,
            &KeywordRequest {
                value: "  купить платье ".into(),
            },
        )
        .await?;
    assert_eq!(edited.value, "купить платье");
    assert_conflict(
        api.update_keyword(
            id,
            manual.id,
            manual.version,
            &KeywordRequest {
                value: "stale".into(),
            },
        )
        .await
        .unwrap_err(),
        edited.version,
    );
    api.delete_keyword(id, manual.id).await?;
    let imported = api
        .import_keywords(
            id,
            &ImportRequest {
                mode: ImportMode::Add,
                entries: vec![ImportRow {
                    source: Some("imported".into()),
                    status: Some("confirmed".into()),
                    value: "synth company phrase".into(),
                }],
            },
        )
        .await?;
    assert_eq!(imported.added, 1);
    assert!(
        imported
            .foundation
            .keywords
            .iter()
            .any(|k| k.value == "synth company phrase" && k.status == "confirmed")
    );
    let company_keywords = api.get_keywords(id).await?;

    let default_request: ProductGoalRequest = serde_json::from_str("{}").unwrap();
    assert_eq!(default_request.mode, ProductGoalMode::Range);
    let goal = api.get_product_goal(id, a).await?;
    assert_eq!(goal.version, 0);
    let sales = api
        .save_product_goal(
            id,
            a,
            goal.version,
            &ProductGoalRequest {
                metric: Some(ProductGoalMetric::Sales),
                start: Some("2026-01-01".parse().unwrap()),
                end: Some("2026-01-31".parse().unwrap()),
                target: Some("100".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(sales.mode, ProductGoalMode::Range);
    assert_eq!(
        sales.plan.total.as_deref().unwrap().parse::<f64>().unwrap(),
        100.0
    );
    assert_conflict(
        api.save_product_goal(id, a, goal.version, &default_request)
            .await
            .unwrap_err(),
        sales.version,
    );
    let weekly = api
        .save_product_goal(
            id,
            a,
            sales.version,
            &ProductGoalRequest {
                metric: Some(ProductGoalMetric::Leads),
                mode: ProductGoalMode::Weekly,
                start: Some("2026-01-01".parse().unwrap()),
                weeks: Some("2".into()),
                target: Some("10".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(weekly.mode, ProductGoalMode::Weekly);
    assert_eq!(
        weekly
            .plan
            .total
            .as_deref()
            .unwrap()
            .parse::<f64>()
            .unwrap(),
        20.0
    );
    assert!(
        weekly
            .details
            .iter()
            .any(|detail| detail.metric == Some(ProductGoalMetric::Sales)
                && detail.range.as_deref().and_then(|v| v.parse::<f64>().ok()) == Some(100.0))
    );
    assert_eq!(api.get_product_goal(id, b).await?.version, 0);

    let segments = api.get_product_segments(id, a).await?;
    assert!(segments.all);
    assert_eq!(segments.segment_ids, [segment_a, segment_b]);
    assert_field(
        api.save_product_segments(
            id,
            a,
            segments.version,
            &ProductSegmentsRequest {
                segment_ids: Some(vec![]),
            },
        )
        .await
        .unwrap_err(),
        "segment_ids",
    );
    let saved_segments = api
        .save_product_segments(
            id,
            a,
            segments.version,
            &ProductSegmentsRequest {
                segment_ids: Some(vec![segment_a]),
            },
        )
        .await?;
    assert!(!saved_segments.all);
    assert_eq!(saved_segments.segment_ids, [segment_a]);
    assert_conflict(
        api.save_product_segments(
            id,
            a,
            segments.version,
            &ProductSegmentsRequest { segment_ids: None },
        )
        .await
        .unwrap_err(),
        saved_segments.version,
    );
    assert!(api.get_product_segments(id, b).await?.all);

    assert!(api.list_jtbd(id, a).await?.is_empty());
    let job = api.create_jtbd(id, a).await?;
    let updated = api
        .update_jtbd(
            id,
            job.id,
            job.version,
            &JtbdRequest {
                situation: Some(" утром ".into()),
                desired_action: Some("взбодриться".into()),
                result: Some("успеть на работу".into()),
            },
        )
        .await?;
    assert_eq!(
        updated.sentence,
        "Когда утром, клиент хочет взбодриться, чтобы успеть на работу."
    );
    assert_conflict(
        api.update_jtbd(id, job.id, job.version, &JtbdRequest::default())
            .await
            .unwrap_err(),
        updated.version,
    );
    let blank = api.create_jtbd(id, a).await?;
    api.delete_jtbd(id, blank.id).await?;
    assert_eq!(api.list_jtbd(id, a).await?, vec![updated]);
    assert!(api.list_jtbd(id, b).await?.is_empty());

    let inherited = api.get_product_positioning(id, a).await?;
    assert!(inherited.own.is_none());
    assert_eq!(inherited.company, company_position);
    let position = api
        .save_product_positioning(
            id,
            a,
            0,
            &PositioningRequest {
                category: Some(" зерно ".into()),
                unified: Some("Зерно из Сидамо".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(position.category.as_deref(), Some("зерно"));
    assert_eq!(
        api.get_product_positioning(id, a).await?.own,
        Some(position.clone())
    );
    assert_conflict(
        api.delete_product_positioning(id, a, 0).await.unwrap_err(),
        position.version,
    );
    api.delete_product_positioning(id, a, position.version)
        .await?;
    assert!(api.get_product_positioning(id, a).await?.own.is_none());

    let initial_usp = api.get_product_usp(id, a).await?;
    assert_eq!(initial_usp.version, 0);
    assert!(initial_usp.unified.is_none());
    let usp = api
        .save_product_usp(
            id,
            a,
            0,
            &UspRequest {
                unified: Some(" Свежий кофе в зёрнах ".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(usp.unified.as_deref(), Some("Свежий кофе в зёрнах"));
    assert_conflict(
        api.save_product_usp(id, a, 0, &UspRequest::default())
            .await
            .unwrap_err(),
        usp.version,
    );
    api.delete_product_usp(id, a, usp.version).await?;
    assert_eq!(api.get_product_usp(id, a).await?.version, 0);
    let usp = api
        .save_product_usp(
            id,
            a,
            0,
            &UspRequest {
                unified: Some("Свежий кофе в зёрнах".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(usp.version, 1);

    assert!(api.list_product_offers(id, a).await?.is_empty());
    let product_offer = api.create_product_offer(id, a).await?;
    let offered = api
        .update_product_offer(
            id,
            product_offer.id,
            product_offer.version,
            &ProductOfferRequest {
                unified: Some("Гарантия".into()),
                cta_primary: Some(" Купить ".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(offered.cta_primary.as_deref(), Some("Купить"));
    assert_eq!(offered.product_id, a);
    assert_conflict(
        api.update_product_offer(
            id,
            product_offer.id,
            product_offer.version,
            &ProductOfferRequest::default(),
        )
        .await
        .unwrap_err(),
        offered.version,
    );
    let blank = api.create_product_offer(id, a).await?;
    api.delete_product_offer(id, blank.id).await?;
    assert_eq!(api.list_product_offers(id, a).await?, vec![offered.clone()]);
    assert_eq!(api.list_project_product_offers(id).await?, vec![offered]);
    assert!(api.list_product_offers(id, b).await?.is_empty());

    assert!(api.get_product_keywords(id, a).await?.keywords.is_empty());
    let generated_product = api.generate_product_keywords(id, a).await?;
    assert!(!generated_product.keywords.is_empty());
    let first = &generated_product.keywords[0];
    assert_eq!(first.source, "generated");
    assert_eq!(api.confirm_keyword(id, first.id).await?.status, "confirmed");
    let b_keyword = api.add_product_keyword(id, b).await?;
    let b_keyword = api
        .update_keyword(
            id,
            b_keyword.id,
            b_keyword.version,
            &KeywordRequest {
                value: first.value.clone(),
            },
        )
        .await?;
    let b_foundation = api.get_product_keywords(id, b).await?;
    assert!(
        b_foundation.keywords[0]
            .overlaps
            .iter()
            .any(|overlap| overlap.product_id == a && overlap.kind == "exact")
    );
    let pinned = api
        .set_keyword_owner(id, b, b_keyword.id, &KeywordOwnerRequest { product_id: a })
        .await?;
    assert_eq!(pinned.keywords[0].owner_product_id, Some(a));
    assert_eq!(pinned.confirmed, 0);
    let imported = api
        .import_product_keywords(
            id,
            a,
            &ImportRequest {
                mode: ImportMode::Add,
                entries: vec![ImportRow {
                    source: None,
                    status: None,
                    value: "synth product phrase".into(),
                }],
            },
        )
        .await?;
    assert_eq!(imported.added, 1);
    assert!(
        imported
            .foundation
            .keywords
            .iter()
            .any(|k| k.value == "synth product phrase")
    );
    assert_eq!(api.get_keywords(id).await?, company_keywords);

    let draft = api.get_product_description(id, a).await?;
    assert_eq!(draft.version, 0);
    assert!(!draft.proposal.is_empty());
    let draft = api
        .save_product_description(
            id,
            a,
            draft.version,
            &ProductDescriptionRequest { text: "".into() },
        )
        .await?;
    assert!(draft.draft.is_empty());
    assert_field(
        api.approve_product_description(
            id,
            a,
            draft.version,
            &ProductDescriptionRequest { text: "  ".into() },
        )
        .await
        .unwrap_err(),
        "text",
    );
    let approved = api
        .approve_product_description(
            id,
            a,
            draft.version,
            &ProductDescriptionRequest {
                text: " Текст продукта. ".into(),
            },
        )
        .await?;
    assert_eq!(approved.approved.as_deref(), Some("Текст продукта."));
    assert_eq!(approved.status, BlockStatus::Ready);
    api.update_product(
        id,
        a,
        product.version,
        &ProductRequest {
            name: "Эфиопия".into(),
            description: Some("Другое зерно.".into()),
            continuum: Some(Continuum::PureProduct),
            primary_category_id: None,
            additional_category_ids: vec![],
        },
    )
    .await?;
    let changed = api.get_product_description(id, a).await?;
    assert_eq!(changed.note, "sources_changed");
    assert!(changed.needs_approval);
    assert_eq!(changed.approved, approved.approved);
    let foundation = api.get_product_foundation(id, a).await?;
    assert_eq!(foundation.product_name, "Эфиопия");
    assert_eq!(foundation.description.value, "Текст продукта.");
    assert_eq!(foundation.segments.len(), 1);
    assert_eq!(foundation.segments[0].id, segment_a);
    assert_eq!(foundation.jtbd.len(), 1);

    api.logout().await?;
    assert_eq!(
        api.get_product_goal(id, a).await.unwrap_err().status(),
        Some(401)
    );
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password: password.into(),
        name: "Other synthetic G00 product".into(),
    })
    .await?;
    assert_eq!(
        api.get_product_foundation(id, a)
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );
    api.logout().await?;
    Ok(())
}
