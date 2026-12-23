use guru_contracts::{GateDefinition, Uuid};
use leptos::prelude::*;

use super::GateExports;
use crate::i18n::{Options, translate};

/// The header of Gates 0–4 and 6: «Ворота N», the title and the exports. Gate 0
/// passes its progress line as the child. Gate 5 has its own header and places
/// `GateExports` separately.
#[component]
pub fn GateHeader(
    gate: GateDefinition,
    project: Uuid,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let number = translate(
        "gates.number",
        Options {
            args: &[("n", &gate.display_number.to_string())],
            ..Default::default()
        },
    );
    view! {
        <header>
            <p class="text-sm font-medium text-ink-muted">{number}</p>
            <h1 class="mt-1 text-2xl font-semibold">{gate.title.clone()}</h1>
            <GateExports gate project />
            {children.map(|children| children())}
        </header>
    }
}
