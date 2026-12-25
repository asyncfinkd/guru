//! Real typed Gate 6 journey: the task journal and its CSV, the report sections
//! and the baseline of the company and a product, the report CSV, a stored site
//! image and the health probes.
use guru_api_client::{ApiClient, ApiError, FileResponse, contracts::*};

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

/// The rows of a CSV answer, whose BOM keeps Cyrillic readable in Excel.
#[track_caller]
fn csv(file: FileResponse) -> Vec<String> {
    assert_eq!(
        file.content_type.as_deref(),
        Some("text/csv; charset=utf-8")
    );
    let text = String::from_utf8(file.bytes).unwrap();
    let text = text.strip_prefix('\u{feff}').expect("a BOM");
    text.lines().map(Into::into).collect()
}

async fn register(api: &ApiClient, email: &str) -> Result<(), ApiError> {
    api.register(&RegisterRequest {
        email: email.into(),
        // Derived from the unique synthetic email at run time, not a literal.
        password: format!("passphrase-{email}"),
        name: "Synthetic G06 reports".into(),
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
    // Both answer without a session.
    api.healthz().await?;
    api.readyz().await?;
    register(&api, &email).await?;
    let project = CreateProjectRequest {
        name: "Кофейня".into(),
    };
    let id = api.create_project(&project).await?.id;
    let product = ProductRequest {
        name: "Эфиопия".into(),
        description: None,
        continuum: Some(Continuum::PureProduct),
        primary_category_id: None,
        additional_category_ids: vec![],
    };
    let product = api.create_product(id, &product).await?.id;

    let report = api.get_project_report(id, None).await?;
    let kinds: Vec<_> = report.history.iter().map(|event| event.kind).collect();
    assert_eq!(kinds, [ReportEventKind::ProjectCreated]);
    assert_eq!(
        report.history[0].source.kind,
        ReportEventSourceKind::Passport
    );
    // The server leaves both lists out while they are empty.
    assert!(report.page_facts.is_empty() && report.campaign_comparisons.is_empty());
    assert!(report.calendar.is_empty() && report.initial_goal.is_none());

    let task = journal(&api, id).await?;
    baseline(&api, id, product).await?;
    history(&api, id, product, task).await?;

    // A change is linked to a campaign forecast; none can exist without a plan.
    let link = LinkForecastChange {
        product_id: None,
        forecast_id: id,
        iteration_id: id,
    };
    assert_status(api.link_forecast_change(id, &link).await, 404);

    let read = image(&api, id, "1.gif").await?;
    let stored = api.get_site_image(id, read).await?;
    // The type of the uploaded file, whatever OpenAPI names.
    assert_eq!(stored.content_type.as_deref(), Some("image/gif"));
    assert_eq!(stored.bytes, GIF);
    assert_status(api.get_site_image(id, product).await, 404);
    // A browser answers an image it has read from its cache, for any account.
    let unread = image(&api, id, "2.gif").await?;

    api.logout().await?;
    assert_status(api.get_project_report(id, None).await, 401);
    assert_status(api.export_journal_csv(id).await, 401);
    register(&api, &format!("other-{email}")).await?;
    for scope in [None, Some(product)] {
        assert_status(api.get_project_report(id, scope).await, 404);
        assert_status(api.export_report_csv(id, scope).await, 404);
        assert_status(api.get_report_baseline(id, scope).await, 404);
        assert_status(api.capture_report_baseline(id, scope).await, 404);
    }
    assert_status(api.link_forecast_change(id, &link).await, 404);
    assert_status(
        field(&api, id, task, JournalField::Task, "Чужая").await,
        404,
    );
    assert_status(status(&api, id, task, JournalStatus::Ready).await, 404);
    assert_status(position(&api, id, task, task, true).await, 404);
    assert_status(api.delete_journal_task(id, task).await, 404);
    assert_status(api.export_journal_csv(id).await, 404);
    assert_status(api.get_site_image(id, unread).await, 404);
    Ok(())
}

const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x00\x00\x00;";

async fn image(api: &ApiClient, id: Uuid, name: &str) -> Result<Uuid, ApiError> {
    let value = api.upload_site_image(id, name, GIF.to_vec()).await?.value;
    let image = value
        .strip_prefix(&format!("/api/projects/{id}/site-images/"))
        .and_then(|rest| rest.strip_suffix(&format!("#{name}")))
        .unwrap();
    Ok(Uuid::parse_str(image).unwrap())
}

async fn add(
    api: &ApiClient,
    id: Uuid,
    section: JournalSection,
    task: &str,
) -> Result<Uuid, ApiError> {
    let body = JournalTaskInput {
        section,
        task: task.into(),
    };
    Ok(api.add_journal_task(id, &body).await?.id)
}

async fn field(
    api: &ApiClient,
    id: Uuid,
    task: Uuid,
    field: JournalField,
    value: &str,
) -> Result<Journal, ApiError> {
    let value = value.into();
    let body = JournalFieldInput { field, value };
    api.set_journal_field(id, task, &body).await
}

async fn status(
    api: &ApiClient,
    id: Uuid,
    task: Uuid,
    status: JournalStatus,
) -> Result<Journal, ApiError> {
    let body = JournalStatusInput { status };
    api.set_journal_status(id, task, &body).await
}

async fn position(
    api: &ApiClient,
    id: Uuid,
    task: Uuid,
    target: Uuid,
    after: bool,
) -> Result<Journal, ApiError> {
    let body = JournalPositionInput { target, after };
    api.move_journal_task(id, task, &body).await
}

/// The tasks a section shows, in its order.
fn rows(journal: &Journal, section: JournalSection) -> Vec<Uuid> {
    let shown = journal.sections.iter().find(|row| row.section == section);
    shown.unwrap().tasks.iter().map(|task| task.id).collect()
}

/// Leaves one completed task, which is returned.
async fn journal(api: &ApiClient, id: Uuid) -> Result<Uuid, ApiError> {
    use JournalSection::{Done, New, Regular, Work};
    let first = add(api, id, New, "Запустить рекламу").await?;
    let second = add(api, id, New, "Проверить сайт").await?;
    let daily = add(api, id, Regular, "").await?;
    assert_eq!(rows(&api.get_journal(id).await?, New), [second, first]);

    let moved = position(api, id, second, first, true).await?;
    assert_eq!(rows(&moved, New), [first, second]);
    let moved = position(api, id, second, first, false).await?;
    assert_eq!(rows(&moved, New), [second, first]);
    assert_field(position(api, id, second, daily, true).await, "target");
    assert_status(position(api, id, second, id, true).await, 404);

    field(api, id, daily, JournalField::Task, "=Отчёт; дня").await?;
    field(api, id, daily, JournalField::Result, "Готов «файл»").await?;
    let dated = field(api, id, second, JournalField::Date, "2026-12-31").await?;
    assert_eq!(dated.sections[0].tasks[0].date, "2026-12-31");
    let wrong = field(api, id, second, JournalField::Date, "31.12.2026").await;
    assert_field(wrong, "value");
    let long = field(api, id, second, JournalField::Task, &"я".repeat(2001)).await;
    assert_field(long, "value");
    assert_status(field(api, id, id, JournalField::Task, "").await, 404);

    let work = status(api, id, second, JournalStatus::InProgress).await?;
    assert_eq!(rows(&work, Work), [second]);
    let done = status(api, id, first, JournalStatus::Ready).await?;
    assert_eq!(rows(&done, Done), [first]);
    assert_eq!((done.stats.total, done.stats.percent), (2, 50));
    // A completed daily task leaves a record and is due again tomorrow.
    let done = status(api, id, daily, JournalStatus::Ready).await?;
    assert!(rows(&done, Regular).is_empty());
    let record = rows(&done, Done)[0];
    assert_ne!(record, daily);
    assert_eq!(api.get_journal(id).await?, done);
    assert_status(status(api, id, id, JournalStatus::Ready).await, 404);

    let lines = csv(api.export_journal_csv(id).await?);
    assert_eq!(lines[0], "Название,Срок,Статус,Результат");
    assert_eq!(lines.len(), 1 + done.export.len());
    let quoted = format!("\"'=Отчёт; дня\",{},Готово,Готов «файл»", done.today);
    assert!(lines.contains(&quoted), "{lines:?}");

    for task in [second, daily, record] {
        api.delete_journal_task(id, task).await?;
    }
    let left = api.get_journal(id).await?;
    assert_eq!(rows(&left, Done), [first]);
    assert_eq!(left.export.len(), 1);
    assert_status(api.delete_journal_task(id, second).await, 404);
    Ok(first)
}

/// A company goal and a product goal, each kept by its own checkpoint.
async fn baseline(api: &ApiClient, id: Uuid, product: Uuid) -> Result<(), ApiError> {
    for scope in [None, Some(product)] {
        let empty = api.get_report_baseline(id, scope).await?;
        assert!(empty.checkpoints.is_empty() && empty.goal_period.is_none());
        assert_eq!(empty.goal.source.state, ReportSourceState::Unset);
    }
    let goal = GoalRequest {
        description: Some("155 заявок".into()),
        metric: Some(GoalMetric::Leads),
        target_value: Some("155".into()),
        deadline: Some("2027-03-31".parse().unwrap()),
        ..Default::default()
    };
    api.create_goal(id, &goal).await?;
    let goal = ProductGoalRequest {
        metric: Some(ProductGoalMetric::Leads),
        start: Some("2027-01-01".parse().unwrap()),
        end: Some("2027-01-31".parse().unwrap()),
        target: Some("40".into()),
        budget: Some("5000".into()),
        description: Some("Заявка с сайта".into()),
        ..Default::default()
    };
    api.save_product_goal(id, product, 0, &goal).await?;
    for (scope, name, description, target) in [
        (None, "Кофейня", "155 заявок", "155"),
        (Some(product), "Эфиопия", "Заявка с сайта", "40"),
    ] {
        let read = api.get_report_baseline(id, scope).await?;
        // A checkpoint of the other scope is not this one's.
        assert!(read.checkpoints.is_empty());
        assert_eq!(read.goal.description.as_deref(), Some(description));
        assert_eq!(read.goal.target.as_deref(), Some(target));
        assert_eq!(read.goal.source.state, ReportSourceState::Goal);
        assert!(read.goal_period.is_some());

        let saved = api.capture_report_baseline(id, scope).await?;
        assert_eq!(saved.outcome, ReportCaptureOutcome::Recorded);
        let checkpoint = &saved.baseline.checkpoints[0];
        assert_eq!(checkpoint.name, name);
        assert_eq!(checkpoint.goal.description.as_deref(), Some(description));
        assert!(!checkpoint.readiness.is_empty());
        let again = api.capture_report_baseline(id, scope).await?;
        assert_eq!(again.outcome, ReportCaptureOutcome::Unchanged);
        assert_eq!(again.baseline, saved.baseline);
        assert_eq!(api.get_report_baseline(id, scope).await?, saved.baseline);
    }
    Ok(())
}

async fn history(api: &ApiClient, id: Uuid, product: Uuid, task: Uuid) -> Result<(), ApiError> {
    let report = api.get_project_report(id, None).await?;
    let moved = report
        .history
        .iter()
        .find(|event| event.kind == ReportEventKind::TaskStatus && event.source.id == Some(task))
        .unwrap();
    assert_eq!(moved.subject, "Запустить рекламу");
    assert_eq!(moved.source.section, Some(JournalSection::Done));
    let after = moved.after.as_ref().unwrap();
    assert_eq!(
        (after.kind, after.value.as_str()),
        (ReportValueKind::TaskStatus, "ready")
    );
    // A deleted task keeps its events without a source.
    let lost = |event: &ReportHistoryEvent| event.source.kind == ReportEventSourceKind::Unavailable;
    assert!(report.history.iter().any(lost));
    assert_eq!(report.initial_goal.unwrap().description, "155 заявок");
    assert_eq!((report.journal.tasks, report.journal.done), (1, 1));

    let goods = api.get_project_report(id, Some(product)).await?;
    let kinds: Vec<_> = goods.history.iter().map(|event| event.kind).collect();
    assert_eq!(kinds, [ReportEventKind::Checkpoint]);
    assert_eq!(goods.initial_goal.unwrap().description, "Заявка с сайта");
    // The journal belongs to the company.
    assert_eq!(goods.journal.tasks, 0);

    for (scope, export, area) in [
        (None, report.export, "Сведения,Область,Компания"),
        (Some(product), goods.export, "Сведения,Область,Эфиопия"),
    ] {
        let lines = csv(api.export_report_csv(id, scope).await?);
        assert_eq!(lines[1], "Сведения,Проект,Кофейня");
        assert_eq!(lines[2], area);
        assert_eq!(lines.len(), export.len());
    }
    Ok(())
}
