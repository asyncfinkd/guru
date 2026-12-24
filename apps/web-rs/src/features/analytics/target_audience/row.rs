//! One row of a portrait: the saved text, its history and its editor.

use guru_ui::disclosure_preference;

use super::approve::ApproveEditor;
use super::icon::{Icon, icon};
use super::panel::BlurEditor;
use super::*;
use crate::features::analytics::audience_view::{items, preview};
use crate::features::gates::jump;
use crate::features::starting_point::offer_history::offer_history;
use crate::forms::serial_save::js_trim;
use crate::i18n::{Options, translate};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    /// The portrait's own text.
    Need(AudienceField),
    /// Read from the linked offer.
    Benefit,
    /// «Оффер»: the linked offer's wording, else the portrait's own.
    Value,
    Cta(OfferWording),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Row {
    field: &'static str,
    kind: Kind,
}

impl Row {
    pub(super) const fn new(field: &'static str, kind: Kind) -> Self {
        Self { field, kind }
    }

    fn raw(self, segment: &AudienceSegment) -> String {
        let offer = segment.offer.as_ref();
        let text = match (self.kind, self.field) {
            (Kind::Need(AudienceField::Jtbd), _) => Some(&segment.jtbd),
            (Kind::Need(AudienceField::Problem), _) => Some(&segment.problem),
            (Kind::Need(AudienceField::Criteria), _) => Some(&segment.criteria),
            (Kind::Need(_), _) => Some(&segment.objections),
            (Kind::Value, _) => Some(&segment.value),
            (Kind::Benefit, "rational") => offer.map(|o| &o.rational),
            (Kind::Benefit, "irrational") => offer.map(|o| &o.irrational),
            (Kind::Benefit, _) => offer.map(|o| &o.social),
            (Kind::Cta(OfferWording::CtaPrimary), _) => offer.map(|o| &o.cta_primary),
            (Kind::Cta(OfferWording::CtaSecondary), _) => offer.map(|o| &o.cta_secondary),
            (Kind::Cta(_), _) => offer.map(|o| &o.cta_alternative),
        };
        text.cloned().unwrap_or_default()
    }
}

/// `audienceRowValue`.
#[derive(Debug, Clone, PartialEq)]
struct Shown {
    has_offer: bool,
    linked: bool,
    /// The wording that is approved instead of edited.
    wording: Option<OfferWording>,
    editable: bool,
    empty: bool,
    missing: bool,
    display: String,
    rest: Vec<String>,
}

impl Shown {
    fn new(row: Row, segment: &AudienceSegment) -> Self {
        let raw = row.raw(segment);
        let has_offer = segment.offer.is_some();
        let wording = match row.kind {
            Kind::Value if has_offer => Some(OfferWording::Unified),
            Kind::Cta(wording) if has_offer => Some(wording),
            _ => None,
        };
        let need = matches!(row.kind, Kind::Need(_));
        let editable = need
            || wording.is_some()
            || (row.kind == Kind::Value && !has_offer && segment.value_editable);
        let empty = js_trim(&raw).is_empty();
        let missing = !need && !has_offer && !editable && empty;
        let (text, rest) = preview(&items(&raw, row.field), row.field);
        let display = if !missing && !text.is_empty() {
            text
        } else if !missing && editable {
            tu("addValue")
        } else {
            tu("noData")
        };
        Self {
            has_offer,
            linked: segment.linked,
            wording,
            editable,
            empty,
            missing,
            display,
            rest,
        }
    }

    fn class(&self) -> String {
        format!(
            "flex min-w-0 flex-1 items-center gap-1 text-left {}",
            if self.empty || self.missing {
                "text-ink-faint"
            } else {
                ""
            }
        )
    }

    fn press(&self) -> Press {
        if self.empty && self.editable {
            Press::Edit
        } else if self.wording.is_some() {
            Press::History
        } else if !self.rest.is_empty() {
            Press::Expand
        } else {
            Press::None
        }
    }

    fn action(&self, kind: Kind) -> Option<Action> {
        if kind == Kind::Benefit && self.has_offer {
            Some(Action::Source)
        } else if let Some(wording) = self.wording {
            Some(Action::Refine(wording))
        } else if self.missing {
            Some(Action::Missing(self.linked))
        } else if !self.empty && self.editable {
            Some(Action::Edit)
        } else {
            None
        }
    }
}

/// What a click on the text does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Press {
    Edit,
    History,
    Expand,
    None,
}

/// The icon button after the text.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Source,
    Refine(OfferWording),
    Missing(bool),
    Edit,
}

impl Action {
    /// `title` and `aria-label`.
    fn labels(self, label: &str) -> (String, String) {
        let with_label = |key: &str| tu_args(key, &[("label", label)]);
        match self {
            Self::Source => (tu("benefitSource"), with_label("benefitSourceAria")),
            Self::Refine(OfferWording::Unified) => (tu("refineOffer"), tu("refineOffer")),
            Self::Refine(_) => (with_label("refine"), with_label("refine")),
            Self::Missing(true) => (tu("noOffer"), tu("noOfferAria")),
            Self::Missing(false) => (tu("notLinkedSource"), tu("notLinkedAria")),
            Self::Edit => (with_label("edit"), with_label("editAria")),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Source => Icon::Source,
            Self::Refine(_) | Self::Edit => Icon::Edit,
            Self::Missing(_) => Icon::Link,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    Read,
    Approve(OfferWording),
    Edit,
}

#[component]
pub(super) fn AudienceRow(
    editor: Editor,
    segment: Memo<AudienceSegment>,
    row: Row,
    on_missing: Callback<()>,
) -> impl IntoView {
    let id = segment.with_untracked(|s| s.id);
    let field = row.field;
    let label = tu(&format!("fields.{field}"));
    let raw = Memo::new(move |_| segment.with(|s| row.raw(s)));
    let shown = Memo::new(move |_| segment.with(|s| Shown::new(row, s)));
    let editing = RwSignal::new(false);
    let mode = Memo::new(move |_| match shown.with(|s| s.wording) {
        _ if !editing.get() => Mode::Read,
        Some(wording) => Mode::Approve(wording),
        None => Mode::Edit,
    });
    let save = Callback::new(move |value| {
        // Only a portrait's own texts open the plain editor.
        let field = match row.kind {
            Kind::Need(field) => field,
            _ => AudienceField::Value,
        };
        editor.set_field(id, field, value);
    });
    let name = label.clone();
    let body = move || {
        match mode.get() {
        Mode::Approve(wording) => view! {
            <ApproveEditor editor segment=id wording label=name.clone() initial=raw open=editing />
        }
        .into_any(),
        Mode::Edit => view! {
            <BlurEditor value=raw open=editing save rows="3"
                class="w-full resize-y rounded-lg border border-line bg-surface px-2 py-1"
                placeholder=tu("addValue") />
        }
        .into_any(),
        Mode::Read => view! {
            <Saved segment row shown label=name.clone() on_edit=Callback::new(move |()| editing.set(true)) on_missing />
        }
        .into_any(),
    }
    };
    view! {
        <div class="grid grid-cols-[7rem_1fr] gap-2 border-t border-line py-2 first:border-t-0">
            <span class="text-xs text-ink-muted">{label}</span>
            <div class="flex min-w-0 flex-col gap-1">{body}</div>
        </div>
    }
}

#[component]
fn Saved(
    segment: Memo<AudienceSegment>,
    row: Row,
    shown: Memo<Shown>,
    label: String,
    on_edit: Callback<()>,
    on_missing: Callback<()>,
) -> impl IntoView {
    let id = segment.with_untracked(|s| s.id);
    let field = row.field;
    let expanded = StoredValue::new(disclosure_preference::<bool>(Some(&format!(
        "audience:{id}:{field}"
    ))));
    let history = StoredValue::new(disclosure_preference::<bool>(Some(&format!(
        "audience-history:{id}:{field}"
    ))));
    let is_expanded = move || expanded.get_value().get().unwrap_or(false);
    let is_history = move || history.get_value().get().unwrap_or(false);
    let press = Memo::new(move |_| shown.with(Shown::press));
    let display = move || shown.with(|s| s.display.clone());
    let class = move || shown.with(Shown::class);
    let click = move |_| match press.get_untracked() {
        Press::Edit => on_edit.run(()),
        Press::History => history.get_value().set(!untrack(is_history)),
        Press::Expand => expanded.get_value().set(!untrack(is_expanded)),
        Press::None => {}
    };
    let pressable = Memo::new(move |_| press.get() != Press::None);
    let expandable = Memo::new(move |_| press.get() == Press::Expand);
    let more = move || {
        translate(
            "analytics.audience.more",
            Options {
                count: Some(shown.with(|s| s.rest.len()) as f64),
                ..Default::default()
            },
        )
    };
    let text = move || {
        if expandable.get() {
            view! {
                <span class="truncate">{display}</span>
                <small class="shrink-0 text-xs text-ink-muted">{more}</small>
                {icon(Icon::Expand)}
            }
            .into_any()
        } else {
            display.into_any()
        }
    };
    let value = move || {
        if pressable.get() {
            view! {
                <button type="button" class=class
                    aria-expanded=move || match press.get() {
                        Press::History => Some(is_history().to_string()),
                        Press::Expand => Some(is_expanded().to_string()),
                        Press::Edit | Press::None => None,
                    }
                    on:click=click>
                    {text}
                </button>
            }
            .into_any()
        } else {
            view! { <span class=move || format!("{} whitespace-pre-line", class())>{display}</span> }.into_any()
        }
    };
    let action = Memo::new(move |_| shown.with(|s| s.action(row.kind)));
    let has_action = Memo::new(move |_| action.get().is_some());
    let act = move |_| match action.get_untracked() {
        Some(Action::Source) => jump("offer"),
        Some(Action::Refine(_) | Action::Edit) => on_edit.run(()),
        Some(Action::Missing(_)) => on_missing.run(()),
        None => {}
    };
    let labels = {
        let label = label.clone();
        Memo::new(move |_| action.get().map(|action| action.labels(&label)))
    };
    let versions = Memo::new(move |_| {
        segment.with(|s| {
            let wording = shown.with(|shown| shown.wording)?;
            let legacy = match wording {
                OfferWording::Unified => s.legacy_value.clone(),
                _ => String::new(),
            };
            Some((wording, s.offer.as_ref()?.history.clone(), legacy))
        })
    });
    let history_open = Memo::new(move |_| is_history());
    let rest = Memo::new(move |_| shown.with(|s| s.rest.clone()));
    let expanded_rest = Memo::new(move |_| is_expanded() && rest.with(|rest| !rest.is_empty()));
    view! {
        <div class="flex items-start gap-1">
            {value}
            {move || has_action.get().then(|| view! {
                <button type="button" class=ICON_BUTTON title=move || labels.get().map(|l| l.0)
                    aria-label=move || labels.get().map(|l| l.1) on:click=act>
                    {move || action.get().map(|action| icon(action.icon()))}
                </button>
            })}
        </div>
        {move || history_open.get().then(|| versions.get()).flatten().and_then(|(wording, versions, legacy)| {
            offer_history(&versions, wording, &label, &legacy)
        })}
        {move || expanded_rest.get().then(|| view! {
            <ul class="list-disc pl-5 text-xs">
                {move || rest.get().into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}
            </ul>
        })}
    }
}
