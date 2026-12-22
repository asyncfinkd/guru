//! Verify the selected G01C and F05.2 contracts against a populated local API.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Fixture {
    email: String,
    password: String,
    project: Uuid,
    product: Uuid,
    control: Uuid,
    segment: Uuid,
    campaign: Uuid,
    report: Uuid,
}

pub async fn exercise(
    origin: &str,
    fixture: Fixture,
    attachment_headers: bool,
) -> Result<(), ApiError> {
    let client = ApiClient::new(origin)?;
    assert!(matches!(
        client.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    assert!(fixture.email.ends_with("@example.test"));
    let project = fixture.project;
    let product = fixture.product;
    assert_eq!(
        client.get_journal(project).await.unwrap_err().status(),
        Some(401)
    );
    client
        .login(&LoginRequest {
            email: fixture.email,
            password: fixture.password,
        })
        .await?;

    let foundation = client.get_product_foundation(project, product).await?;
    assert_eq!(foundation.product_name, "Fixture gift");
    assert_eq!(foundation.landing.value, "https://fixture.invalid/gift");
    assert_eq!(
        client
            .get_product_foundation(project, fixture.control)
            .await?
            .product_name,
        "Control gift"
    );
    assert_eq!(
        client
            .get_product_foundation(project, Uuid::nil())
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );

    let lifecycle = client.get_lifecycle(project, Some(product)).await?;
    assert_eq!(lifecycle.entries.len(), 1);
    let entry = &lifecycle.entries[0];
    assert_eq!(entry.version, 1);
    assert_eq!(entry.research.segment_id, fixture.segment);
    assert_eq!(entry.research.trigger, "Holiday");
    assert_eq!(entry.forecast.as_ref().unwrap().expected_revenue, "2000");
    assert_eq!(
        entry
            .forecast
            .as_ref()
            .unwrap()
            .expected_contribution
            .as_deref(),
        Some("650")
    );
    assert!(entry.measurements.iter().any(|m| m.linked_customers == 1));
    assert!(
        client
            .get_lifecycle(project, None)
            .await?
            .entries
            .is_empty()
    );
    assert!(
        client
            .get_lifecycle(project, Some(fixture.control))
            .await?
            .entries
            .is_empty()
    );

    let business = client.get_business(project, Some(product), None).await?;
    assert_eq!(business.len(), 1);
    let period = &business[0].period;
    assert_eq!(period.context.product_id, Some(product));
    assert_eq!(period.context.target.campaign_id, fixture.campaign);
    assert_eq!(period.context.target.report_id, fixture.report);
    assert_eq!(
        period.context.target.placement,
        EvaluationTool::YandexSearch
    );
    assert_eq!(period.context.target.page_key, format!("product:{product}"));
    assert_eq!(period.context.currency, "RUB");
    let canonical_json = serde_json::to_value(&business[0]).unwrap();
    assert!(canonical_json.get("period").is_none());
    assert!(canonical_json.get("report_source").is_none());
    assert_eq!(
        canonical_json["context"]["target"]["report_id"],
        fixture.report.to_string()
    );
    assert_eq!(period.records.len(), 1);
    let lead = &period.records[0].lead;
    assert_eq!(lead.lead_id, "SYNTHETIC-ECO-LEAD");
    assert_eq!(lead.record_kind, BusinessRecordKind::Lead);
    assert_eq!(lead.qualification, Qualification::Qualified);
    assert_eq!(lead.orders[0].payments[0].amount, "1500");
    assert_eq!(lead.orders[0].items[0].product_id, product);
    assert_eq!(
        period.sold_products[&product].received.as_deref(),
        Some("1500")
    );
    let economics = period.economics.as_ref().unwrap();
    assert_eq!(economics.conversion.ratio.as_deref(), Some("1"));
    assert_eq!(economics.allowed_cpl.as_deref(), Some("800"));
    assert_eq!(economics.source.as_ref().unwrap().model_version, 1);
    assert!(
        economics.approved_plan.is_none(),
        "fixture has no approved campaign plan"
    );
    assert_eq!(
        client
            .get_business(project, Some(product), Some(false))
            .await?,
        business
    );
    assert!(
        client
            .get_business(project, None, None)
            .await?
            .iter()
            .any(|v| v.period.context.target.report_id == fixture.report)
    );
    assert!(
        client
            .get_business(project, Some(fixture.control), None)
            .await?
            .is_empty()
    );
    let variants = client
        .get_business(project, Some(product), Some(true))
        .await?;
    let variant = variants
        .iter()
        .find(|row| row.period.context.target.report_id == fixture.report)
        .unwrap();
    assert!(variant.report_source.is_some());
    assert!(variant.report_status.is_some());

    let created = client
        .add_journal_task(
            project,
            &JournalTaskInput {
                section: JournalSection::New,
                task: "Synthetic quick task".into(),
            },
        )
        .await?;
    assert!(
        created
            .journal
            .sections
            .iter()
            .flat_map(|section| &section.tasks)
            .any(|task| task.id == created.id && task.task == "Synthetic quick task")
    );
    let journal = client.get_journal(project).await?;
    assert_eq!(journal, created.journal);

    let gate = client.export_gate(project, GateSlug::Analytics).await?;
    assert_eq!(gate.data.project.id, project);
    assert_eq!(gate.data.gate.slug, GateSlug::Analytics);
    assert_eq!(gate.data.format, "guru-gate-export-v1");
    assert!(gate.bytes.starts_with(b"{\n  "));
    assert_eq!(
        serde_json::from_slice::<ExportGateFile>(&gate.bytes).unwrap(),
        gate.data
    );
    let all = client.export_project(project).await?;
    assert_eq!(all.data.project.id, project);
    assert_eq!(all.data.format, "guru-project-export-v1");
    assert_eq!(all.data.gate_count as usize, all.data.gates.len());
    assert_eq!(
        serde_json::from_slice::<ExportProjectFile>(&all.bytes).unwrap(),
        all.data
    );
    assert!(
        all.data
            .content
            .iter()
            .flat_map(|table| &table.rows)
            .any(|row| row
                .values()
                .any(|value| value.as_str() == Some("Synthetic quick task")))
    );
    if attachment_headers {
        assert_eq!(
            gate.content_disposition.as_deref(),
            Some("attachment; filename=\"analytics.json\"")
        );
        assert!(all.content_disposition.as_deref().is_some_and(|header| {
            header.starts_with("attachment; filename=\"guru-project-")
                && header.ends_with("-all.json\"")
        }));
    } else {
        // Current cross-origin CORS intentionally does not expose this header;
        // callers use the original React fallback filename.
        assert!(gate.content_disposition.is_none() && all.content_disposition.is_none());
    }
    assert_eq!(
        client
            .export_project(Uuid::nil())
            .await
            .unwrap_err()
            .status(),
        Some(404)
    );
    client.logout().await?;
    Ok(())
}
