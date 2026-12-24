//! Cells shared by the table and «Кандидаты из карточки»: the six metrics, ⧉
//! and «Релевантность». Port of `demand-cells.tsx`.

use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};

use super::*;

/// Keyword, six metrics, ⧉, «Релевантность», «Источник», the last action.
pub(super) const GRID: &str = "grid grid-cols-[minmax(14rem,2.5fr)_repeat(6,minmax(6rem,1fr))_2rem_minmax(8rem,1fr)_minmax(11rem,1.4fr)_1.75rem] items-start gap-2";

/// The rating and «Не релевантна», which keeps it.
pub(super) type Rating = (Option<Relevance>, bool);

#[component]
pub(super) fn CopyButton(#[prop(into)] phrase: Signal<String>) -> impl IntoView {
    // `None` until a copy; then whether it worked, for 1.2 s.
    let status = RwSignal::new(None::<bool>);
    let request = StoredValue::new(0_u32);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let clear = move || {
        if let Some(timer) = timer.try_get_value().flatten() {
            timer.clear();
        }
    };
    on_cleanup(clear);
    let copy = move |_| {
        clear();
        request.update_value(|request| *request += 1);
        let own = request.get_value();
        let text = phrase.get_untracked();
        leptos::task::spawn_local(async move {
            let copied = write_clipboard(&text).await;
            if request.try_get_value() != Some(own) {
                return;
            }
            status.set(Some(copied));
            let reset = move || {
                status.try_set(None);
            };
            timer.set_value(set_timeout_with_handle(reset, Duration::from_millis(1200)).ok());
        });
    };
    view! {
        <button type="button" aria-label=move || td_args("copyKeyword", &[("phrase", &phrase.get())])
            title=td("copyTitle") class="rounded border border-line px-1 py-1" on:click=copy>
            {move || if status.get() == Some(true) { "✓" } else { "⧉" }}
            {move || (status.get() == Some(false)).then(|| view! {
                <span role="status" class="sr-only">{t("errors.clipboard")}</span>
            })}
        </button>
    }
}

/// «Релевантность» with «Не релевантна» as its last value. It shows the saved
/// value until the server has answered.
#[component]
pub(super) fn RelevanceSelect(
    #[prop(into)] phrase: Signal<String>,
    #[prop(into)] rating: Signal<Rating>,
    save: Callback<Rating>,
) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    let value = move || match rating.get() {
        (_, true) => "not_relevant",
        (relevance, false) => relevance.map_or("", Relevance::as_str),
    };
    use_controlled_select(node, Signal::derive(move || value().to_owned()).into());
    let change = move |event| {
        let next = chosen(&event, untrack(value));
        let next = if next == "not_relevant" {
            (rating.get_untracked().0, true)
        } else {
            let ratings = [Relevance::High, Relevance::Medium, Relevance::Low];
            (ratings.into_iter().find(|r| r.as_str() == next), false)
        };
        save.run(next);
    };
    view! {
        <select node_ref=node aria-label=move || td_args("relevanceOf", &[("phrase", &phrase.get())])
            class="rounded-lg border border-line bg-surface px-1 py-1 text-xs" on:change=change>
            {["", "high", "medium", "low", "not_relevant"].map(|value| {
                let key = if value.is_empty() { "none" } else { value };
                view! { <option value=value>{td(&format!("relevanceValues.{key}"))}</option> }
            }).collect_view()}
        </select>
    }
}

/// The metrics, saved on blur. A new saved value replaces its input.
#[component]
pub(super) fn MetricInputs(
    #[prop(into)] values: Signal<Vec<String>>,
    anomaly: Memo<bool>,
    save: Callback<(Metric, String)>,
) -> impl IntoView {
    let cell = move |(index, metric): (usize, Metric)| {
        let value = Memo::new(move |_| values.with(|v| v.get(index).cloned().unwrap_or_default()));
        let odd = Memo::new(move |_| index == 0 && anomaly.get());
        let blur = move |event| {
            on_leave(&event, move |next| {
                if js_trim(&next) != js_trim(&value.get_untracked()) {
                    save.run((metric, next));
                }
            });
        };
        view! {
            <For each=move || [value.get()] key=|value| value.clone() let:initial>
                <input aria-label=metric_label(metric) title=move || odd.get().then(|| td("anomaly"))
                    class=move || format!(
                        "min-w-0 rounded-lg border bg-surface px-2 py-1 {}",
                        if odd.get() { "border-status-problem" } else { "border-line" }
                    )
                    placeholder="–" value=initial on:blur=blur />
            </For>
        }
    };
    METRICS.into_iter().enumerate().map(cell).collect_view()
}

/// «Итого по выборке» under the metric columns.
#[component]
pub(super) fn Totals(
    #[prop(into)] totals: Signal<Vec<guru_contracts::ProductDemandTotal>>,
) -> impl IntoView {
    view! {
        <div class=format!("{GRID} border-t border-line pt-2 font-medium") aria-label=td("total")>
            <span>{td("total")}</span>
            {move || totals.get().into_iter().map(|total| view! {
                <span aria-label=format!("{}: итог", metric_label(total.metric))>{total.label}</span>
            }).collect_view()}
        </div>
    }
}

/// The header cell above ⧉.
#[component]
pub(super) fn CopyHead() -> impl IntoView {
    view! { <span title=td("copyTitle") aria-label=td("copyTitle")>"⧉"</span> }
}
