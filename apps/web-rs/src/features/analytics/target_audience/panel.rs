//! One portrait: its name, its link to a Gate 0 segment and the three zones.

use guru_ui::use_controlled_select;

use super::icon::{Icon, icon};
use super::row::{AudienceRow, Kind, Row};
use super::*;
use crate::features::gates::jump;
use crate::forms::blur::on_leave;
use crate::forms::serial_save::js_trim;

const ZONES: [(&str, &str, &[Row]); 3] = [
    (
        "need",
        "",
        &[
            Row::new("jtbd", Kind::Need(AudienceField::Jtbd)),
            Row::new("problem", Kind::Need(AudienceField::Problem)),
            Row::new("criteria", Kind::Need(AudienceField::Criteria)),
            Row::new("objections", Kind::Need(AudienceField::Objections)),
        ],
    ),
    (
        "benefits",
        "+",
        &[
            Row::new("rational", Kind::Benefit),
            Row::new("irrational", Kind::Benefit),
            Row::new("social", Kind::Benefit),
        ],
    ),
    (
        "result",
        "=",
        &[
            Row::new("value", Kind::Value),
            Row::new("cta_primary", Kind::Cta(OfferWording::CtaPrimary)),
            Row::new("cta_secondary", Kind::Cta(OfferWording::CtaSecondary)),
            Row::new("cta_alternative", Kind::Cta(OfferWording::CtaAlternative)),
        ],
    ),
];

#[component]
pub(super) fn Panel(
    editor: Editor,
    data: Data,
    id: Uuid,
    node: NodeRef<html::Article>,
) -> impl IntoView {
    let segment = item(move || data.with(|d| d.segments.iter().find(|s| s.id == id).cloned()));
    let name = Memo::new(move |_| segment.with(|s| s.name.clone()));
    let linked = Memo::new(move |_| segment.with(|s| s.linked));
    let editing_name = RwSignal::new(false);
    let link_open = RwSignal::new(false);
    let select = NodeRef::<html::Select>::new();
    let open_link = move || {
        if data.with_untracked(|d| d.sources.is_empty()) {
            return jump("segmentation");
        }
        link_open.set(true);
        set_timeout(
            move || {
                if let Some(Some(select)) = select.try_get_untracked() {
                    let _ = select.focus();
                }
            },
            Duration::ZERO,
        );
    };
    let subtitle = move || {
        segment.with(|s| {
            let who = if js_trim(&s.who) == js_trim(&s.name) {
                ""
            } else {
                &s.who
            };
            [who, &s.geography]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" · ")
        })
    };
    let title = move || {
        if editing_name.get() {
            let save = move |value| editor.set_field(id, AudienceField::Name, value);
            view! {
                <BlurEditor value=name open=editing_name save=Callback::new(save) rows="1"
                    class="w-full resize-none rounded-lg border border-line bg-surface px-2 py-1 text-base font-semibold"
                    placeholder=tu("namePlaceholder") />
            }
            .into_any()
        } else {
            view! {
                <button type="button"
                    class=move || format!(
                        "self-start text-left text-base font-semibold hover:underline {}",
                        if name.with(String::is_empty) { "text-ink-faint" } else { "" }
                    )
                    on:click=move |_| editing_name.set(true)>
                    {move || Some(name.get()).filter(|n| !n.is_empty()).unwrap_or_else(|| tu("namePlaceholder"))}
                </button>
            }
            .into_any()
        }
    };
    let action = |key: &str, shown: Icon, run: Callback<()>| {
        let label = tu(key);
        view! {
            <button type="button" class=ICON_BUTTON aria-label=label.clone() title=label on:click=move |_| run.run(())>
                {icon(shown)}
            </button>
        }
    };
    let on_missing = Callback::new(move |()| {
        if linked.get_untracked() {
            jump("offer");
        } else {
            open_link();
        }
    });
    let link = tu("link");
    view! {
        <article node_ref=node class="flex flex-col gap-4 rounded-lg border border-line p-4">
            <header class="flex flex-col gap-1">
                {title}
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <span class="text-xs text-ink-muted">{subtitle}</span>
                    <span class="flex items-center gap-1">
                        <button type="button" class=ICON_BUTTON aria-expanded=move || link_open.get().to_string()
                            aria-label=link.clone() title=link
                            on:click=move |_| if link_open.get_untracked() { link_open.set(false) } else { open_link() }>
                            {icon(Icon::Link)}
                        </button>
                        {move || linked.get().then(|| {
                            action("openSource", Icon::Source, Callback::new(|()| jump("segmentation")))
                        })}
                        {action("duplicate", Icon::Copy, Callback::new(move |()| editor.duplicate(id)))}
                        {action("delete", Icon::Delete, Callback::new(move |()| editor.remove(id)))}
                    </span>
                </div>
                {move || link_open.get().then(|| view! { <LinkForm editor data segment open=link_open node=select /> })}
            </header>
            <div class="grid gap-3 lg:grid-cols-3">
                {ZONES.into_iter().map(|(key, sign, rows)| view! {
                    <section class="flex flex-col gap-1 rounded-lg bg-canvas p-3">
                        <header class="mb-1 flex items-center gap-2">
                            {(!sign.is_empty()).then(|| view! {
                                <span class="text-lg font-semibold text-ink-muted">{sign}</span>
                            })}
                            <strong>{tu(&format!("zones.{key}"))}</strong>
                        </header>
                        {rows.iter().map(|row| view! { <AudienceRow editor segment row=*row on_missing /> }).collect_view()}
                    </section>
                }).collect_view()}
            </div>
        </article>
    }
}

/// «Сегмент компании · Gate 0»: a segment of another portrait can't be chosen.
#[component]
fn LinkForm(
    editor: Editor,
    data: Data,
    segment: Memo<AudienceSegment>,
    open: RwSignal<bool>,
    node: NodeRef<html::Select>,
) -> impl IntoView {
    let id = segment.with_untracked(|s| s.id);
    let value = move || {
        segment.with(|s| {
            s.company_segment_id
                .filter(|_| s.linked)
                .map(|id| id.to_string())
                .unwrap_or_default()
        })
    };
    use_controlled_select(node, Signal::derive(value).into());
    let change = move |event: web_sys::Event| {
        let next = super::super::comparison_controls::chosen(&event, &untrack(value));
        editor.link(id, Uuid::parse_str(&next).ok(), open);
    };
    let sources =
        Memo::new(move |_| data.with(|d| d.sources.iter().map(|s| s.id).collect::<Vec<_>>()));
    let option = move |source: Uuid| {
        let source_id = source.to_string();
        let source =
            item(move || data.with(|d| d.sources.iter().find(|s| s.id == source).cloned()));
        view! {
            <option value=source_id
                disabled=move || source.with(|s| s.portrait_id.is_some_and(|portrait| portrait != id))>
                {move || source.with(|s| if s.name.is_empty() { tu("unnamedSource") } else { s.name.clone() })}
            </option>
        }
    };
    view! {
        <div class="self-end rounded-lg border border-line bg-surface p-3 shadow-lg"
            on:keydown=move |event| if event.key() == "Escape" { open.set(false) }>
            <label class="flex flex-col gap-1 text-xs text-ink-muted">
                {tu("linkLabel")}
                <select node_ref=node class="h-9 rounded-lg border border-line bg-surface px-2 text-sm text-ink"
                    on:change=change>
                    <option value="">{tu("notLinked")}</option>
                    <For each=move || sources.get() key=|id| *id let:id>{option(id)}</For>
                </select>
            </label>
        </div>
    }
}

/// A text edited in place: focused at once, saved on blur when it changed. As
/// React's `defaultValue`, the text leaves the caret at its start.
#[component]
pub(super) fn BlurEditor(
    value: Memo<String>,
    open: RwSignal<bool>,
    save: Callback<String>,
    rows: &'static str,
    class: &'static str,
    placeholder: String,
) -> impl IntoView {
    let node = NodeRef::<html::Textarea>::new();
    focus_on_mount(node);
    let blur = move |event: web_sys::FocusEvent| {
        on_leave(&event, move |next| {
            let saved = value.get_untracked();
            open.set(false);
            if next != saved {
                save.run(next);
            }
        });
    };
    view! {
        <textarea node_ref=node rows=rows class=class placeholder=placeholder
            prop:defaultValue=value.get_untracked() on:blur=blur />
    }
}

/// React's `autoFocus`.
pub(super) fn focus_on_mount(node: NodeRef<html::Textarea>) {
    Effect::new(move |_| {
        if let Some(node) = node.get() {
            let _ = node.focus();
        }
    });
}
