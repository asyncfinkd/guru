//! Read current scoped strategy and readiness evidence for the existing Aladdin action selector.
use std::collections::{BTreeMap, BTreeSet};

use guru_domain::{
    comparison::Relevance,
    content_plan::{self, Row},
    evaluation_tools::{self, Tool},
    forecasting_action::{
        ActionCertainty, ActionEvidence, EvidenceKind as Kind, EvidenceSource as Source,
    },
    forecasting_funnel::{Certainty, Source as FunnelSource, StageView},
    intent::Intent,
    published_content::{self, Verdict},
    wordstat_semantics::FrequencyClassification,
};
use uuid::Uuid;

use super::forecast_plan_context::CurrentForecast;
use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::CurrentUser,
};

pub(super) struct Input<'a> {
    pub state: &'a AppState,
    pub user: &'a CurrentUser,
    pub project: Uuid,
    pub product: Option<Uuid>,
    pub current: &'a CurrentForecast,
    pub disabled: &'a BTreeSet<String>,
    pub stages: &'a [StageView],
    pub blog: &'a guru_db::implementation_blog::Articles,
}

fn evidence(
    kind: Kind,
    source: Source,
    certainty: Certainty,
    items: Vec<String>,
) -> ActionEvidence {
    ActionEvidence {
        kind,
        source,
        certainty: certainty.into(),
        items,
        checked_on: None,
        scheduled_on: None,
        field: None,
        section: None,
        group_id: None,
        observation: None,
    }
}

pub(super) async fn load(input: &Input<'_>) -> ApiResult<Vec<ActionEvidence>> {
    let mut out = page_evidence(input).await?;
    if !evaluation_tools::visible(input.current.tool, input.disabled) {
        out.push(evidence(
            Kind::ToolUnavailable,
            Source::Marketing,
            Certainty::Confirmed,
            Vec::new(),
        ));
    }
    if let Some(product) = input.product {
        out.extend(product_foundation(input));
        if input.current.tool == Tool::YandexSearch {
            out.extend(product_search(input, product).await?);
        }
    } else {
        out.extend(company_context(input).await?);
    }
    if out.iter().any(|row| row.kind == Kind::InformationalDemand) {
        for row in [Row::Carousel, Row::Article, Row::ShortVideo] {
            if content_plan::platforms(row, input.disabled).is_empty() {
                let mut item = evidence(
                    Kind::FormatUnavailable,
                    Source::Marketing,
                    Certainty::Confirmed,
                    Vec::new(),
                );
                item.field = Some(row.key().to_owned());
                out.push(item);
            }
        }
        if let Some(product) = input.product {
            out.extend(resources(input, product).await?);
        }
        out.extend(creative_resources(input).await?);
    }
    if let Some(advice) = &input.current.lifecycle_advice {
        use guru_domain::customer_lifecycle::LifecycleAdviceKind;
        let kind = match advice.kind {
            LifecycleAdviceKind::DecisionWindow => Some(Kind::LifecycleDecisionWindow),
            LifecycleAdviceKind::PrepareFollowup => Some(Kind::LifecycleFollowup),
            LifecycleAdviceKind::VerifyEvidence => None,
        };
        if let Some(kind) = kind {
            let mut items = vec![advice.source.clone(), format!("N={}", advice.sample_size)];
            if let Some(followup) = &advice.followup {
                items.extend([
                    followup.offer.clone(),
                    followup.channel.clone(),
                    followup.restriction.clone(),
                ]);
            }
            let mut row = evidence(kind, Source::Lifecycle, Certainty::Confirmed, items);
            row.field = Some(advice.segment_id.to_string());
            out.push(row);
        }
    }
    // The existing source remains the full list. Keep the decision and supporting examples compact.
    let mut counts = BTreeMap::new();
    out.retain(|row| {
        let count = counts.entry(row.kind).or_insert(0_u8);
        if *count >= 3 {
            return false;
        }
        *count += 1;
        true
    });
    Ok(out)
}

/// Identify an explicitly saved selection hidden only by a disabled placement. No report or forecast is read.
pub(super) async fn unavailable_selection(
    state: &AppState,
    project: Uuid,
    product: Option<Uuid>,
    selected: Option<Uuid>,
    disabled: &BTreeSet<String>,
) -> ApiResult<Vec<ActionEvidence>> {
    use guru_db::product_paid_plan::{self as paid, Placement};
    let Some(selected) = selected else {
        return Ok(Vec::new());
    };
    for (placement, tool) in [
        (Placement::Search, Tool::YandexSearch),
        (Placement::Rsya, Tool::YandexRsya),
    ] {
        if !evaluation_tools::visible(tool, disabled)
            && paid::comparison_versions(&state.pool, project, placement, product)
                .await?
                .iter()
                .any(|row| row.id == selected && row.product_id == product)
        {
            let mut row = evidence(
                Kind::ToolUnavailable,
                Source::Marketing,
                Certainty::Confirmed,
                Vec::new(),
            );
            row.field = Some(placement.key().to_owned());
            return Ok(vec![row]);
        }
    }
    Ok(Vec::new())
}

async fn page_evidence(input: &Input<'_>) -> ApiResult<Vec<ActionEvidence>> {
    let key = match input.product {
        Some(id) if input.current.page_key == format!("product:{id}") => id.to_string(),
        None if input.current.page_key == "fixed:catalog" => "catalog".to_owned(),
        _ => return Ok(Vec::new()),
    };
    let view =
        match super::site_audit::published::response(input.state, input.user, input.project, &key)
            .await
        {
            Ok(view) => view,
            Err(ApiError::NotFound) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
    if !published_content::same_page(&view.url, &input.current.page_url) {
        return Ok(Vec::new());
    }
    let Some(latest) = view.latest else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for field in view
        .fields
        .into_iter()
        .filter(|field| field.verdict == Verdict::Different && field.confirmed_at.is_some())
    {
        let kind = mismatch_kind(&field.section, &field.key);
        let mut row = evidence(
            kind,
            Source::PublishedPage,
            Certainty::Confirmed,
            vec![
                field.expected.unwrap_or_default(),
                field.observed.unwrap_or_default(),
            ],
        );
        row.checked_on = Some(guru_domain::passport_metrics::control_day(
            latest.checked_at,
        ));
        row.field = Some(field.key);
        row.section = Some(field.section);
        out.push(row);
    }
    Ok(out)
}

fn mismatch_kind(section: &str, field: &str) -> Kind {
    match field {
        "price" => Kind::PriceMismatch,
        key if section == "delivery" || key.starts_with("condition:") => Kind::DeliveryMismatch,
        key if key.starts_with("final_cta")
            || matches!(
                key,
                "button_primary"
                    | "button_secondary"
                    | "final_target"
                    | "lead_button"
                    | "lead_body"
            ) =>
        {
            Kind::CheckoutMismatch
        }
        _ => Kind::ContentMismatch,
    }
}

fn product_foundation(input: &Input<'_>) -> Vec<ActionEvidence> {
    use FunnelSource::*;
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for entry in input.stages.iter().flat_map(|stage| &stage.entries) {
        if seen.contains(&entry.source) {
            continue;
        }
        seen.push(entry.source);
        let (kind, missing, source) = match entry.source {
            ProductSegment => (Kind::Audience, None, Source::Gate0),
            ProductJtbd => (Kind::Jtbd, Some(Kind::MissingJtbd), Source::Gate0),
            ProductOffer => (Kind::Offer, Some(Kind::MissingOffer), Source::Gate0),
            ProductPositioning | ProductUsp => (Kind::Positioning, None, Source::Gate0),
            ProductComparison => (Kind::Competitor, None, Source::Comparison),
            ProductLanding => (
                Kind::MissingLanding,
                Some(Kind::MissingLanding),
                Source::Traffic,
            ),
            ProductMetrika => (
                Kind::MissingTracking,
                Some(Kind::MissingTracking),
                Source::Traffic,
            ),
            _ => continue,
        };
        if let Some(fact) = &entry.fact
            && !matches!(kind, Kind::MissingLanding | Kind::MissingTracking)
        {
            out.push(evidence(kind, source, fact.certainty, fact.items.clone()));
        }
        if !entry.ready
            && let Some(missing) = missing
        {
            // Confirmed absence of a saved source or readiness check, never a claim about a shopper.
            out.push(evidence(missing, source, Certainty::Confirmed, Vec::new()));
        }
    }
    out
}

fn wordstat(
    kind: Kind,
    phrase: &str,
    frequency: &FrequencyClassification,
    group: Option<Uuid>,
) -> ActionEvidence {
    let mut row = evidence(
        kind,
        Source::Wordstat,
        Certainty::Confirmed,
        vec![phrase.to_owned()],
    );
    row.checked_on = Some(frequency.observation.received_on);
    row.group_id = group;
    row.observation = Some(frequency.observation.clone());
    row
}

/// A saved exclusion is sufficient to check the group even if its demand has no Wordstat measurement.
fn excluded_phrase(
    phrase: &str,
    frequency: Option<&FrequencyClassification>,
    group: Uuid,
) -> ActionEvidence {
    if let Some(frequency) = frequency {
        return wordstat(Kind::SearchPhraseExcluded, phrase, frequency, Some(group));
    }
    let mut row = evidence(
        Kind::SearchPhraseExcluded,
        Source::SearchGroup,
        Certainty::Confirmed,
        vec![phrase.to_owned()],
    );
    row.group_id = Some(group);
    row
}

fn jtbd_matches(bucket: &str, group: &str) -> bool {
    bucket == group
        || bucket
            .strip_prefix("additional:")
            .is_some_and(|id| id == group)
}

async fn product_search(input: &Input<'_>, product: Uuid) -> ApiResult<Vec<ActionEvidence>> {
    let pool = &input.state.pool;
    let (version, demand, groups, build) = tokio::try_join!(
        async {
            Ok::<_, ApiError>(
                guru_db::product_paid_plan::version(
                    pool,
                    input.user.id,
                    input.project,
                    product,
                    guru_db::product_paid_plan::Placement::Search,
                    Some(input.current.plan_version),
                )
                .await?,
            )
        },
        super::product_demand::build(input.state, input.user, input.project, product),
        async {
            Ok::<_, ApiError>(
                guru_db::product_search::groups(pool, input.user.id, input.project, product)
                    .await?,
            )
        },
        async {
            Ok::<_, ApiError>(
                guru_db::product_search::build(pool, input.user.id, input.project, product).await?,
            )
        },
    )?;
    let Some(version) = version else {
        return Ok(Vec::new());
    };
    let plan: super::product_search_plan::SearchPlanSnapshot =
        serde_json::from_value(version.snapshot.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?;
    if plan.product_id != product
        || !published_content::same_page(&plan.landing_url, &input.current.page_url)
    {
        return Ok(Vec::new());
    }
    let excluded = build.map(|row| row.excluded_phrases).unwrap_or_default();
    let assigned: BTreeSet<_> = groups
        .iter()
        .flat_map(|group| group.phrases.iter().map(String::as_str))
        .collect();
    let mut out = Vec::new();
    for group in plan.groups {
        let current = groups.iter().find(|row| row.id == group.id);
        if current.is_none_or(|current| {
            !current.fixed || current.phrases != group.phrases || current.jtbd_key != group.jtbd
        }) {
            let mut row = evidence(
                Kind::SearchGroupChanged,
                Source::SearchGroup,
                Certainty::Confirmed,
                vec![group.label.clone()],
            );
            row.group_id = current.map(|row| row.id);
            row.checked_on = current
                .and_then(|row| row.fixed_at)
                .map(guru_domain::passport_metrics::control_day)
                .or(Some(guru_domain::passport_metrics::control_day(
                    version.approved_at,
                )));
            out.push(row);
        }
        for phrase in &demand.phrases {
            let frequency = phrase.frequency.as_ref();
            let in_plan = group.phrases.contains(&phrase.key);
            let relevant = matches!(phrase.relevance, Some(Relevance::High | Relevance::Medium))
                && !phrase.not_relevant;
            if in_plan
                && (excluded.contains(&phrase.key)
                    || phrase.not_relevant
                    || phrase.relevance == Some(Relevance::Low)
                    || frequency.is_some_and(|row| row.observation.count == 0))
            {
                out.push(excluded_phrase(&phrase.phrase, frequency, group.id));
            } else if let Some(frequency) = frequency
                && relevant
                && frequency.observation.count > 0
                && jtbd_matches(&phrase.bucket, &group.jtbd)
            {
                if !in_plan
                    && !assigned.contains(phrase.key.as_str())
                    && !excluded.contains(&phrase.key)
                {
                    out.push(wordstat(
                        Kind::SearchDemandOutsideGroup,
                        &phrase.phrase,
                        frequency,
                        Some(group.id),
                    ));
                } else if in_plan && phrase.intent == Some(Intent::Informational) {
                    out.push(wordstat(
                        Kind::InformationalDemand,
                        &phrase.phrase,
                        frequency,
                        Some(group.id),
                    ));
                }
            }
        }
        if let Some(job) = demand.jtbd.iter().find(|job| {
            jtbd_matches(if job.number == 1 { "primary" } else { "" }, &group.jtbd)
                || group.jtbd == job.id.to_string()
                || group.jtbd == format!("additional:{}", job.id)
        }) {
            let mut row = evidence(
                Kind::Jtbd,
                Source::Gate0,
                Certainty::Hypothesis,
                vec![job.sentence.clone()],
            );
            row.group_id = Some(group.id);
            out.push(row);
        }
    }
    Ok(out)
}

fn empty_company_group(group: &guru_db::company_search::Group) -> Option<ActionEvidence> {
    if !group.phrase_keys.is_empty() {
        return None;
    }
    let mut row = evidence(
        Kind::SearchGroupChanged,
        Source::SearchGroup,
        Certainty::Confirmed,
        Vec::new(),
    );
    row.group_id = Some(group.id);
    Some(row)
}

async fn company_context(input: &Input<'_>) -> ApiResult<Vec<ActionEvidence>> {
    let placement = match input.current.tool {
        Tool::YandexSearch => "yandex_search",
        Tool::YandexRsya => "yandex_rsya",
        _ => return Ok(Vec::new()),
    };
    let versions = guru_db::product_paid_plan::company_versions(
        &input.state.pool,
        input.project,
        placement,
        None,
    )
    .await?;
    let Some(version) = versions
        .into_iter()
        .find(|version| version.id == input.current.plan_version)
    else {
        return Ok(Vec::new());
    };
    let snapshot: super::company_paid_plan::CompanyPlanSnapshot =
        serde_json::from_value(version.snapshot.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?;
    if !published_content::same_page(&snapshot.source.page.url, &input.current.page_url) {
        return Ok(Vec::new());
    }
    let group = snapshot.source.group_id;
    let mut out = Vec::new();
    let launch = super::company_launch::load_launch(
        input.state,
        input.user,
        input.project,
        if input.current.tool == Tool::YandexSearch {
            super::company_launch::CompanyLaunchPlacement::Search
        } else {
            super::company_launch::CompanyLaunchPlacement::Rsya
        },
        group,
    )
    .await;
    match launch {
        Ok(launch) => {
            if launch.page.as_ref().is_none_or(|page| {
                !published_content::same_page(&page.url, &input.current.page_url)
            }) {
                let mut row = evidence(
                    Kind::MissingLanding,
                    Source::Traffic,
                    Certainty::Confirmed,
                    vec![snapshot.source.page.name.clone()],
                );
                row.group_id = Some(group);
                out.push(row);
            }
            if let Some(offer) = launch
                .settings
                .offer_id
                .and_then(|id| launch.offers.iter().find(|offer| offer.id == id))
            {
                let mut row = evidence(
                    Kind::Offer,
                    Source::Gate0,
                    Certainty::Hypothesis,
                    vec![offer.text.clone()],
                );
                row.group_id = Some(group);
                out.push(row);
            } else {
                let mut row = evidence(
                    Kind::MissingOffer,
                    Source::Gate0,
                    Certainty::Confirmed,
                    Vec::new(),
                );
                row.group_id = Some(group);
                out.push(row);
            }
        }
        Err(ApiError::NotFound) => {
            let row = evidence(
                if input.current.tool == Tool::YandexSearch {
                    Kind::SearchGroupChanged
                } else {
                    Kind::ToolUnavailable
                },
                if input.current.tool == Tool::YandexSearch {
                    Source::SearchGroup
                } else {
                    Source::Marketing
                },
                Certainty::Confirmed,
                vec![snapshot.source.page.name],
            );
            out.push(row);
        }
        Err(error) => return Err(error),
    }
    if input.current.tool == Tool::YandexSearch {
        let (groups, demand) = tokio::try_join!(
            async {
                Ok::<_, ApiError>(
                    guru_db::company_search::groups(
                        &input.state.pool,
                        input.user.id,
                        input.project,
                    )
                    .await?,
                )
            },
            super::demand::build(input.state, input.user, input.project)
        )?;
        if let Some(current) = groups.iter().find(|row| row.id == group) {
            // Launch readiness rejects an empty group. Link its existing draft when it can still be found.
            if let Some(empty) = empty_company_group(current) {
                if let Some(existing) = out
                    .iter_mut()
                    .find(|row| row.kind == Kind::SearchGroupChanged)
                {
                    existing.group_id = empty.group_id;
                } else {
                    out.push(empty);
                }
            }
            let assigned: BTreeSet<_> = groups
                .iter()
                .flat_map(|row| row.phrase_keys.iter().map(String::as_str))
                .collect();
            for phrase in demand.rows {
                let frequency = phrase.frequency.as_ref();
                let in_group = current.phrase_keys.contains(&phrase.key);
                if in_group
                    && (phrase.relevance == Some(Relevance::Low)
                        || frequency.is_some_and(|row| row.observation.count == 0))
                {
                    out.push(excluded_phrase(&phrase.phrase, frequency, group));
                } else if let Some(frequency) = frequency
                    && matches!(phrase.relevance, Some(Relevance::High | Relevance::Medium))
                    && frequency.observation.count > 0
                    && phrase
                        .intent
                        .and_then(|value| serde_json::to_value(value).ok())
                        .and_then(|value| value.as_str().map(str::to_owned))
                        .as_deref()
                        == Some(current.intent.as_str())
                {
                    if !assigned.contains(phrase.key.as_str()) {
                        out.push(wordstat(
                            Kind::SearchDemandOutsideGroup,
                            &phrase.phrase,
                            frequency,
                            Some(group),
                        ));
                    } else if in_group && phrase.intent == Some(Intent::Informational) {
                        out.push(wordstat(
                            Kind::InformationalDemand,
                            &phrase.phrase,
                            frequency,
                            Some(group),
                        ));
                    }
                }
            }
        }
    }
    Ok(out)
}

async fn resources(input: &Input<'_>, product: Uuid) -> ApiResult<Vec<ActionEvidence>> {
    let mut out = Vec::new();
    if let Some(page) =
        guru_db::site_product_pages::get(&input.state.pool, input.user.id, input.project, product)
            .await?
    {
        let photos = page.photos.as_array().map_or(0, |values| {
            values
                .iter()
                .filter(|value| value.as_str().is_some_and(|link| !link.trim().is_empty()))
                .count()
        });
        if photos >= 2 && !content_plan::platforms(Row::Carousel, input.disabled).is_empty() {
            out.push(evidence(
                Kind::PhotosAvailable,
                Source::Media,
                Certainty::Confirmed,
                vec![photos.to_string()],
            ));
        }
    }
    use guru_domain::implementation_blog::{ArticleField, article_ready};
    if !content_plan::platforms(Row::Article, input.disabled).is_empty() {
        let linked = input
            .blog
            .links
            .iter()
            .filter(|link| link.product_id == product)
            .map(|link| link.article_id)
            .collect::<BTreeSet<_>>();
        let articles = super::implementation_blog::articles(input.blog.clone());
        for article in articles
            .iter()
            .filter(|article| linked.contains(&article.id) && article_ready(article))
        {
            let mut row = evidence(
                Kind::ArticleAvailable,
                Source::Article,
                Certainty::Confirmed,
                vec![article.get(ArticleField::Title).to_owned()],
            );
            row.field = Some(article.id.to_string());
            out.push(row);
        }
    }
    Ok(out)
}

/// Current approved creative and existing calendar plans. A scheduled publication is not a resource deadline.
async fn creative_resources(input: &Input<'_>) -> ApiResult<Vec<ActionEvidence>> {
    use super::implementation_creative::{self, CreativeContent, CreativeMediaKind};
    use guru_domain::implementation_message::Scope;
    let scope = input.product.map_or(Scope::Company, Scope::Product);
    let mut out = Vec::new();
    let mut video = evidence(
        Kind::VideoUnknown,
        Source::Creative,
        Certainty::Hypothesis,
        Vec::new(),
    );
    video.certainty = ActionCertainty::Unknown;
    if let Some(saved) = guru_db::implementation_creative::latest(
        &input.state.pool,
        input.user.id,
        input.project,
        &scope.key(),
    )
    .await?
    {
        let content: CreativeContent = serde_json::from_value(saved.content.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?;
        if published_content::same_page(&content.landing_url, &input.current.page_url)
            && saved.source_revision
                == implementation_creative::source_revision(
                    input.state,
                    input.user,
                    input.project,
                    scope,
                )
                .await?
        {
            if matches!(content.media_kind, CreativeMediaKind::Video)
                && implementation_creative::valid_link(&content.media_url)
                && !content_plan::platforms(Row::ShortVideo, input.disabled).is_empty()
            {
                video = evidence(
                    Kind::VideoAvailable,
                    Source::Creative,
                    Certainty::Confirmed,
                    vec![content.headline],
                );
                video.field = Some(saved.id.to_string());
                video.checked_on = Some(guru_domain::passport_metrics::control_day(
                    saved.approved_at,
                ));
            }
            let options = super::creative_materials::options(input.disabled, scope);
            let today = super::forecasting::today();
            let mut plans = BTreeMap::new();
            for row in guru_db::implementation_creative::materials(
                &input.state.pool,
                input.user.id,
                input.project,
                &scope.key(),
            )
            .await?
            {
                let rank = (row.date < today, row.date, row.id);
                let Some((format, item)) = scheduled_format(
                    row,
                    saved.id,
                    &saved.source_revision,
                    &input.current.page_url,
                    &options,
                )?
                else {
                    continue;
                };
                let entry = plans
                    .entry(format.key())
                    .or_insert_with(|| (rank, item.clone()));
                if rank < entry.0 {
                    *entry = (rank, item);
                }
            }
            out.extend(plans.into_values().map(|(_, item)| item));
        }
    }
    out.push(video);
    Ok(out)
}

fn scheduled_format(
    row: guru_db::implementation_creative::MaterialRow,
    creative_id: Uuid,
    revision: &str,
    page: &str,
    options: &[super::creative_materials::MaterialOption],
) -> ApiResult<Option<(Row, ActionEvidence)>> {
    if row.creative_id != creative_id
        || row.source_revision != revision
        || !matches!(row.status.as_str(), "planned" | "working")
    {
        return Ok(None);
    }
    let content: super::creative_materials::MaterialContent =
        serde_json::from_value(row.material.0)
            .map_err(|error| ApiError::Internal(error.to_string()))?;
    if !matches!(content.row, Row::Carousel | Row::Article | Row::ShortVideo)
        || !published_content::same_page(&content.landing_url, page)
        || !options
            .iter()
            .any(|option| option.row == content.row && option.platform == content.platform)
    {
        return Ok(None);
    }
    let mut item = evidence(
        Kind::FormatScheduled,
        Source::Material,
        Certainty::Confirmed,
        vec![content.headline],
    );
    item.field = Some(row.id.to_string());
    item.section = Some(content.row.key().to_owned());
    item.scheduled_on = Some(row.date);
    Ok(Some((content.row, item)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_calendar_comparison_uses_only_current_matching_active_material() {
        use guru_domain::implementation_message::Scope;
        let creative = Uuid::from_u128(1);
        let options = super::super::creative_materials::options(&BTreeSet::new(), Scope::Company);
        let platform = options
            .iter()
            .find(|option| option.row == Row::Carousel)
            .unwrap()
            .platform
            .clone();
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let material = guru_db::implementation_creative::MaterialRow {
            id: Uuid::from_u128(2),
            creative_id: creative,
            source_revision: "current".into(),
            material: sqlx::types::Json(
                serde_json::json!({"row":"carousel","platform":platform,"headline":"Saved","description":"Description","call_to_action":"CTA","media_kind":"photo","media_url":"https://example.com/image.jpg","landing_url":"https://example.com/item"}),
            ),
            date,
            status: "planned".into(),
            revision: chrono::Utc::now(),
        };
        let read = |row| {
            scheduled_format(
                row,
                creative,
                "current",
                "https://example.com/item",
                &options,
            )
            .unwrap()
        };
        let (format, evidence) = read(material.clone()).unwrap();
        assert_eq!(format, Row::Carousel);
        assert_eq!(evidence.scheduled_on, Some(date));
        assert_eq!(evidence.field, Some(material.id.to_string()));
        let mut stale = material.clone();
        stale.source_revision = "old".into();
        assert!(read(stale).is_none());
        let mut done = material.clone();
        done.status = "done".into();
        assert!(read(done).is_none());
        assert!(
            scheduled_format(
                material.clone(),
                creative,
                "current",
                "https://example.com/other",
                &options
            )
            .unwrap()
            .is_none()
        );
        assert!(
            scheduled_format(
                material,
                creative,
                "current",
                "https://example.com/item",
                &[]
            )
            .unwrap()
            .is_none()
        );
    }

    #[test]
    fn moving_the_last_company_phrase_requires_review_of_the_existing_group() {
        let mut group = guru_db::company_search::Group {
            id: Uuid::from_u128(2),
            intent: "commercial".into(),
            version: 1,
            phrase_keys: vec!["sample".into()],
        };
        assert!(empty_company_group(&group).is_none());
        group.phrase_keys.clear();
        let evidence = empty_company_group(&group).unwrap();
        assert_eq!(evidence.kind, Kind::SearchGroupChanged);
        assert_eq!(evidence.certainty, ActionCertainty::Confirmed);
        assert_eq!(evidence.group_id, Some(group.id));
    }

    #[test]
    fn confirmed_page_fields_and_saved_exclusions_have_distinct_source_actions() {
        assert_eq!(
            mismatch_kind("delivery", "delivery_description"),
            Kind::DeliveryMismatch
        );
        assert_eq!(
            mismatch_kind("hero", "short_description"),
            Kind::ContentMismatch
        );
        assert_eq!(mismatch_kind("hero", "price"), Kind::PriceMismatch);
        assert_eq!(
            mismatch_kind("final_cta", "final_cta_destination"),
            Kind::CheckoutMismatch
        );
        let group = Uuid::from_u128(1);
        let evidence = excluded_phrase("sample", None, group);
        assert_eq!(evidence.certainty, ActionCertainty::Confirmed);
        assert_eq!(evidence.source, Source::SearchGroup);
        assert_eq!(evidence.group_id, Some(group));
        assert!(evidence.observation.is_none());
    }
}
