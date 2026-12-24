//! The JTBD tabs, search, export, copy, «Источник» filter and import.

use super::*;

const TOOL: &str = "rounded-lg border border-line px-2 py-1 text-xs disabled:opacity-50";

/// CSV, XLS and XLSX as the legacy file input accepts them.
pub(super) const METRICS_FILES: &str = ".csv,.xls,.xlsx,text/csv,text/plain,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

#[component]
pub(super) fn FilterBar(screen: Screen, data: Data, additional: Additional) -> impl IntoView {
    let Screen { editor, filter, .. } = screen;
    let tabs = Memo::new(move |_| {
        let mut tabs = vec!["all".to_owned(), "primary".to_owned()];
        additional.with(|a| tabs.extend(a.iter().map(|(id, _)| bucket_of(*id))));
        tabs.push("outside".to_owned());
        tabs
    });
    let tab = move |key: String| {
        let id = key.clone();
        let label = move || {
            if id == "all" {
                td("all")
            } else {
                bucket_label(additional, &id)
            }
        };
        let id = key.clone();
        let count = move || data.with(|d| d.counts.get(&id).copied().unwrap_or_default());
        let id = key.clone();
        let pressed = Memo::new(move |_| filter.with(|filter| *filter == id));
        view! {
            <button type="button" aria-pressed=move || pressed.get().to_string()
                class=move || format!(
                    "rounded-lg border px-2 py-1 text-xs {}",
                    if pressed.get() { "border-brand bg-brand/10" } else { "border-line" }
                )
                on:click=move |_| filter.set(key.clone())>
                {label}{" "}<b>{count}</b>
            </button>
        }
    };
    let no_jtbd = Memo::new(move |_| data.with(|d| d.jtbd.is_empty()));
    let room = Memo::new(move |_| additional.with(|a| a.len() < 3));
    let add = move |_| {
        let api = editor.queries.get_value().api();
        let request = async move { api.create_jtbd(editor.project, editor.product).await };
        editor.run_jtbd(request, move |created| {
            filter.try_set(bucket_of(created.id));
        });
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <div role="group" aria-label=td("filterGroup") class="flex flex-wrap gap-1">
                <For each=move || tabs.get() key=|key| key.clone() let:key>{tab(key)}</For>
            </div>
            {move || room.get().then(|| view! {
                <button type="button" class=TOOL disabled=move || no_jtbd.get()
                    title=move || no_jtbd.get().then(|| td("addJtbdDisabled")) on:click=add>
                    {td("addJtbd")}
                </button>
            })}
        </div>
    }
}

#[component]
pub(super) fn Controls(
    screen: Screen,
    data: Data,
    additional: Additional,
    visible: Memo<Vec<ProductDemandPhrase>>,
    new_count: Memo<usize>,
) -> impl IntoView {
    let Screen {
        editor,
        filter,
        search,
        narrow,
        copy,
        ..
    } = screen;
    let empty = Memo::new(move |_| visible.with(Vec::is_empty));
    let export = move |_| {
        let mut headers = vec![td("keyword")];
        headers.extend(METRICS.map(metric_label));
        headers.extend([td("relevance"), td("source.title")]);
        let rows: Vec<_> = untrack(|| {
            visible.with(|visible| {
                let row = |p: &ProductDemandPhrase| {
                    let rating = if p.not_relevant {
                        "not_relevant"
                    } else {
                        p.relevance.map_or("none", Relevance::as_str)
                    };
                    let mut values = p.values.clone();
                    values.push(td(&format!("relevanceValues.{rating}")));
                    values.push(source_label(additional, p));
                    (p.phrase.clone(), values)
                };
                visible.iter().map(row).collect()
            })
        });
        let csv = demand_csv(
            &headers,
            rows.iter().map(|(phrase, values)| (phrase, values)),
        );
        let product = editor.product.to_string();
        let file = data.with_untracked(|d| {
            filter.with_untracked(|filter| export_file_name(&d.name, &product, filter))
        });
        let _ = download(&file, &format!("\u{feff}{csv}"), "text/csv;charset=utf-8");
    };
    let copy_all = move |_| {
        let words: Vec<_> =
            visible.with_untracked(|v| v.iter().map(|p| p.phrase.clone()).collect());
        leptos::task::spawn_local(async move {
            copy.try_set(if write_clipboard(&words.join("\n")).await {
                td_args("copied", &[("phrases", &phrases(words.len()))])
            } else {
                td("copyFailed")
            });
            set_timeout(
                move || {
                    copy.try_set(String::new());
                },
                Duration::from_millis(1600),
            );
        });
    };
    let copy_label = move || {
        Some(copy.get())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| td("copy"))
    };
    let memberships = [
        ProductDemandMembership::Jtbd,
        ProductDemandMembership::Page,
        ProductDemandMembership::Both,
        ProductDemandMembership::Neither,
    ];
    let select = NodeRef::<html::Select>::new();
    let membership = move || narrow.with(|n| n.membership.map_or("all", |m| m.as_str()).to_owned());
    use_controlled_select(select, Signal::derive(membership).into());
    let has_new = Memo::new(move |_| new_count.get() > 0);
    view! {
        <div class="flex flex-wrap items-end gap-2">
            <label class="flex flex-col gap-1 text-xs">
                <span>{td("search")}</span>
                <input type="search" class="rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                    placeholder=td("searchPlaceholder") prop:value=move || search.get()
                    on:input=move |event| search.set(event_target_value(&event)) />
            </label>
            <button type="button" class=TOOL disabled=move || empty.get() on:click=export>{td("export")}</button>
            <button type="button" class=TOOL disabled=move || empty.get() on:click=copy_all>{copy_label}</button>
            <label class="flex flex-col gap-1 text-xs">
                <span>{td("source.title")}</span>
                <select node_ref=select aria-label=td("membershipFilter")
                    class="rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                    on:change=move |event| {
                        let next = event_target_value(&event);
                        let membership = memberships.into_iter().find(|m| m.as_str() == next);
                        narrow.update(|narrow| narrow.membership = membership);
                    }>
                    <option value="all">{td("membershipAll")}</option>
                    {memberships.map(|m| view! {
                        <option value=m.as_str()>{td(&format!("membership.{}", m.as_str()))}</option>
                    }).collect_view()}
                </select>
            </label>
            {move || has_new.get().then(|| view! {
                <label class="flex items-center gap-1 self-center text-xs">
                    <input type="checkbox" prop:checked=move || narrow.with(|n| n.new_only)
                        on:change=move |event| {
                            let next = event_target_checked(&event);
                            narrow.update(|narrow| narrow.new_only = next);
                        } />
                    {move || td_args("newOnly", &[("count", &new_count.get().to_string())])}
                </label>
            })}
            <MetricsImport screen last=Signal::derive(move || data.with(|d| d.last_import.clone())) />
        </div>
    }
}

/// «Импорт CSV/XLS/XLSX с метриками»: the server reads the rows by its rules
/// for the open tab. Port of `product-demand-import.tsx`.
#[component]
fn MetricsImport(screen: Screen, last: Signal<Option<ProductDemandImport>>) -> impl IntoView {
    let Screen { editor, filter, .. } = screen;
    let last = Memo::new(move |_| last.get());
    let file = NodeRef::<html::Input>::new();
    let on_file = move |_| {
        let Some(chosen) = take_file(file) else {
            return;
        };
        let api = editor.queries.get_value().api();
        let filter = filter.get_untracked();
        let request = async move {
            let body = ProductDemandImportInput {
                file_name: chosen.name(),
                rows: read_table(&api, &chosen).await?,
                filter: Some(filter),
            };
            api.import_product_demand(editor.project, editor.product, &body)
                .await
        };
        editor.run(request, |_| ());
    };
    let result = move || {
        last.get().map(|last| {
            let args = [
                ("matched", &*last.matched.to_string()),
                ("created", &*last.created.to_string()),
                ("service", &*last.unmatched.len().to_string()),
            ];
            view! { <small class=MUTED>{td_args("lastImport", &args)}</small> }
        })
    };
    let unmatched = move || last.get().map(|last| last.unmatched).unwrap_or_default();
    let has_unmatched = Memo::new(move |_| !unmatched().is_empty());
    view! {
        <button type="button" class=SMALL_BUTTON on:click=move |_| {
            if let Some(input) = file.get_untracked() { input.click(); }
        }>{td("importMetrics")}</button>
        <input node_ref=file type="file" accept=METRICS_FILES hidden on:change=on_file />
        {result}
        {move || has_unmatched.get().then(|| view! {
            <Disclosure preference="product-demand-import:MetricsImport" class_name="basis-full text-xs">
                <summary class="cursor-pointer">
                    {move || td_args("unmatched", &[("count", &unmatched().len().to_string())])}
                </summary>
                <div class="mt-1 flex flex-wrap gap-1">
                    {move || unmatched().into_iter().map(|u| view! {
                        <span class="rounded border border-line px-1">{u.phrase}</span>
                    }).collect_view()}
                </div>
                <small class="text-ink-muted">{td("unmatchedNote")}</small>
            </Disclosure>
        })}
    }
}

/// The chosen file; the input is emptied, so the same one can be chosen again.
pub(super) fn take_file(input: NodeRef<html::Input>) -> Option<web_sys::File> {
    let input = input.get_untracked()?;
    let chosen = input.files().and_then(|files| files.get(0));
    input.set_value("");
    chosen
}
