//! Table markup and period labels shared by the Gate 4 analytical blocks.

use guru_contracts::NaiveDate;
use leptos::prelude::*;

use super::format::fmt_date;
use crate::i18n::{Options, t, translate_value};

pub(super) const NOTE: &str = "text-xs text-ink-muted";

pub(super) fn period(start: Option<NaiveDate>, end: Option<NaiveDate>) -> String {
    if start.is_some() || end.is_some() {
        format!("{} — {}", fmt_date(start), fmt_date(end))
    } else {
        "—".to_owned()
    }
}

pub(super) fn analysis_table(
    path: &str,
    columns: &str,
    empty: &str,
    rows: Vec<Vec<AnyView>>,
) -> impl IntoView + use<> {
    let heads = translate_value(&format!("{path}.{columns}"), Options::default());
    let heads = heads.as_array().cloned().unwrap_or_default();
    let columns = heads.len().to_string();
    let body = if rows.is_empty() {
        view! { <tr><td colspan=columns class="px-2 py-1.5 text-ink-muted">{t(&format!("{path}.{empty}"))}</td></tr> }.into_any()
    } else {
        rows.into_iter().map(|row| view! {
            <tr class="border-b border-line last:border-0">
                {row.into_iter().map(|cell| view! { <td class="px-2 py-1.5">{cell}</td> }).collect_view()}
            </tr>
        }).collect_view().into_any()
    };
    view! {
        <div class="overflow-x-auto">
            <table class="w-full text-left text-xs">
                <thead><tr class="border-b border-line text-ink-muted uppercase">
                    {heads.into_iter().map(|head| view! {
                        <th scope="col" class="px-2 py-1.5 font-medium">
                            {head.as_str().unwrap_or_default().to_owned()}
                        </th>
                    }).collect_view()}
                </tr></thead>
                <tbody>{body}</tbody>
            </table>
        </div>
    }
}
