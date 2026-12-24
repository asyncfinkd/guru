//! «Цели посещения страниц»: goals of the bound Metrika counter, created after a
//! preview and tested by marked visits. Port of `metrika-page-goals.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{
    MetrikaGoalOption, PageGoalAction, PageGoalDraft, PageGoalEvidence, PageGoalTest, PageGoalView,
    Uuid, YandexSource,
};
use guru_ui::Alert;
use leptos::prelude::*;

use super::page_goals_view::{earliest, iso, minutes, next_id};
use super::save::Save;
use super::service::latest;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::{Options, exists, t, translate};
use crate::queries::{ApiQueries, use_api_queries};

const BUTTON: &str = "rounded-md border border-line px-2 py-1 disabled:opacity-50";
const START: &str = "rounded-md border border-line px-2 py-1 disabled:opacity-50 self-start";
const INPUT: &str = "rounded-md border border-line bg-surface px-2 py-1";

fn tp(key: &str) -> String {
    t(&format!("traffic.metrikaPageGoals.{key}"))
}

fn tpa(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.metrikaPageGoals.{key}"), args)
}

/// The text of a provider error, else its code.
fn problem(code: &str) -> String {
    let key = format!("traffic.metrikaPageGoals.error.{code}");
    if exists(&key) {
        t(&key)
    } else {
        code.to_owned()
    }
}

/// `JSON.stringify` of the conditions as Metrika returned them.
fn criteria(goal: &MetrikaGoalOption) -> String {
    let json = serde_json::to_string(&goal.criteria).unwrap_or_default();
    js_sys::JSON::parse(&json)
        .and_then(|value| js_sys::JSON::stringify(&value))
        .map_or(json, String::from)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    id: u32,
    name: RwSignal<String>,
    path: RwSignal<String>,
}

fn blank(id: u32) -> Row {
    Row {
        id,
        name: RwSignal::new(String::new()),
        path: RwSignal::new(String::new()),
    }
}

/// What the parts share. The four requests keep their errors apart.
#[derive(Clone, Copy)]
struct Goals {
    project: Uuid,
    data: Memo<PageGoalView>,
    rows: RwSignal<Vec<Row>>,
    previews: RwSignal<Vec<PageGoalEvidence>>,
    preview: Save,
    create: Save,
    connect: Save,
    test: Save,
}

impl Goals {
    fn requests(self) -> [Save; 4] {
        [self.preview, self.create, self.connect, self.test]
    }
    fn busy(self) -> bool {
        self.requests().iter().any(|save| save.pending.get())
    }
    /// The rows are checked one after another: the provider lock is that of the
    /// counter.
    fn preview(self) {
        let Goals {
            project, previews, ..
        } = self;
        let drafts = self.rows.with_untracked(|rows| {
            let draft = |row: &Row| PageGoalDraft {
                name: row.name.get_untracked(),
                path: row.path.get_untracked(),
            };
            rows.iter().map(draft).collect::<Vec<_>>()
        });
        self.preview.send(
            async move |api| {
                let mut found = Vec::new();
                for draft in drafts {
                    let action = PageGoalAction::Preview { draft };
                    found.push(api.act_page_goal(project, &action).await?);
                }
                Ok(found)
            },
            move |_, _, found| {
                previews.try_set(found);
            },
            || {},
        );
    }
    /// Creates the goals without a problem. Also when one is refused the
    /// preview is over and the goals are read again.
    fn create(self) {
        let Goals {
            project, previews, ..
        } = self;
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let items = previews.get_untracked();
        self.create.send(
            async move |api| {
                let mut answer = Ok(());
                for item in items.into_iter().filter(|item| item.status != "error") {
                    let action = PageGoalAction::Create {
                        counter: item.counter,
                        draft: item.draft,
                        expression: item.expression,
                    };
                    if let Err(error) = api.act_page_goal(project, &action).await {
                        answer = Err(error);
                        break;
                    }
                }
                previews.try_set(Vec::new());
                read_again(&queries, project).await;
                if let Some(key) = queries.cache.project_key(Some(project)) {
                    queries.page_goals_changed(key);
                }
                answer
            },
            |_, _, ()| {},
            || {},
        );
    }
    fn connect(self) {
        let project = self.project;
        self.connect.send(
            async move |api| {
                let source = YandexSource::Metrika;
                api.connect_yandex_source(project, source, Some(true)).await
            },
            |_, _, start| {
                let _ = window().location().assign(&start.url);
            },
            || {},
        );
    }
    fn test(self, action: PageGoalAction) {
        let project = self.project;
        let Ok(queries) = use_api_queries() else {
            return;
        };
        self.test.send(
            async move |api| {
                let answer = api.act_page_goal(project, &action).await;
                read_again(&queries, project).await;
                answer
            },
            |_, _, _| {},
            || {},
        );
    }
}

/// React's awaited `onSettled`: the request stays pending until the list is read.
async fn read_again(queries: &ApiQueries, project: Uuid) {
    if let Some(key) = queries.cache.project_key(Some(project)) {
        queries.metrika_page_goals.refetch(key).await;
    }
}

#[component]
pub fn PageGoals(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.project_key(Some(project));
    let query = queries.metrika_page_goals.observe(key);
    let queries = StoredValue::new_local(queries);
    let loaded = Memo::new(move |_| query.data().is_some());
    let pending = Memo::new(move |_| query.is_pending());
    let failure = Memo::new(move |_| query.failure());
    let [preview, create, connect, test] = [(); 4].map(|()| Save::new(project));
    let requests = [preview, create, connect, test];
    // The drafts outlive a list that cannot be read for a moment.
    let rows = RwSignal::new(vec![blank(0)]);
    let previews = RwSignal::new(Vec::new());
    let busy = move || requests.iter().any(|save| save.pending.get());
    let refresh = move |_| {
        if let Some(key) = untrack(key) {
            queries.with_value(|queries| queries.metrika_page_goals.invalidate_exact(&key));
        }
    };
    let content = move || {
        loaded.get().then(|| {
            let goals = Goals {
                project,
                data: latest(move || query.data()),
                rows,
                previews,
                preview,
                create,
                connect,
                test,
            };
            let evidence = Memo::new(move |_| {
                goals.data.with(|data| {
                    let key = |item: &PageGoalEvidence| {
                        format!("{}:{}", item.expression, item.draft.name)
                    };
                    data.evidence.iter().map(key).collect::<Vec<_>>()
                })
            });
            view! {
                <Inventory goals />
                <Drafts goals />
                {move || (!previews.with(Vec::is_empty)).then(|| view! { <Preview goals /> })}
                <For each=move || evidence.get() key=|key| key.clone() let:key>
                    <Evidence goals key />
                </For>
            }
        })
    };
    let problem = |error: &ApiError| {
        view! { <p class="text-status-problem">{error_message(error)}</p> }
    };
    view! {
        <div class="flex flex-col gap-3 rounded-lg border border-line p-3 text-xs">
            <h5 class="text-sm font-semibold">{tp("title")}</h5>
            {move || pending.get().then(|| view! { <p>{t("traffic.metrikaControlView.loading")}</p> })}
            {move || failure.get().as_ref().map(problem)}
            <button type="button" class=START on:click=refresh
                disabled=move || query.fetching.get() || busy()>{tp("refresh")}</button>
            {content}
            {requests.map(|save| move || save.error.get().as_ref().map(problem)).into_iter().collect_view()}
        </div>
    }
    .into_any()
}

/// The counter, its rights and its active goals.
#[component]
fn Inventory(goals: Goals) -> impl IntoView {
    let data = goals.data;
    let target = move || data.with(|data| data.target.clone());
    let counter = move || data.with(|data| tpa("counter", &[("id", &data.counter)]));
    let scope = Memo::new(move |_| data.with(|data| data.write_scope));
    let permission = Memo::new(move |_| data.with(|data| data.write_permission));
    let list = Memo::new(move |_| data.with(|data| data.goals.clone()));
    let title = move || {
        translate(
            "traffic.metrikaPageGoals.inventory",
            Options {
                count: Some(list.with(Vec::len) as f64),
                ..Default::default()
            },
        )
    };
    let row = |goal: MetrikaGoalOption| {
        let criteria = criteria(&goal);
        view! {
            <li class="break-all">
                <strong>{goal.name}</strong>" · "{goal.id}" · "{goal.kind}
                <p class="text-ink-muted">{criteria}</p>
            </li>
        }
    };
    view! {
        <p>{target}" · "{counter}</p>
        <p>
            {tp("read")}" ·"{" "}
            {move || tp(if scope.get() { "writeScope" } else { "noWriteScope" })}" ·"{" "}
            {move || tp(if permission.get() { "canWrite" } else { "noWritePermission" })}
        </p>
        {move || (!scope.get()).then(|| view! {
            <button type="button" class=START disabled=move || goals.busy()
                on:click=move |_| goals.connect()>{tp("authorize")}</button>
        })}
        <details>
            <summary>{title}</summary>
            <ul class="mt-2 space-y-2">{move || list.get().into_iter().map(row).collect_view()}</ul>
        </details>
    }
}

/// The goals to create. A change of any row drops the preview.
#[component]
fn Drafts(goals: Goals) -> impl IntoView {
    let Goals { rows, previews, .. } = goals;
    let many = Memo::new(move |_| rows.with(Vec::len) > 1);
    let full = Memo::new(move |_| rows.with(Vec::len) >= 20);
    let changed = move || previews.set(Vec::new());
    let input = move |text: RwSignal<String>, label: &str, path: bool| {
        view! {
            <label class="flex flex-1 flex-col gap-1">
                {tp(label)}
                <input class=INPUT prop:value=move || text.get() required disabled=move || goals.busy()
                    maxlength=(!path).then_some("200") placeholder=path.then_some("/category")
                    on:input=move |event| {
                        changed();
                        text.set(event_target_value(&event));
                    } />
            </label>
        }
    };
    let row = move |row: Row| {
        let id = row.id;
        view! {
            <div class="flex flex-wrap gap-2">
                {input(row.name, "name", false)}
                {input(row.path, "path", true)}
                {move || many.get().then(|| view! {
                    <button type="button" class=BUTTON disabled=move || goals.busy()
                        on:click=move |_| {
                            changed();
                            rows.update(|rows| rows.retain(|row| row.id != id));
                        }>{tp("remove")}</button>
                })}
            </div>
        }
    };
    let add = move |_| {
        changed();
        rows.update(|rows| {
            let id = next_id(rows.iter().map(|row| row.id));
            rows.push(blank(id));
        });
    };
    view! {
        <form class="flex flex-col gap-2"
            on:submit=move |event| {
                event.prevent_default();
                goals.preview();
            }>
            <For each=move || rows.get() key=|row| row.id children=row />
            <div class="flex flex-wrap gap-2">
                <button type="button" class=BUTTON disabled=move || goals.busy() || full.get() on:click=add>
                    {tp("add")}
                </button>
                <button type="submit" class=BUTTON disabled=move || goals.busy()>{tp("preview")}</button>
            </div>
        </form>
    }
}

/// «Тип условие» of a goal: the condition Metrika keeps, else the expression.
fn condition(item: &PageGoalEvidence) -> AnyView {
    let url = item.condition_url.as_ref().unwrap_or(&item.expression);
    view! { <p class="break-all">{item.condition_type.clone()}" "{url.clone()}</p> }.into_any()
}

/// What will be created, to confirm.
#[component]
fn Preview(goals: Goals) -> impl IntoView {
    let Goals { data, previews, .. } = goals;
    let blocked = Memo::new(move |_| {
        let rights = data.with(|data| data.write_scope && data.write_permission);
        previews.with(|items| {
            items.iter().all(|item| item.status == "error")
                || !rights && items.iter().any(|item| item.status == "preview")
        })
    });
    let item = |item: &PageGoalEvidence| {
        let error = item.error.as_deref().filter(|error| !error.is_empty());
        view! {
            <div>
                <strong>{item.draft.name.clone()}</strong>
                {condition(item)}
                <p>
                    {tp(&format!("status.{}", item.status))}" "{item.goal_id.clone()}" "
                    {item.goal_name.clone()}" "{error.map(problem)}
                </p>
            </div>
        }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-md border border-line p-2">
            <p>{move || data.with(|data| tpa("confirm", &[("id", &data.counter)]))}</p>
            {move || previews.with(|items| items.iter().map(item).collect_view())}
            <button type="button" class=START disabled=move || goals.busy() || blocked.get()
                on:click=move |_| goals.create()>{tp("create")}</button>
        </div>
    }
}

/// A goal of the project with its two tests.
#[component]
fn Evidence(goals: Goals, key: String) -> impl IntoView {
    let data = goals.data;
    let item = latest(move || {
        data.with(|data| {
            let mut items = data.evidence.iter();
            items
                .find(|item| format!("{}:{}", item.expression, item.draft.name) == key)
                .cloned()
        })
    });
    let negative = RwSignal::new(String::new());
    let goal = Memo::new(move |_| {
        item.with(|item| item.goal_id.clone())
            .filter(|id| !id.is_empty())
    });
    let timeout = Memo::new(move |_| data.with(|data| data.visit_timeout_seconds));
    let title = move || {
        item.with(|item| {
            let name = item.goal_name.as_ref().unwrap_or(&item.draft.name);
            view! {
                {name.clone()}" · "{item.goal_id.clone()}" ·"{" "}{tp(&format!("status.{}", item.status))}
            }
        })
    };
    let error = move || {
        item.with(|item| item.error.clone())
            .filter(|error| !error.is_empty())
    };
    let limit = move || {
        timeout.get().map_or_else(
            || tp("timeoutUnknown"),
            |seconds| tpa("timeout", &[("minutes", &minutes(seconds))]),
        )
    };
    let start = move |positive: bool| {
        let Some(goal_id) = goal.get_untracked() else {
            return;
        };
        let path = if positive {
            item.with_untracked(|item| item.draft.path.clone())
        } else {
            negative.get_untracked()
        };
        goals.test(PageGoalAction::StartTest {
            goal_id,
            path,
            positive,
        });
    };
    let checks = move || {
        let checks = item.with(|item| [item.positive.clone(), item.negative.clone()]);
        let check = |check: PageGoalTest| test_view(goals, goal, timeout.get(), check);
        checks.into_iter().flatten().map(check).collect_view()
    };
    let has_goal = Memo::new(move |_| goal.with(Option::is_some));
    view! {
        <div class="flex flex-col gap-2 rounded-md border border-line p-2">
            <strong>{title}</strong>
            {move || item.with(condition)}
            <p>{move || item.with(|item| iso(&item.checked_at))}</p>
            {move || error().map(|error| view! { <p class="text-status-problem">{problem(&error)}</p> })}
            {move || has_goal.get().then(|| view! {
                <p>{tp("testHelp")}</p>
                <p class="text-ink-muted">{limit}</p>
                <p class="text-ink-muted">{tp("verificationHelp")}</p>
                <button type="button" class=START disabled=move || goals.busy()
                    on:click=move |_| start(true)>{tp("positive")}</button>
                <form class="flex flex-wrap gap-2"
                    on:submit=move |event| {
                        event.prevent_default();
                        start(false);
                    }>
                    <label class="flex flex-1 flex-col gap-1">
                        {tp("negativePath")}
                        <input class=INPUT prop:value=move || negative.get() required
                            disabled=move || goals.busy()
                            on:input=move |event| negative.set(event_target_value(&event)) />
                    </label>
                    <button type="submit" class=BUTTON disabled=move || goals.busy()>{tp("negative")}</button>
                </form>
                {checks}
            })}
        </div>
    }
}

/// A marked link and what Metrika has seen of it.
fn test_view(
    goals: Goals,
    goal: Memo<Option<String>>,
    timeout: Option<i64>,
    check: PageGoalTest,
) -> AnyView {
    let test_id = check.id;
    let reaches = check.reaches.map(|n| n.to_string());
    let open = reaches.is_none();
    let evidence = tpa(
        "evidence",
        &[
            ("hit", check.hit_at.as_deref().unwrap_or("—")),
            ("reaches", reaches.as_deref().unwrap_or("—")),
        ],
    );
    let wait = check
        .first_seen_at
        .zip(timeout)
        .filter(|_| open && !check.positive);
    let error = check.error.filter(|error| !error.is_empty());
    let read = move |_| {
        if let Some(goal_id) = goal.get_untracked() {
            goals.test(PageGoalAction::CheckTest { goal_id, test_id });
        }
    };
    view! {
        <div class="flex flex-col gap-1 border-t border-line pt-2">
            <strong>{tp(if check.positive { "positive" } else { "negative" })}</strong>
            <a class="break-all text-accent underline" href=check.url.clone() target="_blank"
                rel="noopener noreferrer">{check.url.clone()}</a>
            <p>{evidence}</p>
            {wait.map(|(seen, timeout)| view! {
                <p class="text-ink-muted">{tpa("negativeEarliest", &[("date", &earliest(seen, timeout))])}</p>
            })}
            {error.map(|error| view! { <p class="text-status-problem">{problem(&error)}</p> })}
            {open.then(|| view! {
                <button type="button" class=START disabled=move || goals.busy() on:click=read>{tp("check")}</button>
            })}
        </div>
    }
    .into_any()
}
