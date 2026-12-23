//! Gate 0 «Текущее состояние маркетинговой системы · Компания». Port of
//! `marketing.tsx`: one document with serial saves, the platform section and
//! the infrastructure and channel tables.

use std::collections::BTreeMap;

use guru_api_client::ApiError;
use guru_contracts::{LegalModel, MarketingSystem, PageIntent, ToolStatus, Uuid};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure, use_controlled_select};
use leptos::{html, prelude::*};
use leptos_router::components::A;

use super::company::{error_message, ta};
use super::goals::invalidate;
use super::marketing_model::{Doc, Field, Row, Section, grouped};
use super::platform::PlatformSection;
use super::segments::SegmentationSkeleton;
use crate::forms::serial_save::{Serial, conflict_current, is_conflict, js_trim};
use crate::i18n::t;
use crate::queries::{ApiQueries, use_api_queries};

pub(super) const CELL: &str = "border-b border-line px-2 py-1.5 align-middle";
pub(super) const INPUT: &str =
    "w-full min-w-24 rounded-md border border-line bg-surface px-2 py-1 text-sm";

const STATUSES: [ToolStatus; 5] = [
    ToolStatus::Works,
    ToolStatus::NeedsImprovement,
    ToolStatus::Broken,
    ToolStatus::Missing,
    ToolStatus::NotNeeded,
];

fn tm(key: &str) -> String {
    t(&format!("startingPoint.marketing.{key}"))
}

fn tma(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("startingPoint.marketing.{key}"), args)
}

const fn tone(status: Option<ToolStatus>) -> &'static str {
    match status {
        Some(ToolStatus::Works) => "border-status-ready/40 bg-status-ready/10 text-status-ready",
        Some(ToolStatus::NeedsImprovement) => {
            "border-status-work/40 bg-status-work/10 text-status-work"
        }
        Some(ToolStatus::Broken | ToolStatus::Missing) => {
            "border-status-problem/40 bg-status-problem/10 text-status-problem"
        }
        Some(ToolStatus::NotNeeded) => "border-line bg-canvas text-ink-muted",
        None => "border-line bg-surface text-ink-muted",
    }
}

/// The edited document and what the server derives from it.
#[derive(Clone, Copy)]
pub(super) struct Form {
    pub project: Uuid,
    pub doc: RwSignal<Doc>,
    pub intents: RwSignal<BTreeMap<String, PageIntent>>,
    pub model: RwSignal<LegalModel>,
    persist: Callback<Doc>,
}

impl Form {
    /// Typing only updates the form; the blur commits.
    pub fn edit(self, edit: impl FnOnce(&mut Doc)) {
        self.doc.update(edit);
    }

    pub fn save(self, edit: impl FnOnce(&mut Doc)) {
        let mut next = self.doc.get_untracked();
        edit(&mut next);
        self.persist.run(next);
    }

    pub fn commit(self) {
        // `None`: blurred by its own removal.
        if let Some(doc) = self.doc.try_get_untracked() {
            self.persist.run(doc);
        }
    }
}

#[component]
pub fn MarketingSystemBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let system = queries
        .marketing_system
        .observe(move || cache.project_key(Some(project)));
    let queries = StoredValue::new_local(queries);
    let phase = Memo::new(move |_| {
        if system.error().is_some() {
            0
        } else if system.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || system.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <SegmentationSkeleton /> }.into_any(),
        // The form keeps its own document; later refetches do not replace it.
        _ => untrack(|| system.data())
            .map(|initial| view! { <MarketingForm project initial queries=queries.get_value() /> })
            .into_any(),
    })
    .into_any()
}

#[component]
fn MarketingForm(project: Uuid, initial: MarketingSystem, queries: ApiQueries) -> impl IntoView {
    let queries = StoredValue::new_local(queries);
    let start = Doc::new(&initial);
    let doc = RwSignal::new(start.clone());
    let model = RwSignal::new(initial.platform.legal_model);
    let intents = RwSignal::new(initial.platform.page_intents);
    let error = RwSignal::new(None::<ApiError>);
    // A queued save outlives the form.
    let version = StoredValue::new(ArcRwSignal::new(initial.version));
    let saved = StoredValue::new(ArcRwSignal::new(start));
    let serial = Serial::new();
    let persist = Callback::new(move |next: Doc| {
        doc.set(next.clone());
        let saved = saved.get_value();
        if saved.with_untracked(|saved| *saved == next) {
            return;
        }
        saved.set(next.clone());
        let version = version.get_value();
        let queries = queries.get_value();
        serial.run(async move {
            error.try_set(None);
            let request = next.request();
            match queries
                .api()
                .save_marketing_system(project, version.get_untracked(), &request)
                .await
            {
                Ok(system) => {
                    version.set(system.version);
                    doc.try_update(|doc| doc.take_view(&system));
                    model.try_set(system.platform.legal_model);
                    intents.try_set(system.platform.page_intents);
                }
                Err(failure) => {
                    if let Some(current) = conflict_current::<MarketingSystem>(&failure) {
                        let fresh = Doc::new(&current);
                        version.set(current.version);
                        saved.set(fresh.clone());
                        doc.try_set(fresh);
                        model.try_set(current.platform.legal_model);
                        intents.try_set(current.platform.page_intents);
                    }
                    error.try_set(Some(failure));
                }
            }
            invalidate(&queries, project);
        });
    });
    let form = Form {
        project,
        doc,
        intents,
        model,
        persist,
    };
    let message = move || {
        error.with(|error| {
            error.as_ref().map(|error| {
                if is_conflict(error) {
                    tm("conflict")
                } else {
                    error_message(error)
                }
            })
        })
    };
    let add_tool = Callback::new(move |()| {
        let name = web_sys::window()
            .and_then(|window| window.prompt_with_message(&tm("toolPrompt")).ok().flatten())
            .map(|name| js_trim(&name).to_owned())
            .filter(|name| !name.is_empty());
        if let Some(name) = name {
            form.save(|doc| doc.add_tool(name));
        }
    });
    let add_channel = Callback::new(move |()| form.save(Doc::add_channel));
    view! {
        <div class="flex flex-col gap-6">
            {move || message().map(|message| view! { <Alert>{message}</Alert> })}
            <PlatformSection form />
            <SystemTable form section=Section::Infra on_add=add_tool />
            <SystemTable form section=Section::Channels on_add=add_channel />
        </div>
    }
}

#[component]
fn EditCell(form: Form, field: Field, index: usize, placeholder: &'static str) -> impl IntoView {
    let placeholder = tm(placeholder);
    view! {
        <input aria-label=placeholder.clone() placeholder=placeholder class=INPUT
            prop:value=move || form.doc.with(|doc| doc.field(field, index))
            on:input=move |event| form.edit(|doc| doc.set_field(field, index, event_target_value(&event)))
            on:blur=move |_| form.commit() />
    }
}

/// «Инфраструктура · Компания» / «Каналы · Компания»: used rows first,
/// switched-off ones under «Неиспользуемые инструменты».
#[component]
fn SystemTable(form: Form, section: Section, on_add: Callback<()>) -> impl IntoView {
    let name = section.as_str();
    let rows = Memo::new(move |_| form.doc.with(|doc| doc.rows(section)));
    let shown = Memo::new(move |_| rows.with(|rows| grouped(rows, true)));
    let hidden = Memo::new(move |_| rows.with(|rows| grouped(rows, false)));
    let has_shown = Memo::new(move |_| shown.with(|rows| !rows.is_empty()));
    let has_hidden = Memo::new(move |_| hidden.with(|rows| !rows.is_empty()));
    let working = move || {
        let working = rows.with(|rows| {
            rows.iter()
                .filter(|row| row.visible && row.status == Some(ToolStatus::Works))
                .count()
        });
        tma(
            "working",
            &[
                ("count", &working.to_string()),
                ("total", &shown.with(Vec::len).to_string()),
            ],
        )
    };
    view! {
        <section class="flex flex-col gap-2">
            <div class="flex items-start justify-between gap-3">
                <div>
                    <strong class="text-sm">{tm(&format!("{name}Title"))}</strong>
                    <p class="mt-1 text-xs text-ink-muted">{tm(&format!("{name}Hint"))}</p>
                </div>
                <span class="shrink-0 text-xs text-ink-muted">{working}</span>
            </div>
            {move || has_shown.get().then(|| view! { <Rows form section rows list=shown /> })}
            {move || has_hidden.get().then(|| view! {
                <Disclosure preference="marketing:SystemTable">
                    <summary class="cursor-pointer text-xs font-medium text-ink-muted">
                        {move || tma("unused", &[("count", &hidden.with(Vec::len).to_string())])}
                    </summary>
                    <Rows form section rows list=hidden />
                </Disclosure>
            })}
            <div>
                <Button variant=ButtonVariant::Secondary class_name="!h-8" on:click=move |_| on_add.run(())>
                    {tm(&format!("{name}Add"))}
                </Button>
            </div>
        </section>
    }
}

#[component]
fn Rows(
    form: Form,
    section: Section,
    rows: Memo<Vec<Row>>,
    list: Memo<Vec<(usize, Option<String>)>>,
) -> impl IntoView {
    view! {
        <div class="overflow-x-auto">
            <table class="w-full min-w-[640px] table-fixed border-collapse text-left text-sm">
                <colgroup>
                    <col class="w-[26%]" />
                    <col class="w-[20%]" />
                    <col class="w-[22%]" />
                    <col class="w-[18%]" />
                    <col class="w-[14%]" />
                </colgroup>
                <thead class="text-xs uppercase tracking-wide text-ink-muted">
                    <tr>
                        {["element", "platform", "role", "status", "source"]
                            .map(|key| view! { <th scope="col" class=CELL>{tm(key)}</th> })
                            .collect_view()}
                    </tr>
                </thead>
                <tbody>
                    <For each=move || list.with(|list| list.iter().map(|(index, _)| *index).collect::<Vec<_>>()) key=|index| *index let:index>
                        <SystemRow form section index rows list />
                    </For>
                </tbody>
            </table>
        </div>
    }
}

#[component]
fn SystemRow(
    form: Form,
    section: Section,
    index: usize,
    rows: Memo<Vec<Row>>,
    list: Memo<Vec<(usize, Option<String>)>>,
) -> impl IntoView {
    let heading = Memo::new(move |_| {
        list.with(|list| {
            list.iter()
                .find(|(at, _)| *at == index)
                .and_then(|(_, heading)| heading.clone())
        })
    });
    let row = Memo::new(move |_| rows.with(|rows| rows.get(index).cloned().unwrap_or_default()));
    // Default rows have fixed places before the custom ones.
    let key = row.with_untracked(|row| row.key.clone());
    let custom = key.is_none();
    let status = Memo::new(move |_| row.with(|row| row.status));
    let name = Memo::new(move |_| {
        row.with(|row| {
            if row.name.is_empty() {
                tm("element")
            } else {
                row.name.clone()
            }
        })
    });
    let or_dash = |text: &str| if text.is_empty() { "—" } else { text }.to_owned();
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(
        select,
        TextProp::from(move || status.get().map_or("", ToolStatus::as_str)),
    );
    let edit = move |field, placeholder| view! { <EditCell form field index placeholder /> };
    let own_channel = custom && section == Section::Channels;
    let platform = if key.as_deref() == Some("crm") && section == Section::Infra {
        edit(Field::Comment, "crmPlaceholder").into_any()
    } else if own_channel {
        edit(Field::Platform, "platform").into_any()
    } else {
        (move || row.with(|row| or_dash(&row.platform))).into_any()
    };
    view! {
        {move || heading.get().map(|group| view! {
            <tr>
                <td colspan="5" class="px-2 pt-3 pb-1 text-xs font-semibold uppercase tracking-wide text-ink-muted">{group}</td>
            </tr>
        })}
        <tr>
            <td class=format!("{CELL} font-medium")>
                {if own_channel {
                    edit(Field::Kind, "channelName").into_any()
                } else {
                    view! {
                        <span title=move || row.with(|row| row.name_title.clone())>
                            {move || row.with(|row| or_dash(&row.name))}
                        </span>
                    }.into_any()
                }}
            </td>
            <td class=CELL>{platform}</td>
            <td class=CELL>
                {if own_channel {
                    edit(Field::Channel, "role").into_any()
                } else {
                    view! {
                        <span title=move || row.with(|row| row.role_title.clone())>
                            {move || row.with(|row| or_dash(&row.role))}
                        </span>
                    }.into_any()
                }}
            </td>
            <td class=CELL>
                <select node_ref=select aria-label=move || tma("statusOf", &[("name", &name.get())])
                    class=move || format!("w-full rounded-full border px-2 py-1 text-xs font-medium {}", tone(status.get()))
                    on:change=move |event| {
                        let value = event_target_value(&event);
                        let chosen = STATUSES.into_iter().find(|status| status.as_str() == value);
                        form.save(|doc| doc.set_status(section, index, chosen));
                    }>
                    <option value="">{tm("statuses.choose")}</option>
                    {STATUSES.map(|status| view! {
                        <option value=status.as_str()>{tm(&format!("statuses.{}", status.as_str()))}</option>
                    }).collect_view()}
                </select>
            </td>
            <td class=CELL>
                <div class="flex items-center gap-1">
                    <SourceCell project=form.project row />
                    {custom.then(|| view! {
                        <Button variant=ButtonVariant::Ghost class_name="!h-7 !px-2" attr:title=tm("remove")
                            attr:aria-label=move || tma("removeNamed", &[("name", &name.get())])
                            on:click=move |_| form.save(|doc| doc.remove(section, index))>"×"</Button>
                    })}
                </div>
            </td>
        </tr>
    }
}

/// «Gate N ↗» to the block a row's state comes from.
#[component]
fn SourceCell(project: Uuid, row: Memo<Row>) -> impl IntoView {
    let gates = use_api_queries()
        .ok()
        .map(|queries| queries.gates.observe(|| Some(())));
    let source = Memo::new(move |_| {
        let source = row.with(|row| row.source.clone())?;
        let gate = gates?
            .data()?
            .into_iter()
            .find(|gate| gate.slug == source.gate)?;
        Some((gate.slug, gate.display_number.to_string(), source.label))
    });
    move || match source.get() {
        None => view! { <span class="text-ink-faint" title=tm("noSource")>"—"</span> }.into_any(),
        Some((slug, number, label)) => {
            let title = tma("openSource", &[("n", &number), ("label", &label)]);
            view! {
                <A href=format!("/projects/{project}/gates/{}", slug.as_str())
                    attr:title=title.clone() attr:aria-label=title
                    attr:class="whitespace-nowrap rounded-md border border-line px-2 py-0.5 text-xs font-medium text-ink-muted hover:bg-canvas hover:text-ink">
                    {tma("sourceButton", &[("n", &number)])}
                </A>
            }
            .into_any()
        }
    }
}
