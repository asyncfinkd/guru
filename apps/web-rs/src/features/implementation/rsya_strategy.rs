//! «5. Стратегия» of РСЯ: what to paste into Direct, how it is counted, the volume check and the
//! checks before launch; and «12г. Запрет показов».

use guru_contracts::{
    BlockStatus, GateSlug, RsyaBudgetStatus, RsyaBuild, RsyaField, RsyaLaunch, RsyaPlacementField,
    RsyaSearchMissing, RsyaVolumeMessage, RsyaVolumeTone,
};
use guru_ui::Disclosure;
use leptos::prelude::*;
use leptos_router::components::A;

use super::message::kept;
use super::paid_launch_target::rsya_check;
use super::plan::SMALL;
use super::rsya::{Rsya, tr, tra};
use super::tool_fields::{LABEL, Leave, LeaveField, ToolPill};
use super::tool_numbers::{num, rub};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::traffic::{rsya_goal, ui::gate_path};

const QUIET: &str = "text-ink-muted";
const PLACEMENTS: usize = 1000;

/// A text or a day of the campaign, saved when the user leaves it.
#[component]
pub fn FieldInput(
    rsya: Rsya,
    field: RsyaField,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] placeholder: MaybeProp<String>,
    #[prop(optional)] date: bool,
) -> impl IntoView {
    let kind = if date { "date" } else { "text" };
    view! {
        <LeaveField kind=Leave::Typed(kind, None, None) value placeholder
            on_save=move |value| rsya.field(field, value) />
    }
}

fn tp(key: &str) -> String {
    tr(&format!("panel.{key}"))
}

fn sum(key: &str, value: String) -> String {
    tra(&format!("panel.{key}"), &[("value", value)])
}

const fn budget_tone(status: RsyaBudgetStatus) -> BlockStatus {
    match status {
        RsyaBudgetStatus::Missing => BlockStatus::NotStarted,
        RsyaBudgetStatus::BelowMinimum => BlockStatus::Problem,
        RsyaBudgetStatus::Enough => BlockStatus::Ready,
    }
}

const fn volume_tone(tone: RsyaVolumeTone) -> BlockStatus {
    match tone {
        RsyaVolumeTone::Unconfirmed => BlockStatus::NotStarted,
        RsyaVolumeTone::Low => BlockStatus::Problem,
        RsyaVolumeTone::Medium => BlockStatus::InProgress,
        RsyaVolumeTone::High => BlockStatus::Ready,
    }
}

fn missing(of: &RsyaSearchMissing) -> String {
    use RsyaSearchMissing as M;
    let known = |group: &u32, known: &u32, count: &u32| {
        vec![
            ("group", group.to_string()),
            ("known", known.to_string()),
            ("count", count.to_string()),
        ]
    };
    let (key, args) = match of {
        M::NoGroups => ("no_groups", vec![]),
        M::NoPhrases { group } => ("no_phrases", vec![("group", group.to_string())]),
        M::Budget {
            count,
            group,
            known: of,
        } => ("budget", known(group, of, count)),
        M::Clicks {
            count,
            group,
            known: of,
        } => ("clicks", known(group, of, count)),
        M::ZeroBudget => ("zero_budget", vec![]),
        M::ZeroLeads => ("zero_leads", vec![]),
    };
    tra(&format!("panel.missing.{key}"), &args)
}

fn volume_message(of: &RsyaVolumeMessage) -> String {
    use RsyaVolumeMessage as M;
    let (key, count) = match of {
        M::Unchecked => ("unchecked", None),
        M::NotSeven => ("not_seven", None),
        M::Stale => ("stale", None),
        M::GoalChanged => ("goal_changed", None),
        M::Evidence => ("evidence", None),
        M::Insufficient { count } => ("insufficient", Some(count)),
        M::Confirmed { count } => ("confirmed", Some(count)),
    };
    let args: Vec<_> = count
        .map(|count| ("count", count.to_string()))
        .into_iter()
        .collect();
    tra(&format!("volume.message.{key}"), &args)
}

/// «понедельник», «—» without a day.
fn weekday(day: &str) -> String {
    if day.is_empty() {
        return "—".to_owned();
    }
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"weekday".into(), &"long".into());
    let date = js_sys::Date::new(&format!("{day}T00:00:00").into());
    date.to_locale_date_string("ru-RU", &options).into()
}

#[component]
pub fn Strategy(rsya: Rsya, tool: Memo<RsyaBuild>, start: Signal<String>) -> impl IntoView {
    let panel = Memo::new(move |_| tool.with(|tool| tool.launch.panel.clone()));
    let status = Memo::new(move |_| panel.with(|of| of.budget_status));
    let budget = move || panel.with(|of| rub(of.budget, 0));
    let price = move || panel.with(|of| rub(of.price, 2));
    let counter = move || {
        tool.with(|tool| {
            let of = &tool.launch;
            if of.counter.is_empty() {
                return tp("counterNone");
            }
            let domain = if of.domain.is_empty() {
                "—"
            } else {
                &of.domain
            };
            format!("{domain} · {}", of.counter)
        })
    };
    let goal = Memo::new(move |_| {
        tool.with(|tool| {
            let name = tool.plan.source.goal.as_ref();
            let name = name
                .map(|of| of.name.clone())
                .filter(|name| !name.is_empty());
            let goal = Some(tool.launch.goal.clone()).filter(|goal| !goal.is_empty())?;
            Some(
                name.into_iter()
                    .chain([goal])
                    .collect::<Vec<_>>()
                    .join(" · "),
            )
        })
    });
    let mismatch = Memo::new(move |_| tool.with(|tool| tool.launch.goal_counter_mismatch));
    let href = format!(
        "{}#{}",
        gate_path(rsya.project, GateSlug::TrafficReadiness),
        rsya_goal::HASH
    );
    let href = StoredValue::new(href);
    let goal = move || match goal.get() {
        Some(goal) => goal.into_any(),
        None => view! {
            {move || tp(if mismatch.get() { "goalCounterMismatch" } else { "goalNone" })}
            " "
            <A href=href.get_value() scroll=false attr:class="underline">{tp("goalStep")}</A>
        }
        .into_any(),
    };
    let reasons = move || {
        panel.with(|of| {
            let lines = of.missing.iter().map(|of| view! { <li>{missing(of)}</li> });
            (!of.missing.is_empty()).then(|| {
                view! {
                    <span class=QUIET>{tp("missingTitle")}</span>
                    <ul class="list-disc pl-5 text-ink-muted">{lines.collect_view()}</ul>
                }
            })
        })
    };
    let count = move |key: &'static str, read: fn(&guru_contracts::RsyaDirectPanel) -> String| {
        view! { <span>{move || sum(key, panel.with(read))}</span> }
    };
    let own = Memo::new(move |_| panel.with(|of| !of.has_search));
    let estimate = Memo::new(move |_| tool.with(|tool| tool.launch.expected_cpa.clone()));
    let estimate = move || {
        own.get().then(|| {
            view! {
                <label class=LABEL>
                    <span class=QUIET>{tp("manual")}</span>
                    <FieldInput rsya field=RsyaField::ExpectedCpa value=estimate />
                    <span class=QUIET>{tp("manualHint")}</span>
                </label>
            }
        })
    };
    let checked = move |key: &'static str| {
        Memo::new(move |_| tool.with(|tool| tool.launch.checks.iter().any(|of| of == key)))
    };
    let check = move |key: &'static str| {
        let checked = checked(key);
        let toggle = move |event| {
            let next = event_target_checked(&event);
            // The box shows what is saved until an answer brings another state.
            event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
            rsya.check(key, next);
        };
        view! {
            <label class="flex items-center gap-2">
                <input id=rsya_check(key) type="checkbox" prop:checked=move || checked.get() on:change=toggle />
                <span>{tr(&format!("checks.{key}"))}</span>
            </label>
        }
    };
    let monday = Memo::new(move |_| tool.with(|tool| tool.launch.monday));
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-col gap-1 rounded-lg border border-line px-3 py-2">
                <div class="flex flex-wrap items-center gap-2">
                    <span class="font-medium">{tp("title")}</span>
                    <span class="ml-auto">
                        <ToolPill status=Signal::derive(move || budget_tone(status.get()))
                            label=Signal::derive(move || tp(&format!("budgetStatus.{}", status.get().as_str()))) />
                    </span>
                </div>
                <span>{tp("strategyType")}": "{tp("strategyTypeValue")}</span>
                <span>
                    {tp("strategy")}": "{move || tp(&format!("strategies.{}", panel.with(|of| of.strategy).as_str()))}
                </span>
                <span>{tp("payment")}": "{tp("paymentValue")}</span>
                <span>{tp("budget")}": "{move || sum("budgetValue", budget())}</span>
                <span>{tp("limit")}": "{move || sum("limitValue", price())}</span>
                <span>{tp("counters")}":"" "{counter}</span>
                <span>{tp("goals")}":"" "{goal}</span>
            </div>
            <Disclosure preference="rsya-strategy:RsyaStrategy" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 font-medium">{tp("how")}</summary>
                <div class="flex flex-col gap-1 border-t border-line px-3 py-2">
                    {count("searchBudget", |of| rub(of.search_budget, 0))}
                    {count("monthlyLeads", |of| num(of.monthly_base_leads, 1))}
                    {count("expected", |of| rub(of.expected, 2))}
                    {count("price", |of| rub(of.price, 2))}
                    {count("weekly", |of| rub(of.budget, 0))}
                    {count("expectedTen", |of| rub(of.expected_ten, 0))}
                    {reasons}
                </div>
            </Disclosure>
            {estimate}
            <Volume rsya tool />
            <div class="flex flex-col gap-1">
                <span class="font-medium">{tr("checks.title")}</span>
                {check("goal_green")}
                <label class="flex items-center gap-2">
                    <input type="checkbox" prop:checked=move || monday.get() disabled />
                    <span>{move || tra("checks.monday", &[("day", start.with(|day| weekday(day)))])}</span>
                </label>
                {check("balance_ready")}
            </div>
        </div>
    }
}

#[component]
fn Volume(rsya: Rsya, tool: Memo<RsyaBuild>) -> impl IntoView {
    let tone = Memo::new(move |_| tool.with(|tool| tool.launch.volume.tone));
    let label = move || tr(&format!("volume.tone.{}", tone.get().as_str()));
    type Field = (RsyaField, &'static str, bool, fn(&RsyaLaunch) -> &String);
    let fields: [Field; 4] = [
        (RsyaField::VolumeFrom, "from", true, |of| {
            &of.volume_check.from
        }),
        (RsyaField::VolumeTo, "to", true, |of| &of.volume_check.to),
        (RsyaField::VolumeCount, "count", false, |of| {
            &of.volume_check.count
        }),
        (RsyaField::VolumeEvidence, "evidence", false, |of| {
            &of.volume_check.evidence_url
        }),
    ];
    let fields = fields.map(|(field, label, date, read)| {
        let value = Memo::new(move |_| tool.with(|tool| read(&tool.launch).clone()));
        view! {
            <label class=LABEL>
                <span class=QUIET>{tr(&format!("volume.{label}"))}</span>
                <FieldInput rsya field value date />
            </label>
        }
    });
    let message = move || tool.with(|tool| volume_message(&tool.launch.volume.message));
    view! {
        <Disclosure preference="rsya-strategy:RsyaStrategy:2" class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-3 py-2">
                <span class="font-medium">{move || tra("volume.title", &[("tone", label())])}</span>
                <span class="ml-auto">
                    <ToolPill status=Signal::derive(move || volume_tone(tone.get())) label=Signal::derive(label) />
                </span>
            </summary>
            <div class="grid gap-2 border-t border-line px-3 py-2 sm:grid-cols-2">
                {fields.collect_view()}
                <span class="sm:col-span-2">{message}</span>
            </div>
        </Disclosure>
    }
}

/// «12г. Запрет показов»: the starter list and the project's own places.
#[component]
pub fn Exclusions(rsya: Rsya, launch: Memo<RsyaLaunch>) -> impl IntoView {
    let te = |key: &str| tr(&format!("exclusions.{key}"));
    let copied = RwSignal::new(false);
    let shown = RwSignal::new(false);
    let ids = Memo::new(move |_| {
        launch.with(|of| {
            let ids = of.placements.iter().map(|of| of.placement.id.clone());
            ids.collect::<Vec<_>>()
        })
    });
    let count = move || ids.with(Vec::len).to_string();
    let starter = move || {
        let starter = launch.with(|of| of.starter_placements.len().to_string());
        tra(
            "exclusions.starter",
            &[("count", starter), ("own", count())],
        )
    };
    let copy = move |_| {
        let text = launch.with_untracked(|of| of.exclusions_copy.clone());
        leptos::task::spawn_local(async move {
            let done = write_clipboard(&text).await;
            copied.try_set(done);
        });
    };
    let places = move || {
        shown.get().then(|| {
            let places = move || launch.with(|of| of.starter_placements.join(", "));
            view! { <p class="break-all text-ink-muted">{places}</p> }
        })
    };
    let row = move |id: String| {
        let id = StoredValue::new(id);
        let place = kept(move || {
            launch.with(|of| {
                let mut places = of.placements.iter();
                id.with_value(|id| places.find(|of| of.placement.id == *id).cloned())
            })
        });
        let field = move |field: RsyaPlacementField| {
            let value = Memo::new(move |_| {
                place.with(|of| match field {
                    RsyaPlacementField::Placement => of.placement.placement.clone(),
                    RsyaPlacementField::Reason => of.placement.reason.clone(),
                })
            });
            view! {
                <LeaveField kind=Leave::Plain value placeholder=te(field.as_str())
                    on_save=move |value| rsya.edit_placement(id.get_value(), field, value) />
            }
        };
        let twice = Memo::new(move |_| place.with(|of| of.duplicate));
        let twice = move || {
            twice.get().map(|of| {
                view! { <span class=QUIET>{te(&format!("duplicate.{}", of.as_str()))}</span> }
            })
        };
        view! {
            <div class="flex flex-col gap-1">
                <div class="grid items-center gap-2 sm:grid-cols-[1fr_1fr_auto]">
                    {field(RsyaPlacementField::Placement)}
                    {field(RsyaPlacementField::Reason)}
                    <button type="button" class=SMALL aria-label=te("remove")
                        on:click=move |_| rsya.remove_placement(id.get_value())>
                        "×"
                    </button>
                </div>
                {twice}
            </div>
        }
    };
    let more = move || {
        ids.with(|ids| ids.len() < PLACEMENTS).then(|| {
            view! {
                <button type="button" class=format!("{SMALL} self-start") on:click=move |_| rsya.add_placement()>
                    {te("add")}
                </button>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-2">
            <div class="flex flex-wrap items-center gap-2">
                <span>{starter}</span>
                <button type="button" class=SMALL on:click=copy>
                    {move || te(if copied.get() { "copied" } else { "copy" })}
                </button>
                <button type="button" class="text-accent underline"
                    on:click=move |_| shown.update(|shown| *shown = !*shown)>
                    {te("showStarter")}
                </button>
            </div>
            {places}
            <span class="font-medium">{move || tra("exclusions.own", &[("count", count())])}</span>
            {move || ids.with(Vec::is_empty).then(|| view! { <span class=QUIET>{te("empty")}</span> })}
            <For each=move || ids.get() key=String::clone children=row />
            {more}
        </div>
    }
}
