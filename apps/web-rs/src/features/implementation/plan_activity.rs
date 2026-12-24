//! A planned activity. Port of `content-plan-activity.tsx`.

use guru_contracts::{
    ActivityCreativeInput, PlanActivityDateInput, PlanActivityKind, PlanActivityView,
    PlanDirectionView, PlanRow, PlanToolDockInput, Uuid,
};
use guru_ui::{Disclosure, confirm};
use leptos::prelude::*;

use super::plan::{FIELD, Plan, SMALL, tp, tpa};
use super::plan_direction::platform_names;
use super::tools::{ToolGroup, Tools};
use crate::i18n::t;

#[component]
pub(super) fn PlanActivityCard(
    plan: Plan,
    tools: Tools,
    activity: Memo<PlanActivityView>,
    direction: Memo<PlanDirectionView>,
    /// The approved creative of the plan.
    creative: Memo<Option<Uuid>>,
    docked: Memo<bool>,
) -> impl IntoView {
    let scope = plan.scope;
    let first = activity.get_untracked();
    let (id, of) = (first.id, first.row);
    let name = format!("rows.{}", of.as_str());
    let label = tp(&format!("{name}.label"));
    let topic = tp(&format!("topics.{}", first.topic.as_str()));
    let number = Memo::new(move |_| activity.with(|a| a.number.to_string()));
    let meta = {
        let key = if scope.product.is_some() {
            "ideaMetaProduct"
        } else {
            "ideaMeta"
        };
        let (label, topic) = (label.clone(), topic.clone());
        move || {
            tpa(
                key,
                &[("n", &number.get()), ("label", &label), ("topic", &topic)],
            )
        }
    };
    let remove = move |event: leptos::ev::MouseEvent| {
        event.prevent_default();
        if !confirm(&tp("deleteConfirm")) {
            return;
        }
        plan.send(
            plan.remove,
            async move |api| match scope.product {
                Some(product) => {
                    api.delete_product_plan_activity(scope.project, product, id)
                        .await
                }
                None => api.delete_plan_activity(scope.project, id).await,
            },
            |()| {},
        );
    };
    let set_date = move |event| {
        let body = PlanActivityDateInput {
            scheduled_date: event_target_value(&event).parse().ok(),
        };
        plan.send(
            plan.date,
            async move |api| match scope.product {
                Some(product) => {
                    api.set_product_plan_activity_date(scope.project, product, id, &body)
                        .await
                }
                None => api.set_plan_activity_date(scope.project, id, &body).await,
            },
            |()| {},
        );
    };
    let bind = move |creative_id: Uuid| {
        let body = ActivityCreativeInput { creative_id };
        plan.send(
            plan.bind,
            async move |api| match scope.product {
                Some(product) => {
                    api.bind_product_activity_creative(scope.project, product, id, &body)
                        .await
                }
                None => {
                    api.bind_company_activity_creative(scope.project, id, &body)
                        .await
                }
            },
            |()| {},
        );
    };
    let day = Memo::new(move |_| activity.with(|a| a.scheduled_date));
    let stale = Memo::new(move |_| activity.with(|a| a.creative_stale));
    // Another creative than the approved one, which can take its place.
    let newer = Memo::new(move |_| {
        creative
            .get()
            .filter(|id| activity.with(|a| a.creative_id != Some(*id)))
    });
    let platforms = {
        let own = tp(&format!("{name}.platforms"));
        move || {
            if of != PlanRow::PaidReach {
                return own.clone();
            }
            direction.with(|d| {
                let row = d.rows.iter().find(|row| row.row == of);
                row.map(platform_names).unwrap_or_default()
            })
        }
    };
    let status = move || {
        tp(if activity.with(|a| a.planned) {
            "status.planned"
        } else {
            "status.draft"
        })
    };
    let paid = (first.kind == Some(PlanActivityKind::Paid)).then(|| {
        view! {
            <p class="text-ink-muted">{tp("paidNote")}</p>
            <label class="flex flex-col gap-1 self-start">
                <span class="text-xs text-ink-muted">{tp("source")}</span>
                <select class=FIELD disabled=true><option value="">{tp("noSource")}</option></select>
            </label>
        }
    });
    // The tool group of the activity; a product's plan docks none.
    let group = Memo::new(move |_| {
        activity
            .with(|a| a.tool)
            .filter(|group| scope.product.is_none() && tools.has(*group))
    });
    let dock = move |group| {
        let body = PlanToolDockInput {
            activity: (!docked.get_untracked()).then_some(id),
            group,
        };
        plan.send(
            plan.dock,
            async move |api| api.set_plan_tool_dock(scope.project, &body).await,
            |()| {},
        );
    };
    view! {
        <div hidden=move || activity.with(|a| !a.visible) class="flex flex-col gap-2"
            data-plan-activity=id.to_string()>
            <Disclosure preference=format!("activity:{id}") class_name="rounded-lg border border-line">
                <summary class="flex cursor-pointer flex-wrap items-start gap-2 px-4 py-3">
                    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <strong>{move || tpa("ideaTitle", &[("n", &number.get())])}</strong>
                        <span class="text-xs text-ink-muted">{meta}</span>
                        <span class="text-xs">
                            "✓ "<strong>{topic}</strong>" → "{move || activity.with(|a| a.message.clone())}
                        </span>
                    </span>
                    <button type="button" class=SMALL disabled=move || plan.remove.pending.get() on:click=remove>
                        {tp("deleteActivity")}
                    </button>
                </summary>
                <div class="flex flex-col gap-3 border-t border-line px-4 py-3">
                    <p>{label}" · "{platforms}" · "<span>{status}</span></p>
                    <label class="flex flex-col gap-1 self-start">
                        <span class="text-xs text-ink-muted">{tp("date")}</span>
                        // A read day starts a new input, as React's `key`.
                        <For each=move || [day.get()] key=|day| *day let:day>
                            <input type="date" class=FIELD value=day.map(|day| day.to_string()).unwrap_or_default()
                                on:input=set_date />
                        </For>
                    </label>
                    {move || stale.get().then(|| view! {
                        <p class="text-status-problem">{t("implementation.message.creative.stale")}</p>
                    })}
                    {move || newer.get().map(|creative| view! {
                        <button type="button" class=format!("{SMALL} self-start")
                            disabled=move || plan.bind.pending.get() on:click=move |_| bind(creative)>
                            {t("implementation.message.creative.bind")}
                        </button>
                    })}
                    {paid}
                </div>
            </Disclosure>
            {move || group.get().map(|group| view! {
                <div class="flex flex-col gap-2">
                    <button type="button" class=format!("{SMALL} self-start")
                        aria-expanded=move || docked.get().to_string()
                        disabled=move || plan.dock.pending.get() on:click=move |_| dock(group)>
                        {tp("openTool")}
                    </button>
                    {move || docked.get().then(|| view! { <ToolGroup tools group open=true /> })}
                </div>
            })}
        </div>
    }
}
