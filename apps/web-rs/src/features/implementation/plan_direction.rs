//! One direction of the plan: the table of its formats and activities, and the
//! planned activities. Port of `content-plan-direction.tsx`.

use std::collections::BTreeMap;

use guru_contracts::{
    ContentPlan, PlanActivityInput, PlanDirectionView, PlanRow, PlanRowView, PlanTopic,
    PlanVolumeLine,
};
use leptos::leptos_dom::helpers::request_animation_frame;
use leptos::prelude::*;

use super::message::kept;
use super::plan::{Plan, SMALL, plan_anchor, tp, tpa};
use super::plan_activity::PlanActivityCard;
use super::plan_model::{lists_platforms, planned};
use super::reveal::{reveal_activity, show_materials};
use super::tools::Tools;

pub(super) const PRESSED: &str = "rounded-lg border border-line px-2.5 py-1 text-xs font-medium hover:bg-canvas disabled:cursor-not-allowed disabled:opacity-50 aria-pressed:border-brand aria-pressed:bg-brand-soft aria-pressed:text-brand";
const CELL: &str = "border-t border-line px-2 py-2 align-top";
const COLUMNS: [&str; 8] = [
    "task",
    "format",
    "topics",
    "message",
    "action",
    "volume",
    "ideas",
    "platforms",
];

/// The topics picked in the rows of a direction; a view choice, not saved.
type Picked = RwSignal<BTreeMap<&'static str, PlanTopic>>;

/// The names of the platforms in the row's own order.
pub(super) fn platform_names(row: &PlanRowView) -> String {
    let names = row.platforms.iter();
    names
        .map(|platform| tp(&format!("platforms.{}", platform.as_str())))
        .collect::<Vec<_>>()
        .join(" · ")
}

#[component]
pub(super) fn PlanDirection(
    plan: Plan,
    tools: Tools,
    data: Memo<ContentPlan>,
    direction: Memo<PlanDirectionView>,
) -> impl IntoView {
    let anchor = plan_anchor(plan.scope);
    let stage = direction.with_untracked(|direction| direction.direction);
    let title = tp(&format!("directions.{}", stage.as_str()));
    let picked: Picked = RwSignal::new(BTreeMap::new());
    let rows = Memo::new(move |_| {
        direction.with(|d| d.rows.iter().map(|row| row.row).collect::<Vec<_>>())
    });
    let activities = Memo::new(move |_| {
        direction.with(|d| d.activities.iter().map(|a| a.id).collect::<Vec<_>>())
    });
    let any_card = Memo::new(move |_| direction.with(|d| d.activities.iter().any(|a| a.visible)));
    let message = Memo::new(move |_| {
        direction.with(|d| d.message.clone().filter(|message| !message.is_empty()))
    });
    let creative = Memo::new(move |_| data.with(|data| data.creative_id));
    let heads = COLUMNS.map(|column| {
        view! { <th class="px-2 py-2 font-medium">{tp(&format!("columns.{column}"))}</th> }
    });
    let to_stage = {
        let label = tpa("stageLinkLabel", &[("direction", &title)]);
        let href = format!("#{anchor}-message-{}", stage.as_str());
        move || {
            message.with(Option::is_none).then(|| view! {
                <a href=href.clone() aria-label=label.clone() class="self-start text-brand underline">{tp("stageLink")}</a>
            })
        }
    };
    view! {
        <section hidden=move || direction.with(|d| !d.visible) class="flex flex-col gap-3"
            data-plan-direction=stage.as_str()>
            <h4 class="font-semibold">{title.clone()}</h4>
            <div class="overflow-x-auto">
                <table class="w-full min-w-[60rem] text-left text-xs">
                    <thead>
                        <tr class="text-ink-muted uppercase">{heads.into_iter().collect_view()}</tr>
                    </thead>
                    <tbody>
                        <For each=move || rows.get() key=|row| *row let:of>
                            <PlanTableRow plan message picked creative=Signal::derive(move || creative.get().is_some())
                                row=kept(move || {
                                    direction.with(|d| d.rows.iter().find(|row| row.row == of).cloned())
                                }) />
                        </For>
                    </tbody>
                </table>
            </div>
            <div class="flex flex-col gap-2" role="group" aria-label=tpa("ideasGroup", &[("direction", &title)])>
                <h5 class="font-medium">{tp("ideas")}</h5>
                <For each=move || activities.get() key=|id| *id let:id>
                    <PlanActivityCard plan tools creative direction
                        docked=Memo::new(move |_| data.with(|data| data.docks.iter().any(|dock| dock.activity == id)))
                        activity=kept(move || {
                            direction.with(|d| d.activities.iter().find(|a| a.id == id).cloned())
                        }) />
                </For>
                {move || (!any_card.get()).then(|| view! { <p class="text-ink-muted">{tp("noIdeas")}</p> })}
            </div>
            {to_stage}
        </section>
    }
}

fn volume(line: &PlanVolumeLine) -> String {
    tpa(
        &format!("volume.{}", line.text.as_str()),
        &[("n", &line.n.to_string())],
    )
}

#[component]
fn PlanTableRow(
    plan: Plan,
    row: Memo<PlanRowView>,
    message: Memo<Option<String>>,
    picked: Picked,
    /// The plan has an approved creative.
    creative: Signal<bool>,
) -> impl IntoView {
    let of: PlanRow = row.with_untracked(|row| row.row);
    let key = of.as_str();
    let name = format!("rows.{key}");
    let topic = Memo::new(move |_| picked.with(|picked| picked.get(key).copied()));
    let base = Memo::new(move |_| row.with(|row| row.base));
    let kind = Memo::new(move |_| row.with(|row| row.kind));
    let topics = Memo::new(move |_| {
        row.with(|row| {
            let topics = row.topics.iter();
            topics
                .map(|item| (item.topic, item.activity.is_some()))
                .collect::<Vec<_>>()
        })
    });
    let topic_names =
        move || topics.with(|topics| topics.iter().map(|item| item.0).collect::<Vec<_>>());
    let pick = move |topic: PlanTopic| {
        picked.update(|picked| {
            if picked.get(key) == Some(&topic) {
                picked.remove(key);
            } else {
                picked.insert(key, topic);
            }
        });
    };
    let topic_button = move |topic_of: PlanTopic| {
        let used = Memo::new(move |_| topics.with(|topics| topics.contains(&(topic_of, true))));
        view! {
            <button type="button" class=PRESSED aria-pressed=move || (topic.get() == Some(topic_of)).to_string()
                on:click=move |_| pick(topic_of)>
                {tp(&format!("topics.{}", topic_of.as_str()))}
                {move || used.get().then(|| view! { <span aria-label=tp("topicUsed")>" ✓"</span> })}
            </button>
        }
    };
    let platforms = {
        let own = format!("{name}.platforms");
        move || {
            row.with(|row| {
                if !lists_platforms(row) {
                    return tp(&own);
                }
                let names = platform_names(row);
                if names.is_empty() {
                    "—".into()
                } else {
                    names
                }
            })
        }
    };
    view! {
        <tr hidden=move || row.with(|row| !row.visible) data-plan-row=key>
            <td class=CELL>{tp(&format!("{name}.task"))}</td>
            <td class=CELL>
                <span class="flex flex-col gap-0.5">
                    <span>{tp(&format!("{name}.label"))}</span>
                    <small class=move || if base.get() { "font-medium text-brand" } else { "text-ink-muted" }>
                        {move || tp(if base.get() { "level.base" } else { "level.extra" })}
                    </small>
                    {move || kind.get().map(|kind| view! {
                        <small class="text-ink-muted">{tp(&format!("kinds.{}", kind.as_str()))}</small>
                    })}
                </span>
            </td>
            <td class=CELL>
                <span class="flex flex-wrap gap-1">
                    <For each=topic_names key=|topic| *topic children=topic_button />
                </span>
            </td>
            <td class=CELL>
                <span class=move || if message.with(Option::is_some) { "" } else { "text-ink-muted" }>
                    {move || message.get().unwrap_or_else(|| tp("noMessage"))}
                </span>
            </td>
            <td class=CELL><RowAction plan row topic message creative /></td>
            <td class=CELL>
                <span class="flex flex-col">
                    <b>{move || row.with(|row| volume(&row.volume))}</b>
                    <small class="text-ink-muted">{move || row.with(|row| volume(&row.note))}</small>
                </span>
            </td>
            <td class=CELL>{move || row.with(|row| row.count.to_string())}</td>
            <td class=CELL>{platforms}</td>
        </tr>
    }
}

#[component]
fn RowAction(
    plan: Plan,
    row: Memo<PlanRowView>,
    topic: Memo<Option<PlanTopic>>,
    message: Memo<Option<String>>,
    creative: Signal<bool>,
) -> impl IntoView {
    let scope = plan.scope;
    let kind = Memo::new(move |_| row.with(|row| row.kind));
    let existing = Memo::new(move |_| row.with(|row| planned(row, topic.get())));
    let run = move |_| {
        let Some(topic) = topic.get_untracked() else {
            return;
        };
        if let Some(id) = existing.get_untracked() {
            reveal_activity(&id.to_string());
            return;
        }
        let body = PlanActivityInput {
            row: row.with_untracked(|row| row.row),
            topic,
        };
        plan.send(
            plan.add,
            async move |api| match scope.product {
                Some(product) => {
                    api.add_product_plan_activity(scope.project, product, &body)
                        .await
                }
                None => api.add_plan_activity(scope.project, &body).await,
            },
            |created| {
                request_animation_frame(move || {
                    reveal_activity(&created.id.to_string());
                });
            },
        );
    };
    let disabled = move || {
        topic.get().is_none()
            || (existing.get().is_none() && (!creative.get() || message.with(Option::is_none)))
            || plan.add.pending.get()
    };
    move || {
        let Some(kind) = kind.get() else {
            return view! {
                <button type="button" class=SMALL disabled=move || !creative.get()
                    on:click=move |_| show_materials(plan_anchor(scope))>{tp("makeIdea")}</button>
            }
            .into_any();
        };
        let paid = kind == guru_contracts::PlanActivityKind::Paid;
        view! {
            <span class="flex flex-col items-start gap-1">
                <button type="button" class=SMALL disabled=disabled on:click=run>
                    {move || tp(if existing.get().is_some() { "openActivity" } else { "planAction" })}
                </button>
                {paid.then(|| view! { <small class="text-ink-muted">{tp("paidDraft")}</small> })}
            </span>
        }
        .into_any()
    }
}
