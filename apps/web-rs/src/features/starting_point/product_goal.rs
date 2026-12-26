//! Gate 0 «Бизнес-цель · Продукт/Услуга». Typing saves after a pause, choices at once; a version
//! conflict keeps the draft until the user picks a version. Every plan number comes from the API.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use guru_api_client::ApiError;
use guru_contracts::{
    ProductGoal, ProductGoalField, ProductGoalMetric, ProductGoalMode, ProductGoalPlan, Uuid,
};
use guru_ui::{Alert, Button, ButtonVariant, SelectField, Skeleton, TextAreaField, TextField};
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;

use super::company::{LazyDetails, error_message, ta};
use super::product_model::{GoalDetail, GoalDraft, PRODUCT_GOAL_METRICS, TargetKind, day};
use crate::features::analytics::unit_economics_view::{amount, number};
use crate::features::lead_economic_limits::LeadEconomicLimits;
use crate::forms::serial_save::{Serial, conflict_current, field_error, is_conflict};
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, use_api_queries};

/// Pause in typing before a save.
const SAVE_DELAY: Duration = Duration::from_millis(600);

fn tg(key: &str) -> String {
    t(&format!("startingPoint.productGoal.{key}"))
}

fn tga(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("startingPoint.productGoal.{key}"), args)
}

/// The key of the header's save note.
fn saved_note(goal: &ProductGoal) -> &'static str {
    match (goal.version, goal.plan.valid) {
        (0, _) => "idle",
        (_, true) => "saved",
        (_, false) => "draft",
    }
}

fn conflict_of(error: &ApiError) -> Option<ProductGoal> {
    is_conflict(error)
        .then(|| conflict_current(error))
        .flatten()
}

#[component]
pub fn ProductGoalSection(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .product_goal
        .observe(move || cache.product_key(Some(project), Some(product)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    let note = RwSignal::new("");
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-5 py-4">
                <span class="text-sm font-medium">{tg("title")}</span>
                <span role="status" class="text-xs text-ink-muted">{move || {
                    let current = note.get();
                    let current = if current.is_empty() {
                        query.data().as_ref().map(saved_note).unwrap_or_default()
                    } else {
                        current
                    };
                    (!current.is_empty()).then(|| tg(&format!("state.{current}")))
                }}</span>
            </summary>
        }
    });
    view! {
        <LazyDetails id="gate0-block-product-goal" anchor="gate0-block-product-goal"
            storage_key=format!("{project}:starting-point:product-goal")
            class_name="rounded-xl border border-line bg-surface" body_class="flex flex-col gap-4 border-t border-line px-5 py-4"
            summary>
            {move || match phase.get() {
                0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }.into_any(),
                1 => view! { <Skeleton class_name="h-40 w-full rounded-lg" /> }.into_any(),
                _ => {
                    let initial = untrack(move || query.data()).expect("mounted with data");
                    view! { <Editor project product initial queries=queries.get_value() note /> }.into_any()
                }
            }}
        </LazyDetails>
    }
    .into_any()
}

/// `useProductGoalDraft`. It outlives the form while a save is queued.
struct Session {
    queries: ApiQueries,
    project: Uuid,
    product: Uuid,
    serial: Serial,
    latest: RefCell<ProductGoal>,
    current: RefCell<GoalDraft>,
    /// Counts draft changes: a save reports «Сохранено» only for the newest.
    revision: Cell<u64>,
    conflicted: Cell<bool>,
    timer: Cell<Option<TimeoutHandle>>,
    goal: RwSignal<ProductGoal>,
    draft: RwSignal<GoalDraft>,
    note: RwSignal<&'static str>,
    error: RwSignal<Option<ApiError>>,
}

impl Session {
    fn remember(&self, saved: ProductGoal) {
        let changed = saved.version > self.latest.borrow().version;
        *self.latest.borrow_mut() = saved.clone();
        self.goal.try_set(saved.clone());
        let cache = self.queries.cache;
        if let Some(key) = cache.product_key(Some(self.project), Some(self.product)) {
            self.queries.product_goal_saved(key, saved, changed);
        }
    }

    fn stop_timer(&self) -> bool {
        let timer = self.timer.take();
        let pending = timer.is_some();
        if let Some(timer) = timer {
            timer.clear();
        }
        pending
    }

    fn run(self: &Rc<Self>) {
        let this = self.clone();
        self.serial.run(async move {
            if this.conflicted.get() {
                return;
            }
            let revision = this.revision.get();
            let body = this.current.borrow().body();
            let version = this.latest.borrow().version;
            this.error.try_set(None);
            let result = this
                .queries
                .api()
                .save_product_goal(this.project, this.product, version, &body)
                .await;
            match result {
                Ok(saved) => {
                    let note = saved_note(&saved);
                    this.remember(saved);
                    if this.revision.get() == revision {
                        this.note.try_set(note);
                    }
                }
                Err(error) => {
                    if let Some(current) = conflict_of(&error) {
                        this.conflicted.set(true);
                        this.stop_timer();
                        this.remember(current);
                    }
                    this.error.try_set(Some(error));
                    this.note.try_set("error");
                }
            }
        });
    }

    fn edit(self: &Rc<Self>, now: bool, change: impl FnOnce(&mut GoalDraft)) {
        change(&mut self.current.borrow_mut());
        self.revision.set(self.revision.get() + 1);
        self.draft.set(self.current.borrow().clone());
        if self.conflicted.get() {
            return;
        }
        self.note.set("saving");
        self.stop_timer();
        if now {
            self.run();
            return;
        }
        let this = self.clone();
        let timer = set_timeout_with_handle(
            move || {
                this.timer.set(None);
                this.run();
            },
            SAVE_DELAY,
        );
        match timer {
            Ok(timer) => self.timer.set(Some(timer)),
            Err(_) => self.run(),
        }
    }

    /// Send a pending edit now.
    fn flush(self: &Rc<Self>) {
        if self.stop_timer() {
            self.run();
        }
    }

    fn use_saved(&self) {
        if !self.conflicted.replace(false) {
            return;
        }
        let latest = self.latest.borrow().clone();
        *self.current.borrow_mut() = GoalDraft::new(&latest);
        self.revision.set(self.revision.get() + 1);
        self.draft.set(self.current.borrow().clone());
        self.error.set(None);
        self.note.set(saved_note(&latest));
    }

    fn save_draft(self: &Rc<Self>) {
        if !self.conflicted.replace(false) {
            return;
        }
        self.note.set("saving");
        self.run();
    }
}

fn target_label(draft: &GoalDraft) -> String {
    match draft.metric {
        None => tg("target.none"),
        Some(ProductGoalMetric::Roi) => tg("target.roi"),
        Some(metric) => format!(
            "{}{}{}",
            tg(&format!("target.{}", metric.as_str())),
            tg(if draft.weekly_slot() {
                "target.perWeek"
            } else {
                "target.perPeriod"
            }),
            if draft.kind() == TargetKind::Money {
                tg("target.rub")
            } else {
                String::new()
            }
        ),
    }
}

#[component]
fn Editor(
    project: Uuid,
    product: Uuid,
    initial: ProductGoal,
    queries: ApiQueries,
    note: RwSignal<&'static str>,
) -> impl IntoView {
    let initial_draft = GoalDraft::new(&initial);
    let goal = RwSignal::new(initial.clone());
    let local = RwSignal::new(initial_draft.clone());
    note.set(saved_note(&initial));
    let error = RwSignal::new(None::<ApiError>);
    let session = StoredValue::new_local(Rc::new(Session {
        queries,
        project,
        product,
        serial: Serial::new(),
        latest: RefCell::new(initial),
        current: RefCell::new(initial_draft),
        revision: Cell::new(0),
        conflicted: Cell::new(false),
        timer: Cell::new(None),
        goal,
        draft: local,
        note,
        error,
    }));
    // Send a pending edit when leaving the form within the app.
    on_cleanup(move || session.with_value(|s| s.flush()));

    let conflict = Memo::new(move |_| error.with(|e| e.as_ref().and_then(conflict_of)));
    let conflicted = Memo::new(move |_| conflict.with(Option::is_some));
    let show_saved = RwSignal::new(false);
    let preview = Memo::new(move |_| conflicted.get() && show_saved.get());
    let draft = Memo::new(move |_| match conflict.get() {
        Some(saved) if show_saved.get() => GoalDraft::new(&saved),
        _ => local.get(),
    });
    let kind = Memo::new(move |_| draft.with(GoalDraft::kind));
    let weekly = Memo::new(move |_| draft.with(|d| d.mode == ProductGoalMode::Weekly));
    let asks_sales = Memo::new(move |_| {
        draft.with(|d| {
            d.metric
                .is_some_and(|metric| metric != ProductGoalMetric::Sales)
        })
    });
    let problem = move |field: ProductGoalField| {
        Signal::derive(move || {
            if conflicted.get() && !preview.get() {
                return String::new();
            }
            error
                .with(|e| field_error(e.as_ref(), field.as_str()))
                .or_else(|| {
                    goal.with(|goal| {
                        let found = goal.plan.errors.iter().find(|e| e.field == field)?;
                        Some(tg(&format!("problems.{}", found.problem.as_str())))
                    })
                })
                .unwrap_or_default()
        })
    };
    // Removing a focused field blurs it after the form is disposed.
    let flush = move |_| {
        session.try_with_value(|s| s.flush());
    };
    let edit = move |now: bool, change: fn(&mut GoalDraft, String)| {
        Callback::new(move |value: String| {
            session.with_value(|s| s.edit(now, |draft| change(draft, value)));
        })
    };
    let read = move |value: fn(&GoalDraft) -> String| Signal::derive(move || draft.with(value));
    let detail = move |value: fn(GoalDetail) -> String| {
        Signal::derive(move || value(draft.with(GoalDraft::detail)))
    };
    let choice = move |action: fn(&Rc<Session>)| {
        move |_| {
            show_saved.set(false);
            session.with_value(action);
        }
    };
    let dates = ("0001-01-01", "9999-12-31");
    view! {
        {move || conflicted.get().then(|| view! {
            <Alert>
                <p>{tg("conflict.message")}</p>
                <div class="mt-2 flex flex-wrap gap-2">
                    <Button variant=ButtonVariant::Secondary on:click=move |_| show_saved.update(|s| *s = !*s)>
                        {move || tg(if preview.get() { "conflict.showDraft" } else { "conflict.showSaved" })}
                    </Button>
                    <Button variant=ButtonVariant::Secondary on:click=choice(|s| s.use_saved())>{tg("conflict.useSaved")}</Button>
                    <Button on:click=choice(Session::save_draft)>{tg("conflict.saveDraft")}</Button>
                </div>
            </Alert>
        })}
        <form novalidate on:submit=move |event| {
            event.prevent_default();
            session.with_value(|s| s.flush());
        }>
            <fieldset class="flex min-w-0 flex-col gap-4" disabled=move || conflicted.get()>
                <SelectField label=tg("fields.metric") value=read(|d| d.metric.map(|m| m.as_str().to_owned()).unwrap_or_default())
                    on_change=edit(true, |d, value| {
                        d.choose_metric(PRODUCT_GOAL_METRICS.into_iter().find(|m| m.as_str() == value));
                    })>
                    <option value="">{tg("chooseMetric")}</option>
                    {PRODUCT_GOAL_METRICS.into_iter().map(|m| view! {
                        <option value=m.as_str()>{tg(&format!("metrics.{}", m.as_str()))}</option>
                    }).collect_view()}
                </SelectField>
                <SelectField label=tg("fields.mode") value=read(|d| d.mode.as_str().to_owned())
                    on_change=edit(true, |d, value| {
                        d.mode = if value == "weekly" { ProductGoalMode::Weekly } else { ProductGoalMode::Range };
                    })>
                    <option value="weekly">{tg("modes.weekly")}</option>
                    <option value="range">{tg("modes.range")}</option>
                </SelectField>
                <TextField label=Signal::derive(move || draft.with(target_label)) input_type="number"
                    attr:inputmode=move || if kind.get() == TargetKind::Count { "numeric" } else { "decimal" }
                    attr:step=move || if kind.get() == TargetKind::Count { "1" } else { "0.01" }
                    attr:min=move || match kind.get() {
                        TargetKind::Rate => None,
                        TargetKind::Count => Some("1"),
                        _ => Some("0"),
                    }
                    value=read(GoalDraft::target) error=problem(ProductGoalField::Target)
                    on_change=edit(false, GoalDraft::set_target) on:blur=flush />
                {move || asks_sales.get().then(|| view! {
                    <TextField label=tg("fields.plannedSales") hint=tg("plannedSalesHint") input_type="number"
                        input_mode="numeric" attr:min="1" attr:step="1"
                        value=read(|d| d.planned_sales.clone()) error=problem(ProductGoalField::PlannedSales)
                        on_change=edit(false, |d, value| d.planned_sales = value) on:blur=flush />
                })}
                <TextAreaField label=tg("fields.description") attr:placeholder=tg("descriptionPlaceholder")
                    value=detail(|d| d.description)
                    error=Signal::derive(move || error.with(|e| field_error(e.as_ref(), "description")).unwrap_or_default())
                    on_change=edit(false, |d, value| d.edit_detail(|d| d.description = value)) on:blur=flush />
                <TextField label=tg("fields.start") input_type="date" attr:min=dates.0 attr:max=dates.1
                    value=read(|d| d.start.clone()) on_change=edit(true, |d, value| d.start = value) />
                {move || if weekly.get() {
                    view! {
                        <TextField label=tg("fields.weeks") input_type="number" input_mode="numeric" attr:min="1" attr:step="1"
                            value=read(|d| d.weeks.clone()) error=problem(ProductGoalField::Weeks)
                            on_change=edit(false, |d, value| d.weeks = value) on:blur=flush />
                    }.into_any()
                } else {
                    view! {
                        <TextField label=tg("fields.end") input_type="date" attr:min=dates.0 attr:max=dates.1
                            value=read(|d| d.end.clone()) error=problem(ProductGoalField::End)
                            on_change=edit(true, |d, value| d.end = value) />
                    }.into_any()
                }}
                <TextField label=tg("fields.budget") input_type="number" input_mode="decimal" attr:min="0" attr:step="0.01"
                    attr:placeholder=tg("budgetPlaceholder") value=read(|d| d.budget.clone())
                    error=problem(ProductGoalField::Budget)
                    on_change=edit(false, |d, value| d.budget = value) on:blur=flush />
                <TextField label=tg("fields.allowedCost") input_type="number" input_mode="decimal" attr:min="0" attr:step="0.01"
                    attr:placeholder=tg("allowedCostPlaceholder") value=detail(|d| d.allowed_cost)
                    error=problem(ProductGoalField::AllowedCost)
                    on_change=edit(false, |d, value| d.edit_detail(|d| d.allowed_cost = value)) on:blur=flush />
            </fieldset>
        </form>
        <PlanSummary goal project product />
    }
}

fn num(value: &str) -> String {
    amount(Some(number(value))).unwrap_or_else(|| value.to_owned())
}

fn money(value: &str) -> String {
    tga("money", &[("value", &num(value))])
}

fn result(value: &str, metric: Option<ProductGoalMetric>) -> String {
    match metric {
        Some(metric @ (ProductGoalMetric::Leads | ProductGoalMetric::Sales)) => translate(
            &format!("startingPoint.productGoal.count.{}", metric.as_str()),
            Options {
                count: Some(number(value)),
                args: &[("value", &num(value))],
                ..Default::default()
            },
        ),
        Some(ProductGoalMetric::Roi) => tga("rate", &[("value", &num(value))]),
        _ => money(value),
    }
}

/// «План на период» for the saved goal.
#[component]
fn PlanSummary(goal: RwSignal<ProductGoal>, project: Uuid, product: Uuid) -> impl IntoView {
    let leads = Memo::new(move |_| goal.with(|g| g.metric == Some(ProductGoalMetric::Leads)));
    let note = move || {
        goal.with(|g| {
            let need = g.plan.budget_need.as_ref().filter(|v| !v.is_empty())?;
            let cost = g.allowed_cost.as_ref().filter(|v| !v.is_empty())?;
            Some(tga(
                "budgetNote",
                &[("cost", &money(cost)), ("need", &money(need))],
            ))
        })
    };
    view! {
        <div class="flex flex-col gap-3">
            {move || goal.with(plan_targets)}
            {move || goal.with(plan_finance)}
            {move || leads.get().then(|| view! { <LeadEconomicLimits project product confirmed_only=true /> })}
            {move || note().map(|note| view! { <p class="rounded-lg bg-canvas p-3 text-sm">{note}</p> })}
            <p class="text-xs text-ink-muted">{tg("hint")}</p>
        </div>
    }
}

fn plan_finance(goal: &ProductGoal) -> Option<impl IntoView + use<>> {
    let sales = match goal.metric? {
        ProductGoalMetric::Leads => false,
        ProductGoalMetric::Sales => true,
        _ => return None,
    };
    let unit = if sales { "Sales" } else { "Leads" };
    let plan = &goal.plan;
    let cost = match plan.cost_per_result.as_ref().filter(|v| !v.is_empty()) {
        Some(cost) => tga("finance.upTo", &[("value", &money(cost))]),
        None if plan.has_plan => tg("finance.needBudget"),
        None => tg("finance.needPlan"),
    };
    let limits = goal
        .order_economics
        .as_ref()
        .filter(|_| sales)
        .map(|economics| &economics.limits);
    let limit = limits.and_then(|l| l.allowed_cpa).map_or_else(
        || tg(&format!("finance.limit{unit}")),
        |cpa| money(&cpa.to_string()),
    );
    let break_even = limits.and_then(|l| l.break_even_cpa).map(|cpa| {
        ta(
            "analytics.unitEconomics.order.break_even_value",
            &[("value", &money(&cpa.to_string()))],
        )
    });
    Some(view! {
        <dl class="grid gap-2 text-sm sm:grid-cols-2">
            <div>
                <dt class="text-xs text-ink-muted">{tg(&format!("finance.cost{unit}"))}</dt>
                <dd>{cost}</dd>
            </div>
            <div>
                <dt class="text-xs text-ink-muted">{tg("finance.limit")}</dt>
                <dd>{limit}</dd>
                <dd class="text-xs text-ink-muted">{break_even}</dd>
            </div>
        </dl>
    })
}

fn period(goal: &ProductGoal, plan: &ProductGoalPlan) -> String {
    if let (true, Some(start), Some(end)) = (plan.has_plan, goal.start, plan.end) {
        let scope = if plan.weekly_target {
            "plan.everyWeek"
        } else {
            "plan.wholePeriod"
        };
        return format!("{} – {}{}", day(start), day(end), tg(scope));
    }
    if !plan.missing.is_empty() {
        let fields: Vec<_> = plan
            .missing
            .iter()
            .map(|field| tg(&format!("plan.missing.{}", field.as_str())))
            .collect();
        return tga("plan.fill", &[("fields", &fields.join(", "))]);
    }
    plan.errors
        .iter()
        .find(|e| e.field == ProductGoalField::Weeks)
        .map(|e| tg(&format!("problems.{}", e.problem.as_str())))
        .unwrap_or_default()
}

fn plan_targets(goal: &ProductGoal) -> impl IntoView + use<> {
    let plan = &goal.plan;
    let filled = |value: &Option<String>| value.clone().filter(|v| !v.is_empty());
    let total = filled(&plan.total)
        .filter(|_| plan.has_plan)
        .map_or_else(|| tg("plan.none"), |total| result(&total, goal.metric));
    let last = plan.weeks.len().saturating_sub(1);
    let weeks = filled(&plan.value)
        .filter(|_| !plan.weeks.is_empty())
        .map(|value| {
            let value = result(&value, goal.metric);
            plan.weeks
                .iter()
                .enumerate()
                .map(|(i, week)| {
                    let gap = plan.weeks_gap && i == last;
                    view! {
                        <li>
                            {gap.then(|| view! { <span class="block">"…"</span> })}
                            {day(week.from)}{" – "}{day(week.to)}{" ·"}{" "}<b>{"≥ "}{value.clone()}</b>
                        </li>
                    }
                })
                .collect_view()
        });
    view! {
        <div class="flex flex-col gap-1 rounded-lg bg-canvas p-3">
            <h3 class="text-sm">{tg("plan.title")}</h3>
            <strong class="text-2xl font-semibold">{total}</strong>
            <p class="text-sm">{period(goal, plan)}</p>
            {weeks.map(|weeks| view! {
                <ul aria-label=tg("plan.weeks") class="mt-1 flex flex-col gap-0.5 text-xs">{weeks}</ul>
            })}
        </div>
    }
}
