use leptos::prelude::*;

use crate::i18n::{Options, t, translate};

/// A titled group of gate blocks.
/// `scope` is `company` or `product`; `label_id` must be unique on the page.
#[component]
pub fn WorkflowGroup(
    #[prop(into)] title: String,
    scope: &'static str,
    #[prop(into)] label_id: String,
    #[prop(optional)] hide_title: bool,
    children: Children,
) -> impl IntoView {
    let heading = translate(
        "gates.workflow.label",
        Options {
            args: &[
                ("title", &title),
                ("scope", &t(&format!("gates.workflow.{scope}"))),
            ],
            ..Default::default()
        },
    );
    let heading_id = label_id.clone();
    view! {
        <section aria-labelledby=label_id class="flex min-w-0 flex-col gap-2">
            <h3 id=heading_id class=if hide_title { "sr-only" } else { "text-sm font-semibold text-ink-muted" }>{heading}</h3>
            {children()}
        </section>
    }
}
