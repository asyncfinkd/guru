//! Serial draft transitions used by the Unit Economics autosave migration.
//! Browser scheduling, transport and query invalidation are owned by the caller.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

const DEBOUNCE_MS: u32 = 500;
const MAX_JS_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// The exact sessionStorage format used by the React calculator.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Draft<M> {
    pub id: String,
    pub version: i64,
    pub model: M,
    #[serde(default)]
    pub delay: u32,
}

impl<M: DeserializeOwned> Draft<M> {
    pub fn from_storage(raw: &str) -> Option<Self> {
        let draft: Self = serde_json::from_str(raw).ok()?;
        (0..=MAX_JS_SAFE_INTEGER)
            .contains(&draft.version)
            .then_some(draft)
    }
}

pub fn unit_economics_draft_key(user_id: &str, project_id: &str, product_id: &str) -> String {
    format!("guru:unit-economics-draft:{user_id}:{project_id}:{product_id}")
}

#[derive(Debug, PartialEq)]
pub enum Failure<E> {
    Conflict(E),
    Request(E),
}

/// Apply only if the stored draft still has this ID. An older component mount
/// may complete its write after a newer mount has already persisted another
/// edit, so the browser adapter must compare the stored ID before updating it.
#[derive(Clone, Debug, PartialEq)]
pub struct StorageUpdate<M> {
    pub expected_id: String,
    pub next: Option<Draft<M>>,
}

pub struct Autosave<M, E> {
    draft: Option<Draft<M>>,
    pending_id: Option<String>,
    failure: Option<Failure<E>>,
}

impl<M: Clone, E> Autosave<M, E> {
    pub fn new(recovered: Option<Draft<M>>) -> Self {
        Self {
            draft: recovered,
            pending_id: None,
            failure: None,
        }
    }

    pub fn draft(&self) -> Option<&Draft<M>> {
        self.draft.as_ref()
    }

    pub fn failure(&self) -> Option<&Failure<E>> {
        self.failure.as_ref()
    }

    /// The React saving indicator is also shown during the debounce interval.
    pub fn saving(&self) -> bool {
        self.draft.is_some() && self.failure.is_none()
    }

    /// `persist` stores the edit immediately, before it can be lost on reload.
    /// A storage error falls back to a zero-delay save, like the React hook.
    pub fn change(
        &mut self,
        id: String,
        model: M,
        server_version: i64,
        immediate: bool,
        persist: impl FnOnce(&Draft<M>) -> bool,
    ) {
        let mut next = Draft {
            id,
            version: self
                .draft
                .as_ref()
                .map_or(server_version, |draft| draft.version),
            model,
            delay: if immediate { 0 } else { DEBOUNCE_MS },
        };
        if !persist(&next) {
            next.delay = 0;
        }
        self.draft = Some(next);
        if matches!(self.failure, Some(Failure::Request(_))) {
            self.failure = None;
        }
    }

    pub fn next_delay(&self) -> Option<u32> {
        if self.pending_id.is_some() || self.failure.is_some() {
            return None;
        }
        self.draft.as_ref().map(|draft| draft.delay)
    }

    /// Called by the scheduler on expiry of the current draft's timer. Further
    /// edits stay in `draft` while the immutable request snapshot is in flight.
    pub fn begin_save(&mut self, scheduled_id: &str) -> Option<Draft<M>> {
        self.next_delay()?;
        let draft = self.draft.as_ref()?;
        if draft.id != scheduled_id {
            return None;
        }
        self.pending_id = Some(draft.id.clone());
        Some(draft.clone())
    }

    pub fn saved(&mut self, sent_id: &str, version: i64) -> Option<StorageUpdate<M>> {
        if self.pending_id.as_deref() != Some(sent_id) {
            return None;
        }
        self.pending_id = None;
        let current = self.draft.take()?;
        let expected_id = current.id.clone();
        if current.id != sent_id {
            self.draft = Some(Draft { version, ..current });
        }
        Some(StorageUpdate {
            expected_id,
            next: self.draft.clone(),
        })
    }

    pub fn failed(&mut self, sent_id: &str, failure: Failure<E>) -> bool {
        if self.pending_id.as_deref() != Some(sent_id) {
            return false;
        }
        self.pending_id = None;
        self.failure = Some(failure);
        true
    }

    pub fn retry(&mut self) {
        self.failure = None;
    }

    /// The caller applies the confirmed conflict snapshot to the query cache
    /// and clears the browser draft, matching the explicit use-saved action.
    pub fn use_saved(&mut self) {
        self.draft = None;
        self.pending_id = None;
        self.failure = None;
    }
}

/// An old response must never replace a newer query cache snapshot.
pub fn accepts_saved_version(current: Option<i64>, saved: i64) -> bool {
    current.is_none_or(|current| current <= saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(state: &mut Autosave<String, &str>, id: &str, model: &str, version: i64) {
        state.change(id.into(), model.into(), version, false, |_| true);
    }

    #[test]
    fn immediate_reload_recovers_exact_draft_and_version() {
        let mut state = Autosave::<String, &str>::new(None);
        let mut persisted = String::new();
        state.change("one".into(), "1700".into(), 4, false, |draft| {
            persisted = serde_json::to_string(draft).unwrap();
            true
        });
        assert_eq!(state.next_delay(), Some(500));
        let recovered = Draft::from_storage(&persisted).unwrap();
        let mut restored = Autosave::<String, &str>::new(Some(recovered));
        let request = restored.begin_save("one").unwrap();
        assert_eq!((request.version, request.model.as_str()), (4, "1700"));
        let update = restored.saved("one", 5).unwrap();
        assert_eq!(update.expected_id, "one");
        assert!(update.next.is_none());
        assert!(!restored.saving());
    }

    #[test]
    fn in_flight_response_rebases_latest_edit_without_rolling_it_back() {
        let mut state = Autosave::<String, &str>::new(None);
        change(&mut state, "one", "price=1890", 7);
        let first = state.begin_save("one").unwrap();
        change(&mut state, "two", "price=1890 fee=15", 7);
        assert!(state.begin_save("two").is_none());
        assert_eq!(first.model, "price=1890");
        let update = state.saved("one", 8).unwrap();
        assert_eq!(update.expected_id, "two");
        assert_eq!(update.next.as_ref().unwrap().model, "price=1890 fee=15");
        let second = state.begin_save("two").unwrap();
        assert_eq!(second.version, 8);
        assert!(state.saved("one", 8).is_none());
        assert!(state.saved("two", 9).unwrap().next.is_none());
    }

    #[test]
    fn concurrent_tab_conflict_preserves_draft_until_explicit_use_saved() {
        let mut state = Autosave::<String, &str>::new(None);
        change(&mut state, "one", "fee=12", 4);
        assert_eq!(state.begin_save("one").unwrap().version, 4);
        assert!(state.failed("one", Failure::Conflict("server version 5")));
        change(&mut state, "two", "fee=14", 5);
        assert_eq!(state.draft().unwrap().version, 4);
        assert_eq!(state.draft().unwrap().model, "fee=14");
        assert_eq!(state.next_delay(), None);
        let persisted = serde_json::to_string(state.draft().unwrap()).unwrap();
        let recovered = Draft::<String>::from_storage(&persisted).unwrap();
        assert_eq!(recovered.version, 4);
        state.use_saved();
        change(&mut state, "three", "fee=14", 5);
        assert_eq!(state.begin_save("three").unwrap().version, 5);
    }

    #[test]
    fn request_failure_can_retry_and_an_edit_clears_only_request_failure() {
        let mut state = Autosave::<String, &str>::new(None);
        change(&mut state, "one", "fee=12", 2);
        state.begin_save("one").unwrap();
        assert!(state.failed("one", Failure::Request("network")));
        assert!(!state.saving());
        assert!(state.begin_save("one").is_none());
        state.retry();
        assert_eq!(state.begin_save("one").unwrap().model, "fee=12");
        assert!(state.failed("one", Failure::Request("network")));
        change(&mut state, "two", "fee=14", 2);
        assert!(state.failure().is_none());
        assert_eq!(state.begin_save("two").unwrap().version, 2);
    }

    #[test]
    fn stale_timer_and_older_mount_cannot_discard_newer_storage() {
        let mut old = Autosave::<String, &str>::new(None);
        change(&mut old, "old", "price=1", 1);
        old.begin_save("old").unwrap();
        let mut current = Autosave::<String, &str>::new(None);
        change(&mut current, "new", "price=2", 1);
        assert!(current.begin_save("old").is_none());
        let update = old.saved("old", 2).unwrap();
        assert_ne!(update.expected_id, current.draft().unwrap().id);
        assert_eq!(current.draft().unwrap().model, "price=2");
        assert!(!accepts_saved_version(Some(5), 4));
        assert!(accepts_saved_version(Some(5), 5));
    }

    #[test]
    fn storage_unavailable_and_legacy_draft_validation() {
        let mut state = Autosave::<String, &str>::new(None);
        state.change("one".into(), "draft".into(), 1, false, |_| false);
        assert_eq!(state.next_delay(), Some(0));
        assert!(
            Draft::<String>::from_storage(r#"{"id":"a","version":-1,"model":"x","delay":0}"#)
                .is_none()
        );
        assert!(
            Draft::<String>::from_storage(
                r#"{"id":"a","version":9007199254740992,"model":"x","delay":0}"#
            )
            .is_none()
        );
        assert_eq!(
            Draft::<String>::from_storage(r#"{"id":"a","version":1,"model":"x"}"#)
                .unwrap()
                .delay,
            0
        );
        let stored = serde_json::json!({"id":"legacy","version":3,"model":{"pricing":{"actual":"1700"}},"delay":500});
        let recovered = Draft::<serde_json::Value>::from_storage(&stored.to_string()).unwrap();
        assert_eq!(serde_json::to_value(recovered).unwrap(), stored);
        assert_eq!(
            unit_economics_draft_key("u", "p", "x"),
            "guru:unit-economics-draft:u:p:x"
        );
    }
}
