//! The campaign registry and its four scope filters.

use guru_contracts::{EvalRegistryRow, Uuid};
use leptos::leptos_dom::helpers::event_target_value;
use leptos::prelude::*;

use super::analysis_blocks::Data;
use super::analysis_table::{NOTE, analysis_table, period};
use super::format::fmt_date_time;
use super::registry_landings::RegistryLandings;
use crate::i18n::{t, ta};

const PATH: &str = "evaluation.blocks.registry";
const SELECT: &str = "rounded-md border border-line bg-surface px-2 py-1.5 text-sm";
type Filter = (&'static str, fn(&EvalRegistryRow) -> String);
const FILTERS: [Filter; 4] = [
    ("campaign", |row| row.external_id.clone()),
    ("period", |row| period(row.period_start, row.period_end)),
    ("type", |row| row.campaign_type.clone()),
    ("platform", |row| {
        row.tool
            .map_or(String::new(), |tool| tool.as_str().to_owned())
    }),
];

fn display(value: &str) -> &str {
    if value.is_empty() { "—" } else { value }
}

#[component]
pub fn RegistryBody(project: Uuid, data: Data) -> impl IntoView {
    let rows = Memo::new(move |_| {
        data.with(|data| {
            data.iter()
                .flat_map(|data| &data.registry)
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let filters = RwSignal::new(std::array::from_fn::<_, 4, _>(|_| String::new()));
    let show = move || {
        rows.with(|rows| {
            filters.with(|filters| {
                rows.iter()
                    .filter(|row| {
                        FILTERS
                            .iter()
                            .zip(filters)
                            .all(|((_, field), filter)| filter.is_empty() || field(row) == *filter)
                    })
                    .map(|row| table_row(project, row))
                    .collect()
            })
        })
    };
    view! {
        <section class="flex flex-col gap-2 rounded-md border border-line px-3 py-2">
            <div class="grid gap-2 sm:grid-cols-4">
                {FILTERS.into_iter().enumerate().map(|(index, (name, field))| view! {
                    <label class="flex flex-col gap-1 text-xs font-medium">
                        {t(&format!("{PATH}.filters.{name}"))}
                        <select class=SELECT on:change=move |event| {
                            filters.update(|filters| filters[index] = event_target_value(&event));
                        } prop:value=move || filters.with(|filters| filters[index].clone())>
                            <option value="">{t(&format!("{PATH}.all.{name}"))}</option>
                            {move || rows.with(|rows| {
                                let mut seen = std::collections::HashSet::new();
                                rows.iter().filter_map(|row| {
                                    let value = field(row);
                                    if value.is_empty() || value == "—" || !seen.insert(value.clone()) {
                                        return None;
                                    }
                                    let label = match name {
                                        "campaign" => row.name.clone(),
                                        "platform" => t(&format!("evaluation.tools.{value}.label")),
                                        _ => value.clone(),
                                    };
                                    Some(view! { <option value=value>{label}</option> })
                                }).collect_view()
                            })}
                        </select>
                    </label>
                }).collect_view()}
            </div>
            <button type="button" disabled=move || filters.with(|filters| filters.iter().all(String::is_empty))
                on:click=move |_| filters.update(|filters| filters.iter_mut().for_each(String::clear))
                class="self-start rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50">
                {t(&format!("{PATH}.reset"))}
            </button>
        </section>
        <p class=NOTE>{t(&format!("{PATH}.note"))}</p>
        {move || analysis_table(PATH, "columns", "empty", show())}
    }
}

fn table_row(project: Uuid, row: &EvalRegistryRow) -> Vec<AnyView> {
    let name = display(&row.name).to_owned();
    let id = ta(&format!("{PATH}.ids"), &[("id", &row.external_id)]);
    let account = (!row.account_id.is_empty()).then(|| {
        ta(
            &format!("{PATH}.landings.account"),
            &[("account", &row.account_id)],
        )
    });
    let registered = row.clone();
    let campaign = view! {
        <span class="flex flex-col">
            {name}
            <small class="text-ink-muted">{id}</small>
            {account.map(|account| view! { <small class="text-ink-muted">{account}</small> })}
            <RegistryLandings project campaign=registered />
        </span>
    }
    .into_any();
    let counts = ta(
        &format!("{PATH}.counts"),
        &[
            ("groups", &row.groups.to_string()),
            ("ads", &row.ads.to_string()),
            ("phrases", &row.phrases.to_string()),
            ("landings", &row.landings.to_string()),
        ],
    );
    let text = [
        row.tool.map_or_else(
            || "—".to_owned(),
            |tool| t(&format!("evaluation.tools.{}.label", tool.as_str())),
        ),
        display(&row.campaign_type).to_owned(),
        display(&row.conversion_definition).to_owned(),
        row.status.map_or_else(
            || "—".to_owned(),
            |status| t(&format!("{PATH}.statuses.{}", status.as_str())),
        ),
        counts,
        display(&row.regions.join(", ")).to_owned(),
        row.last_import_at
            .as_ref()
            .map_or_else(|| "—".to_owned(), fmt_date_time),
        "—".to_owned(),
        display(&row.source).to_owned(),
    ];
    std::iter::once(campaign)
        .chain(text.into_iter().map(|value| value.into_any()))
        .collect()
}
