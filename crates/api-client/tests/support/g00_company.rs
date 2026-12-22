//! Real typed Gate 0 company workflow, shared by native and WASM probes.
use guru_api_client::{ApiClient, ApiError, contracts::*};

fn block(status: &StartingPointStatus, key: &str) -> BlockStatus {
    status
        .blocks
        .iter()
        .find(|row| row.key == key)
        .unwrap()
        .status
}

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
    let password = "synthetic-g00-company-passphrase";
    api.register(&RegisterRequest {
        email: email.clone(),
        password: password.into(),
        name: "Synthetic G00 company".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G00 company".into(),
        })
        .await?
        .id;
    assert!(api.list_goals(id).await?.active.is_empty());
    assert!(api.list_segments(id).await?.active.is_empty());
    let initial = api.get_status(id).await?;
    assert_eq!(block(&initial, "project-goal"), BlockStatus::NotStarted);
    assert_eq!(block(&initial, "usp"), BlockStatus::NotRequired);
    assert!(api.get_company_foundation(id).await?.goals.is_empty());

    let first = api
        .create_goal(
            id,
            &GoalRequest {
                metric: Some(GoalMetric::Leads),
                ..Default::default()
            },
        )
        .await?;
    assert!(first.is_primary);
    assert_eq!(
        block(&api.get_status(id).await?, "project-goal"),
        BlockStatus::InProgress
    );
    let full = GoalRequest {
        description: Some("155 заявок".into()),
        metric: Some(GoalMetric::Leads),
        target_value: Some("155".into()),
        deadline: Some("2027-03-31".parse().unwrap()),
        budget: Some("300000".into()),
        allowed_cost: Some("1935.5".into()),
    };
    let goal = api.update_goal(id, first.id, first.version, &full).await?;
    assert_eq!(goal.allowed_cost.as_deref(), Some("1935.50"));
    assert_eq!(goal.deadline, full.deadline);
    assert_eq!(goal.version, 2);
    let stale = api
        .update_goal(id, first.id, first.version, &full)
        .await
        .unwrap_err();
    let current: CompanyGoal =
        serde_json::from_value(stale.details().unwrap()["current"].clone()).unwrap();
    assert_eq!(current, goal);
    assert_conflict(stale, 2);
    assert_field(
        api.update_goal(
            id,
            first.id,
            goal.version,
            &GoalRequest {
                budget: Some("-1".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err(),
        "budget",
    );
    assert_eq!(
        block(&api.get_status(id).await?, "project-goal"),
        BlockStatus::Ready
    );
    let second = api.create_goal(id, &GoalRequest::default()).await?;
    assert!(!second.is_primary);
    api.make_primary(id, second.id).await?;
    assert_eq!(api.list_goals(id).await?.active[0].id, second.id);
    api.archive_goal(id, second.id).await?;
    let goals = api.list_goals(id).await?;
    assert_eq!(goals.active[0].id, first.id);
    assert_eq!(goals.archived[0].id, second.id);
    assert_eq!(
        api.update_goal(id, second.id, second.version, &GoalRequest::default())
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );
    assert!(!api.restore_goal(id, second.id).await?.is_primary);

    let economics = api.get_economics(id).await?;
    assert_eq!(economics.version, 0);
    let saved = api
        .save_economics(
            id,
            economics.version,
            &EconomicsRequest {
                average_check: Some("1500.5".into()),
                target_cpa: Some("900".into()),
            },
        )
        .await?;
    assert_eq!(saved.average_check.as_deref(), Some("1500.50"));
    assert_eq!(saved.target_cpa.as_deref(), Some("900.00"));
    assert_eq!(api.get_economics(id).await?, saved);
    assert_field(
        api.save_economics(
            id,
            saved.version,
            &EconomicsRequest {
                average_check: Some("-1".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err(),
        "average_check",
    );
    assert_conflict(
        api.save_economics(id, 0, &EconomicsRequest::default())
            .await
            .unwrap_err(),
        saved.version,
    );

    assert_eq!(api.get_brand_purpose(id).await?.version, 0);
    let brand = api
        .save_brand_purpose(
            id,
            0,
            &BrandPurposeRequest {
                functional: Some(" польза ".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(brand.functional.as_deref(), Some("польза"));
    let brand = api
        .save_brand_purpose(
            id,
            brand.version,
            &BrandPurposeRequest {
                functional: Some("польза".into()),
                higher: Some("смысл".into()),
                unified: Some("цель".into()),
            },
        )
        .await?;
    assert_eq!(brand.version, 2);
    assert_eq!(api.get_brand_purpose(id).await?, brand);
    assert_conflict(
        api.save_brand_purpose(id, 1, &BrandPurposeRequest::default())
            .await
            .unwrap_err(),
        2,
    );
    assert_eq!(
        block(&api.get_status(id).await?, "brand-purpose"),
        BlockStatus::Ready
    );

    assert_eq!(api.get_positioning(id).await?.version, 0);
    let positioning = api
        .save_positioning(
            id,
            0,
            &PositioningRequest {
                category: Some("подарки".into()),
                key_difference: Some("ручная работа".into()),
                basis: Some(" проверено ".into()),
                unified: Some("позиция".into()),
            },
        )
        .await?;
    assert_eq!(positioning.basis.as_deref(), Some("проверено"));
    assert_eq!(api.get_positioning(id).await?, positioning);
    assert_conflict(
        api.save_positioning(id, 0, &PositioningRequest::default())
            .await
            .unwrap_err(),
        positioning.version,
    );

    let first_segment = api.create_segment(id, &SegmentRequest::default()).await?;
    assert!(first_segment.is_primary);
    let segment_request = SegmentRequest {
        name: Some("  Частные   покупатели ".into()),
        geography: Some("Москва".into()),
        demographics: Some("25–40".into()),
        psychographics: Some("ценит время".into()),
        behavior: Some("онлайн".into()),
        need_response: Some("скорость".into()),
        unified: Some("Горожане".into()),
    };
    let segment = api
        .update_segment(
            id,
            first_segment.id,
            first_segment.version,
            &segment_request,
        )
        .await?;
    assert_eq!(segment.name.as_deref(), Some("Частные покупатели"));
    assert_conflict(
        api.update_segment(
            id,
            first_segment.id,
            first_segment.version,
            &segment_request,
        )
        .await
        .unwrap_err(),
        segment.version,
    );
    assert_field(
        api.create_segment(
            id,
            &SegmentRequest {
                name: Some("Частные покупатели".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err(),
        "name",
    );
    let other_segment = api
        .create_segment(
            id,
            &SegmentRequest {
                name: Some("Корпоративные".into()),
                unified: Some("Бизнес".into()),
                ..Default::default()
            },
        )
        .await?;
    api.make_segment_primary(id, other_segment.id).await?;
    assert_eq!(api.list_segments(id).await?.active[0].id, other_segment.id);
    api.archive_segment(id, other_segment.id).await?;
    let segments = api.list_segments(id).await?;
    assert_eq!(segments.active[0].id, first_segment.id);
    assert_eq!(segments.archived[0].id, other_segment.id);
    assert!(!api.restore_segment(id, other_segment.id).await?.is_primary);

    let usp = api.get_usp(id).await?;
    assert_eq!(usp.current.version, 0);
    assert!(usp.history.is_empty());
    let usp = api
        .save_usp(
            id,
            0,
            &UspRequest {
                strength: Some(" подарок ".into()),
                unified: Some("Вещь в одном экземпляре".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(usp.strength.as_deref(), Some("подарок"));
    assert_eq!(api.get_usp(id).await?.current, usp);
    assert_conflict(api.archive_usp(id, 0).await.unwrap_err(), usp.version);
    api.archive_usp(id, usp.version).await?;
    let archived = api.get_usp(id).await?;
    assert_eq!(archived.current.version, 0);
    assert_eq!(
        archived.history[0].unified.as_deref(),
        Some("Вещь в одном экземпляре")
    );
    assert_eq!(
        block(&api.get_status(id).await?, "usp"),
        BlockStatus::NotRequired
    );
    let usp = api
        .save_usp(
            id,
            0,
            &UspRequest {
                unified: Some("новое".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(usp.version, 1);

    let foundation = api.get_company_foundation(id).await?;
    assert_eq!(foundation.brand_purpose.value, "цель");
    assert_eq!(foundation.positioning.value, "позиция");
    assert_eq!(foundation.usp.value, "новое");
    assert_eq!(foundation.goals[0].id, first.id);
    assert_eq!(foundation.segments[0].id, first_segment.id);
    assert_eq!(foundation.segments[0].value, "Горожане");
    let status = api.get_status(id).await?;
    assert!(status.progress > initial.progress);
    assert_eq!(block(&status, "project-goal"), BlockStatus::Ready);
    assert_eq!(block(&status, "positioning"), BlockStatus::Ready);

    api.logout().await?;
    assert_eq!(
        api.get_company_foundation(id).await.unwrap_err().status(),
        Some(401)
    );
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password: password.into(),
        name: "Other synthetic G00 company".into(),
    })
    .await?;
    assert_eq!(
        api.get_company_foundation(id).await.unwrap_err().status(),
        Some(404)
    );
    assert_eq!(
        api.create_goal(id, &GoalRequest::default())
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );
    api.logout().await?;
    Ok(())
}
