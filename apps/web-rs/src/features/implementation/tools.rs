//! The company's 5A tools. Port of `company-tools.tsx`.

use std::time::Duration;

use guru_contracts::{
    CompanyTools, GateSlug, ImplementationTool, ImplementationToolGroup,
    ImplementationToolGroupView, ImplementationToolView, ToolServiceInput, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton, StatusPill, TextField};
use leptos::prelude::*;
use leptos_router::components::A;

use super::later::Later;
use super::message::kept;
use super::plan_model::{in_plan, tool_tone};
use super::reveal::reveal_executor;
use crate::features::analytics::customer_lifecycle::LifecycleSummary;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::forms::serial_save::{Serial, js_trim, or_null};
use crate::i18n::{Options, t, translate};

const K: &str = "implementation.tools";

fn tt(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// The tools as the plan shows them; React saves the services one by one.
#[derive(Clone, Copy)]
pub struct Tools {
    pub project: Uuid,
    pub data: Memo<Option<CompanyTools>>,
    pub error: Memo<Option<guru_api_client::ApiError>>,
    pub queue: Serial,
}

impl Tools {
    fn group(self, group: ImplementationToolGroup) -> Option<ImplementationToolGroupView> {
        self.data.with(|tools| {
            let mut groups = tools.as_ref()?.groups.iter();
            groups.find(|view| view.group == group).cloned()
        })
    }

    /// Whether the group has tools; without them it is not shown.
    pub fn has(self, group: ImplementationToolGroup) -> bool {
        self.group(group).is_some()
    }
}

/// «… · Инструменты реализации» with the cards of its tools.
#[component]
pub fn ToolGroup(
    tools: Tools,
    group: ImplementationToolGroup,
    #[prop(optional)] open: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let view = kept(move || tools.group(group));
    let cards = Memo::new(move |_| {
        view.with(|view| view.tools.iter().map(|tool| tool.tool).collect::<Vec<_>>())
    });
    let title = ta(
        &format!("{K}.groupTitle"),
        &[("group", &tt(&format!("groups.{}", group.as_str())))],
    );
    let lifecycle = (group == ImplementationToolGroup::Loyalty).then(|| {
        view! { <LifecycleSummary project=tools.project product=None stage="advocate" /> }
    });
    view! {
        <Disclosure preference=format!("tool-group:{}", group.as_str()) open
            class_name="rounded-lg border border-line" attr:data-tool-group=group.as_str()>
            <summary class="cursor-pointer px-4 py-3 font-medium">{title}</summary>
            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                <For each=move || cards.get() key=|tool| *tool let:tool>
                    <ToolCard tools tool view=kept(move || {
                        view.with(|view| view.tools.iter().find(|item| item.tool == tool).cloned())
                    }) />
                </For>
                {lifecycle}
                {children.map(|children| children())}
            </div>
        </Disclosure>
    }
}

/// «Рекомендации по работе с инструментами»: the groups outside the plan and
/// the 5A stages.
#[component]
pub fn CompanyToolsGuide(tools: Tools) -> impl IntoView {
    let groups = Memo::new(move |_| {
        tools.data.with(|data| {
            let groups = data.iter().flat_map(|data| &data.groups);
            let groups = groups.map(|view| view.group);
            groups.filter(|group| !in_plan(*group)).collect::<Vec<_>>()
        })
    });
    let loading =
        Memo::new(move |_| tools.data.with(Option::is_none) && tools.error.with(Option::is_none));
    let stages = ["aware", "appeal", "ask", "act", "advocate"]
        .map(|stage| view! { <p class="text-ink-muted">{tt(&format!("stages.{stage}"))}</p> });
    view! {
        <Disclosure id="g4-company-tools" class_name="rounded-xl border border-line bg-surface">
            <summary class="cursor-pointer px-5 py-4 text-sm font-medium">{tt("guide")}</summary>
            <div class="flex flex-col gap-3 border-t border-line px-5 py-4 text-sm">
                {move || loading.get().then(|| view! { <Skeleton class_name="h-24" /> })}
                {move || tools.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <For each=move || groups.get() key=|group| *group let:group>
                    <ToolGroup tools group />
                </For>
                {stages.into_iter().collect_view()}
            </div>
        </Disclosure>
    }
}

/// A tool; its service is saved after a pause, or when the card goes.
#[component]
fn ToolCard(
    tools: Tools,
    tool: ImplementationTool,
    view: Memo<ImplementationToolView>,
) -> impl IntoView {
    let project = tools.project;
    let base = format!("items.{}", tool.as_str());
    let draft = RwSignal::new(None::<(u32, String)>);
    let edits = StoredValue::new(0u32);
    let save = Save::queued(project, tools.queue);
    let later = Later::new();
    let change = move |value: String| {
        let edit = edits.get_value() + 1;
        edits.set_value(edit);
        draft.set(Some((edit, value.clone())));
        let Some(ready) = save.prepare() else {
            return;
        };
        let commit = move || {
            let body = ToolServiceInput {
                tool,
                service: or_null(&value),
            };
            ready.send(
                async move |api| api.set_company_tool_service(project, &body).await,
                |queries, key, saved| queries.company_tools.set_saved(key, saved),
                move || {
                    draft.try_update(|draft| {
                        if draft.as_ref().is_some_and(|(of, _)| *of == edit) {
                            *draft = None;
                        }
                    });
                },
            );
        };
        later.schedule(Duration::from_millis(500), commit);
    };
    let value = Memo::new(move |_| {
        draft
            .get()
            .map(|(_, value)| value)
            .or_else(|| view.with(|view| view.service.clone()))
            .unwrap_or_default()
    });
    let default_service = tt(&format!("{base}.service"));
    let service = Memo::new(move |_| {
        value.with(|value| match js_trim(value) {
            "" => default_service.clone(),
            service => service.to_owned(),
        })
    });
    let name = tt(&format!("{base}.title"));
    let title = move || {
        ta(
            &format!("{K}.cardTitle"),
            &[("title", &name), ("service", &service.get())],
        )
    };
    let note = translate(
        &format!("{K}.{base}.note"),
        Options {
            default_value: Some(&serde_json::Value::String(String::new())),
            ..Default::default()
        },
    );
    let status = Memo::new(move |_| view.with(|view| view.status));
    let chooses = Memo::new(move |_| view.with(|view| view.choose_service));
    let executor = (tool == ImplementationTool::ArticlesCases).then(|| view! {
        <A href=gate_path(project, GateSlug::StartingPoint)
            on:click=move |_| reveal_executor(tt("portfolioPage"))
            attr:class="mt-3 inline-block rounded-md border border-line px-3 py-1 text-xs font-medium">
            {tt("openExecutor")}
        </A>
    });
    let error = move || save.error.with(|error| error.as_ref().map(error_message));
    view! {
        <article id=format!("g4-tool-{}", tool.as_str()) class="rounded-lg border border-line px-4 py-3"
            data-tool=tool.as_str()>
            <div class="flex flex-wrap items-start gap-2">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <span class="font-medium">{title}</span>
                    <span class="text-xs text-ink-muted">{move || service.get()}</span>
                    {(!note.is_empty()).then(|| view! { <span class="text-xs text-ink-faint">{note}</span> })}
                </div>
                <StatusPill status=Signal::derive(move || tool_tone(status.get()))
                    label=Signal::derive(move || tt(&format!("status.{}", status.get().as_str()))) />
            </div>
            {executor}
            {move || chooses.get().then(|| view! {
                <TextField class_name="mt-3" label=tt("service")
                    attr:data-field="service" attr:placeholder=tt("servicePlaceholder") attr:maxlength="200"
                    value=Signal::derive(move || value.get())
                    error=Signal::derive(move || error().unwrap_or_default())
                    on_change=Callback::new(change) />
            })}
        </article>
    }
}
