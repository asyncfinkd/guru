//! Which journal sections are open, per project: closed by default and
//! remembered. «+ Новая задача» of the sidebar opens «Новые» from any page.
//! Port of `journal-open.ts`.

use guru_contracts::JournalSection;
use leptos::prelude::*;

thread_local! {
    static CHANGED: ArcTrigger = ArcTrigger::new();
}

/// The stored list: sorted, comma-separated.
fn open_sections_with(raw: &str, section: JournalSection, open: bool) -> String {
    let mut sections = raw
        .split(',')
        .filter(|value| !value.is_empty() && *value != section.as_str())
        .collect::<Vec<_>>();
    if open {
        sections.push(section.as_str());
    }
    sections.sort_unstable();
    sections.dedup();
    sections.join(",")
}

#[cfg(target_arch = "wasm32")]
fn storage_key(identity: &str) -> String {
    format!("guru.journal.open.{identity}")
}

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn read(identity: &str) -> String {
    storage()
        .and_then(|storage| storage.get_item(&storage_key(identity)).ok().flatten())
        .unwrap_or_default()
}
#[cfg(not(target_arch = "wasm32"))]
fn read(_identity: &str) -> String {
    String::new()
}

#[cfg(target_arch = "wasm32")]
fn write(identity: &str, sections: &str) {
    if let Some(storage) = storage() {
        let _ = storage.set_item(&storage_key(identity), sections);
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn write(_identity: &str, _sections: &str) {}

/// Follows every change of the list.
#[cfg(target_arch = "wasm32")]
pub fn section_open(identity: &str, section: JournalSection) -> bool {
    CHANGED.with(ArcTrigger::track);
    read(identity)
        .split(',')
        .any(|value| value == section.as_str())
}

pub fn set_section_open(identity: &str, section: JournalSection, open: bool) {
    write(
        identity,
        &open_sections_with(&read(identity), section, open),
    );
    CHANGED.with(ArcTrigger::notify);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_sections_stay_sorted_and_unique() {
        let new = JournalSection::New;
        assert_eq!(open_sections_with("", new, true), "new");
        assert_eq!(open_sections_with("work,done", new, true), "done,new,work");
        assert_eq!(open_sections_with("new", new, true), "new");
        assert_eq!(open_sections_with("done,new,work", new, false), "done,work");
        assert_eq!(open_sections_with("new", new, false), "");
    }
}
