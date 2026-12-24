//! Texts of a page with «Статус элемента». Port of `Flagged`, `FlagSelect`,
//! `ElementGrid` and `ElementField` in `site-audit-generic.tsx`.

use guru_ui::use_controlled_select;
use leptos::prelude::*;

use super::cta::CtaPicker;
use super::site::{SITE_BOX, SITE_FIELD};
use super::state::ts;
use super::text::{PageTexts, SiteCaption, SiteInput, Text};
use super::view::is_cta_key;

/// «Выбрать», «Работает», «Требует улучшения», «Не работает», «Отсутствует»,
/// «Не требуется».
const FLAGS: [&str; 6] = [
    "",
    "works",
    "needs_improvement",
    "broken",
    "missing",
    "not_needed",
];
const BOX: &str = "w-full min-h-[52px] resize-y rounded-[10px] border border-line bg-surface px-3 py-2 leading-snug placeholder:text-ink-muted";

/// Values with their labels, in the order of the list.
pub type Choices = Vec<(&'static str, String)>;

/// `keys` with the labels `<base>.<key>`; an unset value is named by `unset`.
pub fn choices(base: &str, keys: &[&'static str], unset: &str) -> Choices {
    let label = |key: &&'static str| {
        let name = if key.is_empty() { unset } else { key };
        (*key, ts(&format!("{base}.{name}")))
    };
    keys.iter().map(label).collect()
}

pub fn flags() -> Choices {
    choices("generic.flags", &FLAGS, "none")
}

/// A select which changes with the answer to its write.
#[component]
pub fn SavedSelect(
    #[prop(optional, into)] id: Option<String>,
    /// Without it the select is named by the label around it.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional_no_strip)] title: Option<String>,
    #[prop(into)] class: Signal<String>,
    #[prop(optional)] option_class: Option<&'static str>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Choices>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    let node = NodeRef::new();
    use_controlled_select(node, value.into());
    let change = move |event| {
        let chosen = event_target_value(&event);
        event_target::<web_sys::HtmlSelectElement>(&event).set_value(&value.get_untracked());
        on_change.run(chosen);
    };
    view! {
        <select id=id node_ref=node aria-label=label title=title class=class on:change=change>
            {move || options.get().into_iter().map(|(value, label)| view! { <option value=value class=option_class>{label}</option> }).collect_view()}
        </select>
    }
}

/// A text by key with its flag and note.
#[derive(Clone, Copy)]
struct Flag {
    texts: PageTexts,
    name: StoredValue<String>,
    flag: Memo<String>,
    /// «Не работает» / «Отсутствует» edit the note in the place of the text.
    inline: Memo<bool>,
}

impl Flag {
    fn new(texts: PageTexts, name: &str) -> Self {
        let flag = texts.value(format!("{name}__flag"));
        Self {
            texts,
            name: StoredValue::new(name.to_owned()),
            flag,
            inline: Memo::new(move |_| {
                flag.with(|flag| matches!(flag.as_str(), "broken" | "missing"))
            }),
        }
    }

    fn note(self) -> String {
        self.name.with_value(|name| format!("{name}__flagNote"))
    }

    fn target(self, inline: bool) -> String {
        if inline {
            self.note()
        } else {
            self.name.get_value()
        }
    }

    fn improve(self) -> Memo<bool> {
        Memo::new(move |_| self.flag.with(|flag| flag == "needs_improvement"))
    }

    fn dimmed(self) -> &'static str {
        if self.flag.with(|flag| flag == "not_needed") {
            "opacity-60"
        } else {
            ""
        }
    }

    fn save(self, key: String) -> Callback<String> {
        Callback::new(move |value: String| self.texts.set(key.clone(), value))
    }

    fn select(self, label: &str, class: Signal<String>) -> AnyView {
        view! {
            <SavedSelect label=format!("{} · {label}", ts("generic.flag")) title=Some(ts("generic.flag")) class
                option_class="bg-surface text-ink" value=self.flag options=flags()
                on_change=self.save(self.name.with_value(|name| format!("{name}__flag"))) />
        }
        .into_any()
    }
}

/// A text with «Статус элемента»: «Требует улучшения» adds the note.
#[component]
pub fn Flagged(
    texts: PageTexts,
    #[prop(into)] name: String,
    label: String,
    hint: String,
    #[prop(default = true)] multiline: bool,
) -> impl IntoView {
    let of = Flag::new(texts, &name);
    let improve = of.improve();
    let select = of.select(
        &label,
        Signal::stored(
            "self-start rounded-lg border border-line bg-surface px-2 py-1 text-xs".to_owned(),
        ),
    );
    let text = move || {
        let target = of.target(of.inline.get());
        view! {
            <Text label=label.clone() hint=Some(hint.clone()) value=texts.value(target.clone()) placeholder=""
                multiline pick_cta=is_cta_key(&target) on_save=of.save(target) />
        }
    };
    view! {
        <div class=move || format!("flex flex-col gap-2 rounded-lg border border-line p-2 {}", of.dimmed())>
            {text}
            {move || improve.get().then(|| view! {
                <Text label=ts("generic.improvement") value=texts.value(of.note()) multiline=true
                    placeholder=ts("generic.improvementPlaceholder") on_save=of.save(of.note()) />
            })}
            {select}
        </div>
    }
}

/// The page of a field-card section: a 12-column grid of element cards.
#[component]
pub fn ElementGrid(children: Children) -> impl IntoView {
    view! {
        <div class="@container min-w-0">
            <div class="grid min-w-0 gap-3 rounded-2xl border border-line bg-surface p-3 @2xl:grid-cols-12">
                {children()}
            </div>
        </div>
    }
}

/// The width of an element on the page grid, and whether it is a heading.
fn element_kind(name: &str) -> (&'static str, bool) {
    match name {
        "h1"
        | "landing_subhead"
        | "landing_pain_title"
        | "landing_solution_title"
        | "landing_process_title"
        | "landing_final_cta_headline" => ("@2xl:col-span-7", true),
        "about_hero_photo" | "landing_visual" => ("@2xl:col-span-5", false),
        "about_final_cta"
        | "notfound_home_button"
        | "landing_main_button"
        | "landing_solution_cta"
        | "landing_cases_cta"
        | "landing_faq_button"
        | "landing_final_cta_button"
        | "landing_final_cta_alt"
        | "landing_price" => ("@2xl:col-span-4", false),
        "thankyou_goal"
        | "notfound_search"
        | "landing_result_formula"
        | "landing_recommended"
        | "landing_form"
        | "landing_answer_promise" => ("@2xl:col-span-6", false),
        _ => ("@2xl:col-span-8", false),
    }
}

/// The tone of a flag; its label is shown too.
fn flag_tone(flag: &str) -> &'static str {
    match flag {
        "works" => "border-status-ready/60 text-status-ready",
        "needs_improvement" => "border-status-work/70 text-status-work",
        "broken" | "missing" => "border-status-problem/70 text-status-problem",
        _ => "border-line text-ink",
    }
}

/// One element of the page as its own card: name, hint, «Статус элемента» and
/// the text, as `Flagged`.
#[component]
pub fn ElementField(
    texts: PageTexts,
    #[prop(into)] name: String,
    label: String,
    hint: String,
) -> impl IntoView {
    let of = Flag::new(texts, &name);
    let improve = of.improve();
    let open = RwSignal::new(false);
    let (span, heading) = element_kind(&name);
    let select = of.select(
        &label,
        Signal::derive(move || {
            let tone = of.flag.with(|flag| flag_tone(flag));
            format!(
                "h-[42px] w-[210px] max-w-full rounded-[10px] border bg-surface px-2 text-[13px] font-semibold {tone}"
            )
        }),
    );
    let (group, title) = (label.clone(), label.clone());
    let text = move || {
        let inline = of.inline.get();
        let target = of.target(inline);
        let pick = is_cta_key(&target);
        let size = if heading && !inline {
            "text-[25.6px] font-bold tracking-[-0.02em]"
        } else {
            "text-[15px] font-bold"
        };
        let value = texts.value(target.clone());
        let save = of.save(target);
        view! {
            <span class=if pick { "relative flex items-start" } else { "contents" }>
                <SiteInput label=label.clone() value placeholder="" multiline=true class=format!("{BOX} {size}") on_save=save />
                {pick.then(|| view! {
                    <CtaPicker open value on_pick=save
                        trigger_class="absolute top-2 right-2 rounded px-1 text-ink-muted hover:text-ink" />
                })}
            </span>
        }
    };
    view! {
        <div role="group" aria-label=group class=move || format!(
            "flex min-w-0 flex-col gap-1.5 self-start rounded-[14px] border border-line bg-surface/90 p-3 {span} {}",
            of.dimmed(),
        )>
            <span class="text-[14.5px] leading-snug font-semibold">{title}</span>
            <small class="text-[11px] text-ink-muted">{hint}</small>
            {select}
            {text}
            {move || improve.get().then(|| view! {
                <SiteInput label=ts("generic.improvement") value=texts.value(of.note()) multiline=true
                    placeholder=ts("generic.improvementPlaceholder")
                    class=format!("{BOX} border-dashed border-status-work/70! text-[13px]") on_save=of.save(of.note()) />
            })}
        </div>
    }
}

/// Draws a text of the page in its place.
pub type Draw = Box<dyn Fn(Memo<String>, Callback<String>) -> AnyView + Send>;

/// A text of a product page with «Статус элемента», as `Flagged`: its caption
/// with the status beside it, then the text drawn by `draw`.
#[component]
pub fn SiteFlagged(
    texts: PageTexts,
    name: &'static str,
    label: String,
    hint: String,
    /// On a brand-coloured band of the page.
    #[prop(optional)]
    inverse: bool,
    draw: Draw,
) -> impl IntoView {
    let of = Flag::new(texts, name);
    let improve = of.improve();
    let select = of.select(
        &label,
        Signal::derive(move || {
            let tone = of.flag.with(|flag| match flag.as_str() {
                "" | "not_needed" => "border-line text-ink-muted",
                flag => flag_tone(flag),
            });
            format!(
                "h-6 max-w-full shrink-0 cursor-pointer rounded-full border bg-surface px-2 text-[11px] leading-none font-semibold {tone}"
            )
        }),
    );
    let (group, caption) = (label.clone(), label.clone());
    let text = move || {
        if of.inline.get() {
            view! {
                <SiteInput label=label.clone() value=texts.value(of.note()) placeholder=label.clone() multiline=true
                    class=format!("{SITE_FIELD} min-h-[52px] resize-y text-left") on_save=of.save(of.note()) />
            }
            .into_any()
        } else {
            draw(texts.value(name), of.save(name.to_owned()))
        }
    };
    view! {
        <div role="group" aria-label=group class=move || format!("flex min-w-0 flex-col gap-[5px] {}", of.dimmed())>
            <div class="flex min-w-0 flex-wrap items-center justify-between gap-x-2.5 gap-y-1 text-left">
                <SiteCaption label=caption hint=Some(hint) large=true inverse />
                {select}
            </div>
            {text}
            {move || improve.get().then(|| view! {
                <SiteInput label=ts("generic.improvement") value=texts.value(of.note()) multiline=true
                    placeholder=ts("generic.improvementPlaceholder")
                    class=format!("{SITE_BOX} w-full min-h-9 resize-y border-dashed border-status-work/70! px-[11px] py-1.5 text-[13px] text-left")
                    on_save=of.save(of.note()) />
            })}
        </div>
    }
}
