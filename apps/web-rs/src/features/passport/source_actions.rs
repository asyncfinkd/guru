//! What the Yandex source cards do. Port of `usePassportSourceActions`.

use std::{collections::HashMap, future::Future};

use guru_api_client::ApiError;
use guru_contracts::{
    PassportFetchInput, YandexBindInput, YandexConnectionState, YandexDirectAdvertiserInput,
    YandexDiscovery, YandexResource, YandexSource, YandexSourceView,
};
use leptos::{prelude::*, task::spawn_local};
use leptos_router::{NavigateOptions, hooks::use_navigate};
use wasm_bindgen::JsCast;

use super::model::{Feedback, needs_metrika_account_choice};
use crate::queries::{ApiQueries, ProjectKey};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Panel {
    Guide,
    Details,
}

impl Panel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Guide => "guide",
            Self::Details => "details",
        }
    }
}

/// Several resources found: «Выберите ресурс проекта».
#[derive(Clone, PartialEq)]
pub(super) struct Pending {
    pub options: Vec<YandexResource>,
    pub selected: String,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Busy {
    pub source: YandexSource,
    /// `preparing`, `checking` or `updating` under `passportSources`.
    pub label: &'static str,
}

const PREPARING: &str = "preparing";
pub(super) const CHECKING: &str = "checking";
const UPDATING: &str = "updating";

type PerSource<T> = RwSignal<HashMap<YandexSource, T>>;

#[derive(Clone, Copy)]
pub(super) struct SourceActions {
    queries: StoredValue<ApiQueries, LocalStorage>,
    key: ProjectKey,
    /// An import was started here: «Данные обновлены.» is shown for it.
    pub requested: RwSignal<bool>,
    pub open: PerSource<Panel>,
    pub busy: RwSignal<Option<Busy>>,
    pub feedback: PerSource<Feedback>,
    pub pending: PerSource<Pending>,
}

fn code_of(error: &ApiError) -> String {
    error
        .code()
        .filter(|code| !code.is_empty())
        .unwrap_or("api_unavailable")
        .to_owned()
}

fn state_line(view: &YandexSourceView) -> Feedback {
    Feedback::Key(if view.state == YandexConnectionState::Connected {
        "feedback.confirmed"
    } else {
        "feedback.unconfirmed"
    })
}

fn view_error(view: YandexSourceView) -> Option<String> {
    view.error.filter(|error| !error.is_empty())
}

impl SourceActions {
    pub fn new(queries: ApiQueries, key: ProjectKey) -> Self {
        Self {
            queries: StoredValue::new_local(queries),
            key,
            requested: RwSignal::new(false),
            open: RwSignal::default(),
            busy: RwSignal::new(None),
            feedback: RwSignal::default(),
            pending: RwSignal::default(),
        }
    }

    fn say(self, source: YandexSource, line: Option<Feedback>) {
        self.feedback.try_update(|feedback| match line {
            Some(line) => feedback.insert(source, line),
            None => feedback.remove(&source),
        });
    }

    pub fn show(self, source: YandexSource, panel: Option<Panel>) {
        self.open.try_update(|open| match panel {
            Some(panel) => open.insert(source, panel),
            None => open.remove(&source),
        });
    }

    fn clear_choice(self, source: YandexSource) {
        self.pending.try_update(|pending| {
            pending.remove(&source);
        });
    }

    pub fn choose(self, source: YandexSource, selected: String) {
        self.pending.update(|pending| {
            if let Some(pending) = pending.get_mut(&source) {
                pending.selected = selected;
            }
        });
    }

    /// Every action, also a refused one, refreshes the source cards.
    fn run<F: Future<Output = Result<(), ApiError>> + 'static>(
        self,
        source: YandexSource,
        label: &'static str,
        task: impl FnOnce(ApiQueries) -> F,
    ) {
        self.busy.set(Some(Busy { source, label }));
        self.say(source, None);
        let queries = self.queries.get_value();
        let task = task(queries.clone());
        spawn_local(async move {
            if let Err(error) = task.await {
                self.say(source, Some(Feedback::Code(code_of(&error))));
            }
            self.busy.try_set(None);
            queries.yandex_changed(self.key);
        });
    }

    pub fn connect(self, source: YandexSource) {
        let project = self.key.project_id;
        self.run(source, PREPARING, move |queries| async move {
            let start = queries
                .api()
                .connect_yandex_source(project, source, None)
                .await?;
            let _ = window().location().assign(&start.url);
            Ok(())
        });
    }

    pub fn discover(self, source: YandexSource) {
        let project = self.key.project_id;
        self.run(source, CHECKING, move |queries| async move {
            let found = queries
                .api()
                .discover_yandex_resource(project, source)
                .await?;
            if found.options.len() > 1 {
                self.pending.try_update(|pending| {
                    pending.insert(
                        source,
                        Pending {
                            options: found.options,
                            selected: String::new(),
                        },
                    )
                });
                self.show(source, Some(Panel::Details));
                self.say(source, Some(Feedback::Key("feedback.choose")));
                return Ok(());
            }
            // Direct: the campaigns may belong to another advertiser; «Логин
            // рекламодателя» is in «Подробности».
            if self.discovered(source, found) && source == YandexSource::Direct {
                self.show(source, Some(Panel::Details));
            }
            Ok(())
        });
    }

    /// Says what a search has found; true for an error.
    fn discovered(self, source: YandexSource, found: YandexDiscovery) -> bool {
        let error = found.error.filter(|error| !error.is_empty());
        let refused = error.is_some();
        let line = error.map_or_else(|| state_line(&found.view), Feedback::Code);
        self.say(source, Some(line));
        refused
    }

    fn bind(self, source: YandexSource, resource_id: String) {
        let project = self.key.project_id;
        self.run(source, CHECKING, move |queries| async move {
            let body = YandexBindInput { resource_id };
            let view = queries
                .api()
                .bind_yandex_resource(project, source, &body)
                .await?;
            self.clear_choice(source);
            self.say(source, Some(state_line(&view)));
            Ok(())
        });
    }

    pub fn check(self, source: YandexSource) {
        let project = self.key.project_id;
        self.run(source, CHECKING, move |queries| async move {
            let view = queries.api().check_yandex_access(project, source).await?;
            if view.state != YandexConnectionState::Connected
                && let Some(code) = view_error(view)
            {
                self.say(source, Some(Feedback::Code(code)));
            }
            Ok(())
        });
    }

    /// The passport fetch of «Показатели проекта»: its state shows in the metric
    /// rows, so a refusal here is not repeated under the card.
    async fn fetch_metrics(self, queries: &ApiQueries, source: YandexSource) {
        let body = PassportFetchInput {
            source: source.as_str().to_owned(),
        };
        match queries
            .api()
            .fetch_passport_metrics(self.key.project_id, &body)
            .await
        {
            Ok(next) => queries.passport_fetched(self.key, next, source),
            Err(_) => {
                queries.passport_metrics.invalidate_exact(&self.key);
            }
        }
    }

    /// «Обновить» of a connected Direct card: queues the report import job and the
    /// passport fetch; their progress comes from the polls.
    fn start_import(self) {
        let source = YandexSource::Direct;
        self.run(source, UPDATING, move |queries| async move {
            match queries.api().start_direct_import(self.key.project_id).await {
                Ok(status) => {
                    queries.direct_import.set_saved(self.key, status);
                    self.requested.try_set(true);
                }
                Err(error) => {
                    let code = error.code().filter(|code| !code.is_empty());
                    let line =
                        code.map_or(Feedback::Key("directImport.notStarted"), Feedback::code);
                    self.say(source, Some(line));
                }
            }
            self.fetch_metrics(&queries, source).await;
            Ok(())
        });
    }

    /// «Обновить» of a connected Metrika or Webmaster card: the access check, then
    /// the passport fetch.
    fn update_with_fetch(self, source: YandexSource) {
        let project = self.key.project_id;
        self.run(source, UPDATING, move |queries| async move {
            let view = queries.api().check_yandex_access(project, source).await?;
            if view.state == YandexConnectionState::Connected {
                self.fetch_metrics(&queries, source).await;
            } else if let Some(code) = view_error(view) {
                self.say(source, Some(Feedback::Code(code)));
            }
            Ok(())
        });
    }

    /// «Найти кампании» of the named advertiser.
    pub fn advertiser(self, login: String) {
        let source = YandexSource::Direct;
        let project = self.key.project_id;
        self.run(source, CHECKING, move |queries| async move {
            let body = YandexDirectAdvertiserInput { login };
            let found = queries.api().set_direct_advertiser(project, &body).await?;
            self.discovered(source, found);
            Ok(())
        });
    }

    pub fn disconnect(self, source: YandexSource) {
        let project = self.key.project_id;
        self.run(source, CHECKING, move |queries| async move {
            queries
                .api()
                .disconnect_yandex_source(project, source)
                .await?;
            self.clear_choice(source);
            self.say(source, Some(Feedback::Key("feedback.disconnected")));
            Ok(())
        });
    }

    /// The card's main button (legacy `guruPassportSourceNext`).
    pub fn primary(self, view: &YandexSourceView) {
        use YandexConnectionState::*;
        let source = view.source;
        if source == YandexSource::Wordstat {
            let code = if view.state == NotConfigured {
                "cloud_setup_required"
            } else {
                "budget_required"
            };
            self.say(source, Some(Feedback::code(code)));
            self.show(source, Some(Panel::Guide));
            return;
        }
        match view.state {
            Connected if source == YandexSource::Direct => return self.start_import(),
            Connected => return self.update_with_fetch(source),
            NotConnected | Reauthorize => return self.connect(source),
            _ if needs_metrika_account_choice(view) => return self.connect(source),
            _ => {}
        }
        let choice = self
            .pending
            .with_untracked(|pending| pending.get(&source).cloned())
            .filter(|pending| !pending.options.is_empty());
        let Some(choice) = choice else {
            return self.discover(source);
        };
        if self
            .open
            .with_untracked(|open| open.get(&source) != Some(&Panel::Details))
        {
            self.show(source, Some(Panel::Details));
        } else if !choice.selected.is_empty() {
            self.bind(source, choice.selected);
        } else if let Some(select) = document()
            .get_element_by_id(&format!("passport-{}-choice", source.as_str()))
            .and_then(|select| select.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = select.focus();
        }
    }

    /// Back from Yandex: `?yandex=<source>&result=authorized|<code>`; a new grant
    /// goes on to find the resource.
    pub fn returned(self) {
        let navigate = use_navigate();
        Effect::new(move |_| {
            let location = window().location();
            let Some((source, result)) = location.search().ok().and_then(|search| {
                let query = web_sys::UrlSearchParams::new_with_str(&search).ok()?;
                let name = query.get("yandex")?;
                let source = [
                    YandexSource::Webmaster,
                    YandexSource::Metrika,
                    YandexSource::Direct,
                ]
                .into_iter()
                .find(|source| source.as_str() == name)?;
                let result = query.get("result").filter(|result| !result.is_empty())?;
                Some((source, result))
            }) else {
                return;
            };
            if let Ok(path) = location.pathname() {
                navigate(
                    &path,
                    NavigateOptions {
                        replace: true,
                        ..Default::default()
                    },
                );
            }
            untrack(|| {
                if result == "authorized" {
                    self.discover(source);
                } else {
                    self.say(source, Some(Feedback::Code(result)));
                }
            });
        });
    }
}
