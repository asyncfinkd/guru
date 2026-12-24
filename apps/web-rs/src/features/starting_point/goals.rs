//! Gate 0 «Цель проекта и ограничения · Компания». Port of `project-goal.tsx`:
//! up to three goals with serial blur saves, primary/archive/restore, and the
//! company economics.

use chrono::NaiveDate;
use guru_api_client::ApiError;
use guru_contracts::{CompanyGoal, CompanyGoals, EconomicsRequest, ProjectEconomics, Uuid};
use guru_ui::{
    Alert, Button, ButtonVariant, Disclosure, SelectField, Skeleton, TextAreaField, TextField,
};
use leptos::prelude::*;

use super::company::{
    FieldSkeleton, LazyDetails, Loading, SaveLine, SaveLineSkeleton, error_message, ta,
};
use super::company_model::{Draft, ECONOMICS_FIELDS, GOAL_FIELDS, GOAL_METRICS, MAX_GOALS};
use crate::forms::serial_save::{SaveState, Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn tg(key: &str) -> String {
    t(&format!("startingPoint.goal.{key}"))
}

pub(crate) fn invalidate(queries: &ApiQueries, project: Uuid) {
    if let Some(key) = queries.cache.project_key(Some(project)) {
        queries.invalidate_project(key);
    }
}

/// `act`: run a list action, show its error, then refresh the project.
pub(crate) fn act<F>(
    queries: ApiQueries,
    project: Uuid,
    error: RwSignal<Option<ApiError>>,
    request: F,
) where
    F: std::future::Future<Output = Result<(), ApiError>> + 'static,
{
    error.set(None);
    leptos::task::spawn_local(async move {
        if let Err(failure) = request.await {
            error.try_set(Some(failure));
        }
        invalidate(&queries, project);
    });
}

/// React sends `primary` and `archive` without `unwrap`: an error response is
/// not shown, only the refresh follows; a failed transport still is an error.
pub(crate) fn response_ignored(result: Result<(), ApiError>) -> Result<(), ApiError> {
    result.or_else(|error| match error.status() {
        Some(_) => Ok(()),
        None => Err(error),
    })
}

#[component]
pub fn ProjectGoalBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let goals = queries
        .goals
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if goals.error().is_some() {
            0
        } else if goals.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || goals.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <ProjectGoalSkeleton /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&CompanyGoals>| {
                goals.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Goals project data queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

fn primary_badge() -> impl IntoView {
    view! { <span class="rounded-full bg-brand-soft px-2 py-0.5 text-xs font-medium text-brand">{tg("primaryBadge")}</span> }
}

#[component]
fn Goals(project: Uuid, data: Memo<CompanyGoals>, queries: ApiQueries) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let action_error = RwSignal::new(None::<ApiError>);
    let full = Memo::new(move |_| data.with(|d| d.active.len() >= MAX_GOALS));
    let none = Memo::new(move |_| data.with(|d| d.active.is_empty() && d.archived.is_empty()));
    // A project without goals shows one empty primary goal; it is created on the first saved field.
    let entries = Memo::new(move |_| {
        data.with(|d| {
            if d.active.is_empty() && d.archived.is_empty() {
                vec![None]
            } else {
                d.active.iter().map(|g| Some(g.id)).collect()
            }
        })
    });
    let add = {
        move |_| {
            let api = queries.get_value().api();
            act(queries.get_value(), project, action_error, async move {
                api.create_goal(project, &Draft::from_value::<()>(&[], None).goal_body())
                    .await
                    .map(|_| ())
            });
        }
    };
    let archived = Memo::new(move |_| data.with(|d| d.archived.clone()));
    let has_archived = Memo::new(move |_| archived.with(|a| !a.is_empty()));
    view! {
        <div class="flex flex-col gap-4">
            <For each=move || entries.get() key=|id| *id let:id>
                <GoalEntry project id data queries=queries.get_value() action_error />
            </For>
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <Show when=move || !none.get()>
                <div>
                    <Button variant=ButtonVariant::Secondary attr:disabled=move || full.get() on:click=add>
                        {move || if full.get() { tg("max") } else { tg("add") }}
                    </Button>
                </div>
            </Show>
            <Show when=move || has_archived.get()>
                <Disclosure preference="project-goal:ProjectGoalBlock" class_name="rounded-lg border border-line">
                    <summary class="cursor-pointer px-4 py-2 text-sm font-medium">
                        {move || ta("startingPoint.goal.archived", &[("count", &archived.with(Vec::len).to_string())])}
                    </summary>
                    <ul class="divide-y divide-line border-t border-line">
                        <For each=move || archived.get() key=|goal| (goal.id, goal.description.clone()) let:goal>
                            {
                                let description = goal.description.filter(|d| !d.is_empty());
                                let restore = move |_| {
                                    let api = queries.get_value().api();
                                    act(queries.get_value(), project, action_error, async move {
                                        api.restore_goal(project, goal.id).await.map(|_| ())
                                    });
                                };
                                view! {
                                    <li class="flex items-center justify-between gap-3 px-4 py-2 text-sm">
                                        <span class=if description.is_some() { "" } else { "text-ink-faint" }>
                                            {description.clone().unwrap_or_else(|| tg("untitled"))}
                                        </span>
                                        <Button variant=ButtonVariant::Secondary class_name="!h-8" attr:disabled=move || full.get() on:click=restore>
                                            {tg("restore")}
                                        </Button>
                                    </li>
                                }
                            }
                        </For>
                    </ul>
                </Disclosure>
            </Show>
            <EconomicsSection project />
            <p class="text-xs text-ink-muted">{tg("note")}</p>
        </div>
    }
}

#[component]
fn GoalEntry(
    project: Uuid,
    id: Option<Uuid>,
    data: Memo<CompanyGoals>,
    queries: ApiQueries,
    action_error: RwSignal<Option<ApiError>>,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let goal = Memo::new(move |_| {
        id.and_then(|id| data.with(|d| d.active.iter().find(|g| g.id == id).cloned()))
    });
    let index = Memo::new(move |_| {
        id.and_then(|id| data.with(|d| d.active.iter().position(|g| g.id == id)))
            .unwrap_or(0)
    });
    let initial = goal.get_untracked();
    let draft = RwSignal::new(Draft::from_value(GOAL_FIELDS, initial.as_ref()));
    let saved = RwSignal::new(draft.get_untracked());
    // The latest saved goal; `None` until the first save of a project without goals.
    let latest = RwSignal::new(initial);
    Effect::new(move |_| {
        if let Some(goal) = goal.get() {
            let newer = latest
                .with_untracked(|latest| latest.as_ref().is_none_or(|l| goal.version > l.version));
            if newer {
                latest.set(Some(goal));
            }
        }
    });
    let state = RwSignal::new(SaveState::Idle);
    let conflict = RwSignal::new(false);
    let serial = Serial::new();

    let save = {
        move |next: Draft| {
            if saved.with_untracked(|saved| *saved == next) {
                return;
            }
            state.set(SaveState::Saving);
            let queries = queries.get_value();
            let (saved, latest) = (ArcRwSignal::from(saved), ArcRwSignal::from(latest));
            serial.run(async move {
                let api = queries.api();
                let deadline = next.get("deadline");
                let result = match latest.get_untracked() {
                    // A date input takes years the API refuses with a plain 422
                    // and the typed request cannot hold.
                    _ if !deadline.is_empty() && deadline.parse::<NaiveDate>().is_err() => {
                        Err(ApiError::Http {
                            status: 422,
                            body: None,
                            retry_after: None,
                        })
                    }
                    Some(current) => {
                        api.update_goal(project, current.id, current.version, &next.goal_body())
                            .await
                    }
                    None => api.create_goal(project, &next.goal_body()).await,
                };
                match result {
                    Ok(goal) => {
                        latest.set(Some(goal));
                        saved.set(next);
                        state.try_set(SaveState::Saved);
                    }
                    Err(error) if is_conflict(&error) => {
                        let current = conflict_current::<CompanyGoal>(&error);
                        let fresh = Draft::from_value(GOAL_FIELDS, current.as_ref());
                        latest.set(current);
                        saved.set(fresh.clone());
                        draft.try_set(fresh);
                        conflict.try_set(true);
                        state.try_set(SaveState::Idle);
                    }
                    Err(error) => {
                        state.try_set(SaveState::Error(error));
                    }
                }
                invalidate(&queries, project);
            });
        }
    };

    let error_of = move |field: &'static str| {
        Signal::derive(move || {
            state
                .with(|s| field_error(s.error(), field))
                .unwrap_or_default()
        })
    };
    let change = move |field: &'static str| {
        Callback::new(move |text: String| {
            conflict.set(false);
            draft.update(|d| *d = d.with(field, text));
        })
    };
    // A field blurred by its own removal has no draft any more.
    let blur = move |_| {
        if let Some(next) = draft.try_get_untracked() {
            save(next);
        }
    };
    let text = move |field: &'static str| t(&format!("startingPoint.goal.fields.{field}"));
    let hint = move |field: &'static str| t(&format!("startingPoint.goal.hints.{field}"));
    let value = move |field: &'static str| Signal::derive(move || draft.with(|d| d.get(field)));
    let decimal = {
        move |field: &'static str| {
            view! {
                <TextField label=text(field) hint=hint(field) value=value(field) error=error_of(field)
                    on_change=change(field) input_mode="decimal" attr:data-field=field on:blur=blur />
            }
        }
    };

    let heading = move || {
        if goal.with(|g| g.as_ref().is_none_or(|g| g.is_primary)) {
            tg("primary")
        } else {
            ta(
                "startingPoint.goal.additional",
                &[("n", &index.get().to_string())],
            )
        }
    };
    // Only these two facts change the buttons, so a refetch keeps their focus
    // and a click that also blurred a field still lands on the same button.
    let entry = Memo::new(move |_| goal.with(|g| g.as_ref().map(|g| (g.id, g.is_primary))));
    let actions = move || {
        match entry.get() {
        None => view! {
            {primary_badge()}
            <Button variant=ButtonVariant::Ghost class_name="!h-8" attr:disabled=true>{tg("archive")}</Button>
        }
        .into_any(),
        Some((goal_id, is_primary)) => {
            let primary = {
                move |_| {
                    let api = queries.get_value().api();
                    act(queries.get_value(), project, action_error, async move {
                        response_ignored(api.make_primary(project, goal_id).await)
                    });
                }
            };
            let archive = move |_| {
                let api = queries.get_value().api();
                act(queries.get_value(), project, action_error, async move {
                    response_ignored(api.archive_goal(project, goal_id).await)
                });
            };
            view! {
                {if is_primary {
                    primary_badge().into_any()
                } else {
                    view! { <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=primary>{tg("makePrimary")}</Button> }.into_any()
                }}
                <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=archive>{tg("archive")}</Button>
            }
            .into_any()
        }
    }
    };
    let metric_save = save;

    view! {
        <article class="flex flex-col gap-4 rounded-lg border border-line p-4"
            data-goal-primary=move || goal.with(|g| g.as_ref().is_none_or(|g| g.is_primary)).then_some("true")>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <strong class="text-sm">{heading}</strong>
                <span class="flex items-center gap-2">{actions}</span>
            </div>
            {move || conflict.get().then(|| view! { <Alert>{tg("conflict")}</Alert> })}
            <div class="flex flex-col gap-4">
                <TextAreaField label=text("description") hint=hint("description") value=value("description")
                    error=error_of("description") on_change=change("description") attr:data-field="description"
                    on:blur=blur />
                <SelectField label=text("metric") hint=hint("metric") value=value("metric") attr:data-field="metric"
                    on_change=Callback::new(move |metric: String| {
                        let next = draft.get_untracked().with("metric", metric);
                        draft.set(next.clone());
                        metric_save(next);
                    })>
                    <option value="">{tg("chooseMetric")}</option>
                    {GOAL_METRICS.iter().map(|m| view! { <option value=*m>{tg(&format!("metrics.{m}"))}</option> }).collect_view()}
                </SelectField>
                {decimal("target_value")}
                <TextField label=text("deadline") hint=hint("deadline") value=value("deadline") error=error_of("deadline")
                    on_change=change("deadline") input_type="date" attr:data-field="deadline" on:blur=blur />
                {decimal("budget")}
                {decimal("allowed_cost")}
            </div>
            <SaveLine state />
        </article>
    }
}

#[component]
fn EconomicsSection(project: Uuid) -> impl IntoView {
    let summary = ViewFn::from(|| {
        view! { <summary class="cursor-pointer px-4 py-2 text-sm font-medium">{tg("economics")}</summary> }
    });
    view! {
        <LazyDetails storage_key=format!("{project}:starting-point:project-goal:economics")
            class_name="rounded-lg border border-line" body_class="border-t border-line p-4" summary>
            <EconomicsBody project />
        </LazyDetails>
    }
}

#[component]
fn EconomicsBody(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let economics = queries
        .economics
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if economics.error().is_some() {
            0
        } else if economics.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || economics.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <EconomicsSkeleton /> }.into_any(),
        _ => {
            // Untracked: a refetch must not remount the form and drop its draft.
            let initial = untrack(|| economics.data()).expect("mounted with data");
            view! { <EconomicsForm project initial queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[component]
fn EconomicsForm(project: Uuid, initial: ProjectEconomics, queries: ApiQueries) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let draft = RwSignal::new(Draft::from_value(ECONOMICS_FIELDS, Some(&initial)));
    let saved = RwSignal::new(draft.get_untracked());
    let version = RwSignal::new(initial.version);
    let state = RwSignal::new(SaveState::Idle);
    let serial = Serial::new();
    let save = move |_| {
        let Some(next) = draft.try_get_untracked() else {
            return; // blurred by its own removal
        };
        if saved.with_untracked(|saved| *saved == next) {
            return;
        }
        state.set(SaveState::Saving);
        let queries = queries.get_value();
        let (saved, version) = (ArcRwSignal::from(saved), ArcRwSignal::from(version));
        serial.run(async move {
            let current = version.get_untracked();
            let body: EconomicsRequest = next.goal_body();
            match queries.api().save_economics(project, current, &body).await {
                Ok(result) => {
                    version.set(result.version);
                    saved.set(next);
                    state.try_set(SaveState::Saved);
                }
                Err(error) => {
                    if let Some(current) = conflict_current::<ProjectEconomics>(&error) {
                        version.set(current.version);
                        let fresh = Draft::from_value(ECONOMICS_FIELDS, Some(&current));
                        saved.set(fresh.clone());
                        draft.try_set(fresh);
                    }
                    state.try_set(SaveState::Error(error));
                }
            }
            invalidate(&queries, project);
        });
    };
    let is_conflict_state = move || state.with(|s| s.error().is_some_and(is_conflict));
    let field = move |key: &'static str, label: &'static str| {
        view! {
            <TextField label=tg(label) input_mode="decimal" value=Signal::derive(move || draft.with(|d| d.get(key)))
                error=Signal::derive(move || state.with(|s| field_error(s.error(), key)).unwrap_or_default())
                on_change=Callback::new(move |text: String| draft.update(|d| *d = d.with(key, text)))
                on:blur=save />
        }
    };
    let line = Signal::derive(move || {
        if is_conflict_state() {
            SaveState::Idle
        } else {
            state.get()
        }
    });
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-4">
                {field("average_check", "averageCheck")}
                {field("target_cpa", "targetCpa")}
            </div>
            <SaveLine state=line />
            {move || is_conflict_state().then(|| view! { <Alert>{tg("conflict")}</Alert> })}
        </div>
    }
}

#[component]
fn ProjectGoalSkeleton() -> impl IntoView {
    view! {
        <Loading class_name="flex flex-col gap-4">
            <div class="flex flex-col gap-4 rounded-lg border border-line p-4">
                <div class="flex items-center justify-between gap-2">
                    <Skeleton class_name="h-4 w-36" />
                    <Skeleton class_name="h-6 w-20 rounded-full" />
                </div>
                <div class="flex flex-col gap-4">
                    <FieldSkeleton area=true />
                    {(0..6).map(|_| view! { <FieldSkeleton /> }).collect_view()}
                </div>
                <SaveLineSkeleton />
            </div>
            <Skeleton class_name="h-10 w-40 rounded-lg" />
            <Skeleton class_name="h-10 w-full rounded-lg" />
            <Skeleton class_name="h-3 w-2/3" />
        </Loading>
    }
}

#[component]
fn EconomicsSkeleton() -> impl IntoView {
    view! {
        <Loading class_name="flex flex-col gap-3">
            <div class="flex flex-col gap-4">
                <FieldSkeleton />
                <FieldSkeleton />
            </div>
            <SaveLineSkeleton />
        </Loading>
    }
}
