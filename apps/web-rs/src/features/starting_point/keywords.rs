//! Gate 0 «Фундамент ключевых слов · Компания» and «· Продукт/Услуга». Port of
//! `keywords.tsx` and `use-keyword-draft.ts`: phrases with serial saves,
//! confirmation, generation and CSV export/import; a product's list also shows
//! overlaps with other products and pins a phrase to one of them. The API reads
//! XLS/XLSX files.

use std::collections::HashMap;

use guru_api_client::ApiError;
use guru_contracts::{
    ImportMode, ImportRequest, Keyword, KeywordFoundation, KeywordOverlap, KeywordOwnerRequest,
    KeywordRequest, Uuid,
};
use guru_ui::{
    Alert, Button, ButtonVariant, Dialog, Popover, PopoverAlign, confirm, use_auto_grow,
};
use leptos::{html, prelude::*};
use wasm_bindgen_futures::JsFuture;

use super::company::{error_message, ta};
use super::goals::{act, invalidate, response_ignored};
use super::keyword_csv::{
    ParsedKeywords, is_keyword_file, is_spreadsheet, keywords_csv, keywords_file_name,
    parse_keyword_csv, parse_keyword_tables, product_keywords_file_name,
};
use super::product_model::overlap_owners;
use super::segments::SegmentationSkeleton;
use crate::features::analytics::unit_economics_view::download;
use crate::forms::serial_save::{Serial, conflict_current, field_error, is_conflict};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

fn tk(key: &str) -> String {
    t(&format!("startingPoint.keywords.{key}"))
}

fn count(key: &str, count: impl ToString) -> String {
    ta(
        &format!("startingPoint.keywords.{key}"),
        &[("count", &count.to_string())],
    )
}

fn tpk(key: &str) -> String {
    t(&format!("startingPoint.product.keywords.{key}"))
}

fn tpka(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("startingPoint.product.keywords.{key}"), args)
}

/// The product of a product list: its id and current name.
pub type ProductRef = (Uuid, Signal<String>);

fn alert(message: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.alert_with_message(message);
    }
}

#[component]
pub fn KeywordFoundationBlock(
    project: Uuid,
    #[prop(optional)] product: Option<ProductRef>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let foundation = match product {
        Some((product, _)) => queries
            .product_keywords
            .observe(move || cache.product_key(Some(project), Some(product))),
        None => queries
            .company_keywords
            .observe(move || cache.project_key(Some(project))),
    };
    let project_query = queries
        .project
        .observe(move || cache.project_key(Some(project)));
    let name = Signal::derive(move || project_query.data().map(|p| p.name).unwrap_or_default());
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if foundation.error().is_some() {
            0
        } else if foundation.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || foundation.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        _ => {
            let data = Memo::new(move |previous: Option<&KeywordFoundation>| {
                foundation.data().or_else(|| previous.cloned()).expect("mounted with data")
            });
            view! { <Keywords project product name data queries=queries.get_value() /> }.into_any()
        }
    })
    .into_any()
}

#[derive(Clone)]
struct Pending {
    parsed: ParsedKeywords,
    file_name: String,
}

#[component]
fn Keywords(
    project: Uuid,
    product: Option<ProductRef>,
    name: Signal<String>,
    data: Memo<KeywordFoundation>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let action_error = RwSignal::new(None::<ApiError>);
    let pending = RwSignal::new(None::<Pending>);
    let focus_id = RwSignal::new(None::<Uuid>);
    let file = NodeRef::<html::Input>::new();
    let ids =
        Memo::new(move |_| data.with(|d| d.keywords.iter().map(|k| k.id).collect::<Vec<_>>()));
    let by_id = Memo::new(move |_| {
        data.with(|d| {
            d.keywords
                .iter()
                .map(|k| (k.id, k.clone()))
                .collect::<HashMap<_, _>>()
        })
    });
    let empty = Memo::new(move |_| ids.with(Vec::is_empty));
    let can_generate = Memo::new(move |_| data.with(|d| d.can_generate));

    let generate = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            match product {
                Some((product, _)) => api.generate_product_keywords(project, product).await,
                None => api.generate_keywords(project).await,
            }
            .map(|_| ())
        });
    };
    let add = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            let row = match product {
                Some((product, _)) => api.add_product_keyword(project, product).await?,
                None => api.add_keyword(project).await?,
            };
            focus_id.try_set(Some(row.id));
            Ok(())
        });
    };
    let export = move |_| {
        let csv = data.with_untracked(|d| keywords_csv(&d.keywords));
        let file = match product {
            Some((product, name)) => {
                product_keywords_file_name(&name.get_untracked(), &product.to_string())
            }
            None => keywords_file_name(&name.get_untracked(), &project.to_string()),
        };
        let _ = download(&file, &format!("\u{feff}{csv}"), "text/csv;charset=utf-8");
    };
    let on_file = move |_| {
        let Some(input) = file.get_untracked() else {
            return;
        };
        let chosen = input.files().and_then(|files| files.get(0));
        input.set_value("");
        let Some(chosen) = chosen else {
            return;
        };
        action_error.set(None);
        let file_name = chosen.name();
        if !is_keyword_file(&file_name) {
            alert(&tk("fileType"));
            return;
        }
        let api = queries.get_value().api();
        leptos::task::spawn_local(async move {
            // `Err(None)`: the browser could not read the file.
            let parsed = if is_spreadsheet(&file_name) {
                match JsFuture::from(chosen.array_buffer()).await {
                    Ok(bytes) => api
                        .spreadsheet_rows(js_sys::Uint8Array::new(&bytes).to_vec())
                        .await
                        .map(|book| {
                            let tables: Vec<_> = book.sheets.into_iter().map(|s| s.rows).collect();
                            parse_keyword_tables(&tables)
                        })
                        .map_err(Some),
                    Err(_) => Err(None),
                }
            } else {
                JsFuture::from(chosen.text())
                    .await
                    .ok()
                    .and_then(|text| text.as_string())
                    .map(|text| parse_keyword_csv(&text))
                    .ok_or(None)
            };
            let parsed = match parsed {
                Ok(parsed) => parsed,
                Err(error) => {
                    let message = error.as_ref().and_then(ApiError::server_message);
                    alert(&message.map_or_else(|| tk("readError"), str::to_owned));
                    return;
                }
            };
            if parsed.entries.is_empty() {
                alert(&tk("emptyFile"));
                return;
            }
            pending.try_set(Some(Pending { parsed, file_name }));
        });
    };
    let apply = Callback::new(move |mode: ImportMode| {
        let Some(chosen) = pending.get_untracked() else {
            return;
        };
        let confirmed = data.with_untracked(|d| d.confirmed);
        if mode == ImportMode::Replace
            && confirmed > 0
            && !confirm(&count("replaceConfirm", confirmed))
        {
            return;
        }
        pending.set(None);
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            let body = ImportRequest {
                entries: chosen.parsed.entries,
                mode,
            };
            match product {
                Some((product, _)) => api.import_product_keywords(project, product, &body).await,
                None => api.import_keywords(project, &body).await,
            }
            .map(|_| ())
        });
    });

    // The texts that differ between the company and a product.
    let own = move |key: &str| {
        if product.is_some() { tpk(key) } else { tk(key) }
    };
    view! {
        <div class="flex flex-col gap-4">
            {product.is_none().then(|| view! { <div><strong class="text-sm">{tk("scopeTitle")}</strong></div> })}
            <div>
                <strong class="text-sm">{own("title")}</strong>
                <p class="mt-1 text-xs text-ink-muted">{own("hint")}</p>
            </div>
            <p class="flex flex-wrap gap-3 text-xs text-ink-muted">
                <span>{move || count("total", data.with(|d| d.total))}</span>
                <span>{move || count("confirmed", data.with(|d| d.confirmed))}</span>
                <span>{own("scope")}</span>
            </p>
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=ButtonVariant::Secondary class_name="!h-8" attr:disabled=move || !can_generate.get() on:click=generate>
                    {tk("generate")}
                </Button>
                <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=add>{tk("add")}</Button>
                <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=export>{tk("export")}</Button>
                <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=move |_| {
                    if let Some(input) = file.get_untracked() { input.click(); }
                }>{tk("import")}</Button>
                <input node_ref=file type="file" hidden
                    accept=".csv,.xls,.xlsx,text/csv,application/vnd.ms-excel,application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                    on:change=on_file />
                {move || data.with(|d| d.last_generation_added).map(|added| view! {
                    <small class="text-xs text-ink-muted">{count("lastRun", added)}</small>
                })}
            </div>
            {move || (!can_generate.get()).then(|| view! { <p class="text-sm text-ink-muted">{own("noStrategy")}</p> })}
            {move || action_error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            {move || if empty.get() {
                view! { <p class="text-sm text-ink-faint">{tk("none")}</p> }.into_any()
            } else {
                view! {
                    <ul class="flex flex-col gap-2">
                        <For each=move || ids.get() key=|id| *id let:id>
                            <KeywordRow project product id by_id focus_id action_error queries=queries.get_value() />
                        </For>
                    </ul>
                }.into_any()
            }}
            {move || pending.get().map(|chosen| view! {
                <ImportDialog
                    title={
                        let count = chosen.parsed.entries.len().to_string();
                        let scope = if product.is_some() { "product.keywords" } else { "keywords" };
                        ta(&format!("startingPoint.{scope}.importTitle"), &[("count", &count)])
                    }
                    guru_format=chosen.parsed.guru_format
                    note=ta("startingPoint.keywords.importNote", &[("file", &chosen.file_name)])
                    replace_hint=own("replaceModeHint")
                    on_cancel=Callback::new(move |()| pending.set(None))
                    on_apply=apply
                />
            })}
        </div>
    }
}

/// «… · как применить N фраз?»: «Добавить к существующим» / «Заменить полностью».
#[component]
fn ImportDialog(
    title: String,
    guru_format: bool,
    note: String,
    replace_hint: String,
    on_cancel: Callback<()>,
    on_apply: Callback<ImportMode>,
) -> impl IntoView {
    let mode = move |mode: ImportMode, title: String, hint: String| {
        view! {
            <button type="button" on:click=move |_| on_apply.run(mode)
                class="flex flex-col items-start gap-1 rounded-lg border border-line px-4 py-3 text-left hover:bg-canvas">
                <strong class="text-sm">{title}</strong>
                <small class="text-xs text-ink-muted">{hint}</small>
            </button>
        }
    };
    view! {
        <Dialog on_cancel attr:aria-labelledby="keyword-import-title"
            class_name="m-auto max-w-lg rounded-xl border border-line bg-surface p-6 text-ink backdrop:bg-black/30">
            <p class="text-xs font-medium text-ink-muted">{tk("import")}</p>
            <h2 id="keyword-import-title" class="mt-1 text-base font-semibold">{title}</h2>
            <p class="mt-3 text-sm">{if guru_format { tk("formatGuru") } else { tk("formatExternal") }}</p>
            <p class="mt-1 text-xs text-ink-muted">{note}</p>
            <div class="mt-4 flex flex-col gap-2">
                {mode(ImportMode::Add, tk("addMode"), tk("addModeHint"))}
                {mode(ImportMode::Replace, tk("replaceMode"), replace_hint)}
            </div>
            <div class="mt-4 flex justify-end">
                <Button variant=ButtonVariant::Ghost on:click=move |_| on_cancel.run(())>{tk("cancel")}</Button>
            </div>
        </Dialog>
    }
}

/// One phrase: text, source, status, «✓ Подтвердить», ×; in a product list
/// also its overlaps and «За другим продуктом».
#[component]
fn KeywordRow(
    project: Uuid,
    product: Option<ProductRef>,
    id: Uuid,
    by_id: Memo<HashMap<Uuid, Keyword>>,
    focus_id: RwSignal<Option<Uuid>>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let keyword = Memo::new(move |previous: Option<&Option<Keyword>>| {
        by_id
            .with(|k| k.get(&id).cloned())
            .or_else(|| previous.cloned().flatten())
    });
    let with = move |read: fn(&Keyword) -> String| {
        Memo::new(move |_| keyword.with(|k| k.as_ref().map(read).unwrap_or_default()))
    };
    let source = with(|k| k.source.clone());
    let status = with(|k| k.status.clone());
    let draft = Memo::new(move |_| status.with(|s| s != "confirmed"));
    let stale = Memo::new(move |_| keyword.with(|k| k.as_ref().is_some_and(|k| k.stale)));

    // The other product this phrase is pinned to.
    let elsewhere = Memo::new(move |_| {
        let (product, _) = product?;
        keyword.with(|k| {
            let k = k.as_ref()?;
            let owner = k.owner_product_id.filter(|owner| *owner != product)?;
            let name = k.overlaps.iter().find(|o| o.product_id == owner);
            Some(name.map_or_else(|| owner.to_string(), |o| o.product_name.clone()))
        })
    });
    let overlaps = Memo::new(move |_| {
        keyword.with(|k| k.as_ref().map(|k| k.overlaps.clone()).unwrap_or_default())
    });
    let owner = Memo::new(move |_| keyword.with(|k| k.as_ref().and_then(|k| k.owner_product_id)));
    let overlapping = Memo::new(move |_| product.is_some() && overlaps.with(|o| !o.is_empty()));

    // `useKeywordDraft`: saves against the newest version and restores the
    // server value on a conflict.
    let initial = keyword.get_untracked();
    let value = RwSignal::new(
        initial
            .as_ref()
            .map(|k| k.value.clone())
            .unwrap_or_default(),
    );
    let saved = RwSignal::new(value.get_untracked());
    let latest = RwSignal::new(initial);
    let error = RwSignal::new(None::<ApiError>);
    let serial = Serial::new();
    Effect::new(move |_| {
        if let Some(keyword) = keyword.get() {
            let newer =
                latest.with_untracked(|l| l.as_ref().is_none_or(|l| keyword.version > l.version));
            if newer {
                latest.set(Some(keyword));
            }
        }
    });
    let save = move |_| {
        let Some(next) = value.try_get_untracked() else {
            return; // blurred by its own removal
        };
        if saved.with_untracked(|saved| *saved == next) {
            return;
        }
        let queries = queries.get_value();
        let (saved, latest) = (ArcRwSignal::from(saved), ArcRwSignal::from(latest));
        serial.run(async move {
            error.try_set(None);
            let Some(current) = latest.get_untracked() else {
                return;
            };
            let body = KeywordRequest {
                value: next.clone(),
            };
            match queries
                .api()
                .update_keyword(project, current.id, current.version, &body)
                .await
            {
                Ok(keyword) => {
                    latest.set(Some(keyword));
                    saved.set(next);
                }
                Err(failure) => {
                    if let Some(current) = conflict_current::<Keyword>(&failure) {
                        saved.set(current.value.clone());
                        value.try_set(current.value.clone());
                        latest.set(Some(current));
                    }
                    error.try_set(Some(failure));
                }
            }
            invalidate(&queries, project);
        });
    };
    let confirm_row = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.confirm_keyword(project, id).await.map(|_| ())
        });
    };
    let remove = move |_| {
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            response_ignored(api.delete_keyword(project, id).await)
        });
    };
    let phrase = NodeRef::<html::Textarea>::new();
    use_auto_grow(phrase, Signal::derive(move || value.get()).into());
    // Focus the row just added by «+ Добавить вручную».
    if focus_id.get_untracked() == Some(id) {
        phrase.on_load(|element| {
            request_animation_frame(move || {
                let _ = element.focus();
            });
        });
    }
    let value_error = move || error.with(|e| field_error(e.as_ref(), "value"));
    view! {
        <li class=move || format!("flex flex-col gap-1 rounded-lg border px-3 py-2 {}",
            if draft.get() { "border-dashed border-line" } else { "border-line" })>
            <div class="flex flex-wrap items-center gap-2">
                <textarea node_ref=phrase rows="1" aria-label=tk("phrase") placeholder=tk("placeholder")
                    prop:value=move || value.get()
                    on:input=move |event| value.set(event_target_value(&event))
                    on:blur=save
                    class="min-w-48 flex-1 resize-none overflow-hidden rounded-md border border-line bg-surface px-2 py-1 text-sm" />
                {move || product.filter(|_| overlapping.get()).map(|product| view! {
                    <KeywordOverlaps project product id overlaps owner phrase=value action_error queries=queries.get_value() />
                })}
                <span class="text-xs text-ink-muted">{move || tk(&format!("sources.{}", source.get()))}</span>
                {move || match elsewhere.get() {
                    Some(name) => view! {
                        <span class="text-xs text-ink-muted" title=tpka("ownedElsewhereTitle", &[("name", &name)])>{tpk("ownedElsewhere")}</span>
                    }.into_any(),
                    None => view! {
                        <span class=move || format!("text-xs {}", if draft.get() { "text-status-work" } else { "text-status-ready" })>
                            {move || if draft.get() { tk("draft") } else { tk("confirmedStatus") }}
                        </span>
                    }.into_any(),
                }}
                {move || draft.get().then(|| view! {
                    <Button variant=ButtonVariant::Secondary class_name="!h-7 !px-2 text-xs" on:click=confirm_row>{tk("confirm")}</Button>
                })}
                <Button variant=ButtonVariant::Ghost class_name="!h-7 !px-2" attr:aria-label=tk("remove") on:click=remove>"×"</Button>
            </div>
            {move || stale.get().then(|| view! { <small class="text-xs text-status-problem">{tk("stale")}</small> })}
            {move || value_error().filter(|e| !e.is_empty()).map(|e| view! { <small class="text-xs text-status-problem">{e}</small> })}
            {move || error.with(|e| e.as_ref().is_some_and(is_conflict)).then(|| view! {
                <small class="text-xs text-status-problem">{tk("conflict")}</small>
            })}
        </li>
    }
}

/// «Точно N · Похоже M»: other products with the same or a similar phrase;
/// «Закрепить» picks the product it belongs to.
#[component]
fn KeywordOverlaps(
    project: Uuid,
    product: ProductRef,
    id: Uuid,
    overlaps: Memo<Vec<KeywordOverlap>>,
    owner: Memo<Option<Uuid>>,
    #[prop(into)] phrase: Signal<String>,
    action_error: RwSignal<Option<ApiError>>,
    queries: ApiQueries,
) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let (product, product_name) = product;
    let anchor = NodeRef::<html::Button>::new();
    let open = RwSignal::new(false);
    let choice = RwSignal::new(owner.get_untracked());
    let close = move || {
        open.set(false);
        choice.set(owner.get_untracked());
    };
    let found = Memo::new(move |_| overlaps.with(|o| overlap_owners(o)));
    let counts = Memo::new(move |_| found.with(|(exact, similar, _)| (*exact, *similar)));
    let label = move || {
        let (exact, similar) = counts.get();
        tpka(
            "overlapLabel",
            &[
                ("exact", &exact.to_string()),
                ("similar", &similar.to_string()),
            ],
        )
    };
    let text = move || {
        let (exact, similar) = counts.get();
        [("exact", exact), ("similar", similar)]
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(key, count)| tpka(key, &[("count", &count.to_string())]))
            .collect::<Vec<_>>()
            .join(" · ")
    };
    let pin = move |_| {
        let Some(product_id) = choice.get_untracked() else {
            return;
        };
        open.set(false);
        let api = queries.get_value().api();
        act(queries.get_value(), project, action_error, async move {
            api.set_keyword_owner(project, product, id, &KeywordOwnerRequest { product_id })
                .await
                .map(|_| ())
        });
    };
    let option = move |option: Uuid, name: AnyView, sources: AnyView| {
        view! {
            <label class="flex items-start gap-2 rounded-lg border border-line p-2 text-sm">
                <input type="radio" name=format!("keyword-owner-{id}") value=option.to_string() class="mt-1"
                    prop:checked=move || choice.get() == Some(option) on:change=move |_| choice.set(Some(option)) />
                <span class="flex flex-col">
                    <small class="text-xs text-ink-muted">{tpk("productLabel")}</small>
                    <span>{name}</span>
                    {sources}
                </span>
            </label>
        }
    };
    view! {
        <button node_ref=anchor type="button" aria-expanded=move || open.get().to_string()
            on:click=move |_| if open.get_untracked() { close() } else { open.set(true) }
            class="cursor-pointer rounded-full border border-line px-2 py-0.5 text-xs text-status-work"
            aria-label=label title=tpk("overlapTitle")>
            {text}
        </button>
        <Popover anchor open on_close=Callback::new(move |()| close()) align=PopoverAlign::End class_name="flex w-80 flex-col gap-3">
            <div class="flex flex-col">
                <small class="text-xs text-ink-muted">{tpk("term")}</small>
                <strong class="text-sm">{move || phrase.get()}</strong>
            </div>
            <div role="radiogroup" aria-label=tpk("choose") class="flex flex-col gap-2">
                {option(
                    product,
                    (move || product_name.get()).into_any(),
                    view! { <small class="text-xs text-ink-muted">{tpk("current")}</small> }.into_any(),
                )}
                <For each=move || found.with(|(_, _, owners)| owners.clone()) key=|owner| owner.clone() let:owner>
                    {
                        let sources = owner.sources.into_iter().map(|(exact, phrase)| view! {
                            <small class="text-xs text-ink-muted">
                                {tpka(if exact { "exactMatch" } else { "meaningMatch" }, &[("phrase", &phrase)])}
                            </small>
                        }).collect_view().into_any();
                        option(owner.id, owner.name.into_any(), sources)
                    }
                </For>
            </div>
            <div class="flex justify-end gap-2">
                <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=move |_| close()>{tpk("cancel")}</Button>
                <Button variant=ButtonVariant::Secondary class_name="!h-8"
                    attr:disabled=move || choice.get().is_none() || choice.get() == owner.get() on:click=pin>
                    {move || if owner.get().is_some() { tpk("repin") } else { tpk("pin") }}
                </Button>
            </div>
        </Popover>
    }
}
