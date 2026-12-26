//! Passport «Показатели проекта»: the company, category pages and products with their evaluation
//! period.

use std::time::Duration;

use guru_contracts::{
    PassportPeriodInput, PassportPeriodKey, PassportPeriodLength, PassportPeriodSettings,
    PassportPeriodStatus, PassportRange, PassportScope, Uuid,
};
use guru_ui::{Alert, Card, Disclosure};
use leptos::prelude::*;

use super::assortment::{positions, row_memo};
use super::catalog_groups::{CatalogGroup, GroupRow, catalog_groups};
use super::metric_rows::{Rows, no_date, range_text, tm, tma};
use super::model::{action_text, day, filled};
use super::page::{moscow_time, open_details};
use crate::features::starting_point::company::error_message;
use crate::forms::serial_save::{SaveProgress, SaveState, Serial};
use crate::i18n::t;
use crate::queries::{ApiQueries, ProjectKey, use_api_queries};

const LENGTHS: [PassportPeriodLength; 4] = [
    PassportPeriodLength::Days7,
    PassportPeriodLength::Days14,
    PassportPeriodLength::Days28,
    PassportPeriodLength::Custom,
];

fn scope_anchor(scope: &str) -> String {
    format!("passport-metrics-{}", scope.replacen(':', "-", 1))
}

#[derive(Clone, Copy)]
struct Saver {
    queries: StoredValue<ApiQueries, LocalStorage>,
    key: ProjectKey,
    serial: Serial,
}

#[component]
pub(super) fn MetricsSection(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let Some(key) = queries.cache.project_key(Some(project)) else {
        return ().into_any();
    };
    let metrics = queries.passport_metrics.observe(move || Some(key));
    // A passport fetch is queued or running: ask again until its facts are in.
    queries
        .passport_metrics
        .poll(metrics, key, Duration::from_secs(3), |metrics| {
            metrics.fetching
        });
    let catalog = queries.catalog.observe(move || Some(key));
    let saver = Saver {
        queries: StoredValue::new_local(queries),
        key,
        serial: Serial::new(),
    };
    let failure = Memo::new(move |_| {
        metrics
            .error()
            .or_else(|| catalog.error())
            .map(|error| error_message(&error))
    });
    let ready = Memo::new(move |_| metrics.data().is_some() && catalog.data().is_some());
    let scopes = Memo::new(move |_| {
        metrics
            .data()
            .map(|metrics| metrics.scopes)
            .unwrap_or_default()
    });
    let groups = Memo::new(move |_| {
        catalog
            .data()
            .map(|catalog| catalog_groups(&catalog.categories, &catalog.products))
            .unwrap_or_default()
    });
    (move || {
        if let Some(message) = failure.get() {
            return Some(view! { <Alert>{message}</Alert> }.into_any());
        }
        ready.get().then(|| {
            let company = untrack(|| metrics.data()).expect("mounted with data").company;
            let company = row_memo(company, move || metrics.data().map(|metrics| metrics.company));
            view! {
                <Card class_name="p-6">
                    <h2 id="passport-metrics-title" class="mb-4 text-lg font-semibold">{tm("title")}</h2>
                    <ScopeBody saver scope=company />
                    <h3 class="mt-6 mb-2 text-base font-semibold">{tm("products")}</h3>
                    <div class="flex flex-col gap-2">
                        <For each=move || groups.get() key=CatalogGroup::id let:group>
                            {
                                let id = group.id();
                                let group = row_memo(group, move || {
                                    groups.with(|groups| groups.iter().find(|group| group.id() == id).cloned())
                                });
                                view! { <MetricsGroup saver id group scopes /> }
                            }
                        </For>
                    </div>
                </Card>
            }
            .into_any()
        })
    })
    .into_any()
}

/// The metrics of one scope, once the server has them.
fn scope_memo(scopes: Memo<Vec<PassportScope>>, name: String) -> Memo<Option<PassportScope>> {
    Memo::new(move |_| {
        scopes.with(|scopes| scopes.iter().find(|scope| scope.scope == name).cloned())
    })
}

#[component]
fn MetricsGroup(
    saver: Saver,
    id: Option<Uuid>,
    group: Memo<CatalogGroup>,
    scopes: Memo<Vec<PassportScope>>,
) -> impl IntoView {
    let name = Memo::new(move |_| {
        group
            .with(|group| {
                group
                    .category
                    .as_ref()
                    .map(|category| category.name.clone())
            })
            .unwrap_or_else(|| t("startingPoint.catalog.noCategory"))
    });
    let count = Memo::new(move |_| group.with(|group| group.rows.len()));
    let preference = id.map_or_else(
        || "metrics-category:uncategorized".to_owned(),
        |id| format!("metrics-category:{id}"),
    );
    let category = id.map(|id| {
        let title = Signal::derive(|| tm("categoryPage"));
        view! { <ScopeDetails saver scope=scope_memo(scopes, format!("category:{id}")) title /> }
    });
    view! {
        <Disclosure preference class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer items-baseline gap-3 px-4 py-3">
                <strong class="text-sm">{move || name.get()}</strong>
                <span class="text-xs text-ink-muted">{move || positions(count.get())}</span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                {category}
                <For each=move || group.with(|group| group.rows.clone())
                    key=|row| (row.product.id, row.primary) let:row>
                    {
                        let GroupRow { product, primary } = row;
                        let id = product.id;
                        let title = row_memo(product.name, move || group.with(|group| {
                            group.rows.iter().find(|row| row.product.id == id).map(|row| row.product.name.clone())
                        }));
                        let scope = scope_memo(scopes, id.to_string());
                        if primary {
                            view! { <ScopeDetails saver scope title /> }.into_any()
                        } else {
                            let known = Memo::new(move |_| scope.with(Option::is_some));
                            (move || known.get().then(|| view! {
                                <button type="button" class="self-start text-sm text-brand hover:underline"
                                    on:click=move |_| open_details(&scope_anchor(&id.to_string()))>
                                    {move || title.get()}" ↗"
                                </button>
                            })).into_any()
                        }
                    }
                </For>
            </div>
        </Disclosure>
    }
}

#[component]
fn ScopeDetails(
    saver: Saver,
    scope: Memo<Option<PassportScope>>,
    #[prop(into)] title: Signal<String>,
) -> impl IntoView {
    let known = Memo::new(move |_| scope.with(Option::is_some));
    move || {
        known.get().then(|| {
            let initial = scope.get_untracked().expect("mounted with data");
            let id = scope_anchor(&initial.scope);
            let scope = row_memo(initial, move || scope.get());
            view! {
                <Disclosure id class_name="rounded-lg border border-line">
                    <summary class="cursor-pointer px-4 py-2 text-sm font-medium">{move || title.get()}</summary>
                    <div class="border-t border-line px-4 py-3"><ScopeBody saver scope /></div>
                </Disclosure>
            }
        })
    }
}

#[component]
fn ScopeBody(saver: Saver, scope: Memo<PassportScope>) -> impl IntoView {
    let category = scope.with_untracked(|scope| scope.scope.starts_with("category:"));
    let landing = Memo::new(move |_| {
        scope.with(|scope| {
            scope
                .landing
                .as_ref()
                .map(|landing| landing.canonical.clone())
        })
    });
    let company = Memo::new(move |_| landing.with(Option::is_none));
    view! {
        <div class="flex flex-col gap-4">
            {move || landing.get().map(|url| view! {
                <div class="rounded-lg bg-canvas px-3 py-2 text-sm">
                    <strong>{tm(if category { "landingCategory" } else { "landingProduct" })}</strong>
                    <p>{if url.is_empty() { tm("landingUnconfirmed") } else { url }}</p>
                    <p class="text-xs text-ink-muted">{tm(if category { "categoryNote" } else { "productNote" })}</p>
                </div>
            })}
            <Period saver scope />
            {move || company.get().then(|| view! { <h3 class="text-base font-semibold">{tm("company")}</h3> })}
            <Rows scope />
        </div>
    }
}

fn setting(settings: &PassportPeriodSettings, key: PassportPeriodKey) -> String {
    match key {
        PassportPeriodKey::Change => &settings.change,
        PassportPeriodKey::Custom => &settings.custom,
        PassportPeriodKey::From => &settings.from,
        PassportPeriodKey::After => &settings.after,
        PassportPeriodKey::Duration => return settings.duration.as_str().to_owned(),
        PassportPeriodKey::Auto => return String::new(),
    }
    .clone()
}

/// Period updates return the whole Passport view, so all scopes share the project's write queue.
#[derive(Clone, Copy)]
struct SavePeriod {
    saver: Saver,
    scope: StoredValue<String>,
    progress: StoredValue<ArcRwSignal<SaveProgress<PassportPeriodKey>>>,
    state: RwSignal<SaveState>,
}

impl SavePeriod {
    fn edited(self, key: PassportPeriodKey) {
        if let Some(next) = self
            .progress
            .with_value(|progress| progress.try_update(|progress| progress.edit(key)))
        {
            self.state.set(next);
        }
    }

    fn confirm_current(self, key: PassportPeriodKey) {
        if let Some(Some(next)) = self
            .progress
            .with_value(|progress| progress.try_update(|progress| progress.confirm_current(key)))
        {
            self.state.set(next);
        }
    }

    fn set(self, key: PassportPeriodKey, value: String) {
        let progress = self.progress.get_value();
        progress.update(|progress| progress.begin(key));
        self.state.set(SaveState::Saving);
        let queries = self.saver.queries.get_value();
        let project = self.saver.key;
        let body = PassportPeriodInput {
            key,
            scope: self.scope.get_value(),
            value,
        };
        let state = self.state;
        self.saver.serial.run(async move {
            let result = queries
                .api()
                .set_passport_period(project.project_id, &body)
                .await
                .map(|next| {
                    queries.passport_metrics.set_saved(project, next);
                    queries.cache.mutation_succeeded(project.session.epoch, &[]);
                });
            let next = progress.try_update(|progress| progress.finish(key, result));
            if let Some(next) = next {
                state.try_set(next);
            }
        });
    }
}

/// Keep a focused or unconfirmed date in its native input across server responses.
#[component]
fn SavedInput(
    save: SavePeriod,
    settings: Memo<PassportPeriodSettings>,
    field: PassportPeriodKey,
) -> impl IntoView {
    let saved = Memo::new(move |_| settings.with(|settings| setting(settings, field)));
    let focused = RwSignal::new(false);
    let shown = Memo::new(move |previous: Option<&String>| {
        let pending = save
            .progress
            .with_value(|progress| progress.with(|progress| progress.unconfirmed(field)));
        if focused.get() || pending {
            previous.cloned().unwrap_or_else(|| saved.get())
        } else {
            saved.get()
        }
    });
    let number = field == PassportPeriodKey::Custom;
    let class = if number {
        "w-24 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
    } else {
        "w-44 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
    };
    let blur = move |event| {
        let value = event_target_value(&event);
        let Some(current) = saved.try_get_untracked() else {
            return;
        };
        let unconfirmed = save
            .progress
            .with_value(|progress| progress.with_untracked(|progress| progress.unconfirmed(field)));
        if value != current || unconfirmed {
            save.set(field, value);
        } else {
            save.confirm_current(field);
        }
        focused.try_set(false);
    };
    view! {
        <input type=if number { "number" } else { "date" } class=class prop:value=move || shown.get()
            min=number.then_some("1") max=number.then_some("550") step=number.then_some("1")
            on:focus=move |_| focused.set(true) on:input=move |_| save.edited(field) on:blur=blur />
    }
}

/// «Период оценки».
#[component]
fn Period(saver: Saver, scope: Memo<PassportScope>) -> impl IntoView {
    let save = SavePeriod {
        saver,
        scope: StoredValue::new(scope.with_untracked(|scope| scope.scope.clone())),
        progress: StoredValue::new(ArcRwSignal::new(SaveProgress::default())),
        state: RwSignal::new(SaveState::Idle),
    };
    let settings = Memo::new(move |_| scope.with(|scope| scope.settings.clone()));
    let duration = Memo::new(move |_| settings.with(|settings| settings.duration));
    let shifted = Memo::new(move |_| scope.with(|scope| scope.shifted));
    let before = Memo::new(move |_| scope.with(|scope| range_text(scope.timing.before.as_ref())));
    let after = Memo::new(move |_| scope.with(|scope| scope.timing.after.clone()));
    let date = move |label: &str, field: PassportPeriodKey| {
        view! {
            <label class="flex flex-col gap-1 text-xs">
                <span class="text-ink-muted">{tm(label)}</span>
                <SavedInput save settings field />
            </label>
        }
    };
    let length_button = move |length: PassportPeriodLength| {
        let on = Memo::new(move |_| duration.get() == length);
        let name = length.as_str();
        view! {
            <button type="button" aria-pressed=move || on.get().to_string() title=tm(&format!("purpose.{name}"))
                on:click=move |_| save.set(PassportPeriodKey::Duration, name.to_owned())
                class=move || format!("rounded-lg border px-3 py-1 text-sm {}",
                    if on.get() { "border-brand bg-brand-soft font-medium" } else { "border-line bg-surface" })>
                {if length == PassportPeriodLength::Custom { tm("custom") } else { tma("days", &[("n", name)]) }}
            </button>
        }
    };
    let evaluation = move || match after.get() {
        Some(PassportRange { start, end }) => view! {
            {day(&start, no_date)}" -"{" "}<span title=tm("endTitle")>{day(&end, no_date)}</span>
        }
        .into_any(),
        None => tm("undefined").into_any(),
    };
    view! {
        <div class="flex flex-col gap-3 rounded-lg border border-line px-4 py-3">
            <h3 class="text-base font-semibold">{tm("period")}</h3>
            <div class="flex flex-wrap gap-6">
                {date("change", PassportPeriodKey::Change)}
                <div class="flex flex-col gap-1 text-xs">
                    <span class="text-ink-muted">{tm("durationLabel")}</span>
                    <div role="group" aria-label=tm("durationGroup") class="flex gap-1">
                        {LENGTHS.map(length_button).collect_view()}
                    </div>
                    {move || (duration.get() == PassportPeriodLength::Custom).then(|| view! {
                        <label class="flex items-center gap-2">
                            {tm("customDays")}
                            <SavedInput save settings field=PassportPeriodKey::Custom />
                        </label>
                    })}
                    <span class="text-ink-muted">{move || tm(&format!("purpose.{}", duration.get().as_str()))}</span>
                </div>
            </div>
            <div class="flex flex-wrap gap-8 text-sm">
                <div>
                    <strong>{tm("baselinePeriod")}</strong>
                    <div>{move || before.get()}</div>
                </div>
                <div>
                    <strong>{tm("evaluationPeriod")}</strong>
                    <div>{evaluation}</div>
                </div>
            </div>
            <Progress scope />
            <Disclosure preference="passport-metrics:Period" open=shifted class_name="text-sm">
                <summary class="cursor-pointer">{tm("advanced")}</summary>
                <div class="mt-2 flex flex-col gap-2">
                    <div class="flex flex-wrap gap-4">
                        {date("from", PassportPeriodKey::From)}
                        {date("after", PassportPeriodKey::After)}
                    </div>
                    <div class="flex flex-wrap items-center gap-3">
                        <button type="button" class="rounded-lg border border-line bg-surface px-3 py-1 text-sm"
                                        on:click=move |_| save.set(PassportPeriodKey::Auto, String::new())>
                            {tm("auto")}
                        </button>
                        <span class="text-xs text-ink-muted">{tm("autoNote")}</span>
                    </div>
                    <p class="text-xs text-ink-muted">{tm("method1")}</p>
                    <p class="text-xs text-ink-muted">{tm("method2")}</p>
                </div>
            </Disclosure>
            {move || save.state.with(|state| match state {
                SaveState::Idle => None,
                SaveState::Error(error) => Some(view! {
                    <span role="status" class="text-xs text-status-problem">{error_message(error)}</span>
                }.into_any()),
                _ => Some(view! {
                    <small role="status" class="text-xs text-ink-muted">{t(state.status_key())}</small>
                }.into_any()),
            })}
        </div>
    }
}

/// The period message or progress.
#[component]
fn Progress(scope: Memo<PassportScope>) -> impl IntoView {
    // Nothing here keeps a state: the block follows its data as a whole.
    let shown = Memo::new(move |_| {
        scope.with(|scope| {
            (
                scope.timing.clone(),
                scope.status,
                scope.covered,
                scope.goal_evidence.clone(),
                scope.source_coverage.clone(),
            )
        })
    });
    move || {
        let (timing, status, covered, evidence, coverage) = shown.get();
        if let Some(why) = timing.why {
            return view! {
                <div role="status" class="text-sm text-ink-muted">{tm(&format!("why.{}", why.as_str()))}</div>
            }
            .into_any();
        }
        let (elapsed, n) = (timing.elapsed.to_string(), timing.n.to_string());
        let remaining = timing.remaining.to_string();
        let width = 100.0 * timing.elapsed as f64 / timing.n as f64;
        let missing = (covered < timing.elapsed).then(|| {
            tma(
                "covered",
                &[("covered", &covered.to_string()), ("elapsed", &elapsed)],
            )
        });
        let sources = coverage
            .into_iter()
            .map(|source| {
                let counted = tma(
                    "sourceCoverage",
                    &[
                        ("baseline", &source.baseline_days.to_string()),
                        ("current", &source.current_days.to_string()),
                        ("baselineExpected", &n),
                        ("currentExpected", &elapsed),
                    ],
                );
                let updated = match filled(&source.last_success_at) {
                    Some(at) => tma("sourceUpdated", &[("at", &moscow_time(at))]),
                    None => tm("sourceNeverUpdated"),
                };
                let diagnostic = source.attempt_issue.map(|code| {
                    let issue = action_text(&code, guru_contracts::YandexSource::Webmaster, None);
                    let attempted = source.last_attempt_at.map(|at| tma("sourceAttempt", &[("at", &moscow_time(&at))]));
                    view! {
                        <span class="block">
                            {attempted}{issue}" "
                            <a class="text-brand underline" href="#passport-source-webmaster">{tm("openWebmasterSource")}</a>
                        </span>
                    }
                });
                view! {
                    <li>
                        <span class="font-medium">{tm(&format!("provider.{}", source.provider.as_str()))}</span>
                        " · "{counted}" · "{updated}
                        {diagnostic}
                    </li>
                }
            })
            .collect::<Vec<_>>();
        let status_class = if status == PassportPeriodStatus::Final {
            "rounded-full px-2 py-0.5 text-xs bg-canvas text-status-ready"
        } else {
            "rounded-full px-2 py-0.5 text-xs bg-canvas"
        };
        view! {
            <div class="flex flex-col gap-1 text-sm">
                <div class="flex flex-wrap items-baseline justify-between gap-2">
                    <div class="flex gap-3">
                        <strong>{tma("elapsed", &[("elapsed", &elapsed), ("n", &n)])}</strong>
                        <span class="text-ink-muted">{tma("remaining", &[("n", &remaining)])}</span>
                    </div>
                    <span class=status_class>{tm(&format!("status.{}", status.as_str()))}</span>
                </div>
                <div role="progressbar" aria-label=tm("progress") aria-valuenow=elapsed aria-valuemin="0"
                    aria-valuemax=n class="h-1.5 overflow-hidden rounded-full bg-canvas">
                    <span class="block h-full bg-brand" style:width=format!("{width}%")></span>
                </div>
                <div class="text-xs text-ink-muted">{missing}{tm("coverage")}</div>
                {evidence.filter(|text| !text.is_empty()).map(|text| view! { <p class="text-xs text-ink-muted">{text}</p> })}
                {(!sources.is_empty()).then(|| view! { <ul class="space-y-1 text-xs text-ink-muted">{sources}</ul> })}
            </div>
        }
        .into_any()
    }
}
