//! «JTBD и группы» of РСЯ: separate groups for a chosen JTBD. Port of
//! `rsya-groups.tsx` and `rsya-competitor-sites.tsx`.

use guru_contracts::{
    BlockStatus, GateSlug, ProductPaidTools, RsyaAudience, RsyaGroupEdit, RsyaGroupView, Uuid,
};
use guru_ui::disclosure_preference;
use leptos::prelude::*;

use super::message::kept;
use super::plan::SMALL;
use super::rsya::{Rsya, counted, tr, tra};
use super::rsya_ads::RsyaAd;
use super::rsya_audience::AudienceFields;
use super::tool_fields::{Choice, LABEL, Leave, LeaveField, MUTED, Pick, ToolPill};
use crate::features::navigator::open_target::{NavTarget, TargetPage, use_open_target};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;

const FIELD: &str = "rounded-lg border border-line bg-surface px-2 py-1";
/// Direct takes this many combinatorial ads into a group.
pub const ADS: usize = 3;

fn tg(key: &str) -> String {
    tr(&format!("groups.{key}"))
}

fn dash(text: &str) -> String {
    let text = if text.is_empty() { "—" } else { text };
    text.to_owned()
}

#[component]
pub fn RsyaGroups(rsya: Rsya, data: Memo<ProductPaidTools>) -> impl IntoView {
    let jtbd = RwSignal::new(String::new());
    let free = Memo::new(move |_| data.with(|data| data.rsya.available_jtbd.clone()));
    let taken = Memo::new(move |_| free.with(Vec::is_empty));
    let ids = Memo::new(move |_| {
        data.with(|data| {
            let ids = data.rsya.groups.iter().map(|group| group.id);
            ids.collect::<Vec<_>>()
        })
    });
    let options = Signal::derive(move || {
        let free = free.get().into_iter().map(|of| (of.key, of.text));
        let none = (String::new(), tg("choose"));
        std::iter::once(none).chain(free).collect::<Vec<Choice>>()
    });
    let add = move |_| rsya.add_group(jtbd.get_untracked(), move || jtbd.set(String::new()));
    view! {
        <div class="flex flex-col gap-4">
            <h4 class="font-medium">{tg("editingTitle")}</h4>
            <For each=move || ids.get() key=|id| *id let:id>
                <Group rsya data taken single=Signal::derive(move || ids.with(|ids| ids.len() <= 1))
                    group=kept(move || {
                        data.with(|data| data.rsya.groups.iter().find(|group| group.id == id).cloned())
                    }) />
            </For>
            <div class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-2">
                    <Pick class=FIELD label=tg("choose") value=jtbd options disabled=taken
                        on_pick=move |key| jtbd.set(key) />
                    <button type="button" class=SMALL on:click=add
                        disabled=move || jtbd.with(String::is_empty) || rsya.add_group.pending.get()>
                        {tg("add")}
                    </button>
                </div>
                <span class=MUTED>{move || tg(if taken.get() { "noJtbd" } else { "hint" })}</span>
            </div>
        </div>
    }
}

#[component]
fn Group(
    rsya: Rsya,
    data: Memo<ProductPaidTools>,
    group: Memo<RsyaGroupView>,
    /// Every JTBD has its group already.
    taken: Memo<bool>,
    single: Signal<bool>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let saved = StoredValue::new_local(disclosure_preference::<bool>(Some(&format!(
        "rsya-group:{id}"
    ))));
    let open = Memo::new(move |_| saved.with_value(|saved| saved.get()).unwrap_or(false));
    let toggle = move |_| saved.with_value(|saved| saved.set(!open.get_untracked()));
    let fixed = Memo::new(move |_| group.with(|group| group.fixed));
    let ready = Memo::new(move |_| group.with(|group| group.readiness.ready));
    let status = Memo::new(move |_| group.with(|group| group.status));
    let deletable = Memo::new(move |_| group.with(|group| group.can_delete));
    let number = move || group.with(|group| group.number.to_string());
    let label = move || {
        let key = if open.get() {
            "toggleClose"
        } else {
            "toggleOpen"
        };
        tra(&format!("groups.{key}"), &[("number", number())])
    };
    let meta = move || {
        let (phrases, ads) = group.with(|group| (group.phrase_count, group.ads.len() as u32));
        let args = [
            ("phrases", counted("phraseCount", phrases)),
            ("ads", counted("adCount", ads)),
        ];
        tra("groups.meta", &args)
    };
    let mode = move || {
        if fixed.get() {
            BlockStatus::Ready
        } else {
            BlockStatus::InProgress
        }
    };
    let removal = move || {
        tg(match (fixed.get(), single.get()) {
            (true, _) => "removeFixed",
            (_, true) => "removeOnly",
            _ => "remove",
        })
    };
    let copy = move || {
        tg(if taken.get() {
            "duplicateTaken"
        } else {
            "duplicateTitle"
        })
    };
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line px-3 py-3">
            <div class="flex flex-wrap items-center gap-2">
                <button type="button" class="flex flex-col text-left" on:click=toggle
                    aria-expanded=move || open.get().to_string() aria-label=label>
                    <h5 class="text-xs font-semibold uppercase tracking-wide">
                        {move || tra("groups.title", &[("number", number())])}
                    </h5>
                    <span class="text-xs uppercase text-ink-muted">
                        {meta}" ""· "{move || tg(if open.get() { "close" } else { "open" })}
                    </span>
                </button>
                <ToolPill status=Signal::derive(mode)
                    label=Signal::derive(move || tg(if fixed.get() { "fixed" } else { "editing" })) />
                <ToolPill status
                    label=Signal::derive(move || tg(if ready.get() { "ready" } else { "inProgress" })) />
                <span class="ml-auto flex flex-wrap gap-2">
                    <span class="flex" role="group">
                        <button type="button" class=SMALL aria-pressed=move || (!fixed.get()).to_string()
                            disabled=move || fixed.get() || !ready.get() on:click=move |_| rsya.fix(id, true)>
                            {tg("fix")}
                        </button>
                        <button type="button" class=SMALL aria-pressed=move || fixed.get().to_string()
                            disabled=move || !fixed.get() on:click=move |_| rsya.fix(id, false)>
                            {tg("unfix")}
                        </button>
                    </span>
                    <button class=SMALL type="button" disabled=move || taken.get() title=copy
                        on:click=move |_| rsya.duplicate(id)>
                        {tg("duplicate")}
                    </button>
                    <button type="button" class=SMALL aria-label=tg("remove") title=removal
                        disabled=move || !deletable.get() on:click=move |_| rsya.remove(id)>
                        "×"
                    </button>
                </span>
            </div>
            {move || open.get().then(|| view! { <GroupEditor rsya data group /> })}
        </section>
    }
}

#[component]
fn GroupEditor(
    rsya: Rsya,
    data: Memo<ProductPaidTools>,
    group: Memo<RsyaGroupView>,
) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let ready = Memo::new(move |_| group.with(|group| group.readiness.ready));
    let issues = Memo::new(move |_| group.with(|group| group.issues.clone()));
    let fixed = Memo::new(move |_| group.with(|group| group.fixed));
    let jtbd = Memo::new(move |_| group.with(|group| group.jtbd.clone()));
    let name = Memo::new(move |_| group.with(|group| group.name.clone()));
    let interests = Memo::new(move |_| group.with(|group| group.interests.clone()));
    let ads = Memo::new(move |_| {
        group.with(|group| {
            let ads = group.ads.iter().map(|view| view.ad.id.clone());
            ads.collect::<Vec<_>>()
        })
    });
    let list = move || {
        let issues = issues.get();
        (!issues.is_empty()).then(|| {
            let lines = issues.into_iter().map(|issue| {
                view! { <li>{tg(&format!("issues.{}", issue.as_str()))}</li> }
            });
            view! {
                <ul class="list-disc pl-5 text-xs text-ink-muted">{lines.collect_view()}</ul>
            }
        })
    };
    let badge = move || {
        name.with(String::is_empty).then(|| {
            view! { <span class="rounded border border-line px-1">{tg("nameBadge")}</span> }
        })
    };
    let source = |key: &str, read: fn(&ProductPaidTools) -> String| {
        view! { <span>{tg(key)}": "{move || data.with(read)}</span> }
    };
    let ad = move |ad: String| {
        let at = {
            let ad = ad.clone();
            kept(move || ads.with(|ads| ads.iter().position(|of| *of == ad)))
        };
        let view = kept(move || {
            group.with(|group| group.ads.iter().find(|view| view.ad.id == ad).cloned())
        });
        let count = Signal::derive(move || ads.with(Vec::len));
        view! { <RsyaAd rsya data group=id view number=Signal::derive(move || at.get() + 1) count /> }
    };
    let more = move || {
        ads.with(|ads| ads.len() < ADS).then(|| {
            view! {
                <button class=SMALL type="button" on:click=move |_| rsya.edit(id, RsyaGroupEdit::AdAdd)>
                    {tr("ads.add")}
                </button>
            }
        })
    };
    let audience = Memo::new(move |_| group.with(|group| group.audience.clone()));
    let key = |audience: &RsyaAudience| serde_json::to_string(audience).unwrap_or_default();
    view! {
        {move || (!ready.get()).then(|| view! { <p class=MUTED>{tg("readiness")}</p> })}
        {list}
        <div class="flex flex-col gap-1 rounded-lg border border-dashed border-line px-3 py-2 text-xs">
            <span class="font-medium">{tg("foundation")}</span>
            <span>
                {tg("jtbd")}": "{move || jtbd.with(|jtbd| dash(jtbd))}" ·"" "
                <span class="text-ink-muted">{tg("jtbdFixed")}</span>
            </span>
            {source("category", |data| data.product_name.clone())}
            {source("segment", |data| dash(&data.rsya.segment))}
            {source("offer", |data| dash(&data.rsya.offer))}
        </div>
        <fieldset disabled=move || fixed.get() class="flex flex-col gap-2">
            <h6 class="text-sm font-medium">{tg("audience")}</h6>
            <label class=LABEL>
                <span class="flex items-center gap-2 text-xs text-ink-muted">{tg("name")}{badge}</span>
                <LeaveField kind=Leave::Plain class=FIELD value=name placeholder=jtbd
                    on_save=move |value| rsya.edit(id, RsyaGroupEdit::Name { value }) />
            </label>
            <For each=move || [audience.get()] key=key let:audience>
                <AudienceEditor rsya group saved=audience />
            </For>
            <label class=LABEL>
                <span class=MUTED>{tg("interests")}</span>
                <LeaveField kind=Leave::Area(2) class=FIELD value=interests placeholder=tg("interestsPlaceholder")
                    on_save=move |value| rsya.edit(id, RsyaGroupEdit::Interests { value }) />
            </label>
            <CompetitorSites project=rsya.project product=Some(rsya.product)
                domains=Memo::new(move |_| data.with(|data| data.rsya.launch.competitor_domains.clone())) />
            <h6 class="text-sm font-medium">{tg("ads")}</h6>
            <For each=move || ads.get() key=String::clone children=ad />
            {more}
        </fieldset>
    }
}

/// The audience is a draft until its button saves it; another saved audience
/// starts it anew.
#[component]
fn AudienceEditor(rsya: Rsya, group: Memo<RsyaGroupView>, saved: RsyaAudience) -> impl IntoView {
    let id = group.with_untracked(|group| group.id);
    let draft = RwSignal::new(saved.clone());
    let unchanged = Memo::new(move |_| draft.with(|draft| *draft == saved));
    let suggestions = Memo::new(move |_| group.with(|group| group.default_keywords.clone()));
    let save = move |_| {
        let value = draft.get_untracked();
        rsya.edit(id, RsyaGroupEdit::Audience { value });
    };
    let failure = move || {
        let error = rsya.edit.error.get()?;
        (rsya.edited.get() == Some((id, true))).then(|| {
            view! {
                <p role="alert" class="text-xs text-status-problem">{error_message(&error)}</p>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-2">
            <AudienceFields value=draft suggestions on_change=move |next| draft.set(next) />
            <button type="button" class=format!("{SMALL} self-start") on:click=save
                disabled=move || unchanged.get() || rsya.edit.pending.get()>
                {t("implementation.rsyaAudience.save")}
            </button>
            {failure}
        </div>
    }
}

/// The sites of the Gate 1 comparison: the product's, or the company's own.
#[component]
pub fn CompetitorSites(
    project: Uuid,
    product: Option<Uuid>,
    domains: Memo<Vec<String>>,
) -> impl IntoView {
    let open = use_open_target(project);
    let (anchor, selector, empty, link) = match product {
        Some(_) => (
            "product-comparison-block",
            "#product-comparison-block > details",
            "competitorSitesEmpty",
            "openCompetitorAnalysis",
        ),
        None => (
            "analytics-company-comparison",
            "#analytics-company-comparison",
            "companyCompetitorSitesEmpty",
            "openCompanyCompetitorAnalysis",
        ),
    };
    let href = format!("{}#{anchor}", gate_path(project, GateSlug::Analytics));
    let href = StoredValue::new(href);
    let go = move |event: leptos::ev::MouseEvent| {
        let other = event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key();
        if event.button() != 0 || other {
            return;
        }
        event.prevent_default();
        open.run(NavTarget {
            page: TargetPage::Gate(GateSlug::Analytics),
            selector: selector.into(),
            hash: None,
            parent: None,
            product,
        });
    };
    let body = move || {
        let domains = domains.get();
        if domains.is_empty() {
            return view! {
                <p class="text-ink-muted">{tg(empty)}</p>
                <a href=href.get_value() class="self-start underline underline-offset-2" on:click=go>
                    {tg(link)}
                </a>
            }
            .into_any();
        }
        let lines = domains
            .into_iter()
            .map(|domain| view! { <li>{domain}</li> });
        view! {
            <ul class="list-disc break-all pl-5 text-ink-muted">{lines.collect_view()}</ul>
        }
        .into_any()
    };
    view! {
        <div class="flex flex-col gap-1 text-xs">
            <span class="font-medium">{tg("competitorSites")}</span>
            {body}
        </div>
    }
}
