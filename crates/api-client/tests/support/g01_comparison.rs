//! Real typed Gate 1 comparison, audience, lifecycle and market journey.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::json;

fn assert_field(error: ApiError, field: &str) {
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

fn assert_status<T: std::fmt::Debug>(result: Result<T, ApiError>, status: u16) {
    assert_eq!(result.unwrap_err().status(), Some(status));
}

fn date<T: serde::de::DeserializeOwned>(value: &str) -> T {
    serde_json::from_value(json!(value)).unwrap()
}

fn estimate(low: &str, high: &str) -> MarketEstimate {
    MarketEstimate {
        low: low.into(),
        high: high.into(),
        source: "Росстат".into(),
        method: "сверху вниз".into(),
        assumptions: "доля кофе в зернах".into(),
        source_date: date("2026-11-01"),
        confidence: MarketConfidence::Medium,
        evidence: MarketEvidence::Fact,
    }
}

fn market(tam: MarketEstimate, sam: MarketEstimate) -> MarketAssessment {
    MarketAssessment {
        category: "Кофе в зернах".into(),
        segment: "Домашние бариста".into(),
        geography: "Москва".into(),
        service_conditions: "Доставка за сутки".into(),
        start: date("2026-01-01"),
        end: date("2026-12-31"),
        unit: MarketUnit::Revenue,
        tam: Some(tam),
        sam: Some(sam),
        capacity: None,
        forecast_matches_market: true,
    }
}

fn research(segment_id: Uuid, jtbd_id: Option<Uuid>, trigger: &str) -> LifecycleResearch {
    LifecycleResearch {
        segment_id,
        jtbd_id,
        trigger: trigger.into(),
        need_to_purchase: Some(DayRange { min: 3, max: 14 }),
        contact_to_purchase: Some(DayRange { min: 1, max: 5 }),
        accelerators: "Скидка на первый заказ".into(),
        barriers: "Нет кофемолки".into(),
        season_or_deadline: String::new(),
        source: "Интервью с покупателями".into(),
        source_date: date("2026-11-15"),
        kind: ResearchKind::Interview,
        confidence: MarketConfidence::Medium,
        actions: vec![FollowUp {
            relationship: Relationship::Periodic,
            trigger: "Пачка заканчивается".into(),
            period: Some(DayRange { min: 20, max: 30 }),
            date: None,
            offer: "Повторный заказ".into(),
            channel: "Email".into(),
            economic_goal: "Повторная покупка".into(),
            restriction: "Не чаще раза в месяц".into(),
        }],
        cohort_start: date("2026-09-01"),
        cohort_end: date("2026-11-30"),
        horizon_days: 90,
        forecast: None,
    }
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
        name: "Synthetic G01 comparison".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G01 comparison".into(),
        })
        .await?
        .id;
    let a = api
        .create_product(
            id,
            &ProductRequest {
                name: "Эфиопия".into(),
                description: None,
                continuum: Some(Continuum::PureProduct),
                primary_category_id: None,
                additional_category_ids: vec![],
            },
        )
        .await?
        .id;
    let home = api
        .create_segment(
            id,
            &SegmentRequest {
                name: Some("Домашние бариста".into()),
                unified: Some("Варят кофе дома".into()),
                ..Default::default()
            },
        )
        .await?
        .id;
    let office = api
        .create_segment(
            id,
            &SegmentRequest {
                name: Some("Офисы".into()),
                unified: Some("Кофе для сотрудников".into()),
                ..Default::default()
            },
        )
        .await?
        .id;
    let offer = api.create_offer(id).await?;
    api.update_offer(
        id,
        offer.id,
        offer.version,
        &OfferRequest {
            segment_id: Some(home),
            unified: Some("Свежая обжарка каждую неделю".into()),
            cta_primary: Some("Заказать".into()),
            ..Default::default()
        },
    )
    .await?;
    let beans = api
        .add_company_demand_keyword(
            id,
            &DemandKeywordInput {
                value: "кофе в зернах".into(),
            },
        )
        .await?
        .rows[0]
        .key
        .clone();

    // «Сравнение проектов · Компания».
    let comparison = api.get_company_comparison(id).await?;
    assert_eq!(comparison.phrases.len(), 1);
    assert_eq!(comparison.phrases[0].key, beans);
    assert!(comparison.competitors.is_empty());
    assert_eq!(comparison.own.name, "Synthetic G01 comparison");
    let competitor = |domain: &str, name: &str| CompetitorAddInput {
        key: beans.clone(),
        domain: domain.into(),
        name: name.into(),
        title: format!("{name} — кофе в зернах"),
        kind: Some(Kind::Close),
    };
    let added = api
        .add_company_competitor(
            id,
            &competitor("https://coffee-one.example/shop", "Кофе Один"),
        )
        .await?;
    assert_eq!(added.outcome, AddOutcome::Added);
    let first = added.competitor_id;
    let row = &added.comparison.competitors[0];
    assert_eq!(row.id, first);
    assert_eq!(row.found, vec![beans.clone()]);
    assert_eq!(row.kind, Some(Kind::Close));
    assert_eq!(row.serp_title, "Кофе Один — кофе в зернах");
    assert_eq!(
        api.add_company_competitor(id, &competitor("coffee-one.example", ""))
            .await?
            .outcome,
        AddOutcome::Already
    );
    let second = api
        .add_company_competitor(id, &competitor("coffee-two.example", "Кофе Два"))
        .await?
        .competitor_id;
    assert_field(
        api.add_company_competitor(
            id,
            &CompetitorAddInput {
                key: "чай".into(),
                ..competitor("tea.example", "Чай")
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    assert_field(
        api.add_company_competitor(id, &competitor("не домен", "Кофе Три"))
            .await
            .unwrap_err(),
        "domain",
    );
    assert_field(
        api.add_company_competitor(id, &competitor("coffee-three.example", " "))
            .await
            .unwrap_err(),
        "name",
    );
    let comparison = api
        .update_company_competitor(
            id,
            first,
            &CompetitorUpdateInput {
                field: Some(Field::Strengths),
                value: "Быстрая доставка".into(),
                kind: None,
            },
        )
        .await?;
    let row = comparison
        .competitors
        .iter()
        .find(|c| c.id == first)
        .unwrap();
    assert_eq!(row.strengths, "Быстрая доставка");
    let comparison = api
        .update_company_competitor(
            id,
            first,
            &CompetitorUpdateInput {
                kind: Some(Kind::Far),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(
        comparison
            .competitors
            .iter()
            .find(|c| c.id == first)
            .unwrap()
            .kind,
        Some(Kind::Far)
    );
    assert_field(
        api.update_company_competitor(id, first, &CompetitorUpdateInput::default())
            .await
            .unwrap_err(),
        "field",
    );
    assert_status(
        api.update_company_competitor(
            id,
            Uuid::from_u128(1),
            &CompetitorUpdateInput {
                field: Some(Field::Takeaway),
                value: "—".into(),
                kind: None,
            },
        )
        .await,
        404,
    );
    let comparison = api
        .set_company_search_phrase(
            id,
            &PhraseInput {
                key: beans.clone(),
                relevance: Some("high".into()),
                selected: Some(true),
            },
        )
        .await?;
    assert_eq!(comparison.phrases[0].relevance, Some(Relevance::High));
    assert!(comparison.phrases[0].selected);
    assert_eq!(
        api.get_company_demand(id).await?.rows[0].relevance,
        Some(Relevance::High)
    );
    assert_field(
        api.set_company_search_phrase(
            id,
            &PhraseInput {
                key: beans.clone(),
                relevance: Some("very".into()),
                selected: None,
            },
        )
        .await
        .unwrap_err(),
        "relevance",
    );
    let comparison = api
        .set_company_competitor_found(
            id,
            &FoundInput {
                competitor_id: first,
                key: beans.clone(),
                found: false,
            },
        )
        .await?;
    assert!(
        comparison
            .competitors
            .iter()
            .all(|c| c.id != first || c.found.is_empty())
    );
    let comparison = api
        .set_company_competitor_found(
            id,
            &FoundInput {
                competitor_id: first,
                key: beans.clone(),
                found: true,
            },
        )
        .await?;
    assert_eq!(comparison.phrases[0].counts.total, 2);
    let comparison = api
        .finish_company_search(id, &FinishInput { key: beans.clone() })
        .await?;
    assert!(comparison.phrases[0].finished);
    assert!(comparison.phrases[0].processed);
    assert_field(
        api.finish_company_search(
            id,
            &FinishInput {
                key: "чай".into()
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    let comparison = api.remove_company_competitor(id, first).await?;
    assert_eq!(comparison.competitors.len(), 1);
    assert_eq!(comparison.competitors[0].id, second);
    assert_status(api.remove_company_competitor(id, first).await, 404);

    // «Сравнение проектов · Продукт» reads the product's JTBD phrases.
    let primary = api.create_jtbd(id, a).await?;
    api.update_jtbd(
        id,
        primary.id,
        primary.version,
        &JtbdRequest {
            situation: Some("Утром дома".into()),
            desired_action: Some("сварить кофе".into()),
            result: Some("бодрость".into()),
        },
    )
    .await?;
    api.add_product_demand_phrase(
        id,
        a,
        &ProductDemandPhraseInput {
            value: "сидамо купить".into(),
        },
    )
    .await?;
    let demand = api
        .set_product_demand_assignment(
            id,
            a,
            &ProductDemandAssignmentInput {
                key: "сидамо купить".into(),
                bucket: Some("primary".into()),
            },
        )
        .await?;
    assert_eq!(demand.phrases[0].bucket, "primary");
    let key = "сидамо купить".to_owned();
    let comparison = api.get_product_comparison(id, a).await?;
    assert_eq!(comparison.product_id, a);
    assert_eq!(comparison.name, "Эфиопия");
    assert!(comparison.phrases.iter().any(|p| p.key == key));
    assert!(comparison.jtbd.iter().any(|j| j.primary));
    assert!(comparison.competitors.is_empty());
    assert!(
        comparison
            .known
            .iter()
            .any(|k| k.scope == "company" && k.site_domain == "coffee-two.example")
    );
    let task = comparison
        .criteria
        .iter()
        .position(|c| c.id == "task")
        .unwrap();
    let channels = comparison
        .criteria
        .iter()
        .position(|c| c.id == "channels")
        .unwrap();
    let full = ProductCompetitorInput {
        key: key.clone(),
        domain: "beans.example".into(),
        name: "Зерно Плюс".into(),
        title: "Зерно Плюс — сидамо".into(),
        description: "Свежая обжарка".into(),
        rating: "4.8".into(),
        reviews: "120".into(),
        price: "1 290 ₽".into(),
        landing_url: "https://beans.example/sidamo".into(),
        product: "Сидамо 250 г".into(),
        ctas: vec!["Купить".into()],
        image: String::new(),
        kind: Some("direct".into()),
        similar: Some(true),
        without_landing: false,
    };
    let added = api.add_product_competitor(id, a, &full).await?;
    assert_eq!(added.notice, "Конкурент отмечен для текущего запроса.");
    let rival = added.id;
    assert_eq!(api.add_product_competitor(id, a, &full).await?.id, rival);
    let reused = api
        .add_product_competitor(
            id,
            a,
            &ProductCompetitorInput {
                domain: "coffee-two.example".into(),
                kind: None,
                similar: None,
                ..full.clone()
            },
        )
        .await?;
    assert_eq!(
        reused.notice,
        "Данные конкурента использованы и связаны с текущим запросом."
    );
    let landing_free = api
        .add_product_competitor(
            id,
            a,
            &ProductCompetitorInput {
                key: key.clone(),
                domain: "market.example".into(),
                name: String::new(),
                title: "Маркетплейс — сидамо".into(),
                description: String::new(),
                rating: String::new(),
                reviews: String::new(),
                price: String::new(),
                landing_url: String::new(),
                product: String::new(),
                ctas: vec![],
                image: String::new(),
                kind: None,
                similar: None,
                without_landing: true,
            },
        )
        .await?
        .id;
    assert_field(
        api.add_product_competitor(
            id,
            a,
            &ProductCompetitorInput {
                domain: "other.example".into(),
                similar: None,
                ..full.clone()
            },
        )
        .await
        .unwrap_err(),
        "form",
    );
    assert_field(
        api.add_product_competitor(
            id,
            a,
            &ProductCompetitorInput {
                key: "чай".into(),
                ..full.clone()
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    let comparison = api
        .update_product_competitor(
            id,
            a,
            rival,
            &ProductCompetitorPatch {
                name: Some("Зерно Плюс Москва".into()),
                field: Some(ProductCompetitorField {
                    key: "price".into(),
                    value: "2 000 ₽".into(),
                }),
                ctas: Some(vec!["В корзину".into(), "Купить в 1 клик".into()]),
                kind: Some("substitute".into()),
                similarity: Some("no".into()),
                answer: Some(ProductCriterionText {
                    criterion: "channels".into(),
                    value: "yes".into(),
                }),
                note: Some(ProductCriterionText {
                    criterion: "audience".into(),
                    value: "Те же домашние бариста".into(),
                }),
                ..Default::default()
            },
        )
        .await?;
    let row = comparison
        .competitors
        .iter()
        .find(|c| c.id == rival)
        .unwrap();
    assert_eq!(row.name, "Зерно Плюс Москва");
    assert_eq!(row.fields["price"], "2000");
    assert_eq!(row.ctas, vec!["В корзину", "Купить в 1 клик"]);
    assert_eq!(row.chosen_kind, Some(ProductCompetitorKind::Substitute));
    assert_eq!(row.similar, Some(false));
    assert_eq!(row.answers[channels], ProductCriterionAnswer::Yes);
    // Stage 2 does not apply to a substitute.
    assert_eq!(row.answers[task], ProductCriterionAnswer::NotRequired);
    assert_eq!(row.notes["audience"], "Те же домашние бариста");
    for (patch, field) in [
        (
            ProductCompetitorPatch {
                field: Some(ProductCompetitorField {
                    key: "secret".into(),
                    value: "x".into(),
                }),
                ..Default::default()
            },
            "field",
        ),
        (
            ProductCompetitorPatch {
                answer: Some(ProductCriterionText {
                    criterion: "task".into(),
                    value: "maybe".into(),
                }),
                ..Default::default()
            },
            "answer",
        ),
    ] {
        assert_field(
            api.update_product_competitor(id, a, rival, &patch)
                .await
                .unwrap_err(),
            field,
        );
    }
    assert_status(
        api.update_product_competitor(
            id,
            a,
            Uuid::from_u128(1),
            &ProductCompetitorPatch {
                name: Some("Нет".into()),
                ..Default::default()
            },
        )
        .await,
        404,
    );
    let comparison = api
        .set_product_competitor_found(
            id,
            a,
            landing_free,
            &ProductFoundInput {
                key: key.clone(),
                found: false,
            },
        )
        .await?;
    assert!(
        comparison
            .competitors
            .iter()
            .all(|c| c.id != landing_free || c.found.is_empty())
    );
    assert_field(
        api.set_product_competitor_found(
            id,
            a,
            landing_free,
            &ProductFoundInput {
                key: "чай".into(),
                found: true,
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    let comparison = api
        .finish_product_phrase(id, a, &ProductPhraseInput { key: key.clone() })
        .await?;
    assert!(
        comparison
            .phrases
            .iter()
            .any(|p| p.key == key && p.finished)
    );
    let comparison = api
        .set_product_phrase_selected(
            id,
            a,
            &ProductSelectedInput {
                key: key.clone(),
                selected: true,
            },
        )
        .await?;
    assert!(
        comparison
            .phrases
            .iter()
            .any(|p| p.key == key && p.selected)
    );
    let comparison = api
        .set_product_own_answer(
            id,
            a,
            &ProductCriterionText {
                criterion: "parity".into(),
                value: "no".into(),
            },
        )
        .await?;
    let parity = comparison
        .criteria
        .iter()
        .find(|c| c.id == "parity")
        .unwrap();
    assert_eq!(parity.own, Some(ProductCriterionAnswer::No));
    assert_field(
        api.set_product_own_answer(
            id,
            a,
            &ProductCriterionText {
                criterion: "audience".into(),
                value: "yes".into(),
            },
        )
        .await
        .unwrap_err(),
        "answer",
    );
    api.delete_product_competitor(id, a, landing_free).await?;
    assert!(
        api.get_product_comparison(id, a)
            .await?
            .competitors
            .iter()
            .all(|c| c.id != landing_free)
    );
    assert_status(
        api.delete_product_competitor(id, a, landing_free).await,
        404,
    );

    // «Целевая аудитория · Компания».
    let audience = api.get_target_audience(id).await?;
    assert!(audience.segments.is_empty());
    assert_eq!(audience.sources.len(), 2);
    assert!(audience.sources.iter().all(|s| s.portrait_id.is_none()));
    let audience = api
        .add_audience_segment(
            id,
            &AudienceAddInput {
                company_segment_id: Some(home),
            },
        )
        .await?;
    let linked = &audience.segments[0];
    let portrait = linked.id;
    assert!(linked.linked);
    assert_eq!(linked.company_segment_id, Some(home));
    assert_eq!(linked.value, "Свежая обжарка каждую неделю");
    assert_eq!(
        linked.offer.as_ref().unwrap().unified,
        "Свежая обжарка каждую неделю"
    );
    assert_field(
        api.add_audience_segment(
            id,
            &AudienceAddInput {
                company_segment_id: Some(home),
            },
        )
        .await
        .unwrap_err(),
        "company_segment_id",
    );
    let audience = api
        .add_audience_segment(id, &AudienceAddInput::default())
        .await?;
    assert_eq!(audience.segments.len(), 2);
    let own = audience
        .segments
        .iter()
        .find(|s| s.id != portrait)
        .unwrap()
        .id;
    let audience = api
        .update_audience_segment(
            id,
            portrait,
            &AudienceUpdateInput {
                field: AudienceField::Jtbd,
                value: "Сварить вкусный кофе утром".into(),
            },
        )
        .await?;
    assert_eq!(
        audience
            .segments
            .iter()
            .find(|s| s.id == portrait)
            .unwrap()
            .jtbd,
        "Сварить вкусный кофе утром"
    );
    assert_field(
        api.update_audience_segment(
            id,
            portrait,
            &AudienceUpdateInput {
                field: AudienceField::Value,
                value: "Свой оффер".into(),
            },
        )
        .await
        .unwrap_err(),
        "value",
    );
    let audience = api
        .approve_audience_offer(
            id,
            portrait,
            &AudienceApproveInput {
                field: OfferWording::Unified,
                value: "Обжарка под ваш способ заваривания".into(),
                reason: String::new(),
            },
        )
        .await?;
    let offer = audience
        .segments
        .iter()
        .find(|s| s.id == portrait)
        .unwrap()
        .offer
        .as_ref()
        .unwrap();
    assert_eq!(offer.unified, "Обжарка под ваш способ заваривания");
    let version = offer
        .history
        .iter()
        .find(|v| v.origin == "gate1-target-audience")
        .unwrap();
    assert_eq!(version.field, OfferWording::Unified);
    assert_eq!(version.jtbd, "Сварить вкусный кофе утром");
    assert!(version.reason.as_deref().is_some_and(|r| !r.is_empty()));
    assert_eq!(
        api.list_offers(id).await?[0].unified.as_deref(),
        Some("Обжарка под ваш способ заваривания")
    );
    assert_field(
        api.approve_audience_offer(
            id,
            portrait,
            &AudienceApproveInput {
                field: OfferWording::CtaPrimary,
                value: " ".into(),
                reason: String::new(),
            },
        )
        .await
        .unwrap_err(),
        "value",
    );
    assert_field(
        api.approve_audience_offer(
            id,
            own,
            &AudienceApproveInput {
                field: OfferWording::Unified,
                value: "Оффер".into(),
                reason: String::new(),
            },
        )
        .await
        .unwrap_err(),
        "field",
    );
    let audience = api
        .link_audience_segment(
            id,
            own,
            &AudienceLinkInput {
                company_segment_id: Some(office),
            },
        )
        .await?;
    let source = audience.sources.iter().find(|s| s.id == office).unwrap();
    assert_eq!(source.portrait_id, Some(own));
    assert_field(
        api.link_audience_segment(
            id,
            own,
            &AudienceLinkInput {
                company_segment_id: Some(home),
            },
        )
        .await
        .unwrap_err(),
        "company_segment_id",
    );
    let audience = api.duplicate_audience_segment(id, portrait).await?;
    assert_eq!(audience.segments.len(), 3);
    let copy = audience
        .segments
        .iter()
        .find(|s| s.id != portrait && s.id != own)
        .unwrap();
    assert_eq!(copy.jtbd, "Сварить вкусный кофе утром");
    assert!(!copy.linked);
    let copy = copy.id;
    let audience = api.remove_audience_segment(id, copy).await?;
    assert_eq!(audience.segments.len(), 2);
    assert_status(api.remove_audience_segment(id, copy).await, 404);

    // «Жизненный цикл клиента»: company and product scope, If-Match versions.
    let lifecycle = api.get_lifecycle(id, None).await?;
    assert!(lifecycle.entries.is_empty());
    assert!(lifecycle.segments.iter().any(|s| s.id == home));
    let study = research(home, None, "Закончился кофе");
    let lifecycle = api.save_lifecycle(id, None, 0, &study).await?;
    assert_eq!(lifecycle.entries.len(), 1);
    assert_eq!(lifecycle.entries[0].research, study);
    let version = lifecycle.entries[0].version;
    let error = api
        .save_lifecycle(id, None, 0, &research(home, None, "Другое"))
        .await
        .unwrap_err();
    assert_eq!(error.status(), Some(409));
    assert_eq!(error.details().unwrap()["current"]["version"], version);
    let updated = research(home, None, "Гости придут вечером");
    let lifecycle = api.save_lifecycle(id, None, version, &updated).await?;
    assert_eq!(
        lifecycle.entries[0].research.trigger,
        "Гости придут вечером"
    );
    assert!(lifecycle.entries[0].version > version);
    assert_field(
        api.save_lifecycle(id, None, 0, &research(office, None, " "))
            .await
            .unwrap_err(),
        "research",
    );
    let product_lifecycle = api
        .save_lifecycle(id, Some(a), 0, &research(home, Some(primary.id), "Подарок"))
        .await?;
    assert!(product_lifecycle.jobs.iter().any(|j| j.id == primary.id));
    assert_eq!(product_lifecycle.entries.len(), 1);
    assert_eq!(
        product_lifecycle.entries[0].research.jtbd_id,
        Some(primary.id)
    );
    assert_eq!(api.get_lifecycle(id, None).await?.entries.len(), 1);

    // «Оценка рынка».
    assert!(api.get_market(id, None).await?.assessment.is_none());
    let assessment = market(estimate("1000000", "2000000"), estimate("200000", "400000"));
    let saved = api.save_market(id, None, &assessment).await?;
    assert_eq!(saved.assessment.as_ref(), Some(&assessment));
    assert_eq!(api.get_market(id, None).await?.assessment, Some(assessment));
    assert_field(
        api.save_market(
            id,
            None,
            &market(estimate("100", "200"), estimate("300", "400")),
        )
        .await
        .unwrap_err(),
        "assessment",
    );
    let narrow = market(estimate("500000", "900000"), estimate("100000", "200000"));
    api.save_market(id, Some(a), &narrow).await?;
    assert_eq!(api.get_market(id, Some(a)).await?.assessment, Some(narrow));
    assert_status(api.get_market(id, Some(Uuid::from_u128(1))).await, 404);

    api.logout().await?;
    assert_status(api.get_target_audience(id).await, 401);
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password: password.into(),
        name: "Other synthetic G01 comparison".into(),
    })
    .await?;
    assert_status(api.get_company_comparison(id).await, 404);
    assert_status(api.get_product_comparison(id, a).await, 404);
    assert_status(api.get_target_audience(id).await, 404);
    assert_status(api.get_market(id, None).await, 404);
    api.logout().await?;
    Ok(())
}
