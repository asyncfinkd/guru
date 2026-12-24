//! Shared parts of the page cards. Port of `site-audit-parts.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, Decision, PageNeeded, SiteAuditDecisionInput, SiteAuditNeededInput,
};
use guru_ui::{Disclosure, use_controlled_select};
use leptos::portal::Portal;
use leptos::prelude::*;

use super::state::{ts, ts_args, use_audit};
use super::tilda::TildaDialog;
use super::view::is_tilda_block;
use crate::features::gates::jump;
use crate::features::starting_point::company::StatusPill;

/// Card pill: an excluded card reads «Не учитывается».
#[component]
pub fn AuditPill(#[prop(into)] status: Signal<BlockStatus>) -> impl IntoView {
    let counted = Memo::new(move |_| status.get() != BlockStatus::NotRequired);
    move || {
        if counted.get() {
            view! { <StatusPill status /> }.into_any()
        } else {
            view! {
                <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
                    {ts("notCounted")}
                </span>
            }
            .into_any()
        }
    }
}

/// «Использование страницы» and the URL from «Платформа».
#[component]
pub fn PageTop(
    card: AuditCard,
    #[prop(into)] value: Signal<PageNeeded>,
    #[prop(into)] url: Signal<String>,
) -> impl IntoView {
    const CHOICES: [PageNeeded; 3] = [
        PageNeeded::Needed,
        PageNeeded::NotNeeded,
        PageNeeded::Undecided,
    ];
    let audit = use_audit();
    let node = NodeRef::new();
    let saved = move || value.get().as_str().to_owned();
    use_controlled_select(node, Signal::derive(saved).into());
    let change = move |event| {
        let chosen = event_target_value(&event);
        // Controlled: the choice changes with the answer.
        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&untrack(saved));
        let Some(page_needed) = CHOICES.into_iter().find(|v| v.as_str() == chosen) else {
            return;
        };
        audit.saver().save(async move |api, project| {
            let body = SiteAuditNeededInput { page_needed };
            api.set_site_audit_page_needed(project, card, &body).await
        });
    };
    let address = move || {
        let url = url.get();
        if url.is_empty() {
            view! { <span class="text-ink-faint">{ts("noUrl")}</span> }.into_any()
        } else {
            let href = url.clone();
            view! {
                <a class="break-all underline" href=href target="_blank" rel="noopener noreferrer">{url}</a>
            }
            .into_any()
        }
    };
    view! {
        <div class="grid gap-3 sm:grid-cols-2">
            <label class="flex flex-col gap-1">
                <span class="text-xs text-ink-muted">{ts("usage")}</span>
                <select node_ref=node class="rounded-lg border border-line bg-surface px-2 py-1.5" on:change=change>
                    {CHOICES.map(|v| view! { <option value=v.as_str()>{ts(&format!("needed.{}", v.as_str()))}</option> })}
                </select>
            </label>
            <div class="flex flex-col gap-1">
                <span class="text-xs text-ink-muted">{ts("url")}</span>
                <span class="flex flex-wrap items-baseline gap-2 py-1.5">
                    {address}
                    <button type="button" class="text-xs text-ink-muted hover:underline" on:click=move |_| jump("marketing-system")>
                        {ts("fromPlatform")}
                    </button>
                </span>
            </div>
        </div>
    }
}

/// A page section: title, Tilda label with «✎» («Изменить коды Tilda»), status.
/// `block` is `<card>:<section>`.
#[component]
pub fn SectionFrame(
    title: String,
    tilda: String,
    #[prop(into)] status: Signal<BlockStatus>,
    #[prop(optional, into)] open: Signal<bool>,
    block: String,
    children: Children,
) -> impl IntoView {
    let audit = use_audit();
    let editing = RwSignal::new(false);
    let editable = is_tilda_block(&tilda);
    let texts = StoredValue::new((block.clone(), title.clone(), tilda));
    let shown = Memo::new(move |_| {
        texts.with_value(|(block, _, tilda)| {
            let codes = audit.data.with(|data| {
                let saved = data.tilda.iter().find(|entry| entry.block == *block);
                saved.filter(|_| editable)?.codes.clone()
            });
            match codes {
                Some(codes) if codes.is_empty() => ts("tildaEditor.none"),
                Some(codes) => format!("Tilda: {}", codes.join(" / ")),
                None => tilda.clone(),
            }
        })
    });
    let edit = move |event: leptos::ev::MouseEvent| {
        event.prevent_default();
        event.stop_propagation();
        editing.set(true);
    };
    view! {
        <Disclosure preference=format!("site-section:{block}") open class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-3 py-2">
                <span class="font-medium">{title}</span>
                <span class="ml-auto flex flex-wrap items-center justify-end gap-2">
                    {move || Some(shown.get()).filter(|shown| !shown.is_empty())
                        .map(|shown| view! { <small class="text-xs text-ink-faint">{shown}</small> })}
                    {editable.then(|| view! {
                        <button type="button" class="rounded border border-line px-1.5 text-xs text-ink-muted hover:text-ink"
                            title=ts("tildaEditor.edit") aria-label=ts("tildaEditor.edit") on:click=edit>
                            "✎"
                        </button>
                    })}
                    <StatusPill status />
                </span>
            </summary>
            {move || editing.get().then(|| {
                let (block, title, tilda) = texts.get_value();
                view! {
                    <Portal>
                        <TildaDialog block=block.clone() title=title.clone() tilda=tilda.clone()
                            on_close=Callback::new(move |()| editing.set(false)) />
                    </Portal>
                }
            })}
            <div class="flex flex-col gap-3 border-t border-line p-3">{children()}</div>
        </Disclosure>
    }
}

/// «Внедрено» and «Не учитывать» of a card.
#[component]
pub fn Decisions(
    card: AuditCard,
    title: String,
    #[prop(into)] decision: Signal<Option<Decision>>,
) -> impl IntoView {
    let audit = use_audit();
    let choice = move |value: Decision, label: &str| {
        let checked = Memo::new(move |_| decision.get() == Some(value));
        let change = move |event| {
            let next = event_target_checked(&event).then_some(value);
            // Controlled: the box changes with the answer.
            event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
            audit.saver().save(async move |api, project| {
                let body = SiteAuditDecisionInput { decision: next };
                api.set_site_audit_decision(project, card, &body).await
            });
        };
        view! {
            <label class="flex items-center gap-2">
                <input type="checkbox" prop:checked=checked on:change=change />
                <span>{ts(label)}</span>
            </label>
        }
    };
    view! {
        <div role="group" aria-label=ts_args("decisionGroup", &[("title", &title)])
            class="flex flex-wrap gap-4 border-t border-line pt-3">
            {choice(Decision::Implemented, "implemented")}
            {choice(Decision::Excluded, "exclude")}
        </div>
    }
}

#[component]
pub fn Group(title: String, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-2">
            <h3 class="text-xs font-semibold uppercase tracking-wide text-ink-muted">{title}</h3>
            {children()}
        </section>
    }
}
