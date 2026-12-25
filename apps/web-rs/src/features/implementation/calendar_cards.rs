//! The cards of the calendar: an event of the project or an occasion of the
//! catalogue. Port of `marketing-calendar-cards.tsx`.

use guru_contracts::{
    CalendarAction, CalendarActionInput, CalendarCard, CalendarDecision, CalendarEventCard,
    CalendarPlanInput, CalendarPlanStatus, CalendarPlanView, CalendarTemplateCard, CalendarView,
    GateSlug, NaiveDate, Uuid,
};
use guru_ui::{Button, Disclosure, SelectField, TextAreaField, TextField};
use leptos::prelude::*;
use leptos_router::components::A;

use super::calendar::{Calendar, LINK, options, tk, tka};
use super::calendar_form::EventForm;
use super::calendar_model::{card_key, failure_key, from_event, stamp, template_date};
use super::message::kept;
use super::plan::SMALL;
use crate::features::navigator::open_target::use_open_target;
use crate::features::navigator::targets::{NavTarget, TargetPage};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;

pub(super) const MINTRUD: &str = "https://mintrud.gov.ru/labour/relationship/351";
const EDU: &str = "https://edu.gov.ru/press/9220/12-dekabrya-den-konstitucii-rf/";
const DECISIONS: [CalendarDecision; 3] = [
    CalendarDecision::Use,
    CalendarDecision::NotUse,
    CalendarDecision::Question,
];

/// Shows why a change was refused.
pub(super) fn report_failure(save: Save, message: RwSignal<String>) {
    Effect::new(move |_| {
        let failure = save.error.with(|error| {
            error
                .as_ref()
                .map(|error| tk(&format!("messages.{}", failure_key(error))))
        });
        if let Some(failure) = failure {
            message.set(failure);
        }
    });
}

fn pill(status: &str) -> String {
    let color = match status {
        "done" => "border-status-ready/40 text-status-ready",
        "working" => "border-status-work/40 text-status-work",
        _ => "border-line text-ink-muted",
    };
    format!("rounded-full border px-2 py-0.5 text-xs {color}")
}

/// One list of cards of the view.
#[component]
pub(super) fn Cards(
    calendar: Calendar,
    of: fn(&CalendarView) -> &Vec<CalendarCard>,
    #[prop(optional)] open: bool,
) -> impl IntoView {
    let data = calendar.data;
    let keys = Memo::new(move |_| {
        data.with(|data| of(&data.view).iter().map(card_key).collect::<Vec<_>>())
    });
    let card = move |key: String| {
        let name = key.clone();
        let card = kept(move || {
            data.with(|data| {
                let mut cards = of(&data.view).iter();
                cards.find(|card| card_key(card) == key).cloned()
            })
        });
        view! { <CardView calendar card name open /> }
    };
    view! { <For each=move || keys.get() key=|key| key.clone() children=card /> }
}

#[component]
fn CardView(
    calendar: Calendar,
    card: Memo<CalendarCard>,
    name: String,
    open: bool,
) -> impl IntoView {
    let event = Memo::new(move |_| card.with(|card| card.event.clone()));
    let template = Memo::new(move |_| card.with(|card| card.template.clone()));
    let status = Memo::new(move |_| card.with(|card| card.status));
    let title = move || {
        if let Some(title) = event.with(|event| event.as_ref().map(|event| event.title.clone())) {
            return title;
        }
        let name =
            template.with(|template| template.as_ref().map(|template| template.name.clone()));
        name.map(|name| tk(&format!("templates.{name}.name")))
            .unwrap_or_default()
    };
    let purpose = move || {
        let date = card.with(|card| match (card.date, &card.template) {
            (Some(date), _) => date.to_string(),
            (
                None,
                Some(CalendarTemplateCard {
                    label: Some(label), ..
                }),
            ) => template_date(label).unwrap_or_else(|| tk("occasion.movable")),
            _ => String::new(),
        });
        let mut parts = vec![date];
        event.with(|event| {
            let Some(event) = event else { return };
            let products = event.product_ids.iter();
            let products = products
                .map(|id| calendar.product_name(*id).unwrap_or_else(|| id.to_string()))
                .collect::<Vec<_>>()
                .join(", ");
            parts.push(if products.is_empty() {
                tk("company")
            } else {
                products
            });
            let tool = match event.tool.is_empty() {
                true => String::new(),
                false => tk(&format!("tools.{}", event.tool)),
            };
            let kind = || tk(&format!("type.{}", event.r#type.as_str()));
            parts.push(if tool.is_empty() {
                kind()
            } else {
                tool.clone()
            });
            if event.format != tool {
                parts.push(event.format.clone());
            }
        });
        parts.retain(|part| !part.is_empty());
        parts.join(" · ")
    };
    let (event_id, date) = card.with_untracked(|card| {
        let id = card.event.as_ref().map(|event| event.id.to_string());
        (id, card.date)
    });
    let is_event = event_id.is_some();
    let has_template = Memo::new(move |_| template.with(Option::is_some));
    let body = move || {
        // The parts of a card never change into one another: its key names them.
        is_event.then(|| {
            let event = kept(move || event.get());
            let planned = Memo::new(move |_| {
                let id = event.with(|event| event.id);
                calendar
                    .data
                    .with(|data| data.plan_activity_ids.contains(&id))
            });
            move || match (planned.get(), date) {
                (true, _) => Some(view! { <ActivityLink calendar event /> }.into_any()),
                (false, Some(date)) => Some(view! { <EventBody calendar event date /> }.into_any()),
                (false, None) => None,
            }
        })
    };
    let date_text = date.map(|date| date.to_string()).unwrap_or_default();
    view! {
        <Disclosure preference=format!("calendar-card:{name}") open class_name="rounded-lg border border-line bg-surface"
            attr:data-calendar-event=event_id attr:data-date=date_text>
            <summary class="flex cursor-pointer flex-col gap-1 px-4 py-3">
                <span class="flex flex-wrap items-center gap-2">
                    <strong>{title}</strong>
                    <span class=move || pill(status.get().as_str())>
                        {move || tk(&format!("status.{}", status.get().as_str()))}
                    </span>
                </span>
                <span class="text-xs text-ink-muted">{purpose}</span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                {move || has_template.get().then(|| view! {
                    <TemplateBody calendar template=kept(move || template.get()) />
                })}
                {body()}
            </div>
        </Disclosure>
    }
}

/// An occasion: what it is, its idea and the plans of its owners.
#[component]
fn TemplateBody(calendar: Calendar, template: Memo<CalendarTemplateCard>) -> impl IntoView {
    let flag =
        move |read: fn(&CalendarTemplateCard) -> bool| Memo::new(move |_| template.with(read));
    let (holiday, reference) = (flag(|of| of.holiday), flag(|of| of.reference));
    let undated = flag(|of| of.label.is_some());
    let source = |lead: &str, href: &'static str, label: &str| {
        view! {
            <p>
                {tk(lead)}
                <a class=LINK href=href target="_blank" rel="noopener noreferrer">{tk(label)}</a>
            </p>
        }
    };
    let idea = move || {
        let seed = template.with(|template| tk(&format!("templates.{}.seed", template.name)));
        tka("occasion.idea", &[("seed", &seed)])
    };
    let owners = Memo::new(move |_| {
        template.with(|template| {
            let plans = template.plans.iter();
            plans.map(|plan| plan.owner).collect::<Vec<_>>()
        })
    });
    view! {
        {move || holiday.get().then(|| source("holidayCountry", MINTRUD, "holidaySource"))}
        {move || reference.get().then(|| source("occasion.reference", EDU, "occasion.referenceSource"))}
        <p>{idea}</p>
        {move || undated.get().then(|| view! { <p>{tk("occasion.undated")}</p> })}
        <For each=move || owners.get() key=|owner| *owner let:owner>
            <PlanBlock calendar key_name=Signal::derive(move || template.with(|template| template.key.clone()))
                plan=kept(move || {
                    template.with(|template| template.plans.iter().find(|plan| plan.owner == owner).cloned())
                }) />
        </For>
    }
}

/// The plan of an occasion for the company or a product.
#[component]
fn PlanBlock(
    calendar: Calendar,
    key_name: Signal<String>,
    plan: Memo<CalendarPlanView>,
) -> impl IntoView {
    let project = calendar.project;
    let save = Save::new(project);
    report_failure(save, calendar.feedback);
    // Only what was changed here hides the saved plan.
    let decision_draft = RwSignal::new(None::<String>);
    let campaign_draft = RwSignal::new(None::<String>);
    let preparation_draft = RwSignal::new(None::<String>);
    let text = move |draft: RwSignal<Option<String>>, read: fn(&CalendarPlanView) -> String| {
        Memo::new(move |_| draft.get().unwrap_or_else(|| plan.with(read)))
    };
    let decision = text(decision_draft, |plan| {
        let decision = plan.decision.map(|decision| decision.as_str());
        decision.unwrap_or_default().to_owned()
    });
    let campaign = text(campaign_draft, |plan| plan.campaign.clone());
    let preparation = text(preparation_draft, |plan| plan.preparation.clone());
    let owner = move || match plan.with(|plan| plan.owner) {
        Some(owner) => calendar.product_name(owner).unwrap_or_default(),
        None => tk("company"),
    };
    let planned = move || {
        plan.with(|plan| {
            plan.decision.is_some() || !plan.campaign.is_empty() || !plan.preparation.is_empty()
        })
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let sent = [
            (decision_draft, decision.get_untracked()),
            (campaign_draft, campaign.get_untracked()),
            (preparation_draft, preparation.get_untracked()),
        ];
        let chosen = DECISIONS.into_iter();
        let body = CalendarPlanInput {
            campaign: sent[1].1.clone(),
            decision: chosen
                .into_iter()
                .find(|decision| decision.as_str() == sent[0].1),
            key: key_name.get_untracked(),
            preparation: sent[2].1.clone(),
            product_id: plan.with_untracked(|plan| plan.owner),
        };
        calendar.send(
            save,
            async move |api| api.set_calendar_plan(project, &body).await,
            move || {
                for (draft, sent) in sent {
                    draft.update(|draft| {
                        draft.take_if(|draft| *draft == sent);
                    });
                }
                calendar.feedback.set(tk("messages.saved"));
            },
        );
    };
    let set = |draft: RwSignal<Option<String>>| {
        Callback::new(move |value: String| draft.set(Some(value)))
    };
    let decisions = DECISIONS.map(|decision| {
        let key = decision.as_str();
        (key, tk(&format!("plan.decisions.{key}")))
    });
    view! {
        <div class="flex flex-col gap-1 rounded-md bg-canvas px-3 py-2">
            <strong>{owner}</strong>
            <PlanSummary plan />
            <Disclosure preference="marketing-calendar-cards:PlanBlock">
                <summary class="cursor-pointer text-sm">
                    {move || tk(if planned() { "plan.change" } else { "plan.schedule" })}
                </summary>
                <form class="mt-2 flex flex-col gap-2" on:submit=submit>
                    <SelectField label=tk("plan.decision") value=move || decision.get()
                        on_change=set(decision_draft)>
                        <option value="">{tk("plan.decisionNone")}</option>
                        {options(&decisions)}
                    </SelectField>
                    <TextField label=tk("plan.campaign") value=move || campaign.get() attr:maxlength="2000"
                        on_change=set(campaign_draft) />
                    <TextAreaField label=tk("plan.preparation") value=move || preparation.get()
                        attr:maxlength="2000" on_change=set(preparation_draft) />
                    <div>
                        <Button button_type="submit" attr:disabled=move || save.pending.get()>{tk("plan.save")}</Button>
                    </div>
                </form>
            </Disclosure>
        </div>
    }
}

#[component]
fn PlanSummary(plan: Memo<CalendarPlanView>) -> impl IntoView {
    let line = |key: &str, text: &str| tka(&format!("plan.{key}"), &[("text", text)]);
    let status = move || {
        let (status, decision) = plan.with(|plan| (plan.status, plan.decision));
        status.map(|status| {
            let color = match status {
                CalendarPlanStatus::ReadyLaunch => "done",
                _ => "neutral",
            };
            let decision = decision.map_or("none", |decision| decision.as_str());
            view! {
                <p class="flex items-center gap-2">
                    <span class=pill(color)>{tk(&format!("plan.status.{}", status.as_str()))}</span>
                    {tk(&format!("plan.decisionText.{decision}"))}
                </p>
            }
        })
    };
    let campaign = move || {
        plan.with(|plan| match plan.campaign.is_empty() {
            true => tk("noPlan"),
            false => line("campaignLine", &plan.campaign),
        })
    };
    let preparation = move || {
        let text = plan.with(|plan| plan.preparation.clone());
        (!text.is_empty()).then(|| view! { <p>{line("preparationLine", &text)}</p> })
    };
    view! {
        {move || plan.with(|plan| plan.yearless).then(|| view! { <p>{tk("plan.yearless")}</p> })}
        {status}
        <p>{campaign}</p>
        {preparation}
    }
}

/// Opens the block of Gate 3 that made the event.
#[component]
fn OpenSource(
    calendar: Calendar,
    event: Memo<CalendarEventCard>,
    selector: String,
    #[prop(optional_no_strip)] hash: Option<String>,
) -> impl IntoView {
    let open = use_open_target(calendar.project);
    let go = move |_| {
        let product = event.with_untracked(|event| event.product_ids.first().copied());
        let parent = match product {
            Some(_) => "#g4-product-plan",
            None => "#g4-company-plan",
        };
        open.run(NavTarget {
            page: TargetPage::Gate(GateSlug::Implementation),
            selector: selector.clone(),
            hash: hash.clone(),
            parent: Some(parent.to_owned()),
            product,
        });
    };
    view! {
        <button type="button" class=SMALL on:click=go>
            {t("implementation.message.creative.openMaterial")}
        </button>
    }
}

#[component]
fn ActivityLink(calendar: Calendar, event: Memo<CalendarEventCard>) -> impl IntoView {
    let id = event.with_untracked(|event| event.id);
    let selector = format!("[data-plan-activity=\"{id}\"] > details");
    view! { <OpenSource calendar event selector hash=None /> }
}

/// An event on one of its days: its texts, its actions and its form.
#[component]
fn EventBody(calendar: Calendar, event: Memo<CalendarEventCard>, date: NaiveDate) -> impl IntoView {
    let project = calendar.project;
    let id: Uuid = event.with_untracked(|event| event.id);
    let save = Save::new(project);
    report_failure(save, calendar.feedback);
    let act = move |action: CalendarAction| {
        let body = CalendarActionInput {
            action,
            date: date.to_string(),
            revision: event.with_untracked(|event| event.revision.clone()),
        };
        calendar.send(
            save,
            async move |api| api.act_on_calendar_event(project, id, &body).await,
            move || calendar.feedback.set(tk("messages.saved")),
        );
    };
    let action = move |action: CalendarAction| {
        view! {
            <button type="button" class=SMALL disabled=move || save.pending.get() on:click=move |_| act(action)>
                {tk(&format!("actions.{}", action.as_str()))}
            </button>
        }
    };
    let actions = Memo::new(move |_| event.with(|event| event.actions.clone()));
    let others = move || {
        let mut actions = actions.get();
        actions.retain(|action| *action != CalendarAction::Task);
        actions
    };
    let task = Memo::new(move |_| {
        let own = actions.with(|actions| actions.contains(&CalendarAction::Task));
        (own, event.with(|event| event.task))
    });
    let reports = gate_path(project, GateSlug::Reports);
    let task = move || match task.get() {
        (true, _) => Some(action(CalendarAction::Task).into_any()),
        (false, Some(task)) => {
            let href = format!("{reports}#journal-task-{task}");
            Some(view! { <A href=href attr:class=SMALL>{tk("card.openTask")}</A> }.into_any())
        }
        (false, None) => None,
    };
    let bare = move || event.with(|event| event.details.is_empty() && event.tool.is_empty());
    let preparation = move || {
        event.with(|event| {
            let date = event.preparation?.to_string();
            let late = event.preparation_late.then(|| tk("card.late"));
            Some(tka("card.preparation", &[("date", &date)]) + &late.unwrap_or_default())
        })
    };
    let completed = move || {
        let at = event.with(|event| event.completed_at)?;
        Some(tka("card.completed", &[("stamp", &stamp(at))]))
    };
    let details = move || {
        let details = event.with(|event| event.details.clone());
        (!details.is_empty()).then_some(details)
    };
    let material = Memo::new(move |_| {
        calendar
            .data
            .with(|data| data.creative_material_ids.contains(&id))
    });
    let source = move || {
        let source = event.with(|event| event.source.clone())?;
        let geography = (!source.geography.is_empty()).then(|| format!(" · {}", source.geography));
        Some(view! {
            <p>
                <a class=LINK href=source.href target="_blank" rel="noopener noreferrer">{tk("card.source")}</a>
                {tka("card.checked", &[("date", &source.checked.to_string())])}
                {geography}
            </p>
        })
    };
    let editable = Memo::new(move |_| event.with(|event| event.editable));
    view! {
        {move || bare().then(|| view! { <p>{tk("noPlan")}</p> })}
        {move || preparation().map(|text| view! { <p>{text}</p> })}
        {move || completed().map(|text| view! { <p>{text}</p> })}
        {move || details().map(|text| view! { <p class="whitespace-pre-wrap">{text}</p> })}
        {move || material.get().then(|| view! {
            <OpenSource calendar event selector=format!("#creative-material-{id}")
                hash=Some(format!("creative-material-{id}")) />
        })}
        {source}
        <div class="flex flex-wrap gap-2">
            <For each=others key=|action| *action children=action />
            {task}
        </div>
        {move || editable.get().then(|| view! {
            <Disclosure preference="marketing-calendar-cards:EventBody">
                <summary class="cursor-pointer text-sm">{tk("card.edit")}</summary>
                <div class="mt-2">
                    <EventForm calendar event initial=event.with_untracked(from_event) />
                </div>
            </Disclosure>
        })}
    }
}
