//! Shared real, local-only GURU API journey for native and WASM probes.
use guru_api_client::{ApiClient, ApiError, contracts::*};

pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let client = ApiClient::new(origin)?;
    assert!(
        matches!(
            client.origin().host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]")
        ),
        "Use only a disposable local API"
    );
    assert!(email.ends_with("@example.test"));
    let password = "synthetic-f02-contract-passphrase".to_owned();
    assert_eq!(
        client.me().await.unwrap_err().code(),
        Some("unauthenticated")
    );
    let registered = client
        .register(&RegisterRequest {
            email: email.clone(),
            name: "F02.1 тест".into(),
            password: password.clone(),
        })
        .await?;
    assert_eq!(registered, client.me().await?);
    client.logout().await?;
    assert_eq!(client.me().await.unwrap_err().status(), Some(401));
    let bad = client
        .login(&LoginRequest {
            email: email.clone(),
            password: "incorrect-synthetic-password".into(),
        })
        .await
        .unwrap_err();
    assert_eq!(bad.code(), Some("invalid_credentials"));
    assert_eq!(
        registered,
        client.login(&LoginRequest { email, password }).await?
    );
    assert!(client.list_projects(false).await?.is_empty());
    let gates = client.list_gates().await?;
    assert_eq!(gates.len(), 8);
    assert_eq!(gates[0].slug, GateSlug::StartingPoint);
    assert!(
        gates
            .iter()
            .any(|g| g.slug == GateSlug::Calendar && !g.in_navigation)
    );
    let invalid = client
        .create_project(&CreateProjectRequest { name: " ".into() })
        .await
        .unwrap_err();
    assert_eq!(invalid.status(), Some(422));
    assert_eq!(invalid.details().unwrap()["field"], "name");
    let project = client
        .create_project(&CreateProjectRequest {
            name: "F02.1 · синтетический проект".into(),
        })
        .await?;
    let id = project.id;
    assert_eq!(project, client.get_project(id).await?);
    assert!(
        client
            .list_projects(false)
            .await?
            .iter()
            .any(|p| p.id == id)
    );
    let renamed = client
        .update_project(
            id,
            project.version,
            &UpdateProjectRequest {
                name: Some("F02.1 · переименован".into()),
                ..Default::default()
            },
        )
        .await?;
    let stale = client
        .update_project(
            id,
            project.version,
            &UpdateProjectRequest {
                name: Some("stale".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(stale.status(), Some(409));
    assert_eq!(stale.code(), Some("version_conflict"));
    assert_eq!(
        stale.details().unwrap()["current"]["version"],
        renamed.version
    );
    assert_eq!(client.get_project(id).await?.name, renamed.name);
    let archived = client
        .update_project(
            id,
            renamed.version,
            &UpdateProjectRequest {
                lifecycle_status: Some(ProjectLifecycle::Archived),
                ..Default::default()
            },
        )
        .await?;
    assert!(
        !client
            .list_projects(false)
            .await?
            .iter()
            .any(|p| p.id == id)
    );
    assert!(client.list_projects(true).await?.iter().any(|p| p.id == id));
    client
        .update_project(
            id,
            archived.version,
            &UpdateProjectRequest {
                lifecycle_status: Some(ProjectLifecycle::Active),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(
        client.get_project(Uuid::nil()).await.unwrap_err().status(),
        Some(404)
    );
    let profile = client.get_profile(id).await?;
    let profile = client
        .save_profile(
            id,
            profile.version,
            &SaveProfileRequest {
                niche: Some("подарки".into()),
                geography: Some("Москва".into()),
                website: Some("https://fixture.invalid".into()),
                ..Default::default()
            },
        )
        .await?;
    assert_eq!(profile.niche.as_deref(), Some("подарки"));
    assert_eq!(client.get_profile(id).await?, profile);
    let catalog = client.get_catalog(id).await?;
    assert!(catalog.categories.is_empty() && catalog.products.is_empty());
    let category = client
        .create_category(
            id,
            &CategoryRequest {
                name: "Подарки".into(),
            },
        )
        .await?;
    let category = client
        .rename_category(
            id,
            category.id,
            category.version,
            &CategoryRequest {
                name: "Коллекция".into(),
            },
        )
        .await?;
    let product_body = ProductRequest {
        name: "Коза".into(),
        continuum: Some(Continuum::PureProduct),
        description: None,
        primary_category_id: Some(category.id),
        additional_category_ids: vec![],
    };
    let product = client.create_product(id, &product_body).await?;
    let product = client
        .update_product(
            id,
            product.id,
            product.version,
            &ProductRequest {
                name: "Коза 2027".into(),
                ..product_body
            },
        )
        .await?;
    let catalog = client.get_catalog(id).await?;
    assert_eq!(catalog.categories, vec![category.clone()]);
    assert_eq!(catalog.products, vec![product.clone()]);
    let selection = ProductSelection {
        category_id: Some(category.id),
        product_id: Some(product.id),
        uncategorized: false,
    };
    assert_eq!(
        selection,
        client.save_product_selection(id, &selection).await?
    );
    assert_eq!(selection, client.get_product_selection(id).await?);
    let invalid = client
        .save_product_selection(
            id,
            &ProductSelection {
                uncategorized: true,
                ..selection.clone()
            },
        )
        .await
        .unwrap_err();
    assert_eq!(invalid.status(), Some(422));
    assert_eq!(selection, client.get_product_selection(id).await?);
    let sidebar = client.get_sidebar(id).await?;
    assert!(sidebar.iter().any(|gate| gate.slug == GateSlug::Analytics));
    let list = client.get_unit_economics(id).await?;
    assert_eq!(list.products, 1);
    let economics = client.get_product_unit_economics(id, product.id).await?;
    assert!(!economics.saved);
    let mut model = economics.model.clone();
    model.pricing.actual = "2000".into();
    model.pricing.fees = "12,5".into();
    model.pricing.round = "100".into();
    let updated = client
        .save_product_unit_economics(id, product.id, economics.version, &model)
        .await?;
    assert!(updated.saved && updated.version > economics.version);
    assert_eq!(updated.model.pricing.actual, "2000");
    assert_eq!(updated.model.pricing.fees, "12,5");
    let stale = client
        .save_product_unit_economics(id, product.id, economics.version, &economics.model)
        .await
        .unwrap_err();
    assert_eq!(stale.status(), Some(409));
    assert_eq!(
        client
            .get_product_unit_economics(id, product.id)
            .await?
            .model,
        updated.model
    );
    client.delete_product(id, product.id).await?;
    client.delete_category(id, category.id).await?;
    let catalog = client.get_catalog(id).await?;
    assert!(catalog.categories.is_empty() && catalog.products.is_empty());
    assert_eq!(
        client
            .get_product_unit_economics(id, product.id)
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );
    client.logout().await?;
    client.logout().await?;
    assert_eq!(client.me().await.unwrap_err().status(), Some(401));
    Ok(())
}
