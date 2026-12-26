//! GURU policies layered on leptos-fetch's single shared cache.
use futures::{
    channel::oneshot,
    future::{Either, select},
};
use guru_api_client::ApiError;
use guru_contracts::Uuid;
use leptos::{prelude::*, task::spawn_local_scoped};
use leptos_fetch::{QueryClient, QueryOptions, QueryScopeLocal};
use std::{
    cell::{OnceCell, RefCell},
    collections::{BTreeMap, HashMap},
    fmt::Debug,
    future::Future,
    rc::Rc,
    time::Duration,
};

use super::keys::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueryPolicy {
    pub stale_time: Duration,
    pub gc_time: Duration,
    pub retries: u8,
    pub refetch_on_focus: bool,
}
impl Default for QueryPolicy {
    fn default() -> Self {
        Self {
            stale_time: Duration::from_secs(30),
            gc_time: Duration::from_secs(300),
            retries: 3,
            refetch_on_focus: true,
        }
    }
}
impl QueryPolicy {
    pub fn me() -> Self {
        Self {
            stale_time: Duration::from_secs(300),
            retries: 0,
            ..Self::default()
        }
    }
    /// A read answered by an outside provider: its failure is shown at once.
    pub fn provider_read() -> Self {
        Self {
            retries: 0,
            ..Self::default()
        }
    }
    /// The Metrika goal list, shared by the company and product goal pickers.
    pub fn goal_list() -> Self {
        Self {
            stale_time: Duration::from_secs(60),
            ..Self::provider_read()
        }
    }
    /// A manual comparison with the live provider settings, read anew each time.
    pub fn provider_check() -> Self {
        Self {
            stale_time: Duration::ZERO,
            refetch_on_focus: false,
            ..Self::provider_read()
        }
    }
    /// Metrika's Ecommerce visits of a closed period.
    pub fn visits() -> Self {
        Self {
            stale_time: Duration::from_secs(300),
            ..Self::provider_read()
        }
    }
    /// Shown from cache while it is read again on every mount.
    pub fn always_stale() -> Self {
        Self {
            stale_time: Duration::ZERO,
            ..Self::default()
        }
    }
    /// Read again on every mount and focus, but not after its own answer or a save.
    /// leptos-fetch would do the latter, so `observe` invalidates such a query itself.
    fn reads_on_mount(&self) -> bool {
        self.stale_time.is_zero()
    }
    /// Text that only changes with a deploy.
    pub fn guide() -> Self {
        Self {
            stale_time: Duration::MAX,
            ..Self::default()
        }
    }
    pub fn gates() -> Self {
        Self {
            stale_time: Duration::MAX,
            gc_time: Duration::MAX,
            ..Self::default()
        }
    }
    fn options(self) -> QueryOptions {
        QueryOptions::new()
            .with_stale_time(if self.reads_on_mount() {
                self.gc_time
            } else {
                self.stale_time
            })
            .with_gc_time(self.gc_time)
    }
    fn retry_delay(attempt: u8) -> Duration {
        Duration::from_secs(2_u64.pow(u32::from(attempt).min(5)).min(30))
    }
}

/// Keeps the last successful data available when background refresh fails.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryRecord<T> {
    pub data: Option<T>,
    pub error: Option<ApiError>,
}
impl<T> QueryRecord<T> {
    fn merge(
        previous: Option<Self>,
        result: Result<T, ApiError>,
        version: Option<fn(&T) -> i64>,
    ) -> Self {
        let data = previous.and_then(|record| record.data);
        match result {
            Ok(value) => {
                let data = match (data, version) {
                    (Some(current), Some(version)) if version(&current) > version(&value) => {
                        current
                    }
                    _ => value,
                };
                Self {
                    data: Some(data),
                    error: None,
                }
            }
            Err(error) => Self {
                data,
                error: Some(error),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SessionState {
    epoch: AuthEpoch,
    user: Option<Uuid>,
}

type InvalidateScope = Rc<dyn Fn(&[Invalidation])>;
type FocusObserver = Rc<dyn Fn()>;
type ClearSessionScope = Rc<dyn Fn(AuthEpoch)>;
#[derive(Default)]
struct Registry {
    invalidators: Vec<InvalidateScope>,
    session_clearers: Vec<ClearSessionScope>,
    observers: BTreeMap<u64, FocusObserver>,
    next_id: u64,
}

/// A locally stored adapter shared by every route. The payloads and in-flight
/// requests live exclusively in leptos-fetch; the registry holds callbacks.
#[derive(Clone, Copy)]
pub struct QueryCache {
    client: QueryClient,
    session: RwSignal<SessionState>,
    registry: StoredValue<Registry, LocalStorage>,
}
impl QueryCache {
    pub fn new() -> Self {
        Self {
            client: QueryClient::new().with_options(QueryPolicy::default().options()),
            session: RwSignal::new(SessionState {
                epoch: AuthEpoch(0),
                user: None,
            }),
            registry: StoredValue::new_local(Registry::default()),
        }
    }
    pub fn provide(self) -> Self {
        self.client.provide();
        provide_context(self);
        #[cfg(target_arch = "wasm32")]
        {
            let owner = Owner::current().expect("query cache root owner");
            let focus_owner = owner.clone();
            let focus =
                leptos::leptos_dom::helpers::window_event_listener(leptos::ev::focus, move |_| {
                    focus_owner.with(|| self.refetch_active())
                });
            let visibility = leptos::leptos_dom::helpers::window_event_listener_untyped(
                "visibilitychange",
                move |_| {
                    if leptos::prelude::document().visibility_state()
                        == web_sys::VisibilityState::Visible
                    {
                        owner.with(|| self.refetch_active());
                    }
                },
            );
            on_cleanup(move || {
                focus.remove();
                visibility.remove();
            });
        }
        self
    }
    pub fn auth_epoch(self) -> AuthEpoch {
        self.session.get().epoch
    }
    pub fn session_user_untracked(self) -> Option<Uuid> {
        self.session.get_untracked().user
    }
    pub fn session_key(self) -> Option<SessionKey> {
        let state = self.session.get();
        state.user.map(|user_id| SessionKey {
            epoch: state.epoch,
            user_id,
        })
    }
    pub fn projects_key(self, include_archived: bool) -> Option<ProjectsKey> {
        self.session_key().map(|session| ProjectsKey {
            session,
            include_archived,
        })
    }
    pub fn project_key(self, id: Option<Uuid>) -> Option<ProjectKey> {
        Some(ProjectKey {
            session: self.session_key()?,
            project_id: id?,
        })
    }
    pub fn product_key(self, project: Option<Uuid>, product: Option<Uuid>) -> Option<ProductKey> {
        Some(ProductKey {
            project: self.project_key(project)?,
            product_id: product?,
        })
    }
    pub fn company_product_key(
        self,
        project: Option<Uuid>,
        product: Option<Uuid>,
    ) -> Option<CompanyProductKey> {
        Some(CompanyProductKey {
            project: self.project_key(project)?,
            product_id: product,
        })
    }
    pub fn navigator_key(
        self,
        project: Option<Uuid>,
        product: Option<Uuid>,
    ) -> Option<NavigatorKey> {
        self.company_product_key(project, product)
    }
    pub fn business_key(
        self,
        project: Option<Uuid>,
        product: Option<Uuid>,
        variants: bool,
    ) -> Option<BusinessKey> {
        Some(FeatureKey {
            scope: self.company_product_key(project, product)?,
            params: variants,
        })
    }
    pub fn is_current(self, epoch: AuthEpoch) -> bool {
        self.session.get_untracked().epoch == epoch
    }
    fn key_current(self, key: &impl QueryKey) -> bool {
        key.epoch().is_none_or(|epoch| self.is_current(epoch))
    }

    /// Advance the generation before clearing, disabling old private keys and
    /// preventing completed work from an old account from updating current data.
    pub fn replace_session(self, user: Option<Uuid>) -> AuthEpoch {
        let current = self.session.get_untracked();
        let next = SessionState {
            epoch: AuthEpoch(current.epoch.0.checked_add(1).expect("session generation")),
            user,
        };
        self.session.set(next);
        let clearers = self.registry.with_value(|r| r.session_clearers.clone());
        for clear in clearers {
            clear(current.epoch);
        }
        next.epoch
    }
    pub fn invalidate(self, filters: &[Invalidation]) {
        let callbacks = self.registry.with_value(|r| r.invalidators.clone());
        for callback in callbacks {
            callback(filters);
        }
    }
    /// Mirrors the existing global MutationCache handler. The predicates are
    /// combined per scope so overlapping dependencies invalidate only once.
    pub fn mutation_succeeded(self, epoch: AuthEpoch, effects: &[Invalidation]) {
        if !self.is_current(epoch) {
            return;
        }
        let mut filters = effects.to_vec();
        filters.extend([
            Invalidation::Family(QueryFamily::Sidebar),
            Invalidation::Family(QueryFamily::GateProductReadiness),
        ]);
        self.invalidate(&filters);
    }
    pub fn refetch_active(self) {
        let callbacks = self
            .registry
            .with_value(|r| r.observers.values().cloned().collect::<Vec<_>>());
        for callback in callbacks {
            callback();
        }
    }
    fn observe_focus(self, callback: FocusObserver) {
        let id = self
            .registry
            .try_update_value(|r| {
                r.next_id += 1;
                r.observers.insert(r.next_id, callback);
                r.next_id
            })
            .expect("query cache registry");
        on_cleanup(move || {
            self.registry.try_update_value(|r| {
                r.observers.remove(&id);
            });
        });
    }
}
impl Default for QueryCache {
    fn default() -> Self {
        Self::new()
    }
}

/// A confirmed save supersedes a pending read, including unversioned resources
/// such as product selection. Hand the saved response to the existing fetch
/// and drop its earlier network future. During initial loading, avoid inserting
/// a new library cache entry until that resource resolves (leptos-fetch 0.4.10
/// otherwise hits its CachedUpdated panic branch).
struct PendingWrite<T> {
    value: Option<T>,
    ready: Option<oneshot::Sender<()>>,
}
type PendingWrites<K, T> = Rc<RefCell<HashMap<K, Rc<RefCell<PendingWrite<T>>>>>>;

struct PendingFetch<K: QueryKey, T> {
    key: K,
    writes: PendingWrites<K, T>,
}
impl<K: QueryKey, T> Drop for PendingFetch<K, T> {
    fn drop(&mut self) {
        self.writes.borrow_mut().remove(&self.key);
    }
}

async fn fetch_with_save<K: QueryKey, T>(
    writes: PendingWrites<K, T>,
    key: K,
    request: impl Future<Output = Result<T, ApiError>>,
    version: Option<fn(&T) -> i64>,
) -> Result<T, ApiError> {
    let (ready, notified) = oneshot::channel();
    let write = Rc::new(RefCell::new(PendingWrite {
        value: None,
        ready: Some(ready),
    }));
    writes.borrow_mut().insert(key.clone(), write.clone());
    let _guard = PendingFetch { key, writes };
    let result = select(Box::pin(request), notified).await;
    let saved = write.borrow_mut().value.take();
    // A confirmed save supersedes the earlier read. If both became ready
    // together, keep a demonstrably newer server version.
    match (saved, result) {
        (Some(saved), Either::Left((Ok(current), _)))
            if version.is_some_and(|version| version(&current) > version(&saved)) =>
        {
            Ok(current)
        }
        (Some(saved), _) => Ok(saved),
        (None, Either::Left((result, _))) => result,
        (None, Either::Right(_)) => unreachable!("pending save signalled without a value"),
    }
}

/// One typed query definition. Construct each scope once in the application
/// query context. Every observer with the same typed key shares its cache.
pub struct TypedQuery<K, T> {
    cache: QueryCache,
    scope: Rc<OnceCell<QueryScopeLocal<K, QueryRecord<T>>>>,
    policy: QueryPolicy,
    version: Option<fn(&T) -> i64>,
    pending_writes: PendingWrites<K, T>,
}
impl<K, T> Clone for TypedQuery<K, T> {
    fn clone(&self) -> Self {
        Self {
            cache: self.cache,
            scope: self.scope.clone(),
            policy: self.policy,
            version: self.version,
            pending_writes: self.pending_writes.clone(),
        }
    }
}
impl<K: QueryKey, T: Clone + Debug + 'static> TypedQuery<K, T> {
    pub fn new<F, Fut>(
        cache: QueryCache,
        family: QueryFamily,
        policy: QueryPolicy,
        version: Option<fn(&T) -> i64>,
        fetcher: F,
    ) -> Self
    where
        F: Fn(K) -> Fut + 'static,
        Fut: Future<Output = Result<T, ApiError>> + 'static,
    {
        let fetcher = Rc::new(fetcher);
        let slot: Rc<OnceCell<QueryScopeLocal<K, QueryRecord<T>>>> = Rc::new(OnceCell::new());
        let weak = Rc::downgrade(&slot);
        let pending_writes: PendingWrites<K, T> = Rc::new(RefCell::new(HashMap::new()));
        let writes = pending_writes.clone();
        let scope = QueryScopeLocal::new(move |key: K| {
            let fetcher = fetcher.clone();
            let weak = weak.clone();
            let writes = writes.clone();
            async move {
                if !cache.key_current(&key) {
                    return QueryRecord {
                        data: None,
                        error: None,
                    };
                }
                let previous = || {
                    weak.upgrade()
                        .and_then(|slot| slot.get().cloned())
                        .and_then(|scope| cache.client.get_cached_query(scope, &key))
                };
                let request = retry(policy, || cache.key_current(&key), || fetcher(key.clone()));
                let result = fetch_with_save(writes, key.clone(), request, version).await;
                if !cache.key_current(&key) {
                    return QueryRecord {
                        data: None,
                        error: None,
                    };
                }
                // Reading the current record after the network response preserves
                // a newer saved version and the last confirmed value on errors.
                QueryRecord::merge(previous(), result, version)
            }
        })
        .with_options(policy.options());
        assert!(slot.set(scope).is_ok(), "query scope initialized once");
        let this = Self {
            cache,
            scope: slot,
            policy,
            version,
            pending_writes,
        };
        let registered = this.clone();
        let session_scope = this.clone();
        cache.registry.update_value(|r| {
            r.invalidators.push(Rc::new(move |filters| {
                cache
                    .client
                    .invalidate_queries_with_predicate(registered.scope(), |key| {
                        cache.key_current(key)
                            && filters.iter().any(|filter| filter.matches(family, key))
                    });
            }));
            r.session_clearers.push(Rc::new(move |epoch| {
                let scope = session_scope.scope();
                // In 0.4.10 clearing a scope while its background fetch is
                // active drops the entry that fetch expects to update. Cancel
                // old requests and erase their payloads in place instead.
                // Pending initial entries have no private payload to erase.
                let old_keys = RefCell::new(Vec::new());
                cache
                    .client
                    .invalidate_queries_with_predicate(scope.clone(), |key| {
                        if key.epoch() == Some(epoch) {
                            old_keys.borrow_mut().push(key.clone());
                            true
                        } else {
                            false
                        }
                    });
                for key in old_keys.into_inner() {
                    cache.client.update_query(scope.clone(), &key, |record| {
                        if let Some(record) = record {
                            *record = QueryRecord {
                                data: None,
                                error: None,
                            };
                        }
                    });
                }
            }));
        });
        this
    }
    fn scope(&self) -> QueryScopeLocal<K, QueryRecord<T>> {
        self.scope.get().expect("query scope").clone()
    }
    pub async fn fetch(&self, key: K) -> Option<QueryRecord<T>> {
        if !self.cache.key_current(&key) {
            return None;
        }
        let value = self
            .cache
            .client
            .fetch_query_local(self.scope(), &key)
            .await;
        self.cache.key_current(&key).then_some(value)
    }
    pub fn cached(&self, key: &K) -> Option<QueryRecord<T>> {
        if !self.cache.key_current(key) {
            return None;
        }
        self.cache.client.get_cached_query(self.scope(), key)
    }
    pub fn set_saved(&self, key: K, value: T) {
        if !self.cache.key_current(&key) {
            return;
        }
        let previous = self.cached(&key);
        if let (Some(version), Some(current)) = (
            self.version,
            previous.as_ref().and_then(|record| record.data.as_ref()),
        ) && version(current) > version(&value)
        {
            return;
        }
        if let Some(write) = self.pending_writes.borrow().get(&key).cloned() {
            let mut write = write.borrow_mut();
            if let (Some(version), Some(current)) = (self.version, write.value.as_ref())
                && version(current) > version(&value)
            {
                return;
            }
            write.value = Some(value.clone());
            if let Some(ready) = write.ready.take() {
                let _ = ready.send(());
            }
            if previous.is_none() {
                // The initial resource will publish the save when it resolves.
                return;
            }
        }
        let record = QueryRecord::merge(previous, Ok(value), self.version);
        self.cache
            .client
            .set_query_local(self.scope(), &key, record);
    }
    pub fn invalidate_exact(&self, key: &K) -> bool {
        self.cache.key_current(key) && self.cache.client.invalidate_query(self.scope(), key)
    }
    /// A failed read is never fresh: retry it when an observer
    /// mounts or the window gets focus. leptos-fetch would keep the error
    /// for the whole stale time. A read which is already running is kept.
    fn refresh_stale(&self, key: &K, fetching: Signal<bool>) -> bool {
        let always = self.policy.reads_on_mount();
        let stale = self
            .cached(key)
            .is_some_and(|record| always || record.error.is_some());
        if stale && !fetching.get_untracked() {
            self.invalidate_exact(key);
        }
        stale
    }
    /// While `active` holds for the shown data, read it
    /// again `every` interval after the last answer, but not in a hidden tab.
    #[cfg(target_arch = "wasm32")]
    pub fn poll(&self, view: QueryView<T>, key: K, every: Duration, active: fn(&T) -> bool) {
        let query = self.clone();
        Effect::new(move |_| {
            let wanted = view
                .value
                .with(|record| record.as_ref()?.data.as_ref().map(active))
                .unwrap_or(false);
            if view.fetching.get() || !wanted {
                return;
            }
            let (query, key) = (query.clone(), key.clone());
            let timer = set_interval_with_handle(
                move || {
                    if document().visibility_state() != web_sys::VisibilityState::Hidden {
                        query.invalidate_exact(&key);
                    }
                },
                every,
            );
            if let Ok(timer) = timer {
                on_cleanup(move || timer.clear());
            }
        });
    }
    /// Observe the last manual refresh without starting a read.
    pub fn watch(&self, keyer: impl Fn() -> Option<K> + 'static) -> QueryView<T> {
        let cache = self.cache;
        let keyer = Rc::new(move || {
            keyer().filter(|key| key.epoch().is_none_or(|epoch| cache.auth_epoch() == epoch))
        });
        let scope = self.scope();
        let value = cache.client.subscribe_value_local(scope.clone(), {
            let keyer = keyer.clone();
            move || keyer()
        });
        let fetching = cache.client.subscribe_is_fetching_local(scope, {
            let keyer = keyer.clone();
            move || keyer()
        });
        QueryView {
            value,
            fetching,
            enabled: Signal::derive_local(move || keyer().is_some()),
            _resource: None,
        }
    }
    /// Reads the query now, whatever its age.
    pub async fn refetch(&self, key: K) {
        self.invalidate_exact(&key);
        self.fetch(key).await;
    }
    pub fn observe(&self, keyer: impl Fn() -> Option<K> + 'static) -> QueryView<T> {
        let cache = self.cache;
        let keyer = Rc::new(move || {
            keyer().filter(|key| key.epoch().is_none_or(|epoch| cache.auth_epoch() == epoch))
        });
        let scope = self.scope();
        let resource = cache.client.local_resource(scope.clone(), {
            let keyer = keyer.clone();
            move || keyer()
        });
        let value = cache.client.subscribe_value_local(scope.clone(), {
            let keyer = keyer.clone();
            move || keyer()
        });
        let fetching = cache.client.subscribe_is_fetching_local(scope.clone(), {
            let keyer = keyer.clone();
            move || keyer()
        });
        let enabled = Signal::derive_local({
            let keyer = keyer.clone();
            move || keyer().is_some()
        });
        let mounted = self.clone();
        let mounted_keyer = keyer.clone();
        Effect::new(move |previous: Option<Option<K>>| {
            let key = mounted_keyer();
            if let Some(key) = key.as_ref()
                && previous.as_ref().and_then(Option::as_ref) != Some(key)
            {
                untrack(|| mounted.refresh_stale(key, fetching));
            }
            key
        });
        if self.policy.refetch_on_focus {
            let focused = self.clone();
            cache.observe_focus(Rc::new(move || {
                if let Some(key) = untrack(|| keyer()) {
                    if untrack(|| focused.refresh_stale(&key, fetching)) {
                        return;
                    }
                    let scope = scope.clone();
                    spawn_local_scoped(async move {
                        if cache.key_current(&key) {
                            cache.client.prefetch_query_local(scope, key).await;
                        }
                    });
                }
            }));
        }
        QueryView {
            value,
            fetching,
            enabled,
            _resource: Some(resource),
        }
    }
}

/// The observation is keyed directly into leptos-fetch. A previous resource
/// value cannot be displayed after the reactive key changes.
pub struct QueryView<T: 'static> {
    pub value: Signal<Option<QueryRecord<T>>, LocalStorage>,
    pub fetching: Signal<bool>,
    pub enabled: Signal<bool, LocalStorage>,
    _resource: Option<LocalResource<Option<QueryRecord<T>>>>,
}
impl<T> Copy for QueryView<T> {}
impl<T> Clone for QueryView<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Clone + 'static> QueryView<T> {
    pub fn data(self) -> Option<T> {
        self.value.get().and_then(|record| record.data)
    }
    pub fn error(self) -> Option<ApiError> {
        self.value.get().and_then(|record| record.error)
    }
    /// A query without data hides its error while a retry is loading.
    pub fn failure(self) -> Option<ApiError> {
        let record = self.value.get()?;
        let error = record.error?;
        (record.data.is_some() || !self.fetching.get()).then_some(error)
    }
    /// Whether an enabled query is waiting for its initial result.
    pub fn is_pending(self) -> bool {
        self.data().is_none() && self.failure().is_none()
    }
    pub fn is_loading(self) -> bool {
        self.enabled.get() && self.value.get().is_none()
    }
    pub fn is_refreshing(self) -> bool {
        self.enabled.get() && self.value.get().is_some() && self.fetching.get()
    }
}

async fn retry<T, F, Fut>(
    policy: QueryPolicy,
    still_current: impl Fn() -> bool,
    fetch: F,
) -> Result<T, ApiError>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, ApiError>>,
{
    let mut attempt = 0;
    loop {
        match fetch().await {
            Err(error) if attempt < policy.retries && still_current() => {
                delay(QueryPolicy::retry_delay(attempt)).await;
                if !still_current() {
                    return Err(error);
                }
                attempt += 1;
            }
            result => return result,
        }
    }
}
#[cfg(target_arch = "wasm32")]
async fn delay(duration: Duration) {
    gloo_timers::future::TimeoutFuture::new(duration.as_millis() as u32).await;
}
#[cfg(not(target_arch = "wasm32"))]
async fn delay(_duration: Duration) {
    leptos::task::tick().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_and_refresh_errors_preserve_confirmed_version() {
        let policy = QueryPolicy::default();
        assert_eq!(policy.stale_time, Duration::from_secs(30));
        assert_eq!(policy.gc_time, Duration::from_secs(300));
        assert_eq!(policy.retries, 3);
        assert_eq!(QueryPolicy::me().retries, 0);
        assert_eq!(QueryPolicy::provider_read().retries, 0);
        assert_eq!(QueryPolicy::gates().stale_time, Duration::MAX);
        assert_eq!(QueryPolicy::goal_list().stale_time, Duration::from_secs(60));
        assert_eq!(QueryPolicy::goal_list().retries, 0);
        assert_eq!(QueryPolicy::visits().stale_time, Duration::from_secs(300));
        assert_eq!(QueryPolicy::visits().retries, 0);
        assert_eq!(QueryPolicy::provider_check().stale_time, Duration::ZERO);
        assert!(!QueryPolicy::provider_check().refetch_on_focus);
        assert_eq!(QueryPolicy::guide().gc_time, Duration::from_secs(300));
        assert_eq!(QueryPolicy::retry_delay(2), Duration::from_secs(4));
        let record = QueryRecord::merge(None, Ok(7_i64), Some(|v| *v));
        let old = QueryRecord::merge(Some(record), Ok(6_i64), Some(|v| *v));
        assert_eq!(old.data, Some(7));
        let err = ApiError::Transport {
            message: "fixture".into(),
        };
        let failed = QueryRecord::merge(Some(old), Err(err.clone()), Some(|v| *v));
        assert_eq!(failed.data, Some(7));
        assert_eq!(failed.error, Some(err));
        let current = QueryRecord::merge(Some(failed), Ok(8), Some(|v| *v));
        assert_eq!(current.data, Some(8));
        assert_eq!(current.error, None);
    }

    #[test]
    fn invalidation_respects_project_product_and_family() {
        let session = SessionKey {
            epoch: AuthEpoch(1),
            user_id: Uuid::from_u128(1),
        };
        let project = ProjectKey {
            session,
            project_id: Uuid::from_u128(2),
        };
        let key = ProductKey {
            project,
            product_id: Uuid::from_u128(3),
        };
        assert!(Invalidation::Project(project.project_id).matches(QueryFamily::ProductGoal, &key));
        assert!(!Invalidation::Project(Uuid::from_u128(4)).matches(QueryFamily::ProductGoal, &key));
        let except = |project| Invalidation::ProjectExcept(project, &[QueryFamily::CompanyDemand]);
        assert!(except(project.project_id).matches(QueryFamily::ProductGoal, &key));
        assert!(!except(project.project_id).matches(QueryFamily::CompanyDemand, &project));
        assert!(!except(Uuid::from_u128(4)).matches(QueryFamily::ProductGoal, &key));
        assert!(
            Invalidation::ProductFamily(
                project.project_id,
                key.product_id,
                QueryFamily::ProductGoal
            )
            .matches(QueryFamily::ProductGoal, &key)
        );
        assert!(
            !Invalidation::ProductFamily(project.project_id, key.product_id, QueryFamily::Business)
                .matches(QueryFamily::ProductGoal, &key)
        );
        assert!(
            !Invalidation::ProductFamily(
                project.project_id,
                Uuid::from_u128(4),
                QueryFamily::ProductGoal
            )
            .matches(QueryFamily::ProductGoal, &key)
        );
        // A product goal reaches the company forecast and its own, no others.
        let forecast = |product: u128| {
            Invalidation::CompanyAndProductFamily(
                project.project_id,
                Uuid::from_u128(product),
                QueryFamily::Forecast,
            )
        };
        assert!(forecast(3).matches(QueryFamily::Forecast, &project));
        assert!(forecast(3).matches(QueryFamily::Forecast, &key));
        assert!(!forecast(4).matches(QueryFamily::Forecast, &key));
        assert!(!forecast(3).matches(QueryFamily::ProductGoal, &key));
    }

    #[test]
    fn an_ad_group_refresh_reaches_only_that_group() {
        use super::super::{
            AdGroup, AdGroupKey, CompanyProductKey, DirectStatusKey, DirectStatusOwner, ProjectKey,
            SessionKey,
        };
        use guru_contracts::CompanyLaunchPlacement::{Rsya, Search};
        let (id, other) = (Uuid::from_u128(5), Uuid::from_u128(6));
        let project = ProjectKey {
            session: SessionKey {
                epoch: AuthEpoch(1),
                user_id: Uuid::from_u128(1),
            },
            project_id: Uuid::from_u128(2),
        };
        let group = |placement, id| AdGroup { placement, id };
        let links = |product_id, group| AdGroupKey {
            scope: CompanyProductKey {
                project,
                product_id,
            },
            group,
            params: "ads".to_owned(),
        };
        let family = QueryFamily::DirectAdLinks;
        let changed =
            Invalidation::AdGroupFamily(project.project_id, None, group(Rsya, id), family);
        assert!(changed.matches(family, &links(None, group(Rsya, id))));
        assert!(!changed.matches(family, &links(None, group(Search, id))));
        assert!(!changed.matches(family, &links(None, group(Rsya, other))));
        assert!(!changed.matches(family, &links(Some(other), group(Rsya, id))));
        assert!(!changed.matches(QueryFamily::DirectGroupFacts, &links(None, group(Rsya, id))));
        assert!(!changed.matches(family, &project));

        // The status of a company group in any page state, but not a product's.
        let status = |owner| DirectStatusKey {
            project,
            placement: Rsya,
            owner,
            page: (Some("main".to_owned()), None),
        };
        let family = QueryFamily::DirectLaunchStatus;
        let changed =
            Invalidation::AdGroupFamily(project.project_id, None, group(Rsya, id), family);
        assert!(changed.matches(family, &status(DirectStatusOwner::CompanyGroup(id))));
        assert!(!changed.matches(family, &status(DirectStatusOwner::CompanyGroup(other))));
        assert!(!changed.matches(family, &status(DirectStatusOwner::Product(id))));
    }
}
