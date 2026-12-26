//! Serial blur-save primitives shared by the Gate 0 forms.
//!
//! Each form keeps its draft, the last saved draft and the server version.
//! On blur an unchanged draft is ignored; otherwise the request is queued so
//! every save sends the version the previous one returned. A 409 response
//! carries the current server value in `details.current`.

use guru_api_client::ApiError;
use serde::de::DeserializeOwned;

#[derive(Clone, Debug, PartialEq)]
pub enum SaveState {
    Idle,
    Saving,
    Saved,
    Error(ApiError),
}

impl SaveState {
    pub fn error(&self) -> Option<&ApiError> {
        match self {
            Self::Error(error) => Some(error),
            _ => None,
        }
    }

    /// The `role=status` line under each form.
    pub fn status_key(&self) -> &'static str {
        match self {
            Self::Saving => "startingPoint.passport.saving",
            Self::Saved => "startingPoint.passport.saved",
            _ => "startingPoint.passport.autosave",
        }
    }
}

/// Pending field saves and unresolved failures for one editor.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) struct SaveProgress<K> {
    pending: Vec<K>,
    edited: Vec<K>,
    failures: Vec<(K, ApiError)>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl<K> Default for SaveProgress<K> {
    fn default() -> Self {
        Self {
            pending: Vec::new(),
            edited: Vec::new(),
            failures: Vec::new(),
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
impl<K: Copy + Eq> SaveProgress<K> {
    pub(crate) fn pending(&self, field: K) -> bool {
        self.pending.contains(&field)
    }

    pub(crate) fn failed(&self, field: K) -> bool {
        self.failures.iter().any(|(key, _)| *key == field)
    }

    pub(crate) fn unconfirmed(&self, field: K) -> bool {
        self.pending(field) || self.failed(field)
    }

    pub(crate) fn edit(&mut self, field: K) -> SaveState {
        if !self.edited.contains(&field) {
            self.edited.push(field);
        }
        self.status()
    }

    pub(crate) fn confirm_current(&mut self, field: K) -> Option<SaveState> {
        let index = self.edited.iter().position(|key| *key == field)?;
        self.edited.remove(index);
        Some(self.status())
    }

    pub(crate) fn begin(&mut self, field: K) {
        self.edited.retain(|key| *key != field);
        self.pending.push(field);
    }

    pub(crate) fn finish(&mut self, field: K, result: Result<(), ApiError>) -> SaveState {
        let index = self
            .pending
            .iter()
            .position(|key| *key == field)
            .expect("queued save");
        self.pending.remove(index);
        self.failures.retain(|(key, _)| *key != field);
        if let Err(error) = result {
            self.failures.push((field, error));
        }
        self.status()
    }

    fn status(&self) -> SaveState {
        if !self.pending.is_empty() {
            SaveState::Saving
        } else if let Some((_, error)) = self.failures.last() {
            SaveState::Error(error.clone())
        } else if !self.edited.is_empty() {
            SaveState::Idle
        } else {
            SaveState::Saved
        }
    }
}

/// JavaScript `String.prototype.trim` and regular expression `\s` whitespace.
pub fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

pub fn js_trim(value: &str) -> &str {
    value.trim_matches(js_space)
}

/// `orNull`: blank text is sent as null, anything else unchanged.
pub fn or_null(value: &str) -> Option<String> {
    (!js_trim(value).is_empty()).then(|| value.to_owned())
}

/// `decimalOrNull`: «1 500,5» → «1500.5»; empty → null. Only the first comma
/// is replaced. The server validates the rest.
pub fn decimal_or_null(value: &str) -> Option<String> {
    let compact: String = value.chars().filter(|c| !js_space(*c)).collect();
    or_null(&compact.replacen(',', ".", 1))
}

pub fn is_conflict(error: &ApiError) -> bool {
    error.status() == Some(409)
}

pub fn is_field_error(error: &ApiError) -> bool {
    error.code() == Some("validation_failed")
}

/// The API's validation message for `field`, if the error is a 422 about it.
pub fn field_error(error: Option<&ApiError>, field: &str) -> Option<String> {
    let error = error.filter(|error| is_field_error(error))?;
    let name = error.details()?.get("field")?.as_str()?;
    (name == field)
        .then(|| error.server_message().map(str::to_owned))
        .flatten()
}

/// The current server value sent with a version conflict.
pub fn conflict_current<T: DeserializeOwned>(error: &ApiError) -> Option<T> {
    if !is_conflict(error) {
        return None;
    }
    serde_json::from_value(error.details()?.get("current")?.clone()).ok()
}

pub fn error_message(error: &ApiError, generic: impl FnOnce() -> String) -> String {
    error
        .server_message()
        .map(str::to_owned)
        .unwrap_or_else(generic)
}

#[cfg(target_arch = "wasm32")]
pub use browser::{Serial, SerialQueue};

#[cfg(target_arch = "wasm32")]
mod browser {
    use leptos::prelude::*;
    use std::{cell::RefCell, collections::VecDeque, future::Future, pin::Pin, rc::Rc};

    type Task = Pin<Box<dyn Future<Output = ()>>>;

    #[derive(Default)]
    struct Queue {
        running: bool,
        tasks: VecDeque<Task>,
    }

    /// `useSerial`: runs saves one after another. A task's body runs only when
    /// the previous one has finished, so it reads the latest saved version.
    /// The queue outlives its form: a save queued
    /// by the blur that navigates away is still sent. Tasks therefore must hold
    /// what they need (`ArcRwSignal`), not handles owned by the form.
    #[derive(Clone, Copy)]
    pub struct Serial(StoredValue<SerialQueue, LocalStorage>);

    /// The queue itself, for work that starts a save after its form has gone.
    #[derive(Clone, Default)]
    pub struct SerialQueue(Rc<RefCell<Queue>>);

    impl Default for Serial {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Serial {
        pub fn new() -> Self {
            Self(StoredValue::new_local(SerialQueue::default()))
        }

        pub fn run(self, task: impl Future<Output = ()> + 'static) {
            self.0.get_value().run(task);
        }

        pub fn queue(self) -> SerialQueue {
            self.0.get_value()
        }
    }

    impl SerialQueue {
        pub fn run(&self, task: impl Future<Output = ()> + 'static) {
            let queue = self.0.clone();
            queue.borrow_mut().tasks.push_back(Box::pin(task));
            if std::mem::replace(&mut queue.borrow_mut().running, true) {
                return;
            }
            leptos::task::spawn_local(async move {
                loop {
                    let next = queue.borrow_mut().tasks.pop_front();
                    let Some(task) = next else { break };
                    task.await;
                }
                queue.borrow_mut().running = false;
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::{ErrorBody, ErrorDetail};
    use serde_json::json;

    fn http(status: u16, code: &str, details: serde_json::Value) -> ApiError {
        ApiError::Http {
            status,
            body: Some(Box::new(ErrorBody {
                error: ErrorDetail {
                    code: code.into(),
                    details: Some(details),
                    message: "Сообщение".into(),
                },
            })),
            retry_after: None,
        }
    }

    #[test]
    fn saving_covers_the_queue_and_other_fields_do_not_clear_failures() {
        let mut saves = SaveProgress::default();
        saves.begin("name");
        saves.begin("name");
        saves.begin("description");
        assert_eq!(saves.finish("name", Ok(())), SaveState::Saving);
        assert!(saves.pending("name"));
        assert!(saves.unconfirmed("name"));

        let invalid = http(422, "validation_failed", json!({"field": "name"}));
        assert_eq!(
            saves.finish("name", Err(invalid.clone())),
            SaveState::Saving
        );
        assert_eq!(
            saves.finish("description", Ok(())),
            SaveState::Error(invalid)
        );
        assert!(saves.failed("name"));
        assert!(!saves.pending("name"));

        saves.begin("name");
        assert_eq!(saves.edit("name"), SaveState::Saving);
        assert_eq!(saves.finish("name", Ok(())), SaveState::Idle);
        assert!(!saves.failed("name"));
        assert_eq!(saves.confirm_current("name"), Some(SaveState::Saved));
    }

    #[test]
    fn blank_and_decimal_values_follow_react_helpers() {
        assert_eq!(or_null(" \u{feff}\n"), None);
        assert_eq!(or_null(" a "), Some(" a ".into()));
        assert_eq!(or_null("\u{85}"), Some("\u{85}".into()));
        assert_eq!(decimal_or_null("1 500,5"), Some("1500.5".into()));
        assert_eq!(decimal_or_null("1,5,5"), Some("1.5,5".into()));
        assert_eq!(decimal_or_null("\u{a0}"), None);
    }

    #[test]
    fn field_errors_and_conflict_snapshots() {
        let invalid = http(422, "validation_failed", json!({"field": "budget"}));
        assert_eq!(
            field_error(Some(&invalid), "budget").as_deref(),
            Some("Сообщение")
        );
        assert_eq!(field_error(Some(&invalid), "deadline"), None);
        assert!(is_field_error(&invalid) && !is_conflict(&invalid));
        let conflict = http(409, "version_conflict", json!({"current": {"v": 3}}));
        #[derive(serde::Deserialize, PartialEq, Debug)]
        struct V {
            v: i64,
        }
        assert_eq!(conflict_current::<V>(&conflict), Some(V { v: 3 }));
        assert_eq!(conflict_current::<V>(&invalid), None);
        assert_eq!(field_error(Some(&conflict), "v"), None);
        assert_eq!(
            SaveState::Error(conflict).status_key(),
            "startingPoint.passport.autosave"
        );
    }
}
