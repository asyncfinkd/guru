//! «Как сделать»: the written guide of a step and the Direct access proof from
//! the passport. Port of `markdown-guide.tsx` and `direct-passport-evidence.tsx`.

use guru_contracts::{DirectPassport, DirectPassportStatus, Uuid};
use guru_ui::{Alert, Skeleton};
use leptos::prelude::*;
use leptos_router::components::A;

use super::markdown::{Block, Inline, ListItem, parse_markdown};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::{StepGuideKey, use_api_queries};

fn inlines(parts: Vec<Inline>) -> AnyView {
    parts
        .into_iter()
        .map(|part| match part {
            Inline::Text(text) => text.into_any(),
            Inline::Strong(text) => view! { <strong>{text}</strong> }.into_any(),
            Inline::Code(text) => {
                view! { <code class="rounded bg-canvas px-1 text-xs">{text}</code> }.into_any()
            }
            Inline::Link { label, href } => view! {
                <a href=href target="_blank" rel="noopener noreferrer"
                    class="font-medium underline underline-offset-2 break-all">{label}</a>
            }
            .into_any(),
        })
        .collect_view()
        .into_any()
}

fn heading(level: usize, text: Vec<Inline>) -> AnyView {
    let text = inlines(text);
    match level {
        3 => view! { <h3 class="text-base font-semibold">{text}</h3> }.into_any(),
        4 => view! { <h4 class="text-sm font-semibold">{text}</h4> }.into_any(),
        5 => view! { <h5 class="text-sm font-semibold">{text}</h5> }.into_any(),
        _ => view! { <h6 class="text-sm font-medium">{text}</h6> }.into_any(),
    }
}

/// «Данные выбранного проекта»: the project name and passport website, then the
/// step's note.
#[component]
fn ProjectBox(note: String, project: Uuid, website: Signal<String>) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let query = queries
        .project
        .observe(move || cache.project_key(Some(project)));
    let named = |key: &str, arg: &str, value: String| {
        let value = if value.is_empty() {
            t("traffic.project.none")
        } else {
            value
        };
        ta(&format!("traffic.project.{key}"), &[(arg, &value)])
    };
    view! {
        <section class="flex flex-col gap-1 rounded-lg border border-line bg-canvas px-3 py-2">
            <h5 class="text-sm font-semibold">{t("traffic.project.title")}</h5>
            <p>{move || named("name", "name", query.data().map(|p| p.name).unwrap_or_default())}</p>
            <p>{move || named("website", "website", website.get())}</p>
            {(!note.is_empty()).then(|| view! { <p>{note}</p> })}
        </section>
    }
    .into_any()
}

fn blocks(source: Vec<Block>, project: Uuid, website: Signal<String>) -> AnyView {
    let item = move |item: ListItem| {
        let children = (!item.children.is_empty()).then(|| {
            view! { <div class="mt-1 flex flex-col gap-1">{blocks(item.children, project, website)}</div> }
        });
        view! { <li>{inlines(item.text)}{children}</li> }
    };
    source
        .into_iter()
        .map(|block| match block {
            Block::Heading { level, text } => heading(level, text),
            Block::Paragraph(lines) => {
                let lines = lines
                    .into_iter()
                    .enumerate()
                    .map(|(i, line)| view! { {(i > 0).then(|| view! { <br /> })}{inlines(line)} })
                    .collect_view();
                view! { <p>{lines}</p> }.into_any()
            }
            Block::Code(text) => view! {
                <pre class="overflow-x-auto rounded bg-canvas p-3 text-xs"><code>{text}</code></pre>
            }
            .into_any(),
            Block::Project(note) => view! { <ProjectBox note project website /> }.into_any(),
            Block::Table { head, rows } => {
                let head = head.into_iter().map(|cell| view! {
                    <th class="border-b border-line px-2 py-1 font-semibold">{inlines(cell)}</th>
                });
                let rows = rows.into_iter().map(|row| {
                    let cells = row.into_iter().map(|cell| view! {
                        <td class="border-b border-line px-2 py-1 align-top">{inlines(cell)}</td>
                    });
                    view! { <tr>{cells.collect_view()}</tr> }
                });
                view! {
                    <div class="overflow-x-auto">
                        <table class="w-full border-collapse text-left text-xs">
                            <thead><tr>{head.collect_view()}</tr></thead>
                            <tbody>{rows.collect_view()}</tbody>
                        </table>
                    </div>
                }
                .into_any()
            }
            Block::List {
                ordered,
                start,
                items,
            } => {
                let items = items.into_iter().map(item).collect_view();
                if ordered {
                    view! {
                        <ol start=start.to_string() class="flex list-decimal flex-col gap-1 pl-5">{items}</ol>
                    }
                    .into_any()
                } else {
                    view! { <ul class="flex list-disc flex-col gap-1 pl-5">{items}</ul> }.into_any()
                }
            }
        })
        .collect_view()
        .into_any()
}

/// A step's guide written as Markdown, loaded when it is first shown.
#[component]
pub fn MarkdownGuide(
    service: StoredValue<String>,
    step: StoredValue<String>,
    project: Uuid,
    website: Signal<String>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let guide = queries.step_guide.observe(move || {
        let project = cache.project_key(Some(project))?;
        Some(StepGuideKey {
            scope: project.session,
            params: (service.get_value(), step.get_value()),
        })
    });
    let failure = Memo::new(move |_| guide.error());
    let source = Memo::new(move |_| guide.data().map(|guide| guide.markdown));
    (move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        match source.get() {
            None => view! { <Skeleton class_name="h-24" /> }.into_any(),
            Some(source) => view! {
                <div class="flex flex-col gap-2 text-sm">
                    {blocks(parse_markdown(&source), project, website)}
                </div>
            }
            .into_any(),
        }
    })
    .into_any()
}

fn td(key: &str) -> String {
    t(&format!("traffic.directPassport.{key}"))
}

/// Step 1.2 of Direct: how the user checks the own access.
pub fn direct_personal_guide(status: DirectPassportStatus) -> AnyView {
    let tg = |key: &str| td(&format!("personalGuide.{key}"));
    let status = status.as_str();
    view! {
        <h5 class="font-semibold">{tg("what")}</h5>
        <p>{tg("purpose")}</p>
        <h5 class="font-semibold">{tg("where")}</h5>
        <p>{tg(&format!("action.{status}"))}</p>
        <h5 class="font-semibold">{tg("reconciliation")}</h5>
        <p>{tg(&format!("check.{status}"))}</p>
    }
    .into_any()
}

fn role_name(role: &str) -> String {
    let key = format!(
        "traffic.directPassport.roles.{}",
        role.to_lowercase().replace(['-', '_'], "")
    );
    let name = t(&key);
    // i18next `defaultValue`.
    if name == key { role.to_owned() } else { name }
}

pub(super) fn local_time(time: &chrono::DateTime<chrono::Utc>) -> String {
    js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&time.to_rfc3339()))
        .to_locale_string("ru", &wasm_bindgen::JsValue::UNDEFINED)
        .into()
}

pub(super) fn local_date(time: &chrono::DateTime<chrono::Utc>) -> String {
    js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&time.to_rfc3339()))
        .to_locale_date_string("ru", &wasm_bindgen::JsValue::UNDEFINED)
        .into()
}

/// The passport's proof under steps 1.1 and 1.2 of Direct.
pub fn direct_passport_evidence(
    project: Uuid,
    evidence: &DirectPassport,
    personal: bool,
) -> AnyView {
    use DirectPassportStatus::{Confirmed, Denied, OtherUser};
    let status = if personal {
        evidence.personal
    } else {
        evidence.cabinet
    };
    let message = if status == OtherUser && evidence.cabinet != Confirmed {
        "other_user_unconfirmed"
    } else {
        status.as_str()
    };
    let text = ta(
        &format!(
            "traffic.directPassport.{}.{message}",
            if personal { "personal" } else { "cabinet" }
        ),
        &[("id", evidence.cabinet_id.as_deref().unwrap_or_default())],
    );
    let confirmed = status == Confirmed;
    let role = evidence
        .personal_role
        .as_deref()
        .filter(|role| personal && confirmed && !role.is_empty())
        .map(|role| {
            let text = ta("traffic.directPassport.role", &[("role", &role_name(role))]);
            view! { <p>{text}</p> }
        });
    let source = evidence
        .checked_at
        .as_ref()
        .filter(|_| confirmed)
        .map(|at| {
            let text = ta("traffic.directPassport.source", &[("at", &local_time(at))]);
            view! { <p class="text-xs text-ink-muted">{text}</p> }
        });
    let class = "text-xs font-medium underline underline-offset-2";
    let link = if personal && status == OtherUser {
        view! {
            <a href="https://direct.yandex.ru/" target="_blank" rel="noopener noreferrer" class=class>{td("openDirect")}</a>
        }
        .into_any()
    } else if !confirmed && !(personal && status == Denied) {
        view! { <A href=format!("/projects/{project}/passport") attr:class=class>{td("openPassport")}</A> }
            .into_any()
    } else {
        ().into_any()
    };
    view! { <div class="text-sm"><p>{text}</p>{role}{source}{link}</div> }.into_any()
}
