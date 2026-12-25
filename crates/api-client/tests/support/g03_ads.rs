//! Real typed journey of the paid tools: Search, РСЯ, «Мастер кампаний» and VK
//! Ads of a product, the company's Search and РСЯ groups with their launch and
//! plan, and the facts read from Direct.
use guru_api_client::{ApiClient, ApiError, contracts::*};
use serde_json::Value;

const LANDING: &str = "https://roastery.example/ethiopia";
const IMAGE: &str = "https://roastery.example/coffee.png";
const FIRST: &str = "кофе эфиопия купить";
const SECOND: &str = "эфиопия молотый заказать";
const OTHER_GROUP: Uuid = Uuid::from_u128(7);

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

fn date(value: &str) -> NaiveDate {
    value.parse().unwrap()
}

fn client(origin: &str) -> Result<ApiClient, ApiError> {
    let api = ApiClient::new(origin)?;
    assert!(matches!(
        api.origin().host_str(),
        Some("localhost" | "127.0.0.1" | "[::1]")
    ));
    Ok(api)
}

async fn register(api: &ApiClient, email: &str) -> Result<(), ApiError> {
    api.register(&RegisterRequest {
        email: email.into(),
        // Derived from the unique synthetic email at run time, not a literal.
        password: format!("passphrase-{email}"),
        name: "Synthetic G03 ads".into(),
    })
    .await?;
    Ok(())
}

/// One product of a project and its paid tools.
#[derive(Clone, Copy)]
struct Tools<'a> {
    api: &'a ApiClient,
    id: Uuid,
    product: Uuid,
}

impl Tools<'_> {
    async fn read(self) -> Result<ProductPaidTools, ApiError> {
        self.api.get_product_paid_tools(self.id, self.product).await
    }
    async fn search_field(
        self,
        field: SearchField,
        value: &str,
    ) -> Result<ProductPaidTools, ApiError> {
        let value = value.into();
        let body = SearchFieldInput { field, value };
        self.api
            .set_search_field(self.id, self.product, &body)
            .await
    }
    async fn search_edit(
        self,
        group: Uuid,
        edit: SearchContentEdit,
    ) -> Result<ProductPaidTools, ApiError> {
        self.api
            .edit_search_group(self.id, self.product, group, &edit)
            .await
    }
    async fn search_fixed(self, group: Uuid, fixed: bool) -> Result<ProductPaidTools, ApiError> {
        let body = SearchGroupFixedInput { fixed };
        self.api
            .set_search_group_fixed(self.id, self.product, group, &body)
            .await
    }
    async fn search_phrase(
        self,
        group: Uuid,
        included: bool,
        move_from: Option<Uuid>,
    ) -> Result<ProductPaidTools, ApiError> {
        let body = SearchGroupPhraseInput {
            key: SECOND.into(),
            included,
            move_from,
        };
        self.api
            .set_search_group_phrase(self.id, self.product, group, &body)
            .await
    }
    async fn search_check(self, key: String) -> Result<ProductPaidTools, ApiError> {
        let body = SearchCheckInput { key, checked: true };
        self.api
            .set_search_check(self.id, self.product, &body)
            .await
    }
    async fn exclude(self, excluded: bool) -> Result<ProductPaidTools, ApiError> {
        let key = SECOND.into();
        let body = SearchExclusionInput { key, excluded };
        self.api
            .set_search_exclusion(self.id, self.product, &body)
            .await
    }
    async fn period(self, start: &str, end: &str) -> Result<ProductPaidTools, ApiError> {
        let body = SearchPlanPeriod {
            start: Some(date(start)),
            end: Some(date(end)),
        };
        self.api
            .set_search_plan_period(self.id, self.product, &body)
            .await
    }
    async fn approve_search(
        self,
        revision: &str,
        expected_latest: Option<Uuid>,
    ) -> Result<ProductPaidTools, ApiError> {
        let body = SearchPlanApprovalInput {
            revision: revision.into(),
            expected_latest,
        };
        self.api
            .approve_search_plan(self.id, self.product, &body)
            .await
    }
    async fn rsya_field(self, field: RsyaField, value: &str) -> Result<ProductPaidTools, ApiError> {
        let value = value.into();
        let body = RsyaFieldInput { field, value };
        self.api.set_rsya_field(self.id, self.product, &body).await
    }
    async fn rsya_edit(
        self,
        group: Uuid,
        edit: RsyaGroupEdit,
    ) -> Result<ProductPaidTools, ApiError> {
        self.api
            .edit_rsya_group(self.id, self.product, group, &edit)
            .await
    }
    async fn rsya_fixed(self, group: Uuid, fixed: bool) -> Result<ProductPaidTools, ApiError> {
        let body = RsyaGroupFixedInput { fixed };
        self.api
            .set_rsya_group_fixed(self.id, self.product, group, &body)
            .await
    }
    async fn approve_rsya(
        self,
        revision: &str,
        expected_latest: Option<Uuid>,
        budget: &str,
    ) -> Result<ProductPaidTools, ApiError> {
        let body = RsyaPlanApprovalInput {
            revision: revision.into(),
            expected_latest,
            budget: budget.into(),
            comparison_confirmed: true,
            period: RsyaPlanDates {
                start: date("2027-01-04"),
                end: date("2027-01-10"),
            },
        };
        self.api
            .approve_rsya_plan(self.id, self.product, &body)
            .await
    }
    async fn master(
        self,
        field: MasterCampaignField,
        value: &str,
    ) -> Result<ProductPaidTools, ApiError> {
        let value = value.into();
        let body = MasterCampaignFieldInput { field, value };
        self.api
            .set_master_field(self.id, self.product, &body)
            .await
    }
    async fn vk(self, field: VkAdsField, value: &str) -> Result<VkAds, ApiError> {
        let value = value.into();
        let body = VkAdsFieldInput { field, value };
        self.api.set_vk_field(self.id, self.product, &body).await
    }
    async fn vk_launch(self, launched: bool) -> Result<VkAds, ApiError> {
        let body = VkAdsLaunchInput { launched };
        self.api.set_vk_launch(self.id, self.product, &body).await
    }
    async fn creative(
        self,
        creative: Uuid,
        field: VkAdsCreativeField,
        value: &str,
    ) -> Result<VkAds, ApiError> {
        let value = value.into();
        let body = VkAdsCreativeFieldInput { field, value };
        self.api
            .edit_vk_creative(self.id, self.product, creative, &body)
            .await
    }
}

fn search_group(tools: &ProductPaidTools, index: usize) -> &SearchGroupView {
    &tools.search.jtbd[0].groups[index]
}

/// The main JTBD with two phrases, their forecast and a complete Search group.
async fn ready_search_group(tools: Tools<'_>) -> Result<Uuid, ApiError> {
    let Tools { api, id, product } = tools;
    let jtbd = api.create_jtbd(id, product).await?;
    let text = JtbdRequest {
        situation: Some("утром".into()),
        desired_action: Some("сварить кофе".into()),
        result: Some("проснуться".into()),
    };
    api.update_jtbd(id, jtbd.id, jtbd.version, &text).await?;
    for (key, clicks, budget) in [(FIRST, "300", "3000"), (SECOND, "130", "1300")] {
        let phrase = ProductDemandPhraseInput { value: key.into() };
        api.add_product_demand_phrase(id, product, &phrase).await?;
        let bucket = ProductDemandAssignmentInput {
            key: key.into(),
            bucket: Some("primary".into()),
        };
        api.set_product_demand_assignment(id, product, &bucket)
            .await?;
        for (metric, value) in [
            (Metric::Vol, "1000"),
            (Metric::ForecastClicks, clicks),
            (Metric::ForecastBudget, budget),
        ] {
            let body = ProductDemandMetricInput {
                key: key.into(),
                metric,
                value: value.into(),
            };
            api.set_product_demand_metric(id, product, &body).await?;
        }
    }
    let primary = SearchGroupAddInput {
        jtbd: "primary".into(),
    };
    let added = api.add_search_group(id, product, &primary).await?;
    let view = search_group(&added, 0);
    let group = view.id;
    assert_eq!((view.phrase_count, view.can_fix), (2, false));
    let ad = |index, field, value: &str| SearchContentEdit::Ad {
        index,
        field,
        value: value.into(),
    };
    let mut edits = vec![
        SearchContentEdit::Minus {
            value: "растворимый".into(),
        },
        SearchContentEdit::AdAdd,
        ad(0, SearchAdField::Title, "Эфиопия"),
        ad(0, SearchAdField::Text, "Свежая обжарка"),
        ad(1, SearchAdField::Title, "Кофе в зёрнах"),
        ad(1, SearchAdField::Text, "Доставим за день"),
    ];
    edits.extend((0..4).map(|index| SearchContentEdit::Callout {
        index,
        value: format!("Плюс {index}"),
    }));
    for edit in edits {
        tools.search_edit(group, edit).await?;
    }
    Ok(group)
}

async fn search(tools: Tools<'_>) -> Result<(), ApiError> {
    let Tools { api, id, product } = tools;
    let start = tools.read().await?;
    assert_eq!(start.product_name, "Эфиопия");
    assert_eq!(start.search.status, SearchCampaignStatus::NotStarted);
    assert!(start.search.jtbd.is_empty());
    let unknown = SearchGroupAddInput {
        jtbd: "nope".into(),
    };
    assert_status(api.add_search_group(id, product, &unknown).await, 422);
    let group = ready_search_group(tools).await?;

    // A second group takes a phrase, returns it and is removed.
    let copied = api.duplicate_search_group(id, product, group).await?;
    let copy = search_group(&copied, 1);
    assert_eq!((copy.phrase_count, copy.fixed), (0, false));
    assert_eq!(copy.ads[0].title, "Эфиопия");
    let copy = copy.id;
    let moved = tools.search_phrase(copy, true, Some(group)).await?;
    let counts = [0, 1].map(|index| search_group(&moved, index).phrase_count);
    assert_eq!(counts, [1, 1]);
    tools.search_phrase(group, true, Some(copy)).await?;
    let removed = api.delete_search_group(id, product, copy).await?;
    assert_eq!(removed.search.jtbd[0].groups.len(), 1);

    let edited = tools
        .search_edit(
            group,
            SearchContentEdit::Sitelink {
                index: 0,
                field: SearchSitelinkField::Title,
                value: "Меню".into(),
            },
        )
        .await?;
    assert_eq!(search_group(&edited, 0).sitelinks[0].title, "Меню");
    let long = SearchContentEdit::Callout {
        index: 0,
        value: "x".repeat(26),
    };
    assert_status(tools.search_edit(group, long).await, 422);
    let leads = SearchContentEdit::DesiredLeads { value: "10".into() };
    tools.search_edit(group, leads).await?;
    let scenario = SearchContentEdit::DesiredScenario {
        value: SearchScenarioKey::Optimistic,
    };
    let edited = tools.search_edit(group, scenario).await?;
    let view = search_group(&edited, 0);
    assert_eq!(view.desired_leads, "10");
    assert_eq!(view.assessment.desired_scenario, view.desired_scenario);

    let excluded = tools.exclude(true).await?;
    assert_eq!(excluded.search.excluded[0].text, SECOND);
    assert_status(tools.search_phrase(group, true, None).await, 422);
    tools.exclude(false).await?;
    let ready = tools.search_phrase(group, true, None).await?;
    assert!(search_group(&ready, 0).can_fix);
    let fixed = tools.search_fixed(group, true).await?;
    assert_eq!(fixed.search.status, SearchCampaignStatus::ReadyToLaunch);
    assert_eq!(search_group(&fixed, 0).launch_rank, Some(1));
    let edit = SearchContentEdit::AdAdd;
    assert_status(tools.search_edit(group, edit).await, 422);

    let checked = tools.search_check("campaign:1".into()).await?;
    assert_eq!(checked.search.launch.checks, ["campaign:1"]);
    assert_status(tools.search_check("campaign:17".into()).await, 422);
    let saved = tools.search_field(SearchField::Geography, "Москва").await?;
    assert_eq!(saved.search.targeting[0].value, "Москва");
    let zone = tools.search_field(SearchField::TimeZone, "Mars/Base").await;
    assert_status(zone, 422);
    let gone = SearchSegmentInput {
        segment_id: Some(id),
    };
    assert_status(api.set_search_segment(id, product, &gone).await, 422);
    let none = SearchSegmentInput { segment_id: None };
    let saved = api.set_search_segment(id, product, &none).await?;
    assert_eq!(saved.search.segment_id, None);
    assert_status(tools.period("2027-01-10", "2027-01-04").await, 422);
    let saved = tools.period("2027-01-04", "2027-01-10").await?;
    assert_eq!(saved.search.plan.period.end, Some(date("2027-01-10")));
    assert_eq!(saved.search.plan.revision, None);
    assert!(
        saved
            .search
            .plan
            .approval_missing
            .contains(&SearchApprovalMissing::Goal)
    );
    assert_status(tools.approve_search("", None).await, 422);
    let version = api.get_search_plan_version(id, product, OTHER_GROUP);
    assert_status(version.await, 404);
    let back = tools.search_fixed(group, false).await?;
    assert_eq!(back.search.status, SearchCampaignStatus::NotStarted);
    Ok(())
}

fn image() -> RsyaImage {
    RsyaImage {
        id: String::new(),
        url: IMAGE.into(),
        name: "coffee.png".into(),
        mime: "image/png".into(),
        size: 2048,
        width: 1080,
        height: 607,
        link: true,
    }
}

/// A РСЯ group with a phrase, a heading, a text and an image.
async fn ready_rsya_group(tools: Tools<'_>) -> Result<(Uuid, String), ApiError> {
    let primary = RsyaGroupAddInput {
        jtbd: "primary".into(),
    };
    let added = tools
        .api
        .add_rsya_group(tools.id, tools.product, &primary)
        .await?;
    let view = &added.rsya.groups[0];
    let (group, ad) = (view.id, view.ads[0].ad.id.clone());
    assert_eq!(view.jtbd_key, "primary");
    let item = |list, value: &str| RsyaGroupEdit::Item {
        ad: ad.clone(),
        list,
        index: 0,
        value: value.into(),
    };
    for edit in [
        RsyaGroupEdit::Keywords {
            value: FIRST.into(),
        },
        item(RsyaAdList::Headings, "Кофе Эфиопия"),
        item(RsyaAdList::Texts, "Свежая обжарка"),
        RsyaGroupEdit::ImageAdd {
            ad: ad.clone(),
            image: image(),
        },
    ] {
        tools.rsya_edit(group, edit).await?;
    }
    Ok((group, ad))
}

async fn rsya(tools: Tools<'_>) -> Result<(), ApiError> {
    let Tools { api, id, product } = tools;
    let unknown = RsyaGroupAddInput {
        jtbd: "nope".into(),
    };
    assert_status(api.add_rsya_group(id, product, &unknown).await, 422);
    let (group, ad) = ready_rsya_group(tools).await?;
    let read = tools.read().await?.rsya;
    let view = &read.groups[0];
    assert!(view.readiness.ready, "{view:?}");
    assert_eq!(view.ads[0].images[0].family, RsyaImageFamily::Wide);
    let shown = &view.ads[0].ad;
    assert_eq!((shown.cta, shown.images[0].width), (RsyaCta::None, 1080));

    let cta = RsyaGroupEdit::Cta {
        ad: ad.clone(),
        value: RsyaCta::GoToSite,
    };
    let edited = tools.rsya_edit(group, cta).await?;
    assert_eq!(edited.rsya.groups[0].ads[0].ad.cta, RsyaCta::GoToSite);
    let link = RsyaGroupEdit::Sitelink {
        ad: ad.clone(),
        index: 0,
        field: RsyaSitelinkField::Title,
        value: "Меню".into(),
    };
    let edited = tools.rsya_edit(group, link).await?;
    assert_eq!(edited.rsya.groups[0].ads[0].ad.sitelinks[0].title, "Меню");
    let unsafe_image = RsyaGroupEdit::ImageAdd {
        ad: ad.clone(),
        image: RsyaImage {
            url: "javascript:alert(1)".into(),
            ..image()
        },
    };
    assert_status(tools.rsya_edit(group, unsafe_image).await, 422);
    let audience = RsyaAudience {
        autotargeting: Some(false),
        domains: "one.example".into(),
        include: "Посмотрел карточку".into(),
        exclude: "Оформил заказ".into(),
        keywords: Some(FIRST.into()),
        segment: "Кофейни".into(),
    };
    let edit = RsyaGroupEdit::Audience {
        value: audience.clone(),
    };
    let edited = tools.rsya_edit(group, edit).await?;
    assert_eq!(edited.rsya.groups[0].audience, audience);
    let twice = RsyaGroupEdit::AdDuplicate { ad: ad.clone() };
    let edited = tools.rsya_edit(group, twice).await?;
    assert_eq!(edited.rsya.ad_count, 2);
    let second = edited.rsya.groups[0].ads[1].ad.id.clone();
    let remove = RsyaGroupEdit::AdRemove { ad: second };
    tools.rsya_edit(group, remove).await?;

    let fixed = tools.rsya_fixed(group, true).await?;
    assert!(fixed.rsya.groups[0].fixed);
    let rename = RsyaGroupEdit::Name {
        value: "Утро".into(),
    };
    assert_status(tools.rsya_edit(group, rename).await, 422);
    let copied = api.duplicate_rsya_group(id, product, group).await?;
    let copy = &copied.rsya.groups[1];
    assert!(!copy.fixed && copy.keywords.is_empty());
    let left = api.delete_rsya_group(id, product, copy.id).await?;
    assert_eq!(left.rsya.groups.len(), 1);
    assert_status(api.delete_rsya_group(id, product, group).await, 422);
    tools.rsya_fixed(group, false).await?;

    let saved = tools
        .rsya_field(RsyaField::LaunchDate, "2027-01-05")
        .await?;
    assert!(!saved.rsya.launch.monday, "a Tuesday");
    let wrong = tools.rsya_field(RsyaField::PromotionType, "лотерея").await;
    assert_status(wrong, 422);
    let mut check = RsyaCheckInput {
        key: "balance_ready".into(),
        checked: true,
    };
    let saved = api.set_rsya_check(id, product, &check).await?;
    assert_eq!(saved.rsya.launch.checks, ["balance_ready"]);
    check.key = "nope".into();
    assert_status(api.set_rsya_check(id, product, &check).await, 422);
    let added = api.add_rsya_placement(id, product).await?;
    let placement = added.rsya.launch.placements[0].placement.id.clone();
    let input = RsyaPlacementInput {
        field: RsyaPlacementField::Placement,
        value: "games.example.com".into(),
    };
    let edited = api.edit_rsya_placement(id, product, &placement, &input);
    let edited = edited.await?.rsya.launch;
    assert_eq!(edited.placements[0].placement.placement, input.value);
    assert!(edited.exclusions_copy.contains(&input.value));
    let removed = api.delete_rsya_placement(id, product, &placement).await?;
    assert!(removed.rsya.launch.placements.is_empty());
    let removed = api.delete_rsya_placement(id, product, &placement);
    assert_status(removed.await, 404);

    assert!(read.plan.missing.contains(&RsyaPlanMissing::Goal));
    let refused = tools.approve_rsya(&read.plan.revision, None, "ноль").await;
    assert_field(refused, "budget");
    let refused = tools.approve_rsya(&read.plan.revision, None, "5000").await;
    assert_field(refused, "plan");
    let version = api.get_rsya_plan_version(id, product, OTHER_GROUP);
    assert_status(version.await, 404);
    Ok(())
}

async fn master(tools: Tools<'_>) -> Result<(), ApiError> {
    use MasterCampaignField::{CampaignName, Decision, Geography, Jtbd};
    let Tools { api, id, product } = tools;
    tools.master(CampaignName, "Мастер · Эфиопия").await?;
    tools.master(Geography, "Москва").await?;
    let saved = tools.master(Jtbd, "primary").await?.master;
    assert_eq!(saved.campaign_name, "Мастер · Эфиопия");
    assert_eq!(saved.targeting[0].value, "Москва");
    // The JTBD is shown once a segment is chosen.
    assert_eq!(saved.jtbd_options[0].key, "primary");
    assert_eq!(saved.jtbd_key, "");
    assert_status(tools.master(Decision, "maybe").await, 422);
    let mut segment = MasterCampaignSegmentInput {
        segment_id: Some(id),
    };
    assert_status(api.set_master_segment(id, product, &segment).await, 422);
    segment.segment_id = None;
    let saved = api.set_master_segment(id, product, &segment).await?;
    assert_eq!(saved.master.segment_id, None);
    let held = tools.master(Decision, "hold").await?.master;
    assert_eq!(held.status, BlockStatus::NotRequired);
    assert_eq!(held.label, MasterCampaignLabel::NotLaunching);
    Ok(())
}

fn stage(view: &VkAds, wanted: VkAdsStage) -> &VkAdsStageView {
    let mut stages = view.workspace.stages.iter();
    stages.find(|stage| stage.stage == wanted).unwrap()
}

async fn vk(tools: Tools<'_>) -> Result<(), ApiError> {
    let Tools { api, id, product } = tools;
    let start = api.get_vk_ads(id, product).await?;
    assert_eq!(start.context.product, "Эфиопия");
    assert_eq!(start.workspace.total_stages, 9);
    let mut target = VkAdsTargetFieldInput {
        field: VkAdsTargetField::Objective,
        value: "Охват".into(),
    };
    let saved = api.set_vk_target_field(id, product, &target).await?;
    assert_eq!(saved.target.objective, "Охват");
    let goal = stage(&saved, VkAdsStage::Goal);
    assert_eq!(goal.fields[0].value, "Охват");
    assert_eq!(goal.fields[0].origin, Some(VkAdsOrigin::Campaign));
    target.field = VkAdsTargetField::Decision;
    target.value = "maybe".into();
    let refused = api.set_vk_target_field(id, product, &target);
    assert_status(refused.await, 422);
    let mut segment = VkAdsTargetSegmentInput {
        segment_id: Some(id),
    };
    let refused = api.set_vk_target_segment(id, product, &segment);
    assert_status(refused.await, 422);
    segment.segment_id = None;
    api.set_vk_target_segment(id, product, &segment).await?;

    let saved = tools.vk(VkAdsField::Budget, "5000").await?;
    let budget = stage(&saved, VkAdsStage::Budget);
    assert!(budget.fields.iter().any(|field| field.value == "5000"));
    assert_status(tools.vk(VkAdsField::PeriodStart, "2027-02-30").await, 422);
    let mut status = VkAdsStageStatusInput {
        stage: VkAdsStage::Placements,
        value: VkAdsOverride::NotRequired,
    };
    let saved = api.set_vk_stage_status(id, product, &status).await?;
    let placements = stage(&saved, VkAdsStage::Placements);
    assert_eq!(placements.status, VkAdsStatus::NotRequired);
    status.stage = VkAdsStage::Launch;
    let refused = api.set_vk_stage_status(id, product, &status);
    assert_status(refused.await, 422);
    let mut plan = VkAdsPlanInput {
        format: "image".into(),
        plan: 2,
    };
    let saved = api.set_vk_plan(id, product, &plan).await?;
    assert_eq!(saved.workspace.facts.planned, 2);
    plan.format = "reels".into();
    assert_status(api.set_vk_plan(id, product, &plan).await, 422);
    assert_status(tools.vk_launch(false).await, 422);

    let mut idea = VkAdsCreativeAddInput { idea: None };
    let added = api.add_vk_creative(id, product, &idea).await?;
    let creative = added.workspace.creatives[0].id;
    idea.idea = Some("x".into());
    assert_status(api.add_vk_creative(id, product, &idea).await, 422);
    use VkAdsCreativeField as Field;
    let ready = tools.creative(creative, Field::Status, "ready").await;
    assert_status(ready, 422);
    let saved = tools.creative(creative, Field::Headline, "Эфиопия").await?;
    assert_eq!(saved.workspace.creatives[0].headline, "Эфиопия");
    let left = api.delete_vk_creative(id, product, creative).await?;
    assert!(left.workspace.creatives.is_empty());
    let gone = api.delete_vk_creative(id, product, creative);
    assert_status(gone.await, 404);
    Ok(())
}

/// Saves the pages of the site: a catalog for the company and the product's own.
async fn pages(api: &ApiClient, id: Uuid, product: Uuid, landing: &str) -> Result<(), ApiError> {
    let version = api.get_marketing_system(id).await?.version;
    let site = &landing[..landing.rfind('/').unwrap()];
    let body = MarketingSystemRequest {
        channels: vec![],
        infra: vec![],
        platform: PlatformInput {
            fixed: [("catalog".into(), format!("{site}/catalog"))].into(),
            products: [(product, landing.to_owned())].into(),
            ..Default::default()
        },
    };
    api.save_marketing_system(id, version, &body).await?;
    Ok(())
}

struct Company {
    segment: Uuid,
    offer: Uuid,
    search: Uuid,
    rsya: Uuid,
}

fn intent(view: &CompanySearch) -> &CompanySearchIntent {
    let mut intents = view.intents.iter();
    intents
        .find(|row| row.intent == Intent::Transactional)
        .unwrap()
}

async fn company_groups(api: &ApiClient, id: Uuid) -> Result<Company, ApiError> {
    let segment = SegmentRequest {
        name: Some("Кофейни".into()),
        ..Default::default()
    };
    let segment = api.create_segment(id, &segment).await?.id;
    let offer = api.create_offer(id).await?;
    let text = OfferRequest {
        unified: Some("Обжарка под заказ".into()),
        ..Default::default()
    };
    api.update_offer(id, offer.id, offer.version, &text).await?;

    let [first, second] = ["кофе для кофейни на заказ", "обжарка кофе на заказ"];
    for value in [first, second] {
        let value = value.into();
        api.add_company_demand_keyword(id, &DemandKeywordInput { value })
            .await?;
    }
    let view = api.get_company_search(id).await?;
    let needs = Some(CompanySearchUnavailable::NeedsRelevance);
    assert_eq!(intent(&view).unavailable, needs);
    let create = |keys: &[&str]| CompanySearchCreate {
        intent: Intent::Transactional,
        phrase_keys: keys.iter().map(|&key| key.to_owned()).collect(),
        moves: vec![],
    };
    let early = api.create_company_search_group(id, &create(&[first])).await;
    assert_status(early, 422);
    for key in [first, second] {
        let mark = PhraseInput {
            key: key.into(),
            relevance: Some("high".into()),
            selected: None,
        };
        api.set_company_search_phrase(id, &mark).await?;
    }
    let view = api
        .create_company_search_group(id, &create(&[first]))
        .await?;
    let row = intent(&view);
    let (group, version) = (row.groups[0].id, row.groups[0].version);
    assert_eq!(row.candidates[0].key, second);
    let again = api.create_company_search_group(id, &create(&[first])).await;
    assert_status(again, 409);
    let update = CompanySearchUpdate {
        version,
        phrase_keys: vec![first.into(), second.into()],
        moves: vec![],
    };
    let view = api.update_company_search_group(id, group, &update).await?;
    assert_eq!(intent(&view).groups[0].phrases.len(), 2);
    let stale = api.update_company_search_group(id, group, &update);
    assert_status(stale.await, 409);
    // A new group takes a phrase from the first one.
    let mut moving = create(&[second]);
    moving.moves = vec![CompanySearchMove {
        group,
        version: intent(&view).groups[0].version,
        phrase_keys: vec![second.into()],
    }];
    let view = api.create_company_search_group(id, &moving).await?;
    let sizes = intent(&view).groups.iter().map(|row| row.phrases.len());
    assert_eq!(sizes.collect::<Vec<_>>(), [1, 1]);

    let mut draft = CompanyRsyaDraft {
        name: "Кофейни".into(),
        segment_id: Some(segment),
        page_key: Some("fixed:nowhere".into()),
        interests: "Кофе".into(),
        audience: None,
    };
    let refused = api.create_company_rsya_group(id, &draft);
    assert_status(refused.await, 422);
    draft.page_key = Some("fixed:catalog".into());
    let view = api.create_company_rsya_group(id, &draft).await?;
    let saved = &view.groups[0];
    assert_eq!(saved.interests, "Кофе");
    draft.audience = Some(RsyaAudience {
        include: "Был на сайте".into(),
        ..Default::default()
    });
    let update = CompanyRsyaUpdate {
        draft,
        version: saved.version,
    };
    let rsya = saved.id;
    let view = api.update_company_rsya_group(id, rsya, &update).await?;
    let audience = view.groups[0].audience.as_ref().unwrap();
    assert_eq!(audience.include, "Был на сайте");
    let stale = api.update_company_rsya_group(id, rsya, &update);
    assert_status(stale.await, 409);
    assert_eq!(api.get_company_rsya(id).await?, view);
    Ok(Company {
        segment,
        offer: offer.id,
        search: group,
        rsya,
    })
}

const SEARCH: CompanyLaunchPlacement = CompanyLaunchPlacement::Search;
const RSYA: CompanyLaunchPlacement = CompanyLaunchPlacement::Rsya;

fn launch_settings(offer: Uuid) -> CompanyLaunchSettings {
    CompanyLaunchSettings {
        headline: "Кофе для кофеен".into(),
        ad_text: "Обжарка\nпод заказ".into(),
        offer_id: Some(offer),
        page_key: Some("fixed:catalog".into()),
        utm_template: Some("utm_source=yandex".into()),
        period_start: Some(date("2027-01-04")),
        period_end: Some(date("2027-01-10")),
        strategy: "Ручная".into(),
        budget: "4800,00".into(),
        ad_images: None,
        ad_videos: None,
    }
}

async fn company_launch(api: &ApiClient, id: Uuid, company: &Company) -> Result<(), ApiError> {
    let group = company.search;
    let start = api.get_company_launch(id, SEARCH, group).await?;
    assert_eq!((start.version, start.final_url), (0, None));
    assert!(start.issues.contains(&CompanyLaunchIssue::PageMissing));
    // A group of the other placement is not found.
    let other = api.get_company_launch(id, RSYA, group);
    assert_status(other.await, 404);
    let mut input = CompanyLaunchInput {
        version: 0,
        settings: launch_settings(company.offer),
    };
    input.settings.page_key = Some("fixed:nowhere".into());
    let refused = api.save_company_launch(id, SEARCH, group, &input);
    assert_status(refused.await, 422);
    input.settings.page_key = Some("fixed:catalog".into());
    let saved = api.save_company_launch(id, SEARCH, group, &input).await?;
    assert_eq!((saved.version, &saved.settings), (1, &input.settings));
    let url = saved.final_url.unwrap();
    assert!(url.ends_with("/catalog?utm_source=yandex"), "{url}");
    let stale = api.save_company_launch(id, SEARCH, group, &input);
    assert_status(stale.await, 409);

    // РСЯ reads the page from its group and checks its images.
    let group = company.rsya;
    let mut settings = launch_settings(company.offer);
    settings.page_key = None;
    settings.ad_images = Some(CompanyLaunchImages {
        images: vec![RsyaImage {
            id: OTHER_GROUP.to_string(),
            width: 200,
            height: 200,
            ..image()
        }],
        preview_image: OTHER_GROUP.to_string(),
    });
    settings.ad_videos = Some(CompanyLaunchVideos {
        wide: Some("https://roastery.example/wide.mp4".into()),
        square: None,
        vertical: None,
    });
    let input = CompanyLaunchInput {
        version: 0,
        settings,
    };
    let saved = api.save_company_launch(id, RSYA, group, &input).await?;
    assert_eq!(saved.settings.ad_videos, input.settings.ad_videos);
    let issues = &saved.image_checks.unwrap()[0].issues;
    assert_eq!(*issues, [RsyaImageIssue::TooSmall]);
    assert_eq!(saved.rsya_segment.as_deref(), Some("Кофейни"));
    let view = api.get_company_rsya(id).await?;
    assert_eq!(view.segments[0].id, company.segment);
    Ok(())
}

fn approval(revision: &str) -> CompanyPlanApproval {
    CompanyPlanApproval {
        revision: revision.into(),
        expected_latest: None,
        budget: Some("4800".into()),
        clicks: Some(100),
        conversions: None,
        comparison_confirmed: false,
        shared_budget: None,
        vat_mode: Some(CompanyPlanVatMode::WithVat),
    }
}

/// Without a confirmed goal and a Direct account nothing can be approved or linked.
async fn unconnected(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    company: &Company,
) -> Result<(), ApiError> {
    let group = company.search;
    let plan = api.get_company_plan(id, SEARCH, group).await?;
    assert_eq!(plan.missing, [CompanyPlanMissing::Goal]);
    let refused = api
        .approve_company_plan(id, SEARCH, group, &approval("old"))
        .await;
    assert_status(refused, 409);
    let refused = api
        .approve_company_plan(id, SEARCH, group, &approval(&plan.revision))
        .await;
    assert_field(refused, "revision");
    let status = api.company_direct_status(id, SEARCH, group).await?;
    assert_eq!(status.status, DirectLaunchStatus::NoCampaign);
    let status = api.product_direct_status(id, product, SEARCH).await?;
    assert_eq!(status.gallery_target, Some(DirectGalleryTarget::Product));
    assert!(status.campaigns.is_empty() && status.approved.is_none());
    for read in [None, Some(true)] {
        let links = api.get_links(id, SEARCH, group, None, read).await?;
        assert_eq!(links.reason, Some(DirectAdLinkReason::AccountUnavailable));
        assert_eq!(links.ads[0].title, "Кофе для кофеен");
    }
    let link = |local_ad: &str| DirectAdLinkInput {
        local_ad: local_ad.into(),
        selection: selection(),
    };
    for (ad, field) in [("9", "local_ad"), ("1", "selection")] {
        let saved = api
            .save_link(id, SEARCH, group, None, None, &link(ad))
            .await;
        assert_field(saved, field);
    }
    Ok(())
}

fn selection() -> DirectAdSelection {
    DirectAdSelection {
        registry_id: OTHER_GROUP,
        group_id: "1".into(),
        ad_id: "1".into(),
    }
}

/// Another account finds none of the 52 operations.
async fn stranger(api: &ApiClient, id: Uuid, product: Uuid) {
    let tools = Tools { api, id, product };
    let group = OTHER_GROUP;
    let segment_id = None;
    let search_edit = SearchContentEdit::AdAdd;
    let jtbd = || "primary".to_owned();
    let check = || ("campaign:1".to_owned(), true);
    let settings = CompanyLaunchInput {
        version: 0,
        settings: launch_settings(group),
    };
    let draft = CompanyRsyaDraft {
        name: "Кофейни".into(),
        segment_id: None,
        page_key: None,
        interests: String::new(),
        audience: None,
    };
    let update = CompanyRsyaUpdate {
        draft: draft.clone(),
        version: 1,
    };
    let created = CompanySearchCreate {
        intent: Intent::Transactional,
        phrase_keys: vec![FIRST.into()],
        moves: vec![],
    };
    let searched = CompanySearchUpdate {
        version: 1,
        phrase_keys: vec![FIRST.into()],
        moves: vec![],
    };
    let link = DirectAdLinkInput {
        local_ad: "1".into(),
        selection: selection(),
    };
    let (key, checked) = check();
    let rsya_check = RsyaCheckInput { key, checked };
    let placement = RsyaPlacementInput {
        field: RsyaPlacementField::Reason,
        value: String::new(),
    };
    let target = VkAdsTargetFieldInput {
        field: VkAdsTargetField::Budget,
        value: "1".into(),
    };
    let status = VkAdsStageStatusInput {
        stage: VkAdsStage::Goal,
        value: VkAdsOverride::Auto,
    };
    let plan = VkAdsPlanInput {
        format: "image".into(),
        plan: 1,
    };
    let results = [
        tools.read().await.map(drop),
        api.add_search_group(id, product, &SearchGroupAddInput { jtbd: jtbd() })
            .await
            .map(drop),
        tools.search_edit(group, search_edit).await.map(drop),
        api.delete_search_group(id, product, group).await.map(drop),
        api.duplicate_search_group(id, product, group)
            .await
            .map(drop),
        tools.search_fixed(group, true).await.map(drop),
        tools.search_phrase(group, true, None).await.map(drop),
        tools.search_check(check().0).await.map(drop),
        tools.exclude(true).await.map(drop),
        tools.search_field(SearchField::Age, "18+").await.map(drop),
        api.set_search_segment(id, product, &SearchSegmentInput { segment_id })
            .await
            .map(drop),
        tools.period("2027-01-04", "2027-01-10").await.map(drop),
        tools.approve_search("x", None).await.map(drop),
        api.get_search_plan_version(id, product, group)
            .await
            .map(drop),
        api.add_rsya_group(id, product, &RsyaGroupAddInput { jtbd: jtbd() })
            .await
            .map(drop),
        tools.rsya_edit(group, RsyaGroupEdit::AdAdd).await.map(drop),
        api.delete_rsya_group(id, product, group).await.map(drop),
        api.duplicate_rsya_group(id, product, group).await.map(drop),
        tools.rsya_fixed(group, true).await.map(drop),
        tools
            .rsya_field(RsyaField::Geography, "Москва")
            .await
            .map(drop),
        api.set_rsya_check(id, product, &rsya_check).await.map(drop),
        api.add_rsya_placement(id, product).await.map(drop),
        api.edit_rsya_placement(id, product, "1", &placement)
            .await
            .map(drop),
        api.delete_rsya_placement(id, product, "1").await.map(drop),
        tools.approve_rsya("x", None, "5000").await.map(drop),
        api.get_rsya_plan_version(id, product, group)
            .await
            .map(drop),
        tools
            .master(MasterCampaignField::Notes, "x")
            .await
            .map(drop),
        api.set_master_segment(id, product, &MasterCampaignSegmentInput { segment_id })
            .await
            .map(drop),
        api.get_vk_ads(id, product).await.map(drop),
        tools.vk(VkAdsField::Age, "18+").await.map(drop),
        tools.vk_launch(true).await.map(drop),
        api.set_vk_plan(id, product, &plan).await.map(drop),
        api.set_vk_stage_status(id, product, &status)
            .await
            .map(drop),
        api.set_vk_target_field(id, product, &target)
            .await
            .map(drop),
        api.set_vk_target_segment(id, product, &VkAdsTargetSegmentInput { segment_id })
            .await
            .map(drop),
        api.add_vk_creative(id, product, &VkAdsCreativeAddInput { idea: None })
            .await
            .map(drop),
        tools
            .creative(group, VkAdsCreativeField::Text, "x")
            .await
            .map(drop),
        api.delete_vk_creative(id, product, group).await.map(drop),
        api.get_company_search(id).await.map(drop),
        api.create_company_search_group(id, &created)
            .await
            .map(drop),
        api.update_company_search_group(id, group, &searched)
            .await
            .map(drop),
        api.get_company_rsya(id).await.map(drop),
        api.create_company_rsya_group(id, &draft).await.map(drop),
        api.update_company_rsya_group(id, group, &update)
            .await
            .map(drop),
        api.get_company_launch(id, SEARCH, group).await.map(drop),
        api.save_company_launch(id, SEARCH, group, &settings)
            .await
            .map(drop),
        api.get_company_plan(id, SEARCH, group).await.map(drop),
        api.approve_company_plan(id, SEARCH, group, &approval("x"))
            .await
            .map(drop),
        api.company_direct_status(id, SEARCH, group).await.map(drop),
        api.product_direct_status(id, product, SEARCH)
            .await
            .map(drop),
        api.get_links(id, SEARCH, group, Some(product), None)
            .await
            .map(drop),
        api.save_link(id, SEARCH, group, None, None, &link)
            .await
            .map(drop),
    ];
    assert_eq!(results.len(), 52);
    for (index, result) in results.into_iter().enumerate() {
        let status = result.as_ref().err().and_then(ApiError::status);
        assert_eq!(status, Some(404), "operation {index}: {result:?}");
    }
}

/// Everything that needs no provider grant, on a new account.
pub async fn exercise(origin: &str, email: String) -> Result<(), ApiError> {
    let api = client(origin)?;
    assert!(email.ends_with("@example.test"));
    register(&api, &email).await?;
    let project = CreateProjectRequest {
        name: "Synthetic G03 ads".into(),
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
    pages(&api, id, product, LANDING).await?;
    let tools = Tools {
        api: &api,
        id,
        product,
    };
    // Boxed: together these futures would overflow the 1 MiB stack of a debug WASM build.
    Box::pin(search(tools)).await?;
    Box::pin(rsya(tools)).await?;
    Box::pin(master(tools)).await?;
    Box::pin(vk(tools)).await?;
    let company = Box::pin(company_groups(&api, id)).await?;
    Box::pin(company_launch(&api, id, &company)).await?;
    Box::pin(unconnected(&api, id, product, &company)).await?;

    api.logout().await?;
    assert_status(tools.read().await, 401);
    register(&api, &format!("other-{email}")).await?;
    Box::pin(stranger(&api, id, product)).await;
    api.logout().await
}

/// The approvals and the facts of Direct, on a project whose Metrika and Direct
/// are connected and whose Search campaign is confirmed for the product. Used once.
pub async fn exercise_sources(origin: &str, fixture: Value) -> Result<(), ApiError> {
    let api = client(origin)?;
    let text = |key: &str| fixture[key].as_str().unwrap().to_owned();
    let uuid = |key: &str| text(key).parse::<Uuid>().unwrap();
    api.login(&LoginRequest {
        email: text("email"),
        password: text("password"),
    })
    .await?;
    let (id, product) = (uuid("project"), uuid("product"));
    let fields = MetrikaFields {
        counter_id: Some("3001".into()),
        ..Default::default()
    };
    api.set_metrika_fields(id, &fields).await?;
    let goal = MetrikaPrimaryGoalInput {
        goal_id: "501".into(),
        state: Some(MetrikaGoalState::Works),
    };
    api.set_metrika_primary_goal(id, &goal).await?;
    let goal = ProductYandexGoalInput {
        goal_id: "502".into(),
    };
    api.set_product_yandex_goal(id, product, &goal).await?;
    pages(&api, id, product, &text("product_url")).await?;
    let tools = Tools {
        api: &api,
        id,
        product,
    };
    let group = Box::pin(ready_search_group(tools)).await?;
    Box::pin(product_plans(tools, group)).await?;
    Box::pin(product_links(tools, group)).await?;
    Box::pin(company_plans(&api, id)).await?;
    api.logout().await
}

async fn product_plans(tools: Tools<'_>, group: Uuid) -> Result<(), ApiError> {
    let Tools { api, id, product } = tools;
    tools.search_fixed(group, true).await?;
    tools.period("2027-01-04", "2027-01-10").await?;
    for (field, value) in [
        (SearchField::Currency, "rub"),
        (SearchField::AttributionModel, "Последний переход"),
        (SearchField::VatMode, "С НДС"),
    ] {
        tools.search_field(field, value).await?;
    }
    let ads = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14].map(|n| format!("group:{group}:ad:{n}"));
    let checks = (1..=16).map(|n| format!("campaign:{n}"));
    let checks = checks.chain((1..=9).map(|n| format!("group:{group}:{n}")));
    for key in checks.chain(ads) {
        tools.search_check(key).await?;
    }
    let plan = tools.read().await?.search.plan;
    assert_eq!(plan.approval_missing, [], "{plan:?}");
    assert_eq!(plan.goal.as_ref().unwrap().id, "502");
    assert_status(tools.approve_search("old", None).await, 409);
    let revision = plan.revision.unwrap();
    let saved = tools.approve_search(&revision, None).await?.search.plan;
    assert!(saved.up_to_date);
    let version = saved.approved.unwrap();
    let snapshot = &version.snapshot;
    assert_eq!(snapshot.placement, EvaluationTool::YandexSearch);
    assert_eq!(
        (snapshot.product_id, snapshot.groups[0].id),
        (product, group)
    );
    assert_eq!(snapshot.goal.counter_id, "3001");
    let read = api.get_search_plan_version(id, product, version.id).await?;
    assert_eq!(read, version);

    let (rsya, _) = ready_rsya_group(tools).await?;
    let plan = tools.rsya_fixed(rsya, true).await?.rsya.plan;
    assert_eq!(plan.missing, [], "{plan:?}");
    assert_status(tools.approve_rsya("old", None, "5000").await, 409);
    let saved = tools.approve_rsya(&plan.revision, None, "5000,50").await?;
    let version = saved.rsya.plan.approved.unwrap();
    let snapshot = &version.snapshot;
    assert_eq!(
        (snapshot.budget.as_str(), &*snapshot.currency),
        ("5000.5", "RUB")
    );
    assert_eq!(snapshot.source.placement, EvaluationTool::YandexRsya);
    assert_eq!(snapshot.source.groups[0].id, rsya);
    let read = api.get_rsya_plan_version(id, product, version.id).await?;
    assert_eq!(read, version);

    let status = api.product_direct_status(id, product, SEARCH).await?;
    assert_eq!(status.status, DirectLaunchStatus::Available, "{status:?}");
    assert_eq!(status.campaigns[0].name, "Traffic product");
    let approved = status.approved.unwrap();
    assert_eq!(approved.vat_mode.as_deref(), Some("С НДС"));
    let status = api.product_direct_status(id, product, RSYA).await?;
    assert_eq!(status.approved.unwrap().amount.as_deref(), Some("5000.5"));
    Ok(())
}

/// Links a saved ad of the group to an ad that Direct has for the same page.
async fn product_links(tools: Tools<'_>, group: Uuid) -> Result<(), ApiError> {
    let Tools { api, id, product } = tools;
    let product = Some(product);
    let start = api.get_links(id, SEARCH, group, product, None).await?;
    assert_eq!(start.ads.len(), 2);
    assert!(start.ads.iter().all(|ad| ad.linked.is_none()));
    let fresh = api
        .get_links(id, SEARCH, group, product, Some(true))
        .await?;
    assert_eq!(fresh.reason, None, "{fresh:?}");
    let candidate = &fresh.candidates[0];
    assert_eq!(candidate.campaign_id, "7301");
    let selection = candidate.selection.clone();
    assert_eq!((&*selection.group_id, &*selection.ad_id), ("14", "4"));
    let link = DirectAdLinkInput {
        local_ad: "1".into(),
        selection: selection.clone(),
    };
    let saved = api
        .save_link(id, SEARCH, group, product, None, &link)
        .await?;
    assert_eq!(saved.ads[0].linked.as_ref(), Some(&selection));
    let fresh = api
        .get_links(id, SEARCH, group, product, Some(true))
        .await?;
    let compared = fresh.ads[0].comparison.as_ref().unwrap();
    assert_eq!(compared.state, DirectAdComparisonState::Current);
    assert_eq!(compared.ad_id, "4");
    let read = &fresh.search_groups[0];
    assert!(!read.refresh_failed, "{read:?}");
    // The seeded product has no type, so it is not known to be goods.
    assert_eq!(read.gallery_target, None);
    let facts = read.facts.as_ref().unwrap();
    assert_eq!(facts.group_name.as_deref(), Some("Кофе Эфиопия"));
    assert_eq!(facts.keywords.as_ref().unwrap()[0].text, "кофе эфиопия");
    assert_eq!(facts.ads.as_ref().unwrap()[0].id, "4");
    // The saved facts are answered without asking Direct again.
    let kept = api.get_links(id, SEARCH, group, product, None).await?;
    assert_eq!(kept.search_groups, fresh.search_groups);
    Ok(())
}

async fn company_plans(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let company = company_groups(api, id).await?;
    company_launch(api, id, &company).await?;
    let (search, rsya) = (company.search, company.rsya);
    let plan = api.get_company_plan(id, SEARCH, search).await?;
    assert_eq!(plan.missing, []);
    let source = plan.source.as_ref().unwrap();
    assert_eq!(
        (&*source.goal.id, &*source.page.key),
        ("501", "fixed:catalog")
    );
    let mut negative = approval(&plan.revision);
    negative.conversions = Some(-1.0);
    let refused = api.approve_company_plan(id, SEARCH, search, &negative);
    assert_field(refused.await, "conversions");
    // One campaign budget is approved here and shared with the РСЯ plan.
    let mut input = approval(&plan.revision);
    input.budget = None;
    input.shared_budget = Some(CompanySharedBudgetInput::Approve {
        campaign_key: OTHER_GROUP,
        name: "ЕПК Кофе".into(),
        budget: "5 000".into(),
    });
    let saved = api.approve_company_plan(id, SEARCH, search, &input).await?;
    let shared = &saved.campaign_budgets[0];
    assert_eq!(shared.snapshot.budget, "5000");
    let snapshot = &saved.versions[0].snapshot;
    assert_eq!(snapshot.shared_budget_id, Some(shared.id));
    assert_eq!(snapshot.vat_mode, Some(CompanyPlanVatMode::WithVat));
    assert_eq!(snapshot.source.strategy.as_deref(), Some("Ручная"));
    let plan = api.get_company_plan(id, RSYA, rsya).await?;
    let mut input = approval(&plan.revision);
    let version_id = shared.id;
    input.shared_budget = Some(CompanySharedBudgetInput::Existing { version_id });
    let saved = api.approve_company_plan(id, RSYA, rsya, &input).await?;
    let snapshot = &saved.versions[0].snapshot;
    assert_eq!(snapshot.budget.as_deref(), Some("4800"));
    assert_eq!(snapshot.source.placement, EvaluationTool::YandexRsya);
    assert_eq!(saved, api.get_company_plan(id, RSYA, rsya).await?);
    let status = api.company_direct_status(id, SEARCH, search).await?;
    assert_eq!(status.status, DirectLaunchStatus::NoCampaign);
    assert_eq!(status.gallery_target, Some(DirectGalleryTarget::Catalog));
    let approved = status.approved.unwrap();
    assert_eq!(approved.strategy_text.as_deref(), Some("Ручная"));
    let links = api.get_links(id, SEARCH, search, None, Some(true)).await?;
    assert_eq!(links.reason, Some(DirectAdLinkReason::NoConfirmation));
    Ok(())
}
