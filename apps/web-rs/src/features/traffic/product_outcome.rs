//! «Проверка результата»: the lead test reports its checklist, «События VK
//! Рекламы» confirms the configured event. Port of `Outcome` in
//! `product-services.tsx`.

use guru_contracts::{Outcome, ProductLeadMetrikaProof, ProductOutcomeInput, Route};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::product::{Service, external, or_text, proof, saved_at, tp, tpa};

const MUTED: &str = "text-xs text-ink-muted";
const LIST: &str = "list-disc pl-5 text-sm";

fn rules(keys: &[&str]) -> AnyView {
    let rule = |key: &&str| view! { <li>{tp(&format!("outcome.rules.{key}"))}</li> };
    view! { <ul class=LIST>{keys.iter().map(rule).collect_view()}</ul> }.into_any()
}

#[component]
pub fn OutcomeBlock(block: Service) -> impl IntoView {
    let Service { data, service, .. } = block;
    let lead = block.lead();
    let context = move || {
        let route = service.with(|s| tp(&format!("routeLower.{}", s.route.as_str())));
        let url = data.with(|data| or_text(&data.url, "outcome.noUrl"));
        let (name, id) = (block.name.get(), block.product.to_string());
        let args = [
            ("name", name.as_str()),
            ("id", id.as_str()),
            ("route", route.as_str()),
            ("url", url.as_str()),
        ];
        tpa("outcome.context", &args)
    };
    let saved = move || {
        service.with(|s| match &s.outcome {
            None => tp("outcome.never"),
            Some(saved) if !saved.current && lead => tp("outcome.stale"),
            Some(saved) if !saved.current => tp("vkOutcome.stale"),
            Some(saved) => {
                let result = tp(&format!("outcome.{}", saved.outcome.as_str()));
                tpa(
                    "outcome.saved",
                    &[("result", &result), ("at", &saved_at(s))],
                )
            }
        })
    };
    let instructions = if lead {
        view! { <LeadInstructions block /> }.into_any()
    } else {
        view! { <VkInstructions block /> }.into_any()
    };
    // Other evidence starts the answers of the user anew.
    let metrika = proof(block);
    let controls = move || vec![metrika.get()];
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <h4 class="text-sm font-semibold">{tp("outcome.title")}</h4>
            <p class="text-sm">{tp(if lead { "outcome.lead" } else { "vkOutcome.lead" })}</p>
            <p class=MUTED>{context}</p>
            <Disclosure preference="product-services:Outcome" class_name="text-sm">
                <summary class="cursor-pointer text-xs font-medium text-ink-muted">
                    {tp("outcome.instructions")}
                </summary>
                {instructions}
            </Disclosure>
            <For each=controls key=|metrika| serde_json::to_string(metrika).unwrap_or_default() let:metrika>
                <Controls block metrika />
            </For>
            <p class=MUTED>{saved}</p>
        </section>
    }
}

#[component]
fn LeadInstructions(block: Service) -> impl IntoView {
    let receiver = move || {
        let crm = block.data.with(|data| or_text(&data.crm, "outcome.noCrm"));
        tpa("outcome.receiver", &[("crm", &crm)])
    };
    view! {
        <div class="mt-2 flex flex-col gap-2">
            <p class="text-sm">{tp("outcome.caution")}</p>
            <ul class=LIST>
                <li>{tp("outcome.open")}</li>
                <li>{tp("outcome.send")}</li>
                <li>{receiver}</li>
                <li>{tp("outcome.compare")}</li>
            </ul>
            <p class="text-sm">{tp("outcome.expected")}</p>
            {rules(&["works", "broken", "unknown", "stale"])}
            <p class=MUTED>{tp("outcome.safety")}</p>
        </div>
    }
}

/// The result buttons, and what Metrika showed for the lead test.
#[component]
fn Controls(block: Service, metrika: Option<ProductLeadMetrikaProof>) -> impl IntoView {
    let service = block.service;
    let complete = Memo::new(move |_| service.with(|s| s.complete));
    let seen =
        |of: fn(&ProductLeadMetrikaProof) -> bool| RwSignal::new(metrika.as_ref().is_some_and(of));
    let (goal, view) = (seen(|m| m.goal_reached), seen(|m| m.pageview));
    let binding = StoredValue::new(metrika.map(|metrika| metrika.binding));
    let submit = move |outcome: Outcome| {
        let (goal_reached, pageview) = (goal.get_untracked(), view.get_untracked());
        let binding = binding
            .get_value()
            .filter(|_| outcome == Outcome::Passed && (goal_reached || pageview));
        block.send_outcome(ProductOutcomeInput {
            outcome,
            metrika: binding.map(|binding| ProductLeadMetrikaProof {
                binding,
                goal_reached,
                pageview,
            }),
        });
    };
    let context = move || {
        block.data.with(|data| {
            let scope = &data.yandex;
            let goal = scope.goal.as_ref();
            let args = [
                ("counter", scope.counter_id.as_str()),
                ("goal", goal.map_or("", |goal| &goal.name)),
                ("goalId", goal.map_or("", |goal| &goal.id)),
                ("action", scope.main_action.as_str()),
            ];
            tpa("outcome.metrika.context", &args)
        })
    };
    let checkbox = |value: RwSignal<bool>, key: &str| {
        view! {
            <label class="flex items-start gap-2">
                <input type="checkbox" prop:checked=move || value.get()
                    on:change=move |event| value.set(event_target_checked(&event)) />
                {tp(&format!("outcome.metrika.{key}"))}
            </label>
        }
    };
    let evidence = binding.with_value(Option::is_some).then(|| view! {
        <fieldset class="flex flex-col gap-2 text-xs" disabled=move || block.disabled() || !complete.get()>
            <legend class="font-medium">{tp("outcome.metrika.title")}</legend>
            <p class="text-ink-muted">{context}</p>
            {checkbox(goal, "goal")}
            {checkbox(view, "view")}
        </fieldset>
    });
    let button = move |outcome: Outcome| {
        let pressed = Memo::new(move |_| {
            service.with(|s| {
                let saved = s.outcome.as_ref();
                saved.is_some_and(|saved| saved.outcome == outcome && saved.current)
            })
        });
        let class = move || {
            let tone = match (pressed.get(), outcome) {
                (false, _) => "border-line",
                (true, Outcome::Passed) => "border-status-ready/40 text-status-ready",
                (true, Outcome::Failed) => "border-status-problem/40 text-status-problem",
            };
            format!("rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 {tone}")
        };
        view! {
            <button type="button" class=class aria-pressed=move || pressed.get().to_string()
                disabled=move || block.disabled() || outcome == Outcome::Passed && !complete.get()
                on:click=move |_| submit(outcome)>{tp(&format!("outcome.{}", outcome.as_str()))}</button>
        }
    };
    view! {
        {evidence}
        <div class="flex flex-wrap gap-2">{button(Outcome::Passed)}{button(Outcome::Failed)}</div>
    }
}

/// «Где нажать / Как проверить» of the VK result.
#[component]
fn VkInstructions(block: Service) -> impl IntoView {
    let Service { data, service, .. } = block;
    let website = Memo::new(move |_| service.with(|s| s.route == Route::Website));
    let item = |key: &str| view! { <li>{tp(&format!("vkOutcome.{key}"))}</li> };
    let cabinet = move || {
        data.with(|data| {
            let account = or_text(&data.vk_account, "vkOutcome.unset");
            let project = or_text(&data.project_name, "vkOutcome.noName");
            tpa(
                "vkOutcome.cabinet",
                &[("account", &account), ("project", &project)],
            )
        })
    };
    let domain = move || {
        let site = data.with(|data| or_text(&data.site, "vkOutcome.unset"));
        tpa("vkOutcome.domain", &[("site", &site)])
    };
    let pixel = move || {
        let pixel = data.with(|data| or_text(&data.pixel_id, "pixelNone"));
        tpa("vkOutcome.pixel", &[("pixel", &pixel)])
    };
    let expected = move || {
        let event = data.with(|data| or_text(&data.vk_event, "vkOutcome.noEvent"));
        tpa("vkOutcome.expected", &[("event", &event)])
    };
    let place = move || {
        if website.get() {
            view! { <li>{domain}</li><li>{pixel}</li>{item("visit")} }.into_any()
        } else {
            item("noSite").into_any()
        }
    };
    let steps = Memo::new(move |_| {
        service.with(|s| {
            let steps = s.sections.iter().flat_map(|section| &section.steps);
            let link = |id: &str| format!("#product-step-{}-{id}", s.id);
            steps
                .map(|step| (link(&step.id), step.what.clone()))
                .collect::<Vec<_>>()
        })
    });
    let step = |(href, what): (String, String)| {
        view! { <li><a href=href class="underline underline-offset-2">{what}</a></li> }
    };
    view! {
        <div class="mt-2 flex flex-col gap-2">
            <p class="text-sm">{tp("vkOutcome.caution")}</p>
            <ol class="list-decimal pl-5 text-sm">
                {item("open")}
                <li>{cabinet}</li>
                {place}
                {item("guide")}
                {item("match")}
            </ol>
            <p class="text-sm">{tp("vkOutcome.refs")}</p>
            <ul class=LIST>{move || steps.get().into_iter().map(step).collect_view()}</ul>
            <p class=MUTED>{tp("vkOutcome.safety")}</p>
            <p class="flex flex-wrap gap-3">
                {external("https://help-ru.tilda.cc/vk-pixel", tp("vkOutcome.tildaPixel"))}
                {external("https://help-ru.tilda.cc/statistics/mail-ru", tp("vkOutcome.topMail"))}
            </p>
            <p class="text-xs font-medium text-ink-muted">{tp("vkOutcome.check")}</p>
            <p class="text-sm">{expected}</p>
            {rules(&["works", "broken"])}
        </div>
    }
}
