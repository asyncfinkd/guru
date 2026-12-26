//! Shared parts of the page cards. Port of `site-audit-parts.tsx`.

use guru_contracts::{
    AuditCard, BlockStatus, Decision, PageNeeded, SiteAuditDecisionInput, SiteAuditNeededInput,
};
use guru_ui::{Disclosure, use_controlled_select};
use leptos::portal::Portal;
use leptos::prelude::*;

use super::state::{ts, ts_args, use_audit};
use super::text::PageTexts;
use super::tilda::TildaDialog;
use super::view::is_tilda_block;
use crate::features::gates::jump;
use crate::features::starting_point::company::{LazyDetails, LazyDetailsProps, StatusPill};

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
    let audit = use_audit();
    let change = move |page_needed| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditNeededInput { page_needed };
            api.set_site_audit_page_needed(project, card, &body).await
        });
    };
    view! { <PageHead value on_change=change url /> }
}

/// The same for any page: saved by `on_change`.
#[component]
pub fn PageHead(
    #[prop(into)] value: Signal<PageNeeded>,
    #[prop(into)] on_change: Callback<PageNeeded>,
    #[prop(into)] url: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="grid gap-3 sm:grid-cols-2">
            <label class="flex flex-col gap-1">
                <span class="text-xs text-ink-muted">{ts("usage")}</span>
                <NeededSelect value class_name="rounded-lg border border-line bg-surface px-2 py-1.5" on_change />
            </label>
            <PageAddress url />
        </div>
    }
}

/// The URL from «Платформа».
#[component]
pub fn PageAddress(#[prop(into)] url: Signal<String>) -> impl IntoView {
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
        <div class="flex flex-col gap-1">
            <span class="text-xs text-ink-muted">{ts("url")}</span>
            <span class="flex flex-wrap items-baseline gap-2 py-1.5">
                {address}
                <button type="button" class="text-xs text-ink-muted hover:underline" on:click=move |_| jump("marketing-system")>
                    {ts("fromPlatform")}
                </button>
            </span>
        </div>
    }
}

/// How `SectionFrame` is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionLook {
    /// On a company card.
    #[default]
    Plain,
    /// A block of a product page: its title in capitals, the Tilda label as a pill.
    Block,
    /// A setting of a product page.
    Setting,
}

/// A page section: title, Tilda label with «✎» («Изменить коды Tilda»), status.
/// `block` is `<card>:<section>`; a section without it has no codes to edit.
/// A `label` stands instead of the status.
#[component]
pub fn SectionFrame(
    title: String,
    tilda: String,
    #[prop(into)] status: Signal<BlockStatus>,
    #[prop(optional, into)] label: Signal<Option<String>>,
    #[prop(optional, into)] open: Signal<bool>,
    #[prop(optional, into)] block: Option<String>,
    #[prop(optional)] look: SectionLook,
    children: Children,
) -> impl IntoView {
    let audit = use_audit();
    let plain = look == SectionLook::Plain;
    let title_class = match look {
        SectionLook::Plain => "font-medium",
        SectionLook::Block => "text-sm leading-[1.35] font-[650] tracking-[-0.01em] uppercase",
        SectionLook::Setting => "text-sm leading-[1.35] font-[650] tracking-[-0.01em]",
    };
    let label_class = match look {
        SectionLook::Plain => "text-xs text-ink-faint",
        SectionLook::Block => {
            "rounded-full border border-line px-[9px] py-1 text-[11px] font-semibold text-ink-muted"
        }
        SectionLook::Setting => "text-[11px] font-semibold text-ink-muted",
    };
    let editing = RwSignal::new(false);
    let editable = block.is_some() && is_tilda_block(&tilda);
    let block = block.unwrap_or_else(|| title.clone());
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
        <Disclosure preference=format!("site-section:{block}") open
            class_name=if plain { "rounded-lg border border-line" } else { "min-w-0 rounded-[11px] border border-line" }>
            <summary class=if plain {
                "flex cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-3 py-2"
            } else {
                "flex min-h-[50px] cursor-pointer flex-wrap items-center gap-x-2.5 gap-y-1 px-4 py-3"
            }>
                <span class=title_class>{title}</span>
                <span class="ml-auto flex flex-wrap items-center justify-end gap-2">
                    {move || Some(shown.get()).filter(|shown| !shown.is_empty())
                        .map(|shown| view! { <small class=label_class>{shown}</small> })}
                    {editable.then(|| view! {
                        <button type="button" class="rounded border border-line px-1.5 text-xs text-ink-muted hover:text-ink"
                            title=ts("tildaEditor.edit") aria-label=ts("tildaEditor.edit") on:click=edit>
                            "✎"
                        </button>
                    })}
                    {move || match label.get() {
                        Some(label) => view! {
                            <span class="shrink-0 rounded-full border border-line px-2 py-0.5 text-xs font-medium text-ink-muted">
                                {label}
                            </span>
                        }.into_any(),
                        None => view! { <StatusPill status /> }.into_any(),
                    }}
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
            <div class=if plain {
                "flex flex-col gap-3 border-t border-line p-3"
            } else {
                "flex min-w-0 flex-col gap-4 border-t border-line px-5 pt-[18px] pb-5 max-[700px]:p-3.5"
            }>{children()}</div>
        </Disclosure>
    }
}

/// «Внедрено» and «Не учитывать» of a card.
#[component]
pub fn Decisions(
    card: AuditCard,
    title: String,
    #[prop(into)] decision: Signal<Option<Decision>>,
    /// A required or unknown legal rule disables «Не учитывать».
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let audit = use_audit();
    let change = move |decision| {
        audit.saver().save(async move |api, project| {
            let body = SiteAuditDecisionInput { decision };
            api.set_site_audit_decision(project, card, &body).await
        });
    };
    view! { <DecisionBoxes title decision locked on_change=change /> }
}

/// The same for anything with a decision: saved by `on_change`.
#[component]
pub fn DecisionBoxes(
    title: String,
    #[prop(into)] decision: Signal<Option<Decision>>,
    #[prop(optional, into)] locked: Signal<bool>,
    /// Under a block of a product page: bold labels, larger boxes.
    #[prop(optional)]
    site: bool,
    #[prop(into)] on_change: Callback<Option<Decision>>,
) -> impl IntoView {
    let choice = move |value: Decision, label: &str| {
        let checked = Memo::new(move |_| decision.get() == Some(value));
        let change = move |event| {
            let next = event_target_checked(&event).then_some(value);
            // Controlled: the box changes with the answer.
            event_target::<web_sys::HtmlInputElement>(&event).set_checked(checked.get_untracked());
            on_change.run(next);
        };
        view! {
            <label class="flex items-center gap-2">
                <input type="checkbox" prop:checked=checked on:change=change
                    disabled=move || value == Decision::Excluded && locked.get() && !checked.get() />
                <span>{ts(label)}</span>
            </label>
        }
    };
    view! {
        <div role="group" aria-label=ts_args("decisionGroup", &[("title", &title)])
            class=if site {
                "flex flex-wrap gap-x-6 gap-y-3 border-t border-line px-0.5 pt-3.5 text-[13px] font-extrabold [&_input]:size-5 [&_input]:accent-status-ready"
            } else {
                "flex flex-wrap gap-4 border-t border-line pt-3"
            }>
            {choice(Decision::Implemented, "implemented")}
            {choice(Decision::Excluded, "exclude")}
        </div>
    }
}

/// A page card: its status, «Использование страницы» and other content, and the
/// decisions.
#[component]
pub fn AuditCardFrame(
    card: AuditCard,
    #[prop(default = "flex flex-col gap-4 border-t border-line p-4")] body_class: &'static str,
    #[prop(optional)] anchor: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let audit = use_audit();
    let title = ts(&format!("cards.{}", card.as_str()));
    let state = audit.pick(move |data| {
        let of = data.cards.iter().find(|state| state.card == card);
        of.map(|state| (state.status, state.decision))
    });
    let status = Memo::new(move |_| {
        state.with(|of| of.map_or(BlockStatus::NotStarted, |(status, _)| status))
    });
    let decision = Memo::new(move |_| state.with(|of| of.and_then(|(_, decision)| decision)));
    let pill = ViewFn::from(move || view! { <AuditPill status /> });
    let id = (!anchor.is_empty()).then_some(anchor);
    view! {
        <CardDetails card body_class anchor id pill>
            {children()}
            <Decisions card title=title.clone() decision />
        </CardDetails>
    }
}

/// The frame of a card with its `pill`, without the decisions.
#[component]
pub fn CardDetails(
    card: AuditCard,
    #[prop(default = "flex flex-col gap-4 border-t border-line p-4")] body_class: &'static str,
    /// The address hash which opens the card.
    #[prop(optional)]
    anchor: &'static str,
    #[prop(optional_no_strip)] id: Option<&'static str>,
    pill: ViewFn,
    children: ChildrenFn,
) -> impl IntoView {
    let audit = use_audit();
    let summary = ViewFn::from(move || {
        let pill = pill.clone();
        view! {
            <summary class="flex cursor-pointer items-center justify-between gap-4 px-4 py-3">
                <span class="font-medium">{ts(&format!("cards.{}", card.as_str()))}</span>
                {move || pill.run()}
            </summary>
        }
    });
    LazyDetails(LazyDetailsProps {
        id: id.map(str::to_owned),
        storage_key: format!("{}:analytics:site-audit:{}", audit.project, card.as_str()),
        anchor,
        class_name: "rounded-lg border border-line",
        body_class,
        summary,
        children,
    })
}

/// «Заголовок и описание страницы» and «SEO-сниппет» of a page.
#[component]
pub fn SettingSections(
    texts: PageTexts,
    /// Gives every text the id `<prefix><name>`.
    #[prop(optional)]
    id_prefix: Option<&'static str>,
    #[prop(into)] heading: Signal<BlockStatus>,
    #[prop(into)] seo: Signal<BlockStatus>,
    #[prop(default = true)] seo_tilda: bool,
) -> impl IntoView {
    let th = |key: &str| ts(&format!("home.{key}"));
    let setting = move |name: &'static str| match id_prefix {
        Some(prefix) => {
            view! { <div id=format!("{prefix}{name}")>{texts.setting(name)}</div> }.into_any()
        }
        None => texts.setting(name).into_any(),
    };
    view! {
        <SectionFrame title=th("sections.page_heading") tilda=th("tilda.page_heading") status=heading>
            {["page_title", "page_description"].map(setting)}
        </SectionFrame>
        <SectionFrame title=th("sections.seo") tilda=if seo_tilda { th("tilda.seo") } else { String::new() } status=seo>
            {["seo_title", "seo_description", "seo_keywords"].map(setting)}
        </SectionFrame>
    }
}

/// «Использование страницы» of a card or of one page.
#[component]
pub fn NeededSelect(
    #[prop(into)] value: Signal<PageNeeded>,
    class_name: &'static str,
    #[prop(optional_no_strip)] label: Option<String>,
    #[prop(into)] on_change: Callback<PageNeeded>,
) -> impl IntoView {
    const CHOICES: [PageNeeded; 3] = [
        PageNeeded::Needed,
        PageNeeded::NotNeeded,
        PageNeeded::Undecided,
    ];
    let node = NodeRef::new();
    let saved = move || value.get().as_str().to_owned();
    use_controlled_select(node, Signal::derive(saved).into());
    let change = move |event| {
        let chosen = event_target_value(&event);
        // Controlled: the choice changes with the answer.
        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&untrack(saved));
        if let Some(chosen) = CHOICES.into_iter().find(|v| v.as_str() == chosen) {
            on_change.run(chosen);
        }
    };
    view! {
        <select node_ref=node aria-label=label class=class_name on:change=change>
            {CHOICES.map(|v| view! { <option value=v.as_str()>{ts(&format!("needed.{}", v.as_str()))}</option> })}
        </select>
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
