//! «2 Запуск» of Search: the campaign, group and ad levels of the manual launch checklist.

use std::collections::HashSet;

use guru_contracts::{CompanyLaunchPlacement, SearchBuild, SearchLaunch, SearchScenarioKey};
use leptos::prelude::*;
use serde_json::Value;

use super::direct_status::{DirectScope, GalleryPlacements};
use super::direct_strategy::StrategySummary;
use super::paid_launch_target::search_point;
use super::plan::SMALL;
use super::search::Search;
use super::search_launch_group::LaunchGroup;
use super::tool_fields::INPUT;
use super::tool_numbers::{num, rub};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::starting_point::company::ta;
use crate::forms::blur::on_leave;
use crate::i18n::{Options, t, translate, translate_value};
use crate::queries::DirectStatusOwner;

const K: &str = "implementation.paidTools.launch";
const QUIET: &str = "text-ink-muted";

pub fn tl(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tla<const N: usize>(key: &str, args: [(&str, String); N]) -> String {
    let args = args.each_ref().map(|(name, value)| (*name, value.as_str()));
    ta(&format!("{K}.{key}"), &args)
}

pub fn counted(key: &str, count: u32) -> String {
    translate(
        &format!("{K}.{key}"),
        Options {
            count: Some(f64::from(count)),
            ..Default::default()
        },
    )
}

fn list(key: &str) -> Value {
    translate_value(&format!("{K}.{key}"), Options::default())
}

/// The title of each point with the lines under it.
pub fn points(key: &str) -> Vec<Vec<String>> {
    serde_json::from_value(list(key)).unwrap_or_default()
}

pub fn texts(key: &str) -> Vec<String> {
    serde_json::from_value(list(key)).unwrap_or_default()
}

/// The ticked points and what a click on one does.
#[derive(Clone, Copy)]
pub struct Checks {
    ticked: Memo<HashSet<String>>,
    set: Callback<(String, bool)>,
}

/// One point: a checkbox, the title, its lines and any extra content.
#[component]
pub fn Point(
    number: usize,
    key: String,
    lines: Vec<String>,
    checks: Checks,
    #[prop(optional_no_strip)] after: Option<AnyView>,
) -> impl IntoView {
    let mut lines = lines.into_iter();
    let title = lines.next().unwrap_or_default();
    let rest = lines.map(|line| view! { <span class=QUIET>{line}</span> });
    let rest = rest.collect_view();
    let id = search_point(&key);
    let key = StoredValue::new(key);
    let checked = Memo::new(move |_| {
        checks
            .ticked
            .with(|of| key.with_value(|key| of.contains(key)))
    });
    let toggle = move |event| {
        let next = event_target_checked(&event);
        // The box shows what is saved until an answer brings another state.
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
        checks.set.run((key.get_value(), next));
    };
    view! {
        <li id=id class="flex gap-2">
            <input type="checkbox" aria-label=title.clone() prop:checked=move || checked.get()
                on:change=toggle class="mt-0.5" />
            <div class="flex flex-col gap-0.5">
                <span class="font-medium">{number}" "{title}</span>
                {rest}
                {after}
            </div>
        </li>
    }
}

#[component]
fn Copied(#[prop(into)] value: Signal<String>, label: String) -> impl IntoView {
    let copy = move |_| {
        let value = value.get_untracked();
        leptos::task::spawn_local(async move {
            write_clipboard(&value).await;
        });
    };
    view! {
        <span class="flex items-center gap-2">
            <input readonly prop:value=move || value.get() aria-label=label class=INPUT />
            <button type="button" class=SMALL on:click=copy>{tl("copy")}</button>
        </span>
    }
}

/// The campaigns in Direct of this product's page.
pub fn launch_scope(search: Search, data: Memo<SearchBuild>) -> DirectScope {
    let page = Memo::new(move |_| data.with(|data| data.launch.landing_url.clone()));
    DirectScope {
        project: search.project,
        placement: CompanyLaunchPlacement::Search,
        owner: DirectStatusOwner::Product(search.product),
        page: Signal::derive(move || (None, Some(page.get()))),
    }
}

#[component]
pub fn SearchLaunchStep(search: Search, data: Memo<SearchBuild>) -> impl IntoView {
    let launch = Memo::new(move |_| data.with(|data| data.launch.clone()));
    let scope = launch_scope(search, data);
    let checks = Checks {
        ticked: Memo::new(move |_| launch.with(|of| of.checks.iter().cloned().collect())),
        set: Callback::new(move |(key, checked)| search.check(key, checked)),
    };
    let budget = move || {
        let budget = data.with(|data| data.metrics.budget);
        let value = budget.map_or_else(|| tl("noData"), |sum| rub(Some(sum), 0));
        tla("budget", [("value", value)])
    };
    let ready = move |key: &'static str, count: fn(&SearchBuild) -> u32| {
        move || {
            let (ready, total) = data.with(|data| (count(data), data.summary.groups));
            tla(
                key,
                [("ready", ready.to_string()), ("total", total.to_string())],
            )
        }
    };
    let campaign = points("campaignItems");
    let campaign = campaign.into_iter().enumerate().map(|(index, mut lines)| {
        let after = match index + 1 {
            1 => {
                let name = Memo::new(move |_| launch.with(|of| of.campaign_name.clone()));
                let label = lines.first().cloned().unwrap_or_default();
                let copied = view! {
                    <span class="flex flex-col gap-1">
                        <span>{tl("suggested")}</span>
                        <Copied value=name label />
                    </span>
                };
                Some(copied.into_any())
            }
            3 => Some(view! { <GalleryPlacements scope /> }.into_any()),
            4 => {
                let lines = lines.split_off(1);
                let strategy = view! {
                    <StrategySummary scope><Recommendation data lines /></StrategySummary>
                };
                Some(strategy.into_any())
            }
            7 => Some(view! { <Address search launch /> }.into_any()),
            _ => None,
        };
        let key = format!("campaign:{}", index + 1);
        view! { <Point number=index + 1 key lines checks after /> }
    });
    let counts = move || {
        launch.with(|of| {
            tla(
                "groupCounts",
                [
                    ("total", of.groups_total.to_string()),
                    ("fixed", of.groups_fixed.to_string()),
                    ("editing", of.groups_editing.to_string()),
                ],
            )
        })
    };
    let duplicates = move || counted("duplicates", launch.with(|of| of.fixed_duplicates));
    let about = move || {
        launch.with(|of| {
            tl(if of.groups_total == 0 {
                "dupNoGroups"
            } else if of.groups_fixed == 0 {
                "dupNoFixed"
            } else if of.fixed_duplicates == 0 {
                "dupNone"
            } else {
                "dupSome"
            })
        })
    };
    let groups = Memo::new(move |_| {
        launch.with(|of| of.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    let empty = move || {
        let none = groups.with(Vec::is_empty);
        none.then(|| view! { <p class=QUIET>{tl("noGroups")}</p> })
    };
    view! {
        <div class="flex flex-col gap-4 text-xs">
            <div class="flex flex-col gap-0.5">
                <span>{budget}</span>
                <span>{ready("adsReady", |data| data.summary.ads_ready)}</span>
                <span>{ready("calloutsReady", |data| data.summary.callouts_ready)}</span>
            </div>
            <section class="flex flex-col gap-2">
                <h6 class="text-sm font-semibold">{tl("campaignLevel")}</h6>
                <ol class="flex flex-col gap-3">{campaign.collect_view()}</ol>
            </section>
            <section id="product-search-launch-groups" class="flex flex-col gap-2">
                <h6 class="text-sm font-semibold">{tl("groupLevel")}</h6>
                <p>{counts}</p>
                <p id="product-search-launch-duplicates">{duplicates}" "<small class=QUIET>{about}</small></p>
                {empty}
                <For each=move || groups.get() key=|id| *id let:id>
                    <LaunchGroup search data launch checks id />
                </For>
            </section>
        </div>
    }
}

/// «Рекомендация GURU»: the lines of the strategy with the sums of the forecast.
#[component]
fn Recommendation(data: Memo<SearchBuild>, lines: Vec<String>) -> impl IntoView {
    let base = Memo::new(move |_| {
        data.with(|data| {
            let mut scenarios = data.metrics.scenarios.iter();
            scenarios
                .find(|of| of.scenario == SearchScenarioKey::Base)
                .and_then(|of| of.weekly)
        })
    });
    let weekly = move || match base.get() {
        None => tl("noData"),
        leads => num(leads, 1),
    };
    let reached = move || {
        if base.get().is_none() {
            return tl("noData");
        }
        let ready = data.with(|data| data.launch.count.weekly_ready);
        let key = if ready {
            "weeklyReached"
        } else {
            "weeklyMissed"
        };
        tla(key, [("value", weekly())])
    };
    let line = move |line: String| match line.as_str() {
        "@weeklyBudget" => (move || {
            let sum = data.with(|data| data.launch.weekly_budget);
            let value = sum.map_or_else(|| tl("noData"), |sum| rub(Some(sum), 2));
            tla("weeklyBudget", [("value", value)])
        })
        .into_any(),
        "@targetCpa" => {
            let value = move || {
                let cpa = data.with(|data| data.launch.target_cpa.target_cpa);
                cpa.map_or_else(|| tl("targetCpaMissing"), |cpa| rub(Some(cpa), 2))
            };
            view! {
                <span class="flex flex-col gap-1">
                    {tl("suggested")}
                    <input aria-label=tl("suggested") readonly class=INPUT prop:value=value />
                </span>
            }
            .into_any()
        }
        _ => line.into_any(),
    };
    let lines = lines
        .into_iter()
        .map(|text| view! { <div class=QUIET>{line(text)}</div> });
    view! {
        {lines.collect_view()}
        <p class="rounded-lg bg-canvas px-2 py-1">
            {move || tla("weeklyLeads", [("value", weekly())])}
            " "
            <small class=QUIET>{reached}</small>
        </p>
    }
}

/// «ПАРАМЕТРЫ URL»: the page, the UTM template and the address they make.
#[component]
fn Address(search: Search, launch: Memo<SearchLaunch>) -> impl IntoView {
    let read = move |of: fn(&SearchLaunch) -> &String| {
        Memo::new(move |_| launch.with(|launch| of(launch).clone()))
    };
    let landing = read(|of| &of.landing_url);
    let template = read(|of| &of.utm_template);
    let recommended = read(|of| &of.recommended_utm);
    let address = read(|of| &of.final_url);
    // What was typed stays also when the saved template differs.
    let utm = RwSignal::new(template.get_untracked());
    let leave = move |event| {
        on_leave(&event, move |typed| {
            if typed != template.get_untracked() {
                search.field(guru_contracts::SearchField::UtmTemplate, typed);
            }
        });
    };
    let blank = Memo::new(move |_| template.with(|utm| utm.trim().is_empty()));
    let result = move || {
        if blank.get() {
            view! {
                <span class="flex flex-col gap-1">
                    <span>{tl("utmEmpty")}</span>
                    <Copied value=recommended label=tl("utm") />
                </span>
            }
            .into_any()
        } else {
            view! { <Copied value=address label=tl("finalUrl") /> }.into_any()
        }
    };
    view! {
        <div class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2">
            <span class=QUIET>{tl("landing")}</span>
            <input readonly prop:value=move || landing.get() placeholder=tl("landingEmpty") class=INPUT />
            <label class="flex flex-col gap-0.5">
                <span class=QUIET>{tl("utm")}</span>
                <textarea rows="2" prop:value=move || utm.get() placeholder=move || recommended.get() class=INPUT
                    on:input=move |event| utm.set(event_target_value(&event)) on:blur=leave></textarea>
            </label>
            <span class=QUIET>{tl("finalUrl")}</span>
            {result}
        </div>
    }
}
