use leptos::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
}

impl ButtonVariant {
    fn classes(self) -> &'static str {
        match self {
            Self::Primary => "bg-brand text-on-brand hover:bg-brand-hover disabled:opacity-60",
            Self::Secondary => {
                "border border-line bg-surface text-ink hover:bg-canvas disabled:opacity-60"
            }
            Self::Ghost => "text-ink-muted hover:bg-canvas hover:text-ink",
        }
    }
}

/// Additional native attributes and events are forwarded to the button itself.
#[component]
pub fn Button(
    #[prop(default = ButtonVariant::Primary.into(), into)] variant: Signal<ButtonVariant>,
    #[prop(optional, into)] class_name: TextProp,
    #[prop(default = "button".to_owned(), into)] button_type: String,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type=button_type
            class=move || format!(
                "inline-flex h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-medium transition-colors disabled:cursor-not-allowed {} {}",
                variant.get().classes(),
                class_name.get(),
            )
        >
            {children()}
        </button>
    }
}

#[component]
pub fn Card(
    #[prop(optional, into)] class_name: TextProp,
    #[prop(optional, into)] id: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div id=id class=move || format!("rounded-xl border border-line bg-surface {}", class_name.get())>
            {children()}
        </div>
    }
}

#[component]
pub fn Alert(children: Children) -> impl IntoView {
    view! {
        <div role="alert" class="rounded-lg border border-status-problem/30 bg-status-problem/5 px-3 py-2 text-sm text-status-problem">
            {children()}
        </div>
    }
}

#[component]
pub fn Skeleton(#[prop(optional, into)] class_name: TextProp) -> impl IntoView {
    view! {
        <div aria-hidden="true" class=move || format!("animate-pulse rounded-md bg-line/70 {}", class_name.get()) />
    }
}

/// Shared styling of the React status pill and traffic service pill. The caller
/// supplies the existing localized label, since the two vocabularies differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKind {
    NotStarted,
    InProgress,
    Ready,
    Problem,
    NotRequired,
    Recheck,
}

impl StatusKind {
    fn classes(self) -> &'static str {
        match self {
            Self::NotStarted => "border-line text-ink-muted",
            Self::InProgress | Self::Recheck => "border-status-work/40 text-status-work",
            Self::Ready => "border-status-ready/40 text-status-ready",
            Self::Problem => "border-status-problem/40 text-status-problem",
            Self::NotRequired => "border-line text-ink-faint",
        }
    }
}

#[component]
pub fn StatusPill(
    #[prop(into)] status: Signal<StatusKind>,
    #[prop(into)] label: TextProp,
) -> impl IntoView {
    view! {
        <span class=move || format!("shrink-0 rounded-full border px-2 py-0.5 text-xs font-medium {}", status.get().classes())>
            {move || label.get().to_string()}
        </span>
    }
}
