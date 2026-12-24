//! Texts of the page cards. Port of `useSiteAuditText`, `Text`, `LocField` and
//! `SiteCaption` in `site-audit-parts.tsx` and of the texts typed in place in
//! `site-audit-site.tsx`.

use std::collections::BTreeMap;

use leptos::{html, prelude::*};

use super::cta::CtaPicker;
use super::state::ts;
use super::view::{Draft, is_cta_key};
use crate::forms::blur::on_leave;
use crate::i18n::t;

pub type Fields = Memo<BTreeMap<String, String>>;

/// A text by its key: saved by the card that shows it.
pub type SetField = Callback<(String, String)>;

pub fn field_value(fields: Fields, name: impl Into<String>) -> Memo<String> {
    let name = name.into();
    Memo::new(move |_| fields.with(|fields| fields.get(&name).cloned().unwrap_or_default()))
}

/// The caption of a page field: the label in bold, its hint muted.
#[component]
pub fn SiteCaption(
    label: String,
    #[prop(optional_no_strip)] hint: Option<String>,
    #[prop(optional)] large: bool,
    /// On a brand-coloured band of the page.
    #[prop(optional)]
    inverse: bool,
) -> impl IntoView {
    let tone = if inverse { "text-on-brand" } else { "text-ink" };
    let muted = if inverse {
        "text-on-brand/80"
    } else {
        "text-ink-muted"
    };
    let size = if large {
        "text-[14.5px] leading-[1.4]"
    } else {
        "text-[11px] leading-snug"
    };
    view! {
        <span class=format!("flex min-w-0 flex-wrap items-baseline gap-x-[7px] gap-y-0.5 font-semibold {tone} {size}")>
            <span>{label}</span>
            {hint.filter(|hint| !hint.is_empty())
                .map(|hint| view! { <small class=format!("text-[11px] font-normal {muted}")>{hint}</small> })}
        </span>
    }
}

/// An input whose own text stays while an older save is being confirmed.
#[derive(Clone, Copy)]
pub struct DraftText {
    value: Signal<String>,
    on_save: Callback<String>,
    draft: StoredValue<Draft>,
}

impl DraftText {
    pub fn new(value: Signal<String>, on_save: Callback<String>) -> Self {
        Self {
            value,
            on_save,
            draft: StoredValue::new(Draft::default()),
        }
    }

    /// Show the saved value unless a newer text is typed or being saved.
    fn follow(self, show: impl Fn(&str) + 'static) {
        Effect::new(move |_| {
            let value = self.value.get();
            if self
                .draft
                .try_update_value(|draft| draft.confirm(&value))
                .unwrap_or(false)
            {
                show(&value);
            }
        });
    }

    pub fn follow_input(self, node: NodeRef<html::Input>) {
        self.follow(move |value| {
            if let Some(input) = node.get() {
                input.set_value(value);
            }
        });
    }

    pub fn follow_area(self, node: NodeRef<html::Textarea>) {
        self.follow(move |value| {
            if let Some(area) = node.get() {
                area.set_value(value);
            }
        });
    }

    pub fn edited(self) {
        self.draft.update_value(Draft::edit);
    }

    pub fn submit(self, next: String) {
        self.draft.update_value(|draft| draft.submit(&next));
        self.on_save.run(next);
    }

    pub fn blur(self, next: String) {
        let value = self.value.get_untracked();
        if self
            .draft
            .try_update_value(|draft| draft.blur(&next, &value))
            .unwrap_or(false)
        {
            self.submit(next);
        }
    }
}

/// A setting of a page card: the caption over a boxed text.
#[component]
pub fn Text(
    #[prop(optional, into)] id: Option<String>,
    label: String,
    #[prop(optional_no_strip)] hint: Option<String>,
    #[prop(optional_no_strip)] title: Option<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(optional)] multiline: bool,
    #[prop(default = 2)] rows: u32,
    #[prop(optional)] pick_cta: bool,
    /// A field of a product page: larger caption, 15 px text.
    #[prop(optional)]
    site: bool,
    /// Extra classes of a `site` field, e.g. the size of a page heading.
    #[prop(optional)]
    input_class: &'static str,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    const CLASS: &str =
        "min-h-[42px] w-full rounded-lg border border-line bg-surface px-[11px] py-[9px]";
    let class = match (site, multiline) {
        (false, _) => CLASS.to_owned(),
        (true, false) => {
            format!(
                "{CLASS} min-w-0 text-[15px] leading-normal placeholder:text-ink-muted {input_class}"
            )
        }
        (true, true) => format!(
            "{CLASS} min-w-0 text-[15px] leading-normal placeholder:text-ink-muted {input_class} min-h-[52px] resize-y"
        ),
    };
    let rows = if site { 1 } else { rows };
    let open = RwSignal::new(false);
    let text = DraftText::new(value, on_save);
    let aria = label.clone();
    let fallback = label.clone();
    let placeholder = Signal::derive(move || {
        let own = placeholder.get();
        if own.is_empty() {
            fallback.clone()
        } else {
            own
        }
    });
    let popup = pick_cta.then_some("dialog");
    let click = move |_| {
        if pick_cta {
            open.set(true);
        }
    };
    let left = Callback::new(move |next| text.blur(next));
    let blur = move |event| on_leave(&event, move |text| left.run(text));
    let field = if multiline {
        let node = NodeRef::new();
        text.follow_area(node);
        view! {
            <textarea node_ref=node class=class rows=rows aria-label=aria placeholder=placeholder aria-haspopup=popup
                on:input=move |_| text.edited() on:click=click on:blur=blur></textarea>
        }
        .into_any()
    } else {
        let node = NodeRef::new();
        text.follow_input(node);
        view! {
            <input node_ref=node class=class aria-label=aria placeholder=placeholder aria-haspopup=popup
                on:input=move |_| text.edited() on:click=click on:blur=blur />
        }
        .into_any()
    };
    view! {
        <label id=id class=if site { "flex min-w-0 flex-col gap-[5px]" } else { "flex flex-col gap-1" } title=title>
            <SiteCaption label hint large=site />
            <span class=if pick_cta { "relative flex items-start gap-1" } else { "contents" }>
                {field}
                {pick_cta.then(|| view! { <CtaPicker open value on_pick=on_save /> })}
            </span>
        </label>
    }
}

/// A page text by key, labelled from `<base>.<name>.{label,hint,placeholder}`.
#[component]
pub fn LocField(
    base: &'static str,
    name: &'static str,
    fields: Fields,
    set_field: SetField,
    #[prop(optional)] multiline: bool,
    #[prop(optional)] site: bool,
) -> impl IntoView {
    let text = |key: &str| t(&format!("{base}.{name}.{key}"));
    view! {
        <Text site label=text("label") hint=Some(text("hint")) value=field_value(fields, name)
            placeholder=text("placeholder") multiline pick_cta=is_cta_key(name)
            on_save=move |value| set_field.run((name.to_owned(), value)) />
    }
}

/// How a text of a company page is drawn while it is typed in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteLook {
    H1,
    H2,
    Text,
    Area,
    Path,
}

impl SiteLook {
    /// The placeholder keeps the weight of the page element it stands for.
    pub const fn class(self) -> &'static str {
        match self {
            Self::H1 => {
                "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted w-full resize-none min-h-11 px-1 py-0.5 text-[clamp(28px,3vw,40px)] leading-[1.2] font-bold tracking-[-0.025em]"
            }
            Self::H2 => {
                "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted w-full resize-none min-h-11 px-1 py-0.5 text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em]"
            }
            Self::Text => {
                "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted w-full min-h-[42px] px-[11px] py-[9px] text-sm leading-[1.45] font-bold"
            }
            Self::Area => {
                "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted w-full min-h-[52px] resize-y px-2.5 py-2 text-sm leading-[1.45] font-bold"
            }
            Self::Path => {
                "min-w-0 rounded-lg border border-line bg-surface placeholder:text-ink-muted w-full min-h-9 px-2.5 py-1.5 text-[13px] font-semibold text-ink-muted"
            }
        }
    }

    const fn multiline(self) -> bool {
        !matches!(self, Self::Text | Self::Path)
    }
}

/// A text of the page typed in place; a multi-line text grows with its content.
/// Another saved value starts a new field, as React's `key`.
#[component]
pub fn SiteInput(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(optional)] multiline: bool,
    #[prop(into)] class: String,
    #[prop(into)] on_save: Callback<String>,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    let class = StoredValue::new(class);
    let field = move |own: String| {
        let initial = own.clone();
        let left = Callback::new(move |next: String| {
            if next != own {
                on_save.run(next);
            }
        });
        let blur = move |event| on_leave(&event, move |text| left.run(text));
        let input = move |event| {
            if let Some(on_input) = on_input {
                on_input.run(event_target_value(&event));
            }
        };
        let class = class.get_value();
        if multiline {
            view! {
                <textarea rows="1" aria-label=label placeholder=placeholder prop:value=initial
                    class=format!("field-sizing-content {class}") on:input=input on:blur=blur></textarea>
            }
            .into_any()
        } else {
            view! {
                <input aria-label=label placeholder=placeholder prop:value=initial class=class
                    on:input=input on:blur=blur />
            }
            .into_any()
        }
    };
    view! { <For each=move || [value.get()] key=|value| value.clone() children=field /> }
}

/// The caption over a text of a company page drawn as the page element `look`.
#[component]
pub fn SiteText(
    label: String,
    #[prop(optional_no_strip)] hint: Option<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] placeholder: String,
    look: SiteLook,
    #[prop(optional)] pick_cta: bool,
    #[prop(optional)] class_name: &'static str,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let placeholder = if placeholder.is_empty() {
        label.clone()
    } else {
        placeholder
    };
    let input = view! {
        <SiteInput label=label.clone() value placeholder multiline=look.multiline() class=look.class() on_save />
    };
    let field = if pick_cta {
        view! {
            <span class="relative flex min-w-0 items-center gap-1">
                {input}
                <CtaPicker open value on_pick=on_save
                    trigger_class="absolute right-2 rounded px-1 text-ink-muted hover:text-ink" />
            </span>
        }
        .into_any()
    } else {
        input.into_any()
    };
    let aria = label.clone();
    view! {
        <div role="group" aria-label=aria class=format!("flex min-w-0 flex-col gap-1 {class_name}")>
            <SiteCaption label hint />
            {field}
        </div>
    }
}

/// A CTA of the page drawn as its button with the text typed in it, «⌄» and «→».
#[component]
pub fn SiteCtaField(
    label: String,
    #[prop(optional, into)] caption: Option<String>,
    #[prop(optional, into)] title: Option<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(optional)] secondary: bool,
    /// On a brand-coloured band of the page.
    #[prop(optional)]
    inverse: bool,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let text = DraftText::new(value, on_save);
    let node = NodeRef::new();
    text.follow_input(node);
    let left = Callback::new(move |next| text.blur(next));
    let look = if inverse {
        "border-on-brand bg-on-brand text-brand"
    } else if secondary {
        "border-brand bg-surface text-brand"
    } else {
        "border-brand bg-brand text-on-brand"
    };
    view! {
        <span title=title
            class=format!("relative inline-flex min-h-[38px] max-w-full items-center gap-[7px] rounded-[7px] border px-[14px] py-[9px] focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-ink {look}")>
            {caption.map(|caption| view! { <span class="text-[11px] leading-snug font-[650] opacity-90">{caption}</span> })}
            <input node_ref=node aria-label=label placeholder=placeholder aria-haspopup="dialog"
                class="field-sizing-content max-w-[42ch] min-w-[6ch] border-0 bg-transparent p-0 text-[13px] font-semibold text-inherit outline-none placeholder:text-current placeholder:opacity-70"
                on:input=move |_| text.edited()
                on:click=move |_| open.set(true)
                on:blur=move |event| on_leave(&event, move |text| left.run(text)) />
            <CtaPicker open value on_pick=move |picked| text.submit(picked)
                trigger_class="rounded px-1 text-current opacity-80 hover:opacity-100" />
            <span aria-hidden="true" class="text-[17px] leading-none">"→"</span>
        </span>
    }
}

/// How `SiteLocField` draws its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Look(SiteLook),
    Cta,
    SecondCta,
}

/// A page text by key on a company page, labelled as `LocField`: typed in place,
/// or as the page's button with «CTA» in it.
#[component]
pub fn SiteLocField(
    base: &'static str,
    name: &'static str,
    fields: Fields,
    set_field: SetField,
    place: Place,
    #[prop(optional)] class_name: &'static str,
) -> impl IntoView {
    let text = |key: &str| t(&format!("{base}.{name}.{key}"));
    let (label, hint, placeholder) = (text("label"), text("hint"), text("placeholder"));
    let value = field_value(fields, name);
    let on_save = move |value| set_field.run((name.to_owned(), value));
    match place {
        Place::Look(look) => view! {
            <SiteText label hint=Some(hint) value placeholder look pick_cta=is_cta_key(name) class_name on_save />
        }
        .into_any(),
        _ => view! {
            <span class=format!("flex min-w-0 {class_name}")>
                <SiteCtaField title=format!("{label} · {hint}") label caption=ts("cta") value placeholder
                    secondary=place == Place::SecondCta on_save />
            </span>
        }
        .into_any(),
    }
}

/// The texts of one page and how to save one.
#[derive(Clone, Copy)]
pub struct PageTexts {
    /// The labels of the page's own texts.
    pub base: &'static str,
    pub fields: Fields,
    pub set_field: SetField,
}

impl PageTexts {
    pub fn wide(self, name: &'static str, place: Place, class_name: &'static str) -> impl IntoView {
        let Self {
            base,
            fields,
            set_field,
        } = self;
        view! { <SiteLocField base name fields set_field place class_name /> }
    }

    pub fn at(self, name: &'static str, look: SiteLook) -> impl IntoView {
        self.wide(name, Place::Look(look), "")
    }

    /// A page setting, not a page block. Every page has the same ones.
    pub fn setting(self, name: &'static str) -> AnyView {
        self.draw_setting(name, false)
    }

    /// The same on a product page.
    pub fn site_setting(self, name: &'static str) -> AnyView {
        self.draw_setting(name, true)
    }

    fn draw_setting(self, name: &'static str, site: bool) -> AnyView {
        let Self {
            fields, set_field, ..
        } = self;
        view! {
            <LocField site base="analytics.siteAudit.home.fields" name fields set_field multiline=name != "page_title" />
        }
        .into_any()
    }

    pub fn value(self, name: impl Into<String>) -> Memo<String> {
        field_value(self.fields, name)
    }

    pub fn set(self, name: impl Into<String>, value: impl Into<String>) {
        self.set_field.run((name.into(), value.into()));
    }
}
