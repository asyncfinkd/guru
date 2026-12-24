//! «Критерии сравнения»: two stages of questions with our source or answer, the
//! answers of the competitors and their details.

use super::grid::Rows;
use super::*;

type Answer = ProductCriterionAnswer;

fn answer_label(answer: Answer) -> String {
    let key = match answer {
        Answer::NotRequired => "notRequired",
        answer => answer.as_str(),
    };
    tp(&format!("criteria.{key}"))
}

#[component]
fn Segments(
    value: Signal<Answer>,
    #[prop(into)] label: Signal<String>,
    pick: Callback<Answer>,
) -> impl IntoView {
    let button = move |answer: Answer| {
        let checked = Memo::new(move |_| value.get() == answer);
        view! {
            <button type="button" role="radio" aria-checked=move || checked.get().to_string()
                class=move || format!("px-2 py-1 {}", if checked.get() { "bg-ink text-surface" } else { "" })
                on:click=move |_| pick.run(answer)>
                {answer_label(answer)}
            </button>
        }
    };
    view! {
        <div role="radiogroup" aria-label=move || label.get()
            class="inline-flex overflow-hidden rounded-lg border border-line text-xs">
            {[Answer::Yes, Answer::No, Answer::Unknown].map(button).collect_view()}
        </div>
    }
}

#[component]
pub(super) fn Criteria(rows: Rows) -> impl IntoView {
    let Rows { data, columns, .. } = rows;
    let details = StoredValue::new(disclosure_preference::<Vec<String>>(Some(
        "product-criteria",
    )));
    let status = Signal::derive(move || data.with(|d| d.criteria_status));
    let answered = move || {
        let (answered, total) = data.with(|d| (d.criteria_answered, d.criteria_total));
        tp_args(
            "criteria.count",
            &[
                ("answered", &answered.to_string()),
                ("total", &total.to_string()),
            ],
        )
    };
    let stage = move |group: u32| {
        let ids = move || {
            data.with(|d| {
                let of_stage = d.criteria.iter().filter(|c| c.group == group);
                of_stage.map(|c| c.id.clone()).collect::<Vec<_>>()
            })
        };
        let head = move |suffix: &str| tp(&format!("criteria.stage{group}{suffix}"));
        view! {
            <div>
                <div class="grid min-w-fit gap-2 border-t border-line bg-canvas/40 py-2 text-xs font-medium"
                    style=move || rows.template()>
                    <span>{head("")}</span>
                    <span>{head("Own")}</span>
                    <For each=move || columns.get() key=|id| *id let:_id><span>{head("Them")}</span></For>
                </div>
                <For each=ids key=|id| id.clone() let:id><Criterion rows id details /></For>
            </div>
        }
    };
    view! {
        <div class="grid min-w-fit items-center gap-2 border-t border-line py-2" style=move || rows.template()>
            <h4 class="font-semibold">{tp("criteria.title")}</h4>
            <div class="flex items-center gap-2 text-xs">
                <StatusPill status />
                <small>{answered}</small>
            </div>
        </div>
        {stage(1)}
        {stage(2)}
    }
}

#[component]
fn Criterion(
    rows: Rows,
    id: String,
    details: StoredValue<DisclosurePreference<Vec<String>>>,
) -> impl IntoView {
    let Rows { editor, data, .. } = rows;
    let of = id.clone();
    let indexed = item(move || {
        data.with(|d| {
            let index = d.criteria.iter().position(|c| c.id == of)?;
            Some((index, d.criteria[index].clone()))
        })
    });
    let criterion = Memo::new(move |_| indexed.with(|(_, criterion)| criterion.clone()));
    let id = StoredValue::new(id);
    let open = Memo::new(move |_| {
        let open = details.with_value(DisclosurePreference::get);
        open.is_some_and(|open| id.with_value(|id| open.contains(id)))
    });
    let toggle = move |_| {
        details.with_value(|details| {
            let mut open = untrack(|| details.get()).unwrap_or_default();
            let id = id.get_value();
            if open.contains(&id) {
                open.retain(|open| *open != id);
            } else {
                open.push(id);
            }
            details.set(open);
        });
    };
    let title = Memo::new(move |_| criterion.with(|c| c.title.clone()));
    let own_label = move || format!("{} · {}", title.get(), tp("grid.we"));
    let own_answer = Memo::new(move |_| criterion.with(|c| c.own.unwrap_or(Answer::Unknown)));
    // The stage of a criterion never changes.
    let own = if criterion.with_untracked(|c| c.group == 1) {
        view! { <span class="whitespace-pre-line text-xs">{source_text(criterion)}</span> }
            .into_any()
    } else {
        let pick = move |answer: Answer| editor.set_own(id.get_value(), answer.as_str().to_owned());
        view! {
            <Segments value=own_answer.into() label=Signal::derive(own_label) pick=Callback::new(pick) />
        }
        .into_any()
    };
    let label = view! {
        <button type="button" class="flex flex-col items-start text-left" aria-expanded=move || open.get().to_string()
            on:click=toggle>
            <span>
                <span aria-hidden="true">{move || if open.get() { "▾" } else { "▸" }}</span>{" "}
                <b class="text-ink">{move || title.get()}</b>
            </span>
            <small>{tp("criteria.details")}</small>
        </button>
    };
    let answers = move |c: Memo<ProductCompetitor>| {
        let answer = Memo::new(move |_| {
            let index = indexed.with(|(index, _)| *index);
            c.with(|c| c.answers.get(index).copied().unwrap_or(Answer::Unknown))
        });
        view! { <TheirAnswer editor criterion competitor=c answer /> }.into_any()
    };
    view! {
        <div>
            {rows.row(label, own, answers)}
            {move || open.get().then(|| rows.row(
                tp("criteria.details"),
                view! { <OurDetails criterion /> },
                move |c| view! { <TheirDetails editor criterion competitor=c /> }.into_any(),
            ))}
        </div>
    }
}

fn source_text(criterion: Memo<ProductCriterion>) -> impl Fn() -> String + Copy + Send + Sync {
    move || {
        let text = criterion.with(|c| c.source_text.clone());
        if text.is_empty() {
            tp("criteria.sourceEmpty")
        } else {
            text
        }
    }
}

#[component]
fn TheirAnswer(
    editor: Editor,
    criterion: Memo<ProductCriterion>,
    competitor: Memo<ProductCompetitor>,
    answer: Memo<Answer>,
) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let required = Memo::new(move |_| answer.get() != Answer::NotRequired);
    let label = move || {
        let title = criterion.with(|c| c.title.clone());
        format!("{title} · {}", competitor.with(|c| c.title.clone()))
    };
    let pick = move |value: Answer| {
        let answer = ProductCriterionText {
            criterion: criterion.with_untracked(|c| c.id.clone()),
            value: value.as_str().to_owned(),
        };
        let body = ProductCompetitorPatch {
            answer: Some(answer),
            ..Default::default()
        };
        editor.patch(id, body);
    };
    let signal = Memo::new(move |_| {
        let (group, own) = criterion.with(|c| (c.group, c.own));
        match (group, own, answer.get()) {
            (2, Some(Answer::Yes), Answer::No) => Some(("▲", "criteria.advantage")),
            (2, Some(Answer::No), Answer::Yes) => Some(("▼", "criteria.lag")),
            _ => None,
        }
    });
    move || {
        if !required.get() {
            return view! { <span class=MUTED>{answer_label(Answer::NotRequired)}</span> }
                .into_any();
        }
        view! {
            <span class="flex items-center gap-2">
                <Segments value=answer.into() label=Signal::derive(label) pick=Callback::new(pick) />
                {move || signal.get().map(|(mark, key)| view! { <span aria-label=tp(key)>{mark}</span> })}
            </span>
        }
        .into_any()
    }
}

#[component]
fn OurDetails(criterion: Memo<ProductCriterion>) -> impl IntoView {
    let source = criterion.with_untracked(|c| c.source);
    view! {
        <div class="flex flex-col gap-1 text-xs">
            <strong>{tp("criteria.source")}</strong>
            <p class="whitespace-pre-line">{source_text(criterion)}</p>
            {(source != ProductCriterionSource::Channels).then(|| view! {
                <button type="button" class=START_LINK on:click=move |_| open_source(source)>
                    {tp("guide.openSource")}
                </button>
            })}
        </div>
    }
}

#[component]
fn TheirDetails(
    editor: Editor,
    criterion: Memo<ProductCriterion>,
    competitor: Memo<ProductCompetitor>,
) -> impl IntoView {
    let id = competitor.with_untracked(|c| c.id);
    let (of, fields) = criterion.with_untracked(|c| (c.id.clone(), c.fields.clone()));
    let labels: Vec<_> = fields.iter().map(|field| field.label.as_str()).collect();
    let old_fields = tp_args("criteria.oldFields", &[("fields", &labels.join(", "))]);
    let key = of.clone();
    let note =
        Memo::new(move |_| competitor.with(|c| c.notes.get(&key).cloned().unwrap_or_default()));
    let save_note = move |value| {
        let note = ProductCriterionText {
            criterion: of.clone(),
            value,
        };
        let body = ProductCompetitorPatch {
            note: Some(note),
            ..Default::default()
        };
        editor.patch(id, body);
    };
    let answer = move |guru_contracts::ProductCriterionField { key, label }| {
        let value = field(competitor, key.clone());
        let save = move |value| editor.set_field(id, &key, value, Box::new(|| ()));
        view! {
            <span class="flex flex-col gap-1 text-ink-muted">
                {label.clone()}
                <SavedInput multiline=true label placeholder=tp("criteria.answerPlaceholder") class=TEXTAREA value
                    save=Callback::new(save) />
            </span>
        }
    };
    view! {
        <div class="flex flex-col gap-2 text-xs">
            <strong>{move || competitor.with(|c| c.title.clone())}</strong>
            <span class="flex flex-col gap-1 text-ink-muted">
                {tp("criteria.note")}
                <SavedInput multiline=true label=tp("criteria.note") placeholder=tp("criteria.note") class=TEXTAREA
                    value=note save=Callback::new(save_note) />
            </span>
            <b>{old_fields}</b>
            {fields.into_iter().map(answer).collect_view()}
        </div>
    }
}
