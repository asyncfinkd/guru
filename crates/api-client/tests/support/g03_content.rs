//! Real typed Gate 3 content journey: messages and creatives, the content plan
//! with its materials and visualization, the company blog and the calendar.
use guru_api_client::{ApiClient, ApiError, contracts::*};

const LANDING: &str = "https://roastery.example/ethiopia";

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

/// The company's operations (`product: None`) or the same ones of a product.
#[derive(Clone, Copy)]
struct Owner<'a> {
    api: &'a ApiClient,
    id: Uuid,
    product: Option<Uuid>,
}

macro_rules! scoped {
    ($owner:ident, $company:ident, $product:ident $(, $arg:expr)*) => {
        match $owner.product {
            Some(product) => $owner.api.$product($owner.id, product $(, $arg)*).await,
            None => $owner.api.$company($owner.id $(, $arg)*).await,
        }
    };
}

impl Owner<'_> {
    async fn message(self) -> Result<ImplementationMessage, ApiError> {
        scoped!(self, get_company_message, get_product_message)
    }
    async fn logic(self) -> Result<MessageLogic, ApiError> {
        scoped!(self, get_company_message_logic, get_product_message_logic)
    }
    async fn variant(
        self,
        stage: MessageStage,
        variant: u32,
        text: &str,
    ) -> Result<ImplementationMessage, ApiError> {
        let body = MessageVariantInput {
            stage,
            variant,
            text: text.into(),
        };
        scoped!(
            self,
            set_company_message_variant,
            set_product_message_variant,
            &body
        )
    }
    async fn choice(
        self,
        stage: MessageStage,
        variant: Option<u32>,
    ) -> Result<ImplementationMessage, ApiError> {
        let body = MessageChoiceInput { stage, variant };
        scoped!(
            self,
            set_company_message_choice,
            set_product_message_choice,
            &body
        )
    }
    async fn creative(self) -> Result<CreativeView, ApiError> {
        scoped!(self, get_company_creative, get_product_creative)
    }
    async fn approve(self, body: &CreativeApproval) -> Result<CreativeView, ApiError> {
        scoped!(
            self,
            approve_company_creative,
            approve_product_creative,
            body
        )
    }
    async fn plan(self, priority: Option<PlanPriority>) -> Result<ContentPlan, ApiError> {
        scoped!(self, get_content_plan, get_product_content_plan, priority)
    }
    async fn visualization(
        self,
        priority: Option<PlanPriority>,
        week: Option<NaiveDate>,
    ) -> Result<PlanVisualization, ApiError> {
        scoped!(
            self,
            get_plan_visualization,
            get_product_plan_visualization,
            priority,
            week
        )
    }
    async fn period(self, count: i64, unit: PlanPeriodUnit) -> Result<(), ApiError> {
        let body = PlanPeriodInput { count, unit };
        scoped!(self, set_plan_period, set_product_plan_period, &body)
    }
    async fn base(self, body: &PlanBaseInput) -> Result<(), ApiError> {
        scoped!(self, set_plan_base, set_product_plan_base, body)
    }
    async fn add(self, row: PlanRow, topic: PlanTopic) -> Result<PlanActivityCreated, ApiError> {
        let body = PlanActivityInput { row, topic };
        scoped!(self, add_plan_activity, add_product_plan_activity, &body)
    }
    async fn schedule(self, activity: Uuid, date: Option<NaiveDate>) -> Result<(), ApiError> {
        let body = PlanActivityDateInput {
            scheduled_date: date,
        };
        scoped!(
            self,
            set_plan_activity_date,
            set_product_plan_activity_date,
            activity,
            &body
        )
    }
    async fn bind(self, activity: Uuid, creative_id: Uuid) -> Result<(), ApiError> {
        let body = ActivityCreativeInput { creative_id };
        scoped!(
            self,
            bind_company_activity_creative,
            bind_product_activity_creative,
            activity,
            &body
        )
    }
    async fn remove(self, activity: Uuid) -> Result<(), ApiError> {
        scoped!(
            self,
            delete_plan_activity,
            delete_product_plan_activity,
            activity
        )
    }
    async fn materials(self) -> Result<MaterialPlan, ApiError> {
        scoped!(self, get_company_materials, get_product_materials)
    }
    async fn save_material(self, body: &MaterialInput) -> Result<MaterialPlan, ApiError> {
        scoped!(self, save_company_material, save_product_material, body)
    }
}

fn after(date: NaiveDate, days: usize) -> NaiveDate {
    date.iter_days().nth(days).unwrap()
}

fn approval(view: &CreativeView, headline: &str) -> CreativeApproval {
    CreativeApproval {
        source_revision: view.source_revision.clone(),
        expected_version: view.approved.as_ref().map(|version| version.id),
        content: CreativeContent {
            headline: headline.into(),
            description: "Обжарка в день заказа".into(),
            call_to_action: "Выбрать".into(),
            media_kind: CreativeMediaKind::Photo,
            media_url: "https://roastery.example/ethiopia.jpg".into(),
            landing_url: LANDING.into(),
        },
    }
}

fn event(title: &str, date: NaiveDate) -> CalendarEventInput {
    CalendarEventInput {
        title: title.into(),
        date: date.to_string(),
        r#type: "campaign".into(),
        preparation: String::new(),
        tool: "yandex_direct".into(),
        format: "Баннер".into(),
        details: String::new(),
        product_ids: vec![],
        yearly: false,
        source: String::new(),
        checked: String::new(),
        geography: String::new(),
        revision: None,
    }
}

async fn register(api: &ApiClient, email: &str, password: &str) -> Result<(), ApiError> {
    api.register(&RegisterRequest {
        email: email.into(),
        password: password.into(),
        name: "Synthetic G03 content".into(),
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
    // Derived from the unique synthetic email at run time, not a literal.
    let password = format!("passphrase-{email}");
    register(&api, &email, &password).await?;
    let project = CreateProjectRequest {
        name: "Synthetic G03 content".into(),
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
    let company = Owner {
        api: &api,
        id,
        product: None,
    };
    let goods = Owner {
        product: Some(product),
        ..company
    };
    let today = api
        .get_calendar(id, None, None, None, None, None)
        .await?
        .view
        .today;

    let company_creative = message(company).await?;
    // The product has its own message, creative and plan.
    assert_eq!(goods.message().await?.chosen, 0);
    let product_creative = message(goods).await?;
    let company_activity = plan(company, company_creative, product_creative, today).await?;
    plan(goods, product_creative, company_creative, today).await?;
    docks(company, company_activity).await?;
    tools(&api, id).await?;
    materials(company, company_creative, today).await?;
    materials(goods, product_creative, today).await?;
    let article = blog(&api, id, product, today).await?;
    let event = calendar(&api, id, product, today).await?;

    api.logout().await?;
    assert_status(company.message().await, 401);
    let stranger = format!("other-{email}");
    register(&api, &stranger, &format!("passphrase-{stranger}")).await?;
    for owner in [company, goods] {
        hidden(owner, company_activity, company_creative, today).await;
    }
    let dock = PlanToolDockInput {
        activity: None,
        group: ImplementationToolGroup::Pr,
    };
    assert_status(api.set_plan_tool_dock(id, &dock).await, 404);
    assert_status(api.get_company_tools(id).await, 404);
    let input = service(ImplementationTool::Loyalty, "x");
    assert_status(api.set_company_tool_service(id, &input).await, 404);
    let day = PlanArticleDateInput {
        scheduled_date: None,
    };
    assert_status(api.set_plan_article_date(id, article, &day).await, 404);
    assert_status(api.get_company_blog(id).await, 404);
    assert_status(api.add_blog_article(id).await, 404);
    let edit = BlogEdit::AddFaq;
    assert_status(api.edit_blog_article(id, article, &edit).await, 404);
    let read = api.get_calendar(id, None, None, None, None, None).await;
    assert_status(read, 404);
    let input = self::event("Чужое", today);
    assert_status(api.add_calendar_event(id, &input).await, 404);
    let mut input = input;
    input.revision = Some("1".into());
    assert_status(api.edit_calendar_event(id, event, &input).await, 404);
    let act = CalendarActionInput {
        action: CalendarAction::Done,
        date: today.to_string(),
        revision: "1".into(),
    };
    assert_status(api.act_on_calendar_event(id, event, &act).await, 404);
    let note = CalendarNoteInput {
        period: String::new(),
    };
    assert_status(api.set_calendar_note(id, &note).await, 404);
    let occasion = occasion(None, "");
    assert_status(api.set_calendar_plan(id, &occasion).await, 404);
    Ok(())
}

/// Every operation of a scope answers a stranger with 404.
async fn hidden(owner: Owner<'_>, activity: Uuid, creative: Uuid, today: NaiveDate) {
    assert_status(owner.message().await, 404);
    assert_status(owner.logic().await, 404);
    assert_status(owner.variant(MessageStage::Discover, 0, "x").await, 404);
    assert_status(owner.choice(MessageStage::Discover, None).await, 404);
    assert_status(owner.creative().await, 404);
    let view = CreativeView {
        approved: None,
        proposal: CreativeProposal {
            call_to_action: String::new(),
            description: String::new(),
            headline: String::new(),
            landing_url: String::new(),
        },
        source_revision: "0".into(),
    };
    assert_status(owner.approve(&approval(&view, "x")).await, 404);
    assert_status(owner.plan(None).await, 404);
    assert_status(owner.visualization(None, None).await, 404);
    assert_status(owner.period(1, PlanPeriodUnit::Week).await, 404);
    let base = PlanBaseInput {
        ad: Some(PlanBaseAd::None),
        format: None,
    };
    assert_status(owner.base(&base).await, 404);
    assert_status(owner.add(PlanRow::Pr, PlanTopic::Newsbreak).await, 404);
    assert_status(owner.schedule(activity, None).await, 404);
    assert_status(owner.bind(activity, creative).await, 404);
    assert_status(owner.remove(activity).await, 404);
    assert_status(owner.materials().await, 404);
    let input = material(Uuid::from_u128(1), creative, today);
    assert_status(owner.save_material(&input).await, 404);
}

/// Variants, the choice, the logic and an approved creative.
async fn message(owner: Owner<'_>) -> Result<Uuid, ApiError> {
    let empty = owner.message().await?;
    assert_eq!(empty.label, MessageLabel::Draft);
    assert_eq!(empty.stages.len(), 3);
    assert_eq!(empty.stages[0].variants[1].text, "");
    assert_status(owner.variant(MessageStage::Discover, 0, " ").await, 422);
    assert_status(owner.choice(MessageStage::Discover, Some(0)).await, 422);
    let written = owner
        .variant(MessageStage::Discover, 0, "  Кофе свежей обжарки ")
        .await?;
    assert_eq!(written.stages[0].variants[0].text, "Кофе свежей обжарки");
    let chosen = owner.choice(MessageStage::Discover, Some(0)).await?;
    assert_eq!(chosen.stages[0].selected, Some(0));
    assert_eq!(chosen.label, MessageLabel::Chosen);
    owner
        .variant(MessageStage::Return, 2, "Закажите снова")
        .await?;
    assert_eq!(owner.choice(MessageStage::Return, Some(2)).await?.chosen, 2);
    let cleared = owner.choice(MessageStage::Return, None).await?;
    assert_eq!((cleared.stages[2].selected, cleared.chosen), (None, 1));

    let logic = owner.logic().await?;
    assert!(!logic.formulation.is_empty() && !logic.review.is_empty());
    assert!(!logic.missing.is_empty());

    let draft = owner.creative().await?;
    assert!(draft.approved.is_none());
    let first = approval(&draft, "Кофе свежей обжарки");
    let approved = owner.approve(&first).await?.approved.unwrap();
    assert!(!approved.stale);
    assert_eq!(approved.content, first.content);
    let read = owner.creative().await?;
    assert_eq!(read.approved.as_ref().unwrap().id, approved.id);
    let mut stale = approval(&read, "Другой заголовок");
    stale.source_revision = "0".into();
    assert_status(owner.approve(&stale).await, 409);
    Ok(approved.id)
}

/// Period, base, activities with their days and creatives, and the calendar view.
async fn plan(
    owner: Owner<'_>,
    creative: Uuid,
    foreign: Uuid,
    today: NaiveDate,
) -> Result<Uuid, ApiError> {
    let fresh = owner.plan(None).await?;
    assert_eq!(fresh.priority, PlanPriority::Base);
    assert_eq!(fresh.creative_id, Some(creative));
    assert_eq!(fresh.progress.company.is_some(), owner.product.is_none());
    let all = owner.plan(Some(PlanPriority::All)).await?;
    assert_eq!(all.priority, PlanPriority::All);
    assert!(all.directions.iter().all(|direction| direction.visible));

    assert_status(owner.period(0, PlanPeriodUnit::Week).await, 422);
    owner.period(2, PlanPeriodUnit::Month).await?;
    let base = PlanBaseInput {
        format: Some(PlanBaseFormat::Carousel),
        ad: Some(PlanBaseAd::None),
    };
    owner.base(&base).await?;
    let changed = owner.plan(None).await?;
    assert_eq!(changed.period.count, 2);
    assert_eq!(changed.period.unit, PlanPeriodUnit::Month);
    assert_eq!(changed.base_format, PlanBaseFormat::Carousel);
    assert_eq!(changed.base_ad, PlanBaseAd::None);
    owner.period(1, PlanPeriodUnit::Week).await?;

    // The first topic which this scope offers for a row of the chosen stage.
    let discover = &all.directions[0];
    assert_eq!(discover.message.as_deref(), Some("Кофе свежей обжарки"));
    let mut offered = discover
        .rows
        .iter()
        .filter(|row| row.kind.is_some())
        .flat_map(|row| row.topics.iter().map(|topic| (row.row, topic.topic)));
    let (row, topic) = offered.next().unwrap();
    let removed = owner.add(row, topic).await?.id;
    owner.remove(removed).await?;
    assert_status(owner.remove(removed).await, 404);
    let activity = owner.add(row, topic).await?.id;
    assert_status(owner.add(row, topic).await, 422);
    let bank = owner.visualization(Some(PlanPriority::All), None).await?;
    assert!(bank.bank.iter().any(|item| item.id == activity));

    owner.schedule(activity, Some(today)).await?;
    let week = owner
        .visualization(Some(PlanPriority::All), Some(today))
        .await?;
    let day = week.days.iter().find(|day| day.date == today).unwrap();
    assert!(day.items.iter().any(|item| item.id == activity));
    let next = owner
        .visualization(Some(PlanPriority::All), Some(week.week.next))
        .await?;
    assert_eq!(next.week.start, week.week.next);
    assert_eq!(next.week.previous, week.week.start);

    // Only the approved creative of the same scope can be bound.
    assert_field(owner.bind(activity, foreign).await, "creative_id");
    owner.bind(activity, creative).await?;
    let bound = owner.plan(Some(PlanPriority::All)).await?;
    let shown = bound.directions[0].activities.iter();
    let shown = shown.clone().find(|item| item.id == activity).unwrap();
    assert_eq!(shown.scheduled_date, Some(today));
    assert_eq!(shown.creative_id, Some(creative));
    assert!(!shown.creative_stale);

    owner.schedule(activity, None).await?;
    Ok(activity)
}

/// Only the company opens a tool at an activity, and only at one of its group.
async fn docks(owner: Owner<'_>, activity: Uuid) -> Result<(), ApiError> {
    let read = owner.plan(Some(PlanPriority::All)).await?;
    let mut shown = read.directions.iter().flat_map(|d| &d.activities);
    let group = shown.find(|item| item.id == activity).unwrap().tool;
    let activity = match group {
        Some(_) => activity,
        None => owner.add(PlanRow::Pr, PlanTopic::Newsbreak).await?.id,
    };
    let group = group.unwrap_or(ImplementationToolGroup::Pr);
    let other = PlanToolDockInput {
        activity: Some(activity),
        group: match group {
            ImplementationToolGroup::Email => ImplementationToolGroup::Pr,
            _ => ImplementationToolGroup::Email,
        },
    };
    assert_status(owner.api.set_plan_tool_dock(owner.id, &other).await, 422);
    let mut dock = PlanToolDockInput {
        activity: Some(activity),
        group,
    };
    owner.api.set_plan_tool_dock(owner.id, &dock).await?;
    let docks = owner.plan(None).await?.docks;
    assert_eq!((docks[0].activity, docks[0].group), (activity, group));
    dock.activity = None;
    owner.api.set_plan_tool_dock(owner.id, &dock).await?;
    assert!(owner.plan(None).await?.docks.is_empty());
    Ok(())
}

fn service(tool: ImplementationTool, name: &str) -> ToolServiceInput {
    ToolServiceInput {
        tool,
        service: Some(name.into()),
    }
}

/// The services of the company's tools: trimmed, cleared and refused.
async fn tools(api: &ApiClient, id: Uuid) -> Result<(), ApiError> {
    let chosen = |tools: CompanyTools| {
        let mut groups = tools.groups.into_iter();
        let group = groups.find(|view| view.group == ImplementationToolGroup::Pr);
        let tool = group.unwrap().tools.remove(0);
        assert_eq!(tool.tool, ImplementationTool::PrPublications);
        assert_eq!(tool.stage, ToolStage::Aware);
        assert_eq!(tool.status, ImplementationToolStatus::NoImplementation);
        assert!(tool.choose_service);
        tool.service
    };
    let read = api.get_company_tools(id).await?;
    assert_eq!(read.groups.len(), 8);
    assert_eq!(chosen(read), None);
    let pr = ImplementationTool::PrPublications;
    let input = service(pr, "  Pressfeed ");
    let saved = api.set_company_tool_service(id, &input).await?;
    assert_eq!(chosen(saved).as_deref(), Some("Pressfeed"));
    let read = api.get_company_tools(id).await?;
    assert_eq!(chosen(read).as_deref(), Some("Pressfeed"));
    // A tool with its own service has nothing to choose.
    let fixed = service(ImplementationTool::EmailCrm, "Mailchimp");
    assert_status(api.set_company_tool_service(id, &fixed).await, 422);
    let long = service(pr, &"я".repeat(201));
    assert_status(api.set_company_tool_service(id, &long).await, 422);
    let input = service(pr, " ");
    let cleared = api.set_company_tool_service(id, &input).await?;
    assert_eq!(chosen(cleared), None);
    Ok(())
}

fn material(id: Uuid, creative_id: Uuid, date: NaiveDate) -> MaterialInput {
    MaterialInput {
        id,
        creative_id,
        revision: None,
        bind_existing: false,
        date,
        content: MaterialContent {
            row: PlanRow::Article,
            platform: "tilda_blog".into(),
            headline: "Как выбрать кофе".into(),
            description: "Коротко о выборе".into(),
            call_to_action: "Читать".into(),
            media_kind: CreativeMediaKind::Photo,
            media_url: "https://roastery.example/ethiopia.jpg".into(),
            landing_url: LANDING.into(),
            stage: None,
            context: None,
        },
    }
}

async fn materials(owner: Owner<'_>, creative: Uuid, today: NaiveDate) -> Result<(), ApiError> {
    let empty = owner.materials().await?;
    assert_eq!(empty.creative.unwrap().id, creative);
    assert!(empty.materials.is_empty());
    let known =
        |option: &MaterialOption| option.row == PlanRow::Article && option.platform == "tilda_blog";
    assert!(empty.options.iter().any(known));
    // The page names a new material itself.
    let id = Uuid::from_u128(creative.as_u128() ^ 1);
    let mut input = material(id, creative, today);
    let saved = owner.save_material(&input).await?;
    let first = saved.materials.iter().find(|item| item.id == id).unwrap();
    assert_eq!(first.content, input.content);
    input.revision = Some(first.revision);
    input.date = after(today, 1);
    input.content.stage = Some(MessageStage::Return);
    let moved = owner.save_material(&input).await?;
    let second = moved.materials.iter().find(|item| item.id == id).unwrap();
    assert_eq!(second.date, input.date);
    assert_eq!(second.content.stage, Some(MessageStage::Return));
    assert_status(owner.save_material(&input).await, 409);
    let calendar = owner
        .api
        .get_calendar(owner.id, None, None, None, None, None);
    assert!(calendar.await?.creative_material_ids.contains(&id));
    Ok(())
}

async fn blog(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    today: NaiveDate,
) -> Result<Uuid, ApiError> {
    assert_eq!(api.get_company_blog(id).await?.count, 0);
    let added = api.add_blog_article(id).await?;
    assert_eq!((added.count, added.articles[0].toc.len()), (1, 1));
    let article = added.articles[0].id;
    let edit = async |edit: BlogEdit| {
        let blog = api.edit_blog_article(id, article, &edit).await?;
        Ok::<_, ApiError>(blog.articles.into_iter().next().unwrap())
    };
    let title = BlogEdit::Field {
        field: BlogArticleField::Title,
        value: "Как выбрать кофе".into(),
    };
    assert_eq!(edit(title).await?.fields["title"], "Как выбрать кофе");
    let day = BlogEdit::Field {
        field: BlogArticleField::PublicationDate,
        value: today.to_string(),
    };
    assert_eq!(edit(day).await?.publication_day, Some(today));
    let value = String::from("Введение");
    assert_eq!(
        edit(BlogEdit::Toc { index: 0, value }).await?.toc,
        ["Введение"]
    );
    assert_status(edit(BlogEdit::RemoveToc { index: 0 }).await, 422);
    assert_eq!(edit(BlogEdit::AddToc).await?.toc.len(), 2);
    assert_eq!(edit(BlogEdit::RemoveToc { index: 1 }).await?.toc.len(), 1);
    let question = BlogEdit::Faq {
        index: 0,
        part: BlogFaqPart::Question,
        value: "Почему?".into(),
    };
    assert_eq!(edit(question).await?.faq[0].question, "Почему?");
    assert_eq!(edit(BlogEdit::AddFaq).await?.faq.len(), 2);
    assert_eq!(edit(BlogEdit::RemoveFaq { index: 1 }).await?.faq.len(), 1);

    let kind = BlogBlockKind::Paragraph;
    let paragraph = edit(BlogEdit::AddBlock { kind }).await?.blocks[0].id;
    let kind = BlogBlockKind::Image;
    let image = edit(BlogEdit::AddBlock { kind }).await?.blocks[1].id;
    let set = |block, field| BlogEdit::Block {
        block,
        field,
        value: "https://roastery.example/a.png".into(),
    };
    let written = edit(set(image, BlogBlockField::Src)).await?;
    assert_eq!(written.blocks[1].src, "https://roastery.example/a.png");
    assert_status(edit(set(image, BlogBlockField::Text)).await, 422);
    let down = |block| BlogEdit::MoveBlock {
        block,
        direction: BlogMoveDirection::Down,
    };
    assert_eq!(edit(down(paragraph)).await?.blocks[0].id, image);
    assert_status(edit(down(paragraph)).await, 422);
    let left = edit(BlogEdit::RemoveBlock { block: image }).await?.blocks;
    assert_eq!((left.len(), left[0].id), (1, paragraph));
    let link = |product, linked| BlogEdit::Product { linked, product };
    assert_status(edit(link(Uuid::nil(), true)).await, 422);
    assert_eq!(edit(link(product, true)).await?.products, [product]);
    assert!(edit(link(product, false)).await?.products.is_empty());

    // Its day in the company's plan.
    let mut day = PlanArticleDateInput {
        scheduled_date: Some(after(today, 1)),
    };
    api.set_plan_article_date(id, article, &day).await?;
    let week = api
        .get_plan_visualization(id, None, day.scheduled_date)
        .await?;
    let mut items = week.days.iter().flat_map(|day| &day.items);
    let shown = items.find(|item| item.id == article).unwrap();
    assert_eq!(shown.source, PlanCalendarSource::Article);
    day.scheduled_date = None;
    api.set_plan_article_date(id, article, &day).await?;
    let unknown = api.set_plan_article_date(id, Uuid::from_u128(1), &day);
    assert_status(unknown.await, 404);
    Ok(article)
}

fn occasion(product_id: Option<Uuid>, campaign: &str) -> CalendarPlanInput {
    CalendarPlanInput {
        key: "q4__unity_day".into(),
        product_id,
        decision: (!campaign.is_empty()).then_some(CalendarDecision::Use),
        campaign: campaign.into(),
        preparation: String::new(),
    }
}

async fn calendar(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    today: NaiveDate,
) -> Result<Uuid, ApiError> {
    let date = after(today, 5);
    let on = date.to_string();
    // The day as the page reads it, with a scope, a product and a tool.
    let read = async |scope, product, tool| {
        let range = Some(CalendarRange::Day);
        let read = api.get_calendar(id, scope, product, Some(&on), range, tool);
        Ok::<_, ApiError>(read.await?.view)
    };
    let wrong = api.get_calendar(id, None, None, Some("2026-13-01"), None, None);
    assert_status(wrong.await, 422);
    assert_field(api.add_calendar_event(id, &event(" ", date)).await, "event");
    let mut outside = event("Выставка", date);
    outside.r#type = "external".into();
    assert_field(api.add_calendar_event(id, &outside).await, "source");
    let mut input = event("Запуск акции", date);
    input.preparation = after(today, 2).to_string();
    let added = api.add_calendar_event(id, &input).await?.id;
    let mut own = event("Дегустация", date);
    own.product_ids = vec![product];
    own.yearly = true;
    let own = api.add_calendar_event(id, &own).await?.id;

    let find = |view: &CalendarView, wanted: Uuid| {
        let events = view.day.iter().filter_map(|card| card.event.clone());
        events.clone().find(|event| event.id == wanted)
    };
    let all = read(None, None, None).await?;
    assert_eq!((all.date, all.range), (date, CalendarRange::Day));
    let card = find(&all, added).unwrap();
    assert_eq!(card.r#type, CalendarEventType::Campaign);
    assert_eq!(card.preparation, Some(after(today, 2)));
    let scope = Some(CalendarScope::Product);
    let goods = read(scope, Some(product), None).await?;
    assert_eq!(goods.product, Some(product));
    assert!(find(&goods, own).is_some());
    let tool = read(Some(CalendarScope::Tool), None, Some("vk_ads")).await?;
    assert!(find(&tool, added).is_none());

    input.title = "Запуск акции весной".into();
    input.revision = Some("1".into());
    let edited = api.edit_calendar_event(id, added, &input);
    assert_status(edited.await, 409);
    input.revision = Some(card.revision);
    api.edit_calendar_event(id, added, &input).await?;
    let card = find(&read(None, None, None).await?, added).unwrap();
    assert_eq!(card.title, "Запуск акции весной");
    let mut act = CalendarActionInput {
        action: CalendarAction::Series,
        date: on.clone(),
        revision: card.revision,
    };
    let refused = api.act_on_calendar_event(id, added, &act);
    assert_field(refused.await, "action");
    act.action = CalendarAction::Working;
    api.act_on_calendar_event(id, added, &act).await?;
    let refused = api.act_on_calendar_event(id, added, &act);
    assert_status(refused.await, 409);
    let day = read(None, None, None).await?.day;
    let shown = day.iter().find(|card| {
        let event = card.event.as_ref();
        event.is_some_and(|event| event.id == added)
    });
    assert_eq!(shown.unwrap().status, CalendarCardStatus::Working);

    let mut unknown = occasion(None, "Скидка");
    unknown.key = "q9__nothing".into();
    assert_field(api.set_calendar_plan(id, &unknown).await, "key");
    let plan = occasion(Some(Uuid::nil()), "Скидка");
    assert_field(api.set_calendar_plan(id, &plan).await, "product_id");
    api.set_calendar_plan(id, &occasion(None, "Скидка")).await?;
    let unity = format!("{}-11-04", today.format("%Y"));
    let stored = async || {
        let range = Some(CalendarRange::Day);
        let read = api.get_calendar(id, None, None, Some(&unity), range, None);
        let view = read.await?.view;
        let mut templates = view.day.into_iter().filter_map(|card| card.template);
        let template = templates.find(|item| item.key == "q4__unity_day").unwrap();
        let plans = template.plans.into_iter();
        Ok::<_, ApiError>(plans.filter(|plan| plan.stored).collect::<Vec<_>>())
    };
    let plans = stored().await?;
    assert_eq!((plans.len(), plans[0].campaign.as_str()), (1, "Скидка"));
    assert_eq!(plans[0].decision, Some(CalendarDecision::Use));
    // An empty plan is removed.
    api.set_calendar_plan(id, &occasion(None, "")).await?;
    assert!(stored().await?.is_empty());

    let mut note = CalendarNoteInput {
        period: "x".repeat(501),
    };
    assert_status(api.set_calendar_note(id, &note).await, 422);
    note.period = "Сезон отпусков".into();
    api.set_calendar_note(id, &note).await?;
    let read = api.get_calendar(id, None, None, None, None, None).await?;
    assert_eq!(read.note, "Сезон отпусков");
    Ok(added)
}
