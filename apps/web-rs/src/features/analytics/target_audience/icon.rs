//! The line icons of the block.

use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Icon {
    Edit,
    Source,
    Link,
    Copy,
    Delete,
    Expand,
}

pub(super) fn icon(icon: Icon) -> impl IntoView {
    let paths: &[&str] = match icon {
        Icon::Edit => &["M12 20h9", "M16.5 3.5a2.12 2.12 0 0 1 3 3L9 17l-4 1 1-4Z"],
        Icon::Source => &["M13 5h6v6", "m19 5-9 9", "M19 13v6H5V5h6"],
        Icon::Link => &[
            "M10 13a5 5 0 0 0 7 .5l3-3a5 5 0 0 0-7-7l-1.5 1.5",
            "M14 11a5 5 0 0 0-7-.5l-3 3a5 5 0 0 0 7 7L12.5 19",
        ],
        Icon::Copy => &["M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"],
        Icon::Delete => &["M4 7h16", "M10 4h4", "M6 7l1 13h10l1-13", "M10 11v5m4-5v5"],
        Icon::Expand => &["m6 9 6 6 6-6"],
    };
    view! {
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.7"
            stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            {(icon == Icon::Copy).then(|| view! { <rect x="8" y="8" width="12" height="12" rx="2" /> })}
            {paths.iter().map(|d| view! { <path d=*d /> }).collect_view()}
        </svg>
    }
}
