//! Real typed Gate 1 company and product demand journey.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::json;

fn assert_field(error: ApiError, field: &str) {
    assert_eq!(error.status(), Some(422), "{error:?}");
    assert_eq!(error.details().unwrap()["field"], field);
}

fn observation(key: &str, count: u64) -> FrequencyObservation {
    serde_json::from_value(json!({
        "source": "wordstat",
        "phrase_key": key,
        "count": count,
        "region": "Москва",
        "period_start": "2026-11-01",
        "period_end": "2026-11-30",
        "query_type": "фраза без операторов",
        "received_on": "2026-12-01",
    }))
    .unwrap()
}

fn rows(cells: &[&[&str]]) -> Vec<Vec<String>> {
    cells
        .iter()
        .map(|row| row.iter().map(|cell| (*cell).to_owned()).collect())
        .collect()
}

fn phrase<'a>(demand: &'a ProductDemand, key: &str) -> Option<&'a ProductDemandPhrase> {
    demand.phrases.iter().find(|phrase| phrase.key == key)
}

/// Fixture only: «Карточка товара» belongs to the untyped G01B site audit, so the
/// page the card candidates read is created by one plain request.
async fn seed_product_card_page(
    api: &ApiClient,
    email: &str,
    password: &str,
    project: Uuid,
    product: Uuid,
) {
    let mut url = api.origin().clone();
    url.set_path(&format!(
        "/api/projects/{project}/site-audit/product-pages/{product}"
    ));
    #[cfg(not(target_arch = "wasm32"))]
    let request = {
        let client = reqwest::Client::builder()
            .cookie_store(true)
            .build()
            .unwrap();
        let mut login = api.origin().clone();
        login.set_path("/api/auth/login");
        let response = client
            .post(login)
            .header("content-type", "application/json")
            .body(json!({ "email": email, "password": password }).to_string())
            .send()
            .await
            .expect("fixture login");
        assert!(response.status().is_success(), "fixture login");
        client.post(url)
    };
    #[cfg(target_arch = "wasm32")]
    let request = {
        let _ = (email, password);
        reqwest::Client::new().post(url).fetch_credentials_include()
    };
    let response = request.send().await.expect("fixture product page");
    assert_eq!(response.status().as_u16(), 200, "fixture product page");
    // Read the body: a dropped browser response aborts its fetch.
    response.bytes().await.expect("fixture product page body");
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
        name: "Synthetic G01 demand".into(),
    })
    .await?;
    let id = api
        .create_project(&CreateProjectRequest {
            name: "Synthetic G01 demand".into(),
        })
        .await?
        .id;
    let product = |name: &str, continuum: Option<Continuum>| ProductRequest {
        name: name.into(),
        description: None,
        continuum,
        primary_category_id: None,
        additional_category_ids: vec![],
    };
    let a = api
        .create_product(id, &product("Эфиопия", Some(Continuum::PureProduct)))
        .await?
        .id;
    let b = api.create_product(id, &product("Бразилия", None)).await?.id;

    // «Спрос · Компания».
    let empty = api.get_company_demand(id).await?;
    assert!(empty.rows.is_empty());
    assert!(empty.last_import.is_none());
    assert_eq!(empty.totals.len(), 6);
    let demand = api
        .add_company_demand_keyword(
            id,
            &DemandKeywordInput {
                value: "кофе в зернах".into(),
            },
        )
        .await?;
    assert_eq!(demand.rows.len(), 1);
    let beans = demand.rows[0].key.clone();
    assert_eq!(beans, "кофе в зернах");
    assert_eq!(demand.rows[0].values, vec![String::new(); 6]);
    assert_field(
        api.add_company_demand_keyword(
            id,
            &DemandKeywordInput {
                value: " Кофе  в зернах ".into(),
            },
        )
        .await
        .unwrap_err(),
        "value",
    );
    let demand = api
        .add_company_demand_keyword(
            id,
            &DemandKeywordInput {
                value: "купить кофе".into(),
            },
        )
        .await?;
    assert_eq!(demand.rows.len(), 2);
    let confirmed = api.get_keywords(id).await?;
    assert_eq!(confirmed.keywords.len(), 2);
    assert!(confirmed.keywords.iter().all(|k| k.status == "confirmed"));

    let demand = api
        .set_company_demand_metric(
            id,
            &DemandMetricInput {
                key: beans.clone(),
                metric: Metric::Vol,
                value: "1 200".into(),
            },
        )
        .await?;
    let row = demand.rows.iter().find(|row| row.key == beans).unwrap();
    assert_eq!(row.values[0], "1 200");
    assert_field(
        api.set_company_demand_metric(
            id,
            &DemandMetricInput {
                key: "чай".into(),
                metric: Metric::Bid,
                value: "5".into(),
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    let demand = api
        .set_company_wordstat(
            id,
            &WordstatInput {
                key: beans.clone(),
                observation: Some(observation(&beans, 1200)),
            },
        )
        .await?;
    let row = demand.rows.iter().find(|row| row.key == beans).unwrap();
    let frequency = row.frequency.as_ref().unwrap();
    assert_eq!(frequency.observation, observation(&beans, 1200));
    assert_field(
        api.set_company_wordstat(
            id,
            &WordstatInput {
                key: beans.clone(),
                observation: Some(observation("купить кофе", 10)),
            },
        )
        .await
        .unwrap_err(),
        "observation",
    );
    let demand = api
        .set_company_wordstat(
            id,
            &WordstatInput {
                key: beans.clone(),
                observation: None,
            },
        )
        .await?;
    assert!(
        demand
            .rows
            .iter()
            .find(|row| row.key == beans)
            .unwrap()
            .frequency
            .is_none()
    );

    let demand = api
        .import_company_demand(
            id,
            &DemandImportInput {
                file_name: " wordstat.csv ".into(),
                rows: rows(&[
                    &["Фраза", "Показов/мес"],
                    &["Купить кофе", "300"],
                    &["чай", "50"],
                    &["Итого", "350"],
                ]),
            },
        )
        .await?;
    let import = demand.last_import.as_ref().unwrap();
    assert_eq!(import.file_name, "wordstat.csv");
    assert_eq!(import.applied, 1);
    assert_eq!(import.unmatched.len(), 1);
    assert_eq!(import.unmatched[0].phrase, "чай");
    assert_eq!(import.unmatched[0].reason, SkipReason::NotInList);
    let bought = demand
        .rows
        .iter()
        .find(|row| row.key == "купить кофе")
        .unwrap();
    assert_eq!(bought.values[0], "300");
    assert_eq!(
        demand
            .rows
            .iter()
            .find(|row| row.key == beans)
            .unwrap()
            .values[0],
        "1 200"
    );
    assert_field(
        api.import_company_demand(
            id,
            &DemandImportInput {
                file_name: "empty.csv".into(),
                rows: rows(&[&["", ""]]),
            },
        )
        .await
        .unwrap_err(),
        "rows",
    );
    let demand = api
        .remove_company_demand_keyword(
            id,
            &DemandRemoveInput {
                key: "купить кофе".into(),
            },
        )
        .await?;
    assert_eq!(demand.rows.len(), 1);
    assert_eq!(
        api.remove_company_demand_keyword(
            id,
            &DemandRemoveInput {
                key: "купить кофе".into(),
            },
        )
        .await
        .unwrap_err()
        .status(),
        Some(404)
    );

    // «Семантика и спрос · Продукт»: JTBD №1 and an additional JTBD.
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
    let extra = api.create_jtbd(id, a).await?.id;
    let extra_bucket = format!("additional:{extra}");
    let gate0 = api.add_product_keyword(id, a).await?;
    let gate0 = api
        .update_keyword(
            id,
            gate0.id,
            gate0.version,
            &KeywordRequest {
                value: "зерно сидамо".into(),
            },
        )
        .await?;
    api.confirm_keyword(id, gate0.id).await?;

    let demand = api.get_product_demand(id, a).await?;
    assert_eq!(demand.product_id, a);
    assert_eq!(demand.name, "Эфиопия");
    assert_eq!(demand.jtbd.len(), 2);
    assert_eq!(demand.jtbd[0].id, primary.id);
    assert_eq!(demand.jtbd[0].number, 1);
    let sidamo = phrase(&demand, "зерно сидамо").unwrap();
    assert_eq!(sidamo.sources, vec![ProductDemandSource::Gate0]);
    assert!(!sidamo.stored);
    let card = demand.card.as_ref().unwrap();
    assert!(!card.can_generate);
    assert_eq!(card.total, 0);
    assert_eq!(demand.page_target, None);
    assert_eq!(demand.page_blocked, Some(ProductDemandPageBlocked::NoPage));
    assert_eq!(
        api.get_product_demand(id, b).await?.page_blocked,
        Some(ProductDemandPageBlocked::NoType)
    );
    assert_eq!(
        api.add_card_candidate(id, a).await.unwrap_err().status(),
        Some(404)
    );
    assert_eq!(
        api.generate_card_candidates(id, a)
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );

    let demand = api
        .add_product_demand_phrase(
            id,
            a,
            &ProductDemandPhraseInput {
                value: "эфиопия сидамо купить".into(),
            },
        )
        .await?;
    assert!(phrase(&demand, "эфиопия сидамо купить").unwrap().stored);
    assert_field(
        api.add_product_demand_phrase(
            id,
            a,
            &ProductDemandPhraseInput {
                value: "Эфиопия сидамо купить".into(),
            },
        )
        .await
        .unwrap_err(),
        "value",
    );
    let demand = api
        .rename_product_demand_phrase(
            id,
            a,
            &ProductDemandRenameInput {
                key: "эфиопия сидамо купить".into(),
                value: "Кофе сидамо купить".into(),
            },
        )
        .await?;
    assert!(phrase(&demand, "эфиопия сидамо купить").is_none());
    let bought = phrase(&demand, "кофе сидамо купить").unwrap();
    assert_eq!(bought.phrase, "Кофе сидамо купить");
    assert_field(
        api.rename_product_demand_phrase(
            id,
            a,
            &ProductDemandRenameInput {
                key: "кофе сидамо купить".into(),
                value: "  ".into(),
            },
        )
        .await
        .unwrap_err(),
        "value",
    );

    let demand = api
        .set_product_demand_metric(
            id,
            a,
            &ProductDemandMetricInput {
                key: "зерно сидамо".into(),
                metric: Metric::Bid,
                value: "15".into(),
            },
        )
        .await?;
    let sidamo = phrase(&demand, "зерно сидамо").unwrap();
    assert!(sidamo.stored);
    assert_eq!(sidamo.values[4], "15");
    let demand = api
        .set_product_wordstat(
            id,
            a,
            &WordstatInput {
                key: "зерно сидамо".into(),
                observation: Some(observation("зерно сидамо", 700)),
            },
        )
        .await?;
    assert_eq!(
        phrase(&demand, "зерно сидамо")
            .unwrap()
            .frequency
            .as_ref()
            .unwrap()
            .observation
            .count,
        700
    );
    let demand = api
        .set_product_demand_relevance(
            id,
            a,
            &ProductDemandRelevanceInput {
                key: "зерно сидамо".into(),
                relevance: Some(Relevance::High),
                not_relevant: false,
            },
        )
        .await?;
    assert_eq!(
        phrase(&demand, "зерно сидамо").unwrap().relevance,
        Some(Relevance::High)
    );
    let demand = api
        .set_product_demand_relevance(
            id,
            a,
            &ProductDemandRelevanceInput {
                key: "зерно сидамо".into(),
                relevance: None,
                not_relevant: true,
            },
        )
        .await?;
    let sidamo = phrase(&demand, "зерно сидамо").unwrap();
    assert!(sidamo.not_relevant);
    assert_eq!(sidamo.relevance, Some(Relevance::High));
    let demand = api
        .set_product_demand_not_relevant(
            id,
            a,
            &ProductDemandNotRelevantInput {
                key: "Зерно сидамо".into(),
                not_relevant: false,
            },
        )
        .await?;
    assert!(!phrase(&demand, "зерно сидамо").unwrap().not_relevant);
    assert_field(
        api.set_product_demand_not_relevant(
            id,
            a,
            &ProductDemandNotRelevantInput {
                key: "чай".into(),
                not_relevant: true,
            },
        )
        .await
        .unwrap_err(),
        "key",
    );

    let demand = api
        .set_product_demand_assignment(
            id,
            a,
            &ProductDemandAssignmentInput {
                key: "кофе сидамо купить".into(),
                bucket: Some(extra_bucket.clone()),
            },
        )
        .await?;
    assert_eq!(
        phrase(&demand, "кофе сидамо купить").unwrap().bucket,
        extra_bucket
    );
    assert_eq!(demand.counts.get(&extra_bucket), Some(&1));
    for bucket in ["elsewhere".to_owned(), format!("additional:{b}")] {
        assert_field(
            api.set_product_demand_assignment(
                id,
                a,
                &ProductDemandAssignmentInput {
                    key: "кофе сидамо купить".into(),
                    bucket: Some(bucket),
                },
            )
            .await
            .unwrap_err(),
            "bucket",
        );
    }
    let demand = api
        .set_product_demand_assignment(
            id,
            a,
            &ProductDemandAssignmentInput {
                key: "зерно сидамо".into(),
                bucket: Some("company".into()),
            },
        )
        .await?;
    assert_eq!(phrase(&demand, "зерно сидамо").unwrap().bucket, "company");
    let company = api.get_company_demand(id).await?;
    let moved = company
        .rows
        .iter()
        .find(|row| row.key == "зерно сидамо")
        .unwrap();
    assert_eq!(moved.values[4], "15");
    let demand = api
        .set_product_demand_assignment(
            id,
            a,
            &ProductDemandAssignmentInput {
                key: "зерно сидамо".into(),
                bucket: None,
            },
        )
        .await?;
    assert_ne!(phrase(&demand, "зерно сидамо").unwrap().bucket, "company");
    assert_field(
        api.add_product_demand_phrase_to_page(
            id,
            a,
            &ProductDemandKeyInput {
                key: "кофе сидамо купить".into(),
            },
        )
        .await
        .unwrap_err(),
        "key",
    );

    let demand = api
        .import_product_demand(
            id,
            a,
            &ProductDemandImportInput {
                file_name: "direct.csv".into(),
                rows: rows(&[
                    &["Фраза", "Показов/мес"],
                    &["зерно сидамо", "900"],
                    &["сидамо свежая обжарка", "40"],
                ]),
                filter: Some(extra_bucket.clone()),
            },
        )
        .await?;
    let import = demand.last_import.as_ref().unwrap();
    assert_eq!(import.file_name, "direct.csv");
    assert_eq!(import.matched, 1);
    assert_eq!(import.created, 1);
    assert_eq!(phrase(&demand, "зерно сидамо").unwrap().values[0], "900");
    let fresh = phrase(&demand, "сидамо свежая обжарка").unwrap();
    assert!(fresh.new_from_import);
    assert_eq!(fresh.bucket, extra_bucket);
    assert_field(
        api.import_product_demand(
            id,
            a,
            &ProductDemandImportInput {
                file_name: "empty.csv".into(),
                rows: vec![],
                filter: None,
            },
        )
        .await
        .unwrap_err(),
        "rows",
    );

    // «Карточка товара» enables card candidates and «→ На страницу».
    let description = api.get_product_description(id, a).await?;
    api.approve_product_description(
        id,
        a,
        description.version,
        &ProductDescriptionRequest {
            text: "Свежеобжаренное зерно сидамо с ягодной кислинкой".into(),
        },
    )
    .await?;
    seed_product_card_page(&api, &email, password, id, a).await;
    let demand = api.get_product_demand(id, a).await?;
    assert_eq!(demand.page_target, Some(ProductDemandSource::ProductPage));
    assert_eq!(demand.page_blocked, None);
    let card = demand.card.as_ref().unwrap();
    assert!(card.can_generate);
    assert_eq!(card.total, 0);
    let demand = api.generate_card_candidates(id, a).await?;
    let card = demand.card.as_ref().unwrap();
    assert!(card.total > 0);
    assert_eq!(card.last_generation_added, i32::try_from(card.total).ok());
    assert!(card.keywords.iter().all(|k| k.source == "generated"));
    assert_eq!(card.rows.len(), card.keywords.len());
    let generated = card.total;
    let manual = api.add_card_candidate(id, a).await?;
    assert_eq!(manual.source, "manual");
    assert_eq!(manual.status, "confirmed");
    assert_eq!(manual.value, "");
    let demand = api
        .import_card_candidates(
            id,
            a,
            &ProductCardImportInput {
                mode: ImportMode::Add,
                rows: rows(&[
                    &["phrase", "source", "status"],
                    &["сидамо в подарок", "manual", "confirmed"],
                    &["кофе для турки", "imported", "draft"],
                    &["зерно сидамо", "manual", "confirmed"],
                ]),
            },
        )
        .await?;
    let card = demand.card.as_ref().unwrap();
    let gift = card
        .keywords
        .iter()
        .find(|k| k.value == "сидамо в подарок")
        .unwrap();
    assert_eq!(
        (gift.source.as_str(), gift.status.as_str()),
        ("manual", "confirmed")
    );
    assert!(card.keywords.iter().all(|k| k.value != "зерно сидамо"));
    assert!(card.total >= generated + 2);
    let gift = phrase(&demand, "сидамо в подарок").unwrap();
    assert!(gift.sources.contains(&ProductDemandSource::Card));
    assert_field(
        api.import_card_candidates(
            id,
            a,
            &ProductCardImportInput {
                mode: ImportMode::Replace,
                rows: rows(&[&[""]]),
            },
        )
        .await
        .unwrap_err(),
        "rows",
    );

    let demand = api
        .add_product_demand_phrase_to_page(
            id,
            a,
            &ProductDemandKeyInput {
                key: "кофе сидамо купить".into(),
            },
        )
        .await?;
    let bought = phrase(&demand, "кофе сидамо купить").unwrap();
    assert!(bought.on_page);
    assert!(bought.sources.contains(&ProductDemandSource::ProductPage));
    let demand = api
        .remove_product_demand_phrase_from_page(
            id,
            a,
            &ProductDemandKeyInput {
                key: "кофе сидамо купить".into(),
            },
        )
        .await?;
    let bought = phrase(&demand, "кофе сидамо купить").unwrap();
    assert!(!bought.on_page);
    assert!(bought.stored);
    let demand = api
        .move_product_demand_phrase_to_candidates(
            id,
            a,
            &ProductDemandKeyInput {
                key: "кофе сидамо купить".into(),
            },
        )
        .await?;
    assert!(phrase(&demand, "кофе сидамо купить").is_none());
    let card = demand.card.as_ref().unwrap();
    let parked = card
        .keywords
        .iter()
        .position(|k| k.value == "Кофе сидамо купить")
        .unwrap();
    assert_eq!(card.keywords[parked].status, "draft");
    assert_eq!(card.rows[parked].origin, "analysis");
    let demand = api
        .set_product_demand_metric(
            id,
            a,
            &ProductDemandMetricInput {
                key: "кофе сидамо купить".into(),
                metric: Metric::QueryCount,
                value: "12".into(),
            },
        )
        .await?;
    let card = demand.card.as_ref().unwrap();
    let row = card
        .rows
        .iter()
        .find(|row| row.key == "кофе сидамо купить")
        .unwrap();
    assert_eq!(row.values[1], "12");
    assert_field(
        api.move_product_demand_phrase_to_candidates(
            id,
            a,
            &ProductDemandKeyInput {
                key: "кофе сидамо купить".into(),
            },
        )
        .await
        .unwrap_err(),
        "key",
    );
    assert_eq!(
        api.get_product_demand(id, Uuid::from_u128(1))
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );

    api.logout().await?;
    assert_eq!(
        api.get_company_demand(id).await.unwrap_err().status(),
        Some(401)
    );
    api.register(&RegisterRequest {
        email: format!("other-{email}"),
        password: password.into(),
        name: "Other synthetic G01 demand".into(),
    })
    .await?;
    assert_eq!(
        api.get_company_demand(id).await.unwrap_err().status(),
        Some(404)
    );
    assert_eq!(
        api.get_product_demand(id, a).await.unwrap_err().status(),
        Some(404)
    );
    api.logout().await?;
    Ok(())
}
