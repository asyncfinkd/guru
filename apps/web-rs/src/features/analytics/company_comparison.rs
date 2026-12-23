//! Gate 1 «Сравнение проектов · Компания» (docs/domain/01-gates-0-2.md): the
//! guide through the search phrases, the found competitors, the relevance of
//! the phrases and the columns. Port of `analytics/company-comparison.tsx`.

use std::{collections::HashMap, future::Future, time::Duration};

use guru_api_client::ApiError;
use guru_contracts::{
    AddOutcome, CompanyComparison, ComparisonCompetitor, ComparisonPhrase, CompetitorAddInput,
    CompetitorUpdateInput, Field, FinishInput, FoundInput, Kind, PhraseInput, Uuid,
};
use guru_ui::{
    Alert, Button, ButtonVariant, Disclosure, Skeleton, disclosure_preference,
    use_controlled_select,
};
use leptos::{ev::SubmitEvent, html, prelude::*};

use super::company_demand::write_clipboard;
use super::comparison_view::{
    self as cv, CompaniesSort, CompaniesView, KINDS, QueriesView, UNRATED, can_leave,
};
use super::demand_sort::use_demand_sort;
use super::keyed_rows::KeyedRows;
use crate::features::gates::jump;
use crate::features::starting_point::company::{LazyDetails, StatusPill, error_message, ta};
use crate::forms::serial_save::{Serial, js_trim};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};
use crate::routes::sidebar_anchors::{StepAnchor, reveal};

mod columns;
mod controls;
mod guide;
mod matches;
mod overviews;

use columns::Columns;
use controls::*;
use guide::Guide;
use matches::{Matches, competitor};
use overviews::{CompaniesOverview, QueriesOverview};

const ANCHOR: &str = "analytics-company-comparison";
const RELEVANCE_ANCHOR: &str = "analytics-company-comparison-relevance";
const INPUT: &str = "h-10 w-full rounded-lg border border-line bg-surface px-3 text-sm text-ink";
const BOX: &str = "rounded-lg border border-line";
const LINK: &str = "text-brand hover:underline";
const MUTED: &str = "text-xs text-ink-muted";

fn tc(key: &str) -> String {
    t(&format!("analytics.comparison.{key}"))
}

fn tc_args(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("analytics.comparison.{key}"), args)
}

fn tc_count(key: &str, count: impl ToString) -> String {
    tc_args(key, &[("count", &count.to_string())])
}

fn type_label(kind: Option<Kind>) -> String {
    tc(&format!("types.{}", kind.map_or("none", Kind::as_str)))
}

fn progress(phrases: &[ComparisonPhrase]) -> [(&'static str, String); 2] {
    [
        ("processed", cv::processed(phrases).to_string()),
        ("total", phrases.len().to_string()),
    ]
}

fn progress_text(key: &str, phrases: &[ComparisonPhrase]) -> String {
    let [(a, x), (b, y)] = progress(phrases);
    tc_args(key, &[(a, &x), (b, &y)])
}

/// The text before, inside and after the only element of a translation.
fn marked(text: &str, tag: &str) -> (String, String) {
    let (before, rest) = text.split_once(&format!("<{tag}>")).unwrap_or((text, ""));
    let inside = rest
        .split_once(&format!("</{tag}>"))
        .unwrap_or((rest, ""))
        .0;
    (before.to_owned(), inside.to_owned())
}

fn frequency(value: Option<f64>) -> String {
    match value {
        None => tc("frequencyNone"),
        Some(value) => {
            let value = js_sys::Number::from(value).to_locale_string("ru-RU");
            tc_args("frequency", &[("value", &String::from(value))])
        }
    }
}

/// An item of a list by its key. The last value stays while the item is removed.
fn item<T: Clone + PartialEq + Send + Sync + 'static>(
    find: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<T> {
    Memo::new(move |previous: Option<&T>| {
        find()
            .or_else(|| previous.cloned())
            .expect("a listed item exists when it is mounted")
    })
}

#[derive(Clone, Default, PartialEq)]
struct Draft {
    domain: String,
    title: String,
    name: String,
    kind: Option<Kind>,
}

/// What React keeps in the editor itself: it survives a failed read, which
/// replaces the content with an alert.
#[derive(Clone, Copy)]
struct Editor {
    project: Uuid,
    queries: StoredValue<ApiQueries, LocalStorage>,
    serial: Serial,
    error: RwSignal<Option<ApiError>>,
    chosen: RwSignal<Option<String>>,
    notice: RwSignal<String>,
    form_open: RwSignal<bool>,
    form: RwSignal<Draft>,
    form_error: RwSignal<String>,
}

/// The answer of every write is the whole block; the other blocks refetch.
fn apply(queries: &ApiQueries, project: Uuid, next: CompanyComparison) {
    if let Some(key) = queries.cache.project_key(Some(project)) {
        queries.company_comparison_saved(key, next);
    }
}

impl Editor {
    /// Queue a write; its error is shown above the block. The task outlives the
    /// editor, so it holds no handle that it must read.
    fn run(
        self,
        request: impl Future<Output = Result<CompanyComparison, ApiError>> + 'static,
        done: impl FnOnce(bool) + 'static,
    ) {
        let Self { project, error, .. } = self;
        let queries = self.queries.get_value();
        self.serial.run(async move {
            error.try_set(None);
            let result = request.await;
            let ok = result.is_ok();
            match result {
                Ok(next) => apply(&queries, project, next),
                Err(failure) => {
                    error.try_set(Some(failure));
                }
            }
            done(ok);
        });
    }

    fn update(self, id: Uuid, body: CompetitorUpdateInput, done: impl FnOnce(bool) + 'static) {
        let api = self.queries.get_value().api();
        let project = self.project;
        self.run(
            async move { api.update_company_competitor(project, id, &body).await },
            done,
        );
    }

    fn set_field(self, id: Uuid, field: Field, value: String, done: impl FnOnce(bool) + 'static) {
        let body = CompetitorUpdateInput {
            field: Some(field),
            value,
            ..Default::default()
        };
        self.update(id, body, done);
    }

    fn set_kind(self, id: Uuid, kind: Kind) {
        let body = CompetitorUpdateInput {
            kind: Some(kind),
            ..Default::default()
        };
        self.update(id, body, |_| ());
    }

    fn set_found(self, competitor_id: Uuid, key: String, found: bool) {
        let api = self.queries.get_value().api();
        let project = self.project;
        let body = FoundInput {
            competitor_id,
            found,
            key,
        };
        self.run(
            async move { api.set_company_competitor_found(project, &body).await },
            |_| (),
        );
    }

    fn set_phrase(self, key: String, relevance: Option<String>, selected: Option<bool>) {
        let api = self.queries.get_value().api();
        let project = self.project;
        let body = PhraseInput {
            key,
            relevance,
            selected,
        };
        self.run(
            async move { api.set_company_search_phrase(project, &body).await },
            |_| (),
        );
    }

    fn remove(self, competitor: &ComparisonCompetitor) {
        let name = [&competitor.name, &competitor.domain]
            .into_iter()
            .find(|name| !name.is_empty())
            .cloned()
            .unwrap_or_else(|| tc("matches.competitorFallback"));
        let question = tc_args("matches.removeConfirm", &[("name", &name)]);
        if !window().confirm_with_message(&question).unwrap_or(false) {
            return;
        }
        let api = self.queries.get_value().api();
        let (project, id) = (self.project, competitor.id);
        self.run(
            async move { api.remove_company_competitor(project, id).await },
            |_| (),
        );
    }

    fn finish(self, key: String) {
        if self.typed() {
            return self.notice.set(tc("guide.formFirst"));
        }
        let api = self.queries.get_value().api();
        let (project, notice) = (self.project, self.notice);
        self.run(
            async move {
                api.finish_company_search(project, &FinishInput { key })
                    .await
            },
            move |ok| {
                if ok {
                    notice.try_set(tc("guide.finishedNotice"));
                }
            },
        );
    }

    /// Whether the open form holds text.
    fn typed(self) -> bool {
        self.form_open.get_untracked()
            && self.form.with_untracked(|form| {
                [&form.domain, &form.title, &form.name]
                    .into_iter()
                    .any(|value| !js_trim(value).is_empty())
            })
    }

    fn choose(self, key: String) {
        self.chosen.set(Some(key));
        self.notice.set(String::new());
    }

    /// From the list of the guide: typed text must not be lost.
    fn pick(self, key: String) {
        if self.typed() {
            self.notice.set(tc("guide.formFirst"));
        } else {
            self.choose(key);
        }
    }

    /// From the overviews: the current search must be finished and rated.
    fn go_to(self, phrase: Option<ComparisonPhrase>, key: String) {
        if phrase.is_some_and(|phrase| phrase.key != key && !can_leave(&phrase)) {
            self.notice.set(tc("guide.leaveFirst"));
        } else {
            self.choose(key);
        }
    }

    fn reset_form(self) {
        self.form.try_set(Draft::default());
        self.form_error.try_set(String::new());
        self.form_open.try_set(false);
    }

    fn add(self, key: String) {
        let Draft {
            domain,
            title,
            name,
            kind,
        } = self.form.get_untracked();
        let body = CompetitorAddInput {
            domain,
            key,
            kind,
            name,
            title,
        };
        let queries = self.queries.get_value();
        self.serial.run(async move {
            self.form_error.try_set(String::new());
            match queries
                .api()
                .add_company_competitor(self.project, &body)
                .await
            {
                Ok(added) => {
                    apply(&queries, self.project, added.comparison);
                    self.reset_form();
                    self.notice.try_set(tc(match added.outcome {
                        AddOutcome::Added => "form.added",
                        AddOutcome::Marked => "form.marked",
                        AddOutcome::Already => "form.alreadyNotice",
                    }));
                }
                Err(failure) if names_field(&failure) => {
                    self.form_error.try_set(error_message(&failure));
                }
                Err(failure) => {
                    self.error.try_set(Some(failure));
                }
            }
        });
    }
}

/// A 422 about one field belongs to the form.
fn names_field(error: &ApiError) -> bool {
    error.code() == Some("validation_failed")
        && error
            .details()
            .and_then(|details| details.get("field")?.as_str())
            .is_some_and(|field| !field.is_empty())
}

/// `unrated` counts the clicks on «Без оценки релевантности» of the demand block.
#[component]
pub fn CompanyComparisonBlock(project: Uuid, unrated: RwSignal<u32>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .company_comparison
        .observe(move || cache.project_key(Some(project)));
    Effect::watch(
        move || unrated.get(),
        |_, _, _| {
            reveal(
                StepAnchor::nested(RELEVANCE_ANCHOR, ANCHOR),
                Duration::from_secs(5),
            )
        },
        false,
    );
    let loaded = Memo::new(move |_| query.data().is_some());
    let answers = Memo::new(move |_| {
        query
            .data()
            .filter(|d| d.total > 0)
            .map(|d| (d.filled.to_string(), d.total.to_string()))
    });
    let answered = Memo::new(move |_| answers.with(Option::is_some));
    let status = Memo::new(move |_| query.data().map(|d| d.status));
    let text = move |read: fn(&CompanyComparison) -> String| {
        Memo::new(move |_| query.data().as_ref().map(read).unwrap_or_default())
    };
    let scope = text(|d| tc_args("scope", &[("name", &d.own.name)]));
    let columns = text(|d| tc_count("columnsCount", d.competitors.len()));
    let phrases = text(|d| {
        let progress = progress_text("guide.processedText", &d.phrases);
        tc_args("summaryQueries", &[("progress", &progress)])
    });
    let summary = ViewFn::from(move || {
        view! {
            <summary class="flex cursor-pointer flex-col gap-0.5 px-5 py-4">
                <span class="text-sm font-medium">{t("analytics.blocks.company-comparison")}</span>
                {move || loaded.get().then(|| view! {
                    <small class=MUTED>{move || scope.get()}" ·"{" "}{move || columns.get()}</small>
                })}
                <small class=MUTED>{tc("hint")}</small>
                {move || loaded.get().then(|| view! {
                    <span class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-ink-muted">
                        {tc("summaryCompetitors")}
                        {move || answered.get().then(|| view! {
                            <span>
                                "·"{" "}
                                {move || answers.get().map(|(filled, total)| tc_args("answers", &[("filled", &filled), ("total", &total)]))}
                            </span>
                            <StatusPill status=Signal::derive(move || status.get().unwrap_or(guru_contracts::BlockStatus::NotStarted)) />
                        })}
                    </span>
                    <small class=MUTED>{move || phrases.get()}</small>
                })}
            </summary>
        }
    });
    view! {
        <LazyDetails id=ANCHOR storage_key=format!("{project}:analytics:company-comparison")
            class_name="rounded-xl border border-line bg-surface" body_class="border-t border-line px-5 py-4" summary>
            <ComparisonEditor project unrated />
        </LazyDetails>
    }
    .into_any()
}

#[component]
fn ComparisonEditor(project: Uuid, unrated: RwSignal<u32>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .company_comparison
        .observe(move || cache.project_key(Some(project)));
    let editor = Editor {
        project,
        queries: StoredValue::new_local(queries),
        serial: Serial::new(),
        error: RwSignal::new(None),
        chosen: RwSignal::new(None),
        notice: RwSignal::default(),
        form_open: RwSignal::new(false),
        form: RwSignal::default(),
        form_error: RwSignal::default(),
    };
    let phase = Memo::new(move |_| {
        if query.error().is_some() {
            0
        } else if query.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || query.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-40 w-full" /> }.into_any(),
        _ => {
            let data = item(move || query.data());
            view! { <Comparison editor unrated data /> }.into_any()
        }
    })
    .into_any()
}

type Data = Memo<CompanyComparison>;

#[component]
fn Comparison(editor: Editor, unrated: RwSignal<u32>, data: Data) -> impl IntoView {
    let (sort, _) = use_demand_sort(editor.project);
    let ordered = Memo::new(move |_| data.with(|d| cv::guide_order(&d.phrases, sort.get())));
    let current = Memo::new(move |_| {
        ordered.with(|ordered| {
            editor
                .chosen
                .with(|chosen| cv::current_phrase(ordered, chosen.as_deref()).cloned())
        })
    });
    let has_phrase = Memo::new(move |_| current.with(Option::is_some));
    let go_to = Callback::new(move |key| editor.go_to(current.get_untracked(), key));
    let guide = move || {
        if has_phrase.get() {
            let phrase = item(move || current.get());
            view! { <Guide editor data ordered phrase /> }.into_any()
        } else {
            view! {
                <strong>{tc("guide.title")}</strong>
                <p class="text-ink-muted">{tc("guide.noPhrases")}</p>
                <button type="button" class="self-start text-xs font-medium text-brand hover:underline"
                    on:click=move |_| jump("keyword-foundation")>
                    {tc("guide.openFoundation")}
                </button>
            }
            .into_any()
        }
    };
    let matches = move || {
        has_phrase.get().then(|| {
            let key = Memo::new(move |previous: Option<&String>| {
                current
                    .with(|phrase| phrase.as_ref().map(|p| p.key.clone()))
                    .or_else(|| previous.cloned())
                    .unwrap_or_default()
            });
            let domain_errors = RwSignal::new(HashMap::<Uuid, String>::new());
            // React's `Disclosure` starts its content again under another name.
            view! {
                <For each=move || [key.get()] key=|key| key.clone() let:key>
                    <Matches editor data phrase=key domain_errors />
                </For>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-4 text-sm">
            <h3 class="font-medium">{tc("title")}</h3>
            {move || editor.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <section class="flex flex-col gap-3 rounded-lg border border-line p-4">
                {guide}
                {move || Some(editor.notice.get()).filter(|notice| !notice.is_empty())
                    .map(|notice| view! { <small role="status" class="text-xs font-medium">{notice}</small> })}
                <CompaniesOverview data go_to />
                <For each=move || [unrated.get()] key=|request| *request let:request>
                    <QueriesOverview data go_to unrated=request != 0 />
                </For>
                {matches}
            </section>
            <Columns editor data />
        </div>
    }
}
