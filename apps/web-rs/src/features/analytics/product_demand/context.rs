//! The text above the table: the tab's explanation or its JTBD.

use guru_contracts::JtbdRequest;

use super::*;

const SENTENCE: &str = "rounded-lg border border-line bg-canvas px-2 py-1";

#[component]
pub(super) fn JtbdContext(screen: Screen, data: Data, filter: String) -> impl IntoView {
    let key = filter.clone();
    let count = Memo::new(move |_| data.with(|d| d.counts.get(&key).copied().unwrap_or_default()));
    let to_table = move |_| {
        if let Some(table) = document().get_element_by_id("gate1-product-jtbd") {
            scroll(&table, web_sys::ScrollLogicalPosition::Center);
        }
    };
    let link = move || {
        view! {
            <button type="button" class="self-start text-xs underline" on:click=to_table>
                {move || td_args("finalLink", &[("phrases", &phrases(count.get() as usize))])}
            </button>
        }
    };
    match filter.as_str() {
        "all" => view! { <p class=MUTED>{td("contextAll")}</p> }.into_any(),
        "outside" => view! { <p class=MUTED>{td("contextOutside")}</p> }.into_any(),
        "primary" => view! {
            <div class="flex flex-col gap-1">
                <strong>{td("primaryTitle")}</strong>
                <small class=MUTED>{td("primaryNote")}</small>
                <div class=SENTENCE>
                    {move || data.with(|d| d.jtbd.first().and_then(filled)).unwrap_or_else(|| td("notFilled"))}
                </div>
                {link()}
            </div>
        }
        .into_any(),
        _ => {
            let id = data.with_untracked(|d| {
                let entry = d.jtbd.iter().find(|j| bucket_of(j.id) == filter);
                entry.map(|entry| entry.id)
            });
            let Some(id) = id else {
                return ().into_any();
            };
            let entry =
                item(move || data.with(|d| d.jtbd.iter().find(|j| j.id == id).cloned()));
            view! {
                <div class="flex flex-col gap-2">
                    <Fields screen entry />
                    <small class=MUTED>{td("sentence")}</small>
                    <div class=SENTENCE>{move || entry.with(|e| e.sentence.clone())}</div>
                    {link()}
                </div>
            }
            .into_any()
        }
    }
}

/// The sentence of a JTBD with at least one part.
fn filled(main: &ProductDemandJtbd) -> Option<String> {
    let parts = [&main.situation, &main.desired_action, &main.result];
    let text = main.sentence.replace('…', "");
    let filled = parts.iter().any(|part| !part.is_empty()) && !js_trim(&text).is_empty();
    filled.then(|| main.sentence.clone())
}

fn part(jtbd: &ProductDemandJtbd, index: usize) -> &String {
    [&jtbd.situation, &jtbd.desired_action, &jtbd.result][index]
}

/// «Удалить JTBD» and its three parts, saved on blur.
#[component]
fn Fields(screen: Screen, entry: Memo<ProductDemandJtbd>) -> impl IntoView {
    let Screen { editor, filter, .. } = screen;
    let id = entry.with_untracked(|e| e.id);
    let delete = move |_| {
        let api = editor.queries.get_value().api();
        let request = async move { api.delete_jtbd(editor.project, id).await };
        editor.run_jtbd(request, move |()| {
            filter.try_set("outside".to_owned());
        });
    };
    let save = move |index: usize, value: String| {
        let entry = entry.get_untracked();
        let mut parts = [0, 1, 2].map(|i| Some(part(&entry, i).clone()));
        parts[index] = Some(value);
        let [situation, desired_action, result] =
            parts.map(|part| part.filter(|part| !part.is_empty()));
        let body = JtbdRequest {
            desired_action,
            result,
            situation,
        };
        let api = editor.queries.get_value().api();
        // Two parts saved at once carry the same version, as in React: the
        // second one is refused.
        let request = async move {
            api.update_jtbd(editor.project, id, entry.version, &body)
                .await
        };
        editor.run_jtbd(request, |_| ());
    };
    let field = move |index: usize, label: &str| {
        let blur = move |event| {
            on_leave(&event, move |next| {
                let next = js_trim(&next);
                if entry.with_untracked(|e| next != js_trim(part(e, index))) {
                    save(index, next.to_owned());
                }
            });
        };
        view! {
            <label class="flex flex-col gap-1 text-xs">
                <span>{td(label)}</span>
                // Every saved version replaces the inputs.
                <For each=move || [entry.with(|e| e.version)] key=|version| *version let:_version>
                    <textarea rows="1" class="rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                        prop:defaultValue=entry.with_untracked(|e| part(e, index).clone()) on:blur=blur />
                </For>
            </label>
        }
    };
    view! {
        <div class="flex items-center justify-between gap-2">
            <strong>{move || jtbd_label(entry.with(|e| e.number))}</strong>
            <button type="button" class=SMALL_BUTTON on:click=delete>{td("deleteJtbd")}</button>
        </div>
        <div class="grid gap-2 sm:grid-cols-3">
            {field(0, "situation")}{field(1, "desired")}{field(2, "result")}
        </div>
    }
}
