//! The React Unit Economics draft uses tab-local sessionStorage. The adapter
//! keeps read/write failures recoverable and compares the stored draft ID
//! before applying a response from an earlier component mount.

use serde::{Serialize, de::DeserializeOwned};
use web_sys::Storage;

use super::autosave::{Draft, StorageUpdate, unit_economics_draft_key};

pub struct BrowserDraftStorage {
    key: String,
}

impl BrowserDraftStorage {
    pub fn unit_economics(user_id: &str, project_id: &str, product_id: &str) -> Self {
        Self {
            key: unit_economics_draft_key(user_id, project_id, product_id),
        }
    }

    fn storage() -> Option<Storage> {
        web_sys::window()?.session_storage().ok().flatten()
    }

    fn read_from<M: DeserializeOwned>(&self, storage: &Storage) -> Option<Draft<M>> {
        let raw = storage.get_item(&self.key).ok().flatten()?;
        Draft::from_storage(&raw)
    }

    pub fn read<M: DeserializeOwned>(&self) -> Option<Draft<M>> {
        self.read_from(&Self::storage()?)
    }

    fn write_to<M: Serialize>(&self, storage: &Storage, draft: Option<&Draft<M>>) -> bool {
        match draft {
            Some(draft) => serde_json::to_string(draft)
                .ok()
                .is_some_and(|encoded| storage.set_item(&self.key, &encoded).is_ok()),
            None => storage.remove_item(&self.key).is_ok(),
        }
    }

    /// Returns false when browser storage is disabled, full or inaccessible.
    /// The caller then schedules an immediate save instead of relying on it.
    pub fn write<M: Serialize>(&self, draft: Option<&Draft<M>>) -> bool {
        Self::storage().is_some_and(|storage| self.write_to(&storage, draft))
    }

    /// The identity check and write are synchronous in the same tab, so a
    /// late response cannot remove or rebase a newer stored draft.
    pub fn apply<M: Serialize + DeserializeOwned>(&self, update: &StorageUpdate<M>) -> bool {
        let Some(storage) = Self::storage() else {
            return false;
        };
        let Some(current) = self.read_from::<M>(&storage) else {
            return false;
        };
        if current.id != update.expected_id {
            return false;
        }
        self.write_to(&storage, update.next.as_ref())
    }
}
