//! «Источник»: where the phrase goes (its JTBD group and «Семантика страницы»),
//! set by hand in a popover, and below it where the phrase came from.

use guru_ui::{Popover, PopoverAlign};

use super::*;

/// Where a source link «↗» leads (Gate 0 is a jump to its block).
fn open_source(source: ProductDemandSource) {
    match source {
        ProductDemandSource::Gate0 => jump("product"),
        ProductDemandSource::ProductPage => open_page("product-card-block"),
        ProductDemandSource::ServicePage => open_page("service-page-block"),
        ProductDemandSource::Card => open_page("product-card-candidates"),
    }
}

#[component]
pub(super) fn SourceCell(
    row: Memo<ProductDemandPhrase>,
    additional: Additional,
    /// Why «Семантика страницы» cannot be ticked.
    blocked: Memo<Option<String>>,
    assign: Callback<String>,
    set_on_page: Callback<bool>,
) -> impl IntoView {
    let anchor = NodeRef::<html::Button>::new();
    let key = row.with_untracked(|p| p.key.clone());
    let saved = StoredValue::new(disclosure_preference::<bool>(Some(&format!(
        "demand-phrase:{key}"
    ))));
    let open = Memo::new(move |_| saved.with_value(|saved| saved.get()).unwrap_or(false));
    let set_open = move |open: bool| saved.with_value(|saved| saved.set(open));
    let jtbd = Memo::new(move |_| {
        row.with(|p| {
            if p.bucket == "primary" || p.bucket.starts_with("additional:") {
                p.bucket.clone()
            } else {
                "pending".to_owned()
            }
        })
    });
    let label = Memo::new(move |_| row.with(|p| source_label(additional, p)));
    let title = move || {
        let phrase = row.with(|p| p.phrase.clone());
        td_args("source.of", &[("phrase", &phrase), ("value", &label.get())])
    };
    let border = move || {
        if row.with(|p| p.membership) == ProductDemandMembership::Both {
            "border-brand"
        } else {
            "border-line"
        }
    };
    let origins = Memo::new(move |_| row.with(|p| p.sources.clone()));
    let origin = |(index, source): (usize, ProductDemandSource)| {
        view! {
            <span>
                {(index > 0).then(|| view! { <span aria-hidden="true">"· "</span> })}
                <button type="button" class="underline" title=td("sourceTitle") on:click=move |_| open_source(source)>
                    {td(&format!("sources.{}", source.as_str()))}{" "}<span aria-hidden="true">"↗"</span>
                </button>
            </span>
        }
    };
    let new = Memo::new(move |_| row.with(|p| p.new_from_import));
    let analysis =
        Memo::new(move |_| row.with(|p| p.sources.is_empty() && !p.new_from_import && p.stored));
    view! {
        <div class="flex min-w-0 flex-col gap-1">
            <button node_ref=anchor type="button" aria-haspopup="dialog" aria-expanded=move || open.get().to_string()
                aria-label=title
                class=move || format!(
                    "flex items-center justify-between gap-1 rounded-lg border bg-surface px-2 py-1 text-left text-xs {}",
                    border()
                )
                on:click=move |_| set_open(!open.get_untracked())>
                <span class="truncate">{move || label.get()}</span>
                <span aria-hidden="true">"▾"</span>
            </button>
            <small class="flex flex-wrap items-center gap-x-1 text-xs text-ink-muted">
                {move || origins.get().into_iter().enumerate().map(origin).collect_view()}
                {move || new.get().then(|| view! {
                    <span class="rounded-full border border-status-progress px-1.5" title=td("newFromImportHint")>
                        {td("source.importedNew")}
                    </span>
                })}
                {move || analysis.get().then(|| view! { <span>{td("source.analysis")}</span> })}
            </small>
            <Popover anchor open on_close=Callback::new(move |()| set_open(false)) align=PopoverAlign::End
                role=Some("dialog".to_owned()) aria_label=Some(td("source.title"))
                class_name="flex w-64 flex-col gap-3 text-sm">
                <Choices row additional blocked jtbd assign set_on_page />
            </Popover>
        </div>
    }
}

/// The JTBD group and the page. Both show the saved choice until the server has
/// answered.
#[component]
fn Choices(
    row: Memo<ProductDemandPhrase>,
    additional: Additional,
    blocked: Memo<Option<String>>,
    jtbd: Memo<String>,
    assign: Callback<String>,
    set_on_page: Callback<bool>,
) -> impl IntoView {
    let name = StoredValue::new(format!("jtbd-{}", row.with_untracked(|p| p.key.clone())));
    let groups = Memo::new(move |_| {
        let mut groups = vec!["pending".to_owned(), "primary".to_owned()];
        additional.with(|a| groups.extend(a.iter().map(|(id, _)| bucket_of(*id))));
        groups
    });
    let node = NodeRef::<html::Fieldset>::new();
    let choose = move |group: &str| {
        assign.run(group.to_owned());
        if let Some(node) = node.get_untracked() {
            let groups = groups.get_untracked();
            restore_radios(&node, |index, _| {
                jtbd.with_untracked(|jtbd| groups.get(index) == Some(jtbd))
            });
        }
    };
    let group = move |group: String| {
        let id = group.clone();
        let checked = Memo::new(move |_| jtbd.with(|jtbd| *jtbd == id));
        let id = group.clone();
        view! {
            <label class="flex items-center gap-2">
                <input type="radio" name=name.get_value() prop:checked=move || checked.get()
                    on:change=move |_| choose(&group) />
                {move || bucket_label(additional, &id)}
            </label>
        }
    };
    let on_page = Memo::new(move |_| row.with(|p| p.on_page));
    let reason = Memo::new(move |_| blocked.get().filter(|_| !on_page.get()));
    let change = move |event| {
        let next = event_target_checked(&event);
        event_target::<web_sys::HtmlInputElement>(&event).set_checked(on_page.get_untracked());
        set_on_page.run(next);
    };
    view! {
        <fieldset node_ref=node class="flex flex-col gap-1">
            <legend class="mb-1 text-xs text-ink-muted">{td("source.jtbd")}</legend>
            <For each=move || groups.get() key=|key| key.clone() let:key>{group(key)}</For>
        </fieldset>
        <label class="flex items-start gap-2 border-t border-line pt-2" title=move || blocked.get()>
            <input type="checkbox" class="mt-1" prop:checked=move || on_page.get()
                disabled=move || reason.with(Option::is_some) on:change=change />
            <span class="flex flex-col">
                {td("source.page")}
                {move || reason.get().map(|reason| view! { <small class=MUTED>{reason}</small> })}
            </span>
        </label>
    }
}
