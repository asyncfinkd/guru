//! Real typed Gate 5 journey: the periods, funnels and recommendations of the
//! company and a product, the campaign locks and a product's learning loop.
use guru_api_client::{ApiClient, ApiError, contracts::*};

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
struct Scope<'a> {
    api: &'a ApiClient,
    id: Uuid,
    product: Option<Uuid>,
}

macro_rules! scoped {
    ($scope:ident, $company:ident, $product:ident $(, $arg:expr)*) => {
        match $scope.product {
            Some(product) => $scope.api.$product($scope.id, product $(, $arg)*).await,
            None => $scope.api.$company($scope.id $(, $arg)*).await,
        }
    };
}

impl Scope<'_> {
    async fn forecast(self) -> Result<CompanyForecast, ApiError> {
        scoped!(self, get_company_forecast, get_product_forecast)
    }
    async fn period(
        self,
        key: ForecastPeriodKey,
        value: &str,
    ) -> Result<CompanyForecast, ApiError> {
        let body = ForecastPeriodInput {
            key,
            value: value.into(),
        };
        scoped!(
            self,
            set_company_forecast_period,
            set_product_forecast_period,
            &body
        )
    }
    async fn funnel(self) -> Result<CompanyFunnel, ApiError> {
        scoped!(self, get_company_funnel, get_product_funnel)
    }
    async fn aladdin(self) -> Result<CompanyAladdin, ApiError> {
        scoped!(self, get_company_aladdin, get_product_aladdin)
    }
    async fn confirm(self, recommendation: &str) -> Result<CompanyAladdin, ApiError> {
        let body = AladdinConfirmInput {
            id: recommendation.into(),
            iteration_id: None,
        };
        scoped!(
            self,
            confirm_company_recommendation,
            confirm_product_recommendation,
            &body
        )
    }
    async fn reset(self) -> Result<CompanyAladdin, ApiError> {
        scoped!(
            self,
            reset_company_confirmations,
            reset_product_confirmations
        )
    }
    async fn campaigns(self, picked: Option<Uuid>) -> Result<CampaignForecasts, ApiError> {
        let read = self
            .api
            .get_campaign_forecasts(self.id, self.product, picked);
        read.await
    }
    async fn lock(self) -> Result<CampaignForecastLock, ApiError> {
        let body = CampaignForecastInput {
            plan_id: self.id,
            campaign_id: self.id,
            revision: "outdated".into(),
        };
        let lock = self
            .api
            .lock_campaign_forecast(self.id, self.product, None, &body);
        lock.await
    }
}

async fn register(api: &ApiClient, email: &str) -> Result<(), ApiError> {
    api.register(&RegisterRequest {
        email: email.into(),
        // Derived from the unique synthetic email at run time, not a literal.
        password: format!("passphrase-{email}"),
        name: "Synthetic G05 forecast".into(),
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
    register(&api, &email).await?;
    let project = CreateProjectRequest {
        name: "Synthetic G05 forecast".into(),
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
    let company = Scope {
        api: &api,
        id,
        product: None,
    };
    let goods = Scope {
        product: Some(product),
        ..company
    };

    let block = api.get_product_learning(id, product).await?.block;
    assert_eq!(block, Some(LearningBlock::NoGoal));
    assert_field(
        lock(&api, id, product, ["", "", "", "", "", ""]).await,
        "no_goal",
    );
    let range = period(company).await?;
    // The product has its own period.
    assert_eq!(goods.forecast().await?.timing.after, None);
    assert_eq!(period(goods).await?, range);
    goal(company, goods, &range).await?;
    recommendations(company, goods).await?;
    for scope in [company, goods] {
        let stages = scope.funnel().await?.stages;
        assert_eq!(stages.len(), 5);
        assert_eq!(stages[0].stage, FunnelStageKey::Aware);
        // Without an approved plan there is nothing to lock.
        for picked in [None, Some(id)] {
            let view = scope.campaigns(picked).await?;
            assert_eq!(view.block, Some(CampaignForecastBlock::SelectPlan));
            assert!(view.candidate.is_none() && view.locks.is_empty());
        }
        assert_field(scope.lock().await, "forecast");
    }
    let locked = learning(&api, id, product, &range).await?;

    api.logout().await?;
    assert_status(company.forecast().await, 401);
    register(&api, &format!("other-{email}")).await?;
    for scope in [company, goods] {
        assert_status(scope.forecast().await, 404);
        assert_status(scope.period(ForecastPeriodKey::Duration, "7").await, 404);
        assert_status(scope.funnel().await, 404);
        assert_status(scope.aladdin().await, 404);
        assert_status(scope.confirm("set-goal").await, 404);
        assert_status(scope.reset().await, 404);
        assert_status(scope.campaigns(None).await, 404);
        assert_status(scope.lock().await, 404);
    }
    assert_status(api.get_product_learning(id, product).await, 404);
    assert_status(lock(&api, id, product, HYPOTHESES).await, 404);
    let entry = LearningJournalInput::default();
    let added = api.add_learning_journal(id, product, locked, &entry);
    assert_status(added.await, 404);
    let close = LearningCloseInput::default();
    let closed = api.close_learning_cycle(id, product, locked, &close);
    assert_status(closed.await, 404);
    Ok(())
}

/// A week starting tomorrow.
async fn period(scope: Scope<'_>) -> Result<PassportRange, ApiError> {
    use ForecastPeriodKey::{Change, Custom, Duration, Plan};
    let empty = scope.forecast().await?;
    assert!(!empty.timing.planned);
    assert_eq!(empty.settings.duration, None);
    // The period decides on confirmations: without it none is possible.
    let shown = scope.aladdin().await?.recommendations;
    assert_eq!(shown[0].id, "set-period");
    assert!(!shown[0].can_confirm);
    assert_field(scope.confirm("set-period").await, "id");

    for (key, value) in [
        (Duration, "8"),
        (Change, "2026-13-01"),
        (Custom, "12345678901"),
        (Plan, "plan"),
    ] {
        assert_field(scope.period(key, value).await, "value");
    }
    let set = scope.period(Duration, "7").await?;
    assert_eq!(set.settings.duration, Some(PassportPeriodLength::Days7));
    let set = scope.period(Change, &set.today).await?;
    assert_eq!(set.settings.change, set.today);
    assert_eq!(set.timing.n, 7);
    assert!(set.timing.planned);
    assert_eq!(scope.forecast().await?, set);
    Ok(set.timing.after.unwrap())
}

/// A lead goal of the product for exactly the forecast period.
async fn goal(company: Scope<'_>, goods: Scope<'_>, range: &PassportRange) -> Result<(), ApiError> {
    let goal = ProductGoalRequest {
        metric: Some(ProductGoalMetric::Leads),
        start: Some(range.start.parse().unwrap()),
        end: Some(range.end.parse().unwrap()),
        target: Some("40".into()),
        budget: Some("5000".into()),
        allowed_cost: Some("300".into()),
        ..Default::default()
    };
    let product = goods.product.unwrap();
    goods
        .api
        .save_product_goal(goods.id, product, 0, &goal)
        .await?;
    let read = goods.forecast().await?;
    assert!(read.goal.valid && read.goal.current);
    assert_eq!(read.goal.metric, Some(GoalMetric::Leads));
    assert_eq!(read.inputs.budget.as_deref(), Some("5000"));
    assert_eq!(read.inputs.desired_cpl.as_deref(), Some("300"));
    // The company sums the budgets of its products for the same period.
    let read = company.forecast().await?;
    assert_eq!(read.inputs.budget.as_deref(), Some("5000"));
    assert!(!read.goal.valid);
    Ok(())
}

async fn recommendations(company: Scope<'_>, goods: Scope<'_>) -> Result<(), ApiError> {
    let view = company.aladdin().await?;
    let goal = view
        .recommendations
        .iter()
        .find(|item| item.id == "set-goal");
    assert!(matches!(
        goal.unwrap().kind,
        AladdinRecommendationKind::SetGoal { .. }
    ));
    for (scope, other) in [(company, goods), (goods, company)] {
        let view = scope.aladdin().await?;
        assert!(view.command.len() <= 4);
        // A goal budget alone is no correction.
        assert_eq!(view.after.status, AdjustedStatus::NoData);
        assert_field(scope.confirm("no-such-recommendation").await, "id");
        let first = &view.recommendations[0];
        assert!(first.can_confirm && !first.confirmed);
        let confirmed = scope.confirm(&first.id).await?;
        let item = &confirmed.recommendations[0];
        assert!(item.confirmed && !item.can_confirm);
        assert_eq!(scope.aladdin().await?, confirmed);
        // Each scope has its own confirmations.
        let untouched = other.aladdin().await?.recommendations;
        assert!(untouched.iter().all(|item| !item.confirmed));
        let reset = scope.reset().await?.recommendations;
        assert!(reset.iter().all(|item| !item.confirmed));
    }
    Ok(())
}

const HYPOTHESES: [&str; 6] = ["", "10 000", "2,5", "3", "", "900"];

async fn lock(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    hypotheses: [&str; 6],
) -> Result<ProductLearning, ApiError> {
    let body = LearningLockInput {
        decision_plan: "Запустить поиск".into(),
        hypotheses: hypotheses.map(Into::into).into(),
    };
    api.lock_product_forecast(id, product, &body).await
}

async fn learning(
    api: &ApiClient,
    id: Uuid,
    product: Uuid,
    range: &PassportRange,
) -> Result<Uuid, ApiError> {
    let view = api.get_product_learning(id, product).await?;
    assert_eq!((view.block, view.period.as_ref()), (None, Some(range)));
    assert_eq!(view.goal.target, Some(40.0));
    assert_eq!(view.forecast.chain.len(), 6);
    assert_eq!(view.forecast.chain[0].as_ref().unwrap().p50, Some(5000.0));
    let over = lock(api, id, product, ["", "", "120", "", "", ""]).await;
    assert_field(over, "rate_over");
    let view = lock(api, id, product, HYPOTHESES).await?;
    assert_field(lock(api, id, product, HYPOTHESES).await, "duplicate");
    let row = &view.locks[0];
    assert!(row.intact && !row.ended && row.closed.is_none() && row.review.is_none());
    assert_eq!(row.lock.period, *range);
    assert_eq!(row.lock.chain[2].hypothesis, Some(0.025));
    assert_eq!(row.lock.decision_plan, "Запустить поиск");
    let locked = row.id;

    let add = async |entry| api.add_learning_journal(id, product, locked, &entry).await;
    let wrong = LearningJournalInput {
        clicks: "много".into(),
        ..Default::default()
    };
    assert_field(add(wrong).await, "journal_number");
    assert_field(add(LearningJournalInput::default()).await, "journal_empty");
    let entry = LearningJournalInput {
        spend: "1 500".into(),
        goal_ok: "no".into(),
        leads: "0".into(),
        external: "Сезон".into(),
        ..Default::default()
    };
    let view = add(entry).await?;
    let entry = &view.locks[0].journal[0].entry;
    assert_eq!((entry.spend, entry.leads), (Some(1500.0), Some(0.0)));
    assert_eq!(entry.goal_ok, Some(LearningYesNo::No));
    assert_eq!(entry.external.as_deref(), Some("Сезон"));
    assert_eq!(api.get_product_learning(id, product).await?, view);

    let close = LearningCloseInput {
        changed: "Починили цель".into(),
    };
    let closed = api.close_learning_cycle(id, product, locked, &close);
    assert_field(closed.await, "not_ended");
    let unknown = api.close_learning_cycle(id, product, id, &close);
    assert_status(unknown.await, 404);
    Ok(locked)
}
