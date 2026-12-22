//! Real-browser query cache regression probe, built as a WASM cdylib.
#![cfg(target_arch = "wasm32")]

use gloo_timers::future::TimeoutFuture;
use guru_api_client::ApiError;
use guru_contracts::*;
use guru_web::queries::*;
use leptos::{prelude::*, task::spawn_local_scoped};
use std::{cell::Cell, rc::Rc, time::Duration};
use wasm_bindgen::prelude::*;

async fn until(label: &str, check: impl Fn() -> bool) -> Result<(), String> {
    for _ in 0..400 {
        if untrack(&check) {
            return Ok(());
        }
        TimeoutFuture::new(25).await;
    }
    Err(format!("timed out: {label}"))
}
fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn error_message(error: ApiError) -> String {
    format!("{} {:?}", error, error.code())
}

#[wasm_bindgen]
pub fn mount_probe(origin: String, email: String) {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&info.to_string().into());
    }));
    leptos::mount::mount_to_body(move || view! {<Probe origin email/>});
}

#[component]
fn Probe(origin: String, email: String) -> impl IntoView {
    let cache = QueryCache::new().provide();
    let api = ApiQueries::new(cache, &origin).expect("local origin");
    let project = RwSignal::new(None::<Uuid>);
    let product = RwSignal::new(None::<Uuid>);
    let first = api
        .project
        .observe(move || cache.project_key(project.get()));
    let second = api
        .project
        .observe(move || cache.project_key(project.get()));
    let sidebar = api
        .sidebar
        .observe(move || cache.project_key(project.get()));
    let company_navigator = api
        .navigator
        .observe(move || cache.navigator_key(project.get(), None));
    let product_navigator = api
        .navigator
        .observe(move || cache.navigator_key(project.get(), Some(product.get()?)));
    let summary = api
        .unit_economics
        .observe(move || cache.project_key(project.get()));
    let calculator = api
        .product_unit_economics
        .observe(move || cache.product_key(project.get(), product.get()));
    let foundation = api
        .product_foundation
        .observe(move || cache.product_key(project.get(), product.get()));
    let lifecycle = api
        .lifecycle
        .observe(move || cache.company_product_key(project.get(), Some(product.get()?)));
    let business = api
        .business
        .observe(move || cache.business_key(project.get(), Some(product.get()?), false));
    let variants = api
        .business
        .observe(move || cache.business_key(project.get(), Some(product.get()?), true));
    let journal = api
        .journal
        .observe(move || cache.project_key(project.get()));
    let result = RwSignal::new("running".to_owned());

    // Controlled fetch timing proves reactivity and races independently of
    // localhost network timing, while authentic API calls below test wire use.
    let counter = Rc::new(Cell::new(0_u32));
    let fail = Rc::new(Cell::new(false));
    let synthetic = TypedQuery::new(
        cache,
        QueryFamily::Visualization,
        QueryPolicy {
            stale_time: Duration::from_millis(300),
            gc_time: Duration::from_secs(2),
            retries: 0,
            refetch_on_focus: true,
        },
        None,
        {
            let counter = counter.clone();
            let fail = fail.clone();
            move |_: ()| {
                let counter = counter.clone();
                let fail = fail.clone();
                async move {
                    counter.set(counter.get() + 1);
                    if fail.get() {
                        Err(ApiError::Transport {
                            message: "synthetic refresh failure".into(),
                        })
                    } else {
                        Ok(counter.get())
                    }
                }
            }
        },
    );
    let synthetic_view = synthetic.observe(|| Some(()));
    let slow_key = RwSignal::new(None::<ProjectKey>);
    let slow = TypedQuery::new(
        cache,
        QueryFamily::ContentPlan,
        QueryPolicy {
            retries: 0,
            ..QueryPolicy::default()
        },
        None,
        move |key: ProjectKey| async move {
            if key.project_id == Uuid::from_u128(41) {
                TimeoutFuture::new(250).await;
            }
            Ok(key.project_id)
        },
    );
    let slow_view = slow.observe(move || slow_key.get());
    spawn_local_scoped(async move {
        let run = async {
            require(
                !untrack(|| first.enabled.get()),
                "private observer enabled before auth",
            )?;
            let raw = api.api();
            let original_epoch = untrack(|| cache.auth_epoch());
            require(
                api.me
                    .fetch(original_epoch)
                    .await
                    .and_then(|record| record.error)
                    .is_some_and(|error| error.is_unauthenticated()),
                "anonymous Me should return 401 without retries",
            )?;
            let second_email = format!("second-{email}");
            let me = raw
                .register(&RegisterRequest {
                    email,
                    name: "F03 query probe".into(),
                    password: "synthetic-query-probe-passphrase".into(),
                })
                .await
                .map_err(error_message)?;
            require(
                api.accept_me(original_epoch, me.clone()),
                "session was not accepted",
            )?;
            require(
                api.me
                    .fetch(untrack(|| cache.auth_epoch()))
                    .await
                    .and_then(|r| r.data)
                    == Some(me.clone()),
                "Me cache was not seeded by login",
            )?;
            let gates = api
                .gates
                .fetch(())
                .await
                .and_then(|r| r.data)
                .unwrap_or_default();
            require(
                gates.len() == 8 && api.gates.fetch(()).await.and_then(|r| r.data) == Some(gates),
                "gate definitions cache",
            )?;
            let a = raw
                .create_project(&CreateProjectRequest {
                    name: "Query A".into(),
                })
                .await
                .map_err(error_message)?;
            let b = raw
                .create_project(&CreateProjectRequest {
                    name: "Query B".into(),
                })
                .await
                .map_err(error_message)?;
            let product_a = raw
                .create_product(
                    a.id,
                    &ProductRequest {
                        name: "Product A".into(),
                        continuum: Some(Continuum::PureProduct),
                        description: None,
                        primary_category_id: None,
                        additional_category_ids: vec![],
                    },
                )
                .await
                .map_err(error_message)?;
            let product_b = raw
                .create_product(
                    b.id,
                    &ProductRequest {
                        name: "Product B".into(),
                        continuum: Some(Continuum::PureProduct),
                        description: None,
                        primary_category_id: None,
                        additional_category_ids: vec![],
                    },
                )
                .await
                .map_err(error_message)?;
            project.set(Some(a.id));
            product.set(Some(product_a.id));
            until("duplicate project observers and initial calculator", || {
                first.data().is_some_and(|p| p.id == a.id)
                    && second.data().is_some_and(|p| p.id == a.id)
                    && sidebar.data().is_some()
                    && company_navigator
                        .data()
                        .is_some_and(|n| n.product_path.is_none())
                    && product_navigator
                        .data()
                        .is_some_and(|n| n.product_path.is_some())
                    && summary.data().is_some()
                    && calculator
                        .data()
                        .is_some_and(|p| p.product_id == product_a.id)
                    && foundation
                        .data()
                        .is_some_and(|data| data.product_name == "Product A")
                    && lifecycle.data().is_some()
                    && business.data().is_some()
                    && variants.data().is_some()
                    && journal.data().is_some()
            })
            .await?;
            let old = untrack(|| calculator.data()).unwrap();
            let key = untrack(|| cache.product_key(Some(a.id), Some(product_a.id))).unwrap();
            let mut model = old.model.clone();
            model.pricing.actual = "2300".into();
            let saved = raw
                .save_product_unit_economics(a.id, product_a.id, old.version, &model)
                .await
                .map_err(error_message)?;
            api.unit_economics_saved(key, saved.clone());
            api.product_unit_economics.set_saved(key, old.clone());
            require(
                api.product_unit_economics
                    .cached(&key)
                    .and_then(|r| r.data)
                    .is_some_and(|d| {
                        d.version == saved.version && d.model.pricing.actual == "2300"
                    }),
                "older save replaced confirmed version",
            )?;
            until("dependency refresh", || {
                !sidebar.fetching.get()
                    && !summary.fetching.get()
                    && !business.fetching.get()
                    && !variants.fetching.get()
                    && summary
                        .data()
                        .is_some_and(|summary| summary.status == saved.status)
                    && calculator
                        .data()
                        .is_some_and(|d| d.version == saved.version)
            })
            .await?;
            let project_a = untrack(|| cache.project_key(Some(a.id))).unwrap();
            project.set(Some(b.id));
            product.set(Some(product_b.id));
            require(
                untrack(|| first.data()).is_none_or(|p| p.id == b.id),
                "previous project leaked through view",
            )?;
            require(
                untrack(|| calculator.data()).is_none_or(|p| p.product_id == product_b.id),
                "previous product leaked through view",
            )?;
            until("switch project and product", || {
                first.data().is_some_and(|p| p.id == b.id)
                    && company_navigator
                        .data()
                        .is_some_and(|n| n.product_path.is_none())
                    && product_navigator
                        .data()
                        .is_some_and(|n| n.product_path.is_some())
                    && calculator
                        .data()
                        .is_some_and(|p| p.product_id == product_b.id)
                    && foundation
                        .data()
                        .is_some_and(|data| data.product_name == "Product B")
                    && lifecycle.data().is_some()
                    && business.data().is_some()
                    && variants.data().is_some()
                    && journal.data().is_some()
            })
            .await?;

            let project_b = untrack(|| cache.project_key(Some(b.id))).unwrap();
            // A real unversioned ProductSelection response must supersede a
            // slower earlier GET. Capture the old server value and delay its
            // delivery so the race is deterministic regardless of API speed.
            let prior = raw
                .get_product_selection(b.id)
                .await
                .map_err(error_message)?;
            let started = Rc::new(Cell::new(false));
            let stale_selection = TypedQuery::new(
                cache,
                QueryFamily::ProductSelection,
                QueryPolicy::default(),
                None,
                {
                    let prior = prior.clone();
                    let started = started.clone();
                    move |_: ProjectKey| {
                        let prior = prior.clone();
                        let started = started.clone();
                        async move {
                            started.set(true);
                            TimeoutFuture::new(900).await;
                            Ok(prior)
                        }
                    }
                },
            );
            stale_selection.set_saved(project_b, prior.clone());
            let selection_view = stale_selection.observe(move || Some(project_b));
            stale_selection.invalidate_exact(&project_b);
            until("unversioned read started", || started.get()).await?;
            let selected = raw
                .save_product_selection(
                    b.id,
                    &ProductSelection {
                        category_id: None,
                        product_id: Some(product_b.id),
                        uncategorized: true,
                    },
                )
                .await
                .map_err(error_message)?;
            require(
                selected != prior,
                "selection fixture must change persisted state",
            )?;
            stale_selection.set_saved(project_b, selected.clone());
            require(
                untrack(|| selection_view.data()) == Some(selected.clone()),
                "confirmed selection unavailable immediately",
            )?;
            TimeoutFuture::new(950).await;
            require(
                untrack(|| selection_view.data()) == Some(selected.clone()),
                "late unversioned read replaced confirmed selection",
            )?;
            require(
                api.selection.fetch(project_b).await.and_then(|r| r.data) == Some(selected),
                "actual selection reread did not match",
            )?;

            let created = raw
                .add_journal_task(
                    b.id,
                    &JournalTaskInput {
                        section: JournalSection::New,
                        task: "Synthetic quick task".into(),
                    },
                )
                .await
                .map_err(error_message)?;
            let task = created.id;
            api.journal_created(project_b, created);
            until("journal mutation cache", || {
                journal.data().is_some_and(|j| {
                    j.sections
                        .iter()
                        .flat_map(|s| &s.tasks)
                        .any(|t| t.id == task)
                }) && !sidebar.fetching.get()
            })
            .await?;

            slow_key.set(untrack(|| cache.project_key(Some(Uuid::from_u128(41)))));
            TimeoutFuture::new(25).await;
            let expected = Uuid::from_u128(42);
            slow_key.set(untrack(|| cache.project_key(Some(expected))));
            until("new key beats delayed old key", || {
                slow_view.data() == Some(expected)
            })
            .await?;
            TimeoutFuture::new(300).await;
            require(
                untrack(|| slow_view.data()) == Some(expected),
                "late previous query overwrote current scope",
            )?;
            slow_key.set(None);
            require(
                untrack(|| slow_view.data()).is_none(),
                "disabled dependent key retained old data",
            )?;

            until("synthetic initial fetch", || {
                synthetic_view.data().is_some()
            })
            .await?;
            let before = counter.get();
            TimeoutFuture::new(350).await;
            leptos::prelude::window()
                .dispatch_event(&web_sys::Event::new("focus").unwrap())
                .unwrap();
            until("focus refresh", || {
                counter.get() > before && !synthetic_view.fetching.get()
            })
            .await?;
            let fresh_count = counter.get();
            leptos::prelude::window()
                .dispatch_event(&web_sys::Event::new("focus").unwrap())
                .unwrap();
            TimeoutFuture::new(20).await;
            require(counter.get() == fresh_count, "focus refetched fresh query")?;
            let last = untrack(|| synthetic_view.data()).unwrap();
            fail.set(true);
            synthetic.invalidate_exact(&());
            until("background error", || {
                synthetic_view.error().is_some() && !synthetic_view.fetching.get()
            })
            .await?;
            require(
                untrack(|| synthetic_view.data()) == Some(last),
                "background error dropped last successful data",
            )?;
            fail.set(false);
            synthetic.invalidate_exact(&());
            until("retry returns new data", || {
                synthetic_view.error().is_none() && synthetic_view.data().is_some_and(|v| v > last)
            })
            .await?;

            let attempts = Rc::new(Cell::new(0_u8));
            let retried = TypedQuery::new(
                cache,
                QueryFamily::Journal,
                QueryPolicy {
                    retries: 1,
                    refetch_on_focus: false,
                    ..QueryPolicy::default()
                },
                None,
                {
                    let attempts = attempts.clone();
                    move |_: ()| {
                        let attempts = attempts.clone();
                        async move {
                            attempts.set(attempts.get() + 1);
                            if attempts.get() == 1 {
                                Err(ApiError::Transport {
                                    message: "first attempt".into(),
                                })
                            } else {
                                Ok(7_u8)
                            }
                        }
                    }
                },
            );
            require(
                retried.fetch(()).await.and_then(|r| r.data) == Some(7) && attempts.get() == 2,
                "automatic retry did not recover",
            )?;

            let versioned = TypedQuery::new(
                cache,
                QueryFamily::ProductGoal,
                QueryPolicy {
                    retries: 0,
                    ..QueryPolicy::default()
                },
                Some(|v: &i64| *v),
                |_: ProductKey| async {
                    TimeoutFuture::new(160).await;
                    Ok(1_i64)
                },
            );
            let race_key = untrack(|| cache.product_key(Some(b.id), Some(product_b.id))).unwrap();
            let race_view = versioned.observe(move || Some(race_key));
            TimeoutFuture::new(30).await;
            versioned.set_saved(race_key, 8);
            versioned.set_saved(race_key, 7);
            TimeoutFuture::new(200).await;
            require(
                untrack(|| race_view.data()) == Some(8),
                "late query response replaced newer saved version",
            )?;
            versioned.invalidate_exact(&race_key);
            TimeoutFuture::new(30).await;
            versioned.set_saved(race_key, 9);
            TimeoutFuture::new(200).await;
            require(
                untrack(|| race_view.data()) == Some(9),
                "late background refresh replaced newer saved version",
            )?;

            let gc = TypedQuery::new(
                cache,
                QueryFamily::Calendar,
                QueryPolicy {
                    stale_time: Duration::from_millis(25),
                    gc_time: Duration::from_millis(75),
                    retries: 0,
                    refetch_on_focus: false,
                },
                None,
                |_: ()| async { Ok(9_u8) },
            );
            require(
                gc.fetch(()).await.and_then(|r| r.data) == Some(9),
                "GC fixture initial fetch",
            )?;
            until("unused cache entry collected", || gc.cached(&()).is_none()).await?;

            let old_epoch = untrack(|| cache.auth_epoch());
            // A deliberately delayed private query is still in
            // flight when the account changes. Its result cannot repopulate
            // the private cache, even if the request itself finishes.
            slow_key.set(untrack(|| cache.project_key(Some(Uuid::from_u128(41)))));
            let delayed_old_key = untrack(|| slow_key.get()).unwrap();
            slow.invalidate_exact(&delayed_old_key);
            TimeoutFuture::new(25).await;
            raw.logout().await.map_err(error_message)?;
            require(
                api.clear_session(old_epoch),
                "logout generation was not cleared",
            )?;
            require(
                untrack(|| first.data()).is_none() && untrack(|| calculator.data()).is_none(),
                "logout retained private data",
            )?;
            require(
                api.project.cached(&project_a).is_none()
                    && api.project.fetch(project_a).await.is_none(),
                "stale old key accessible after logout",
            )?;
            require(
                !api.accept_me(original_epoch, me),
                "late auth response restored old session",
            )?;
            TimeoutFuture::new(300).await;
            require(
                untrack(|| slow_view.data()).is_none() && slow.cached(&delayed_old_key).is_none(),
                "late private read restored old session data",
            )?;
            project.set(None);
            product.set(None);
            let epoch = untrack(|| cache.auth_epoch());
            let second_me = raw
                .register(&RegisterRequest {
                    email: second_email,
                    name: "Second synthetic account".into(),
                    password: "synthetic-query-probe-passphrase".into(),
                })
                .await
                .map_err(error_message)?;
            require(
                api.accept_me(epoch, second_me),
                "second session not accepted",
            )?;
            let third = raw
                .create_project(&CreateProjectRequest {
                    name: "Query C".into(),
                })
                .await
                .map_err(error_message)?;
            project.set(Some(third.id));
            until("new account private query", || {
                first.data().is_some_and(|p| p.id == third.id)
                    && sidebar.data().is_some()
                    && summary.data().is_some()
                    && company_navigator.data().is_some()
                    && product_navigator.data().is_none()
                    && foundation.data().is_none()
                    && lifecycle.data().is_none()
                    && business.data().is_none()
                    && variants.data().is_none()
                    && journal.data().is_some_and(|j| {
                        j.sections
                            .iter()
                            .flat_map(|section| &section.tasks)
                            .all(|row| row.id != task)
                    })
            })
            .await?;
            require(
                api.project.cached(&project_a).is_none()
                    && api.project.fetch(project_a).await.is_none(),
                "old account key remained readable",
            )?;
            let epoch = untrack(|| cache.auth_epoch());
            raw.logout().await.map_err(error_message)?;
            require(api.clear_session(epoch), "second logout failed")?;
            Ok::<(), String>(())
        }
        .await;
        result.set(match run {
            Ok(()) => "passed".into(),
            Err(error) => format!("failed: {error}"),
        });
    });
    view! {<pre id="query-probe-result">{move||result.get()}</pre><span id="query-probe-project">{move||first.data().map(|p|p.id.to_string()).unwrap_or_default()}</span>}
}
