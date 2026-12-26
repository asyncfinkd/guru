//! «Проверка источника и принадлежности»: the detected fields of a report,
//! editable, with its issues and first rows. Port of `ReportForm` of
//! `import-dialog.tsx`.

use guru_contracts::{
    EvalImportConversionKind, EvalImportMeta, EvalImportMode, EvalImportReportPreview,
    EvalImportSalesDefinition, EvalImportScope, EvaluationTool, Uuid,
};
use guru_ui::{Disclosure, use_controlled_select};
use leptos::{html, prelude::*};
use serde::de::DeserializeOwned;

use super::active_tool::catalog_tools;
use super::import_flow::{BUTTON, NOTE, PRIMARY};
use super::import_text::{issue_message, ti};
use crate::features::traffic::service::latest;
use crate::i18n::{Options, t, translate};
use crate::queries::use_api_queries;

const FIELD: &str = "flex flex-col gap-1 text-xs font-medium";
const INPUT: &str = "rounded-md border border-line bg-surface px-2 py-1.5 text-sm font-normal";
const CURRENCIES: [&str; 5] = ["RUB", "USD", "EUR", "KZT", "BYN"];

/// The value of a choice; an empty one is none.
fn parse<T: DeserializeOwned>(value: String) -> Option<T> {
    serde_json::from_value(value.into()).ok()
}

/// The edited fields. The form is unmounted before they are removed.
#[derive(Clone, Copy)]
struct Fields {
    meta: Memo<EvalImportMeta>,
    edited: RwSignal<Option<EvalImportMeta>>,
}

impl Fields {
    fn set(self, change: impl FnOnce(&mut EvalImportMeta)) {
        self.edited.update(|meta| {
            if let Some(meta) = meta {
                change(meta);
            }
        });
    }

    /// An input that shows the field and writes every keystroke. A date that is
    /// being typed has no value yet: the shown digits stay.
    fn input(
        self,
        label: &str,
        kind: &'static str,
        list: Option<&'static str>,
        read: impl Fn(&EvalImportMeta) -> String + Send + Sync + 'static,
        write: impl Fn(&mut EvalImportMeta, String) + Copy + 'static,
    ) -> impl IntoView {
        let node = NodeRef::<html::Input>::new();
        let value = Memo::new(move |_| self.meta.with(&read));
        let show = move || {
            let value = value.get();
            if let Some(node) = node.get()
                && node.value() != value
            {
                node.set_value(&value);
            }
        };
        Effect::new(move |_| show());
        view! {
            <label class=FIELD>
                {ti(&format!("fields.{label}"), &[])}
                <input node_ref=node type=kind list=list class=INPUT
                    on:input=move |event| {
                        self.set(|meta| write(meta, event_target_value(&event)));
                        // An equal field still corrects the typed text.
                        show();
                    } />
                {list.map(|id| view! {
                    <datalist id=id>
                        {CURRENCIES.map(|code| view! { <option value=code></option> }).collect_view()}
                    </datalist>
                })}
            </label>
        }
    }

    fn text(
        self,
        label: &str,
        read: fn(&EvalImportMeta) -> &String,
        write: fn(&mut EvalImportMeta) -> &mut String,
    ) -> impl IntoView {
        self.input(
            label,
            "text",
            None,
            move |meta| read(meta).clone(),
            move |meta, value| *write(meta) = value,
        )
    }

    fn select(
        self,
        label: &str,
        value: impl Fn(&EvalImportMeta) -> String + Send + Sync + 'static,
        write: impl Fn(&mut EvalImportMeta, String) + Copy + 'static,
        options: impl IntoView,
    ) -> impl IntoView {
        let node = NodeRef::<html::Select>::new();
        let value = Memo::new(move |_| self.meta.with(&value));
        use_controlled_select(node, (move || value.get()).into());
        view! {
            <label class=FIELD>
                {ti(&format!("fields.{label}"), &[])}
                <select node_ref=node class=INPUT
                    on:change=move |event| self.set(|meta| write(meta, event_target_value(&event)))>
                    {options}
                </select>
            </label>
        }
    }
}

fn choices<const N: usize>(group: &str, names: [&'static str; N]) -> impl IntoView + use<N> {
    names
        .map(|name| {
            let label = ti(&format!("{group}.{name}"), &[]);
            // «Не указано» has no value.
            let value = if name == "none" { "" } else { name };
            view! { <option value=value>{label}</option> }
        })
        .collect_view()
}

#[component]
pub fn ReportForm(
    project: Uuid,
    report: Memo<Option<EvalImportReportPreview>>,
    meta: RwSignal<Option<EvalImportMeta>>,
    mode: RwSignal<EvalImportMode>,
    #[prop(into)] busy: Signal<bool>,
    recheck: Callback<()>,
    import: Callback<()>,
    cancel: Callback<()>,
) -> impl IntoView {
    let report = latest(move || report.get());
    let fields = Fields {
        meta: latest(move || meta.get()),
        edited: meta,
    };
    let recognized = move || {
        report.with(|report| {
            let kind = ti(&format!("reportTypes.{}", report.report_type.as_str()), &[]);
            let (rows, campaigns) = (report.rows, report.entity_ids.len());
            ti(
                "recognized",
                &[
                    ("type", &kind),
                    ("rows", &rows.to_string()),
                    ("campaigns", &campaigns.to_string()),
                ],
            )
        })
    };
    let issues = Memo::new(move |_| {
        report.with(|report| report.issues.iter().map(issue_message).collect::<Vec<_>>())
    });
    let duplicates = Memo::new(move |_| report.with(|report| report.duplicates));
    let confirmed = Memo::new(move |_| fields.meta.with(|meta| meta.confirmed));
    let rows = Memo::new(move |_| {
        report.with(|report| (report.source_columns.clone(), report.first_rows.clone()))
    });
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line px-4 py-3" data-evaluation-preview="true">
            <h5 class="text-sm font-semibold">{ti("title", &[])}</h5>
            <p class="text-xs">{recognized}</p>
            <Show when=move || report.with(|report| report.entry_notes.context_attribution)>
                <p class=NOTE>{ti("contextAttribution", &[])}</p>
            </Show>
            <ReportFields project report fields mode />
            <label class="flex items-start gap-2 text-xs">
                <input type="checkbox" prop:checked=move || confirmed.get()
                    on:change=move |event| fields.set(|meta| meta.confirmed = event_target_checked(&event)) />
                {ti("fields.confirm", &[])}
            </label>
            {move || issues.with(|issues| (!issues.is_empty()).then(|| view! {
                <ul class="flex list-disc flex-col gap-1 pl-5 text-xs text-status-problem"
                    data-evaluation-issues="true">
                    {issues.iter().map(|text| view! { <li>{text.clone()}</li> }).collect_view()}
                </ul>
            }))}
            <p class=NOTE>{move || translate("evaluation.imports.duplicates", Options {
                count: Some(duplicates.get() as f64),
                ..Default::default()
            })}</p>
            <Disclosure preference="import-dialog:ReportForm" class_name="rounded-md border border-line">
                <summary class="cursor-pointer px-3 py-2 text-xs font-medium">{ti("firstRows", &[])}</summary>
                <div class="overflow-x-auto border-t border-line">
                    <table class="w-full text-left text-xs">
                        {move || {
                            let (columns, rows) = rows.get();
                            view! {
                                <thead>
                                    <tr class="border-b border-line text-ink-muted">
                                        {columns.into_iter().map(|column| view! {
                                            <th scope="col" class="px-2 py-1 font-medium">{column}</th>
                                        }).collect_view()}
                                    </tr>
                                </thead>
                                <tbody>
                                    {rows.into_iter().map(|row| view! {
                                        <tr class="border-b border-line last:border-0">
                                            {row.into_iter().map(|cell| view! { <td class="px-2 py-1">{cell}</td> }).collect_view()}
                                        </tr>
                                    }).collect_view()}
                                </tbody>
                            }
                        }}
                    </table>
                </div>
            </Disclosure>
            <span class="flex flex-wrap gap-2">
                <button type="button" class=PRIMARY
                    disabled=move || busy.get() || issues.with(|issues| !issues.is_empty())
                    on:click=move |_| import.run(())>{ti("import", &[])}</button>
                <button type="button" class=BUTTON disabled=move || busy.get()
                    on:click=move |_| recheck.run(())>{ti("continue", &[])}</button>
                <button type="button" class=BUTTON on:click=move |_| cancel.run(())>{ti("cancel", &[])}</button>
            </span>
        </section>
    }
}

#[component]
fn ReportFields(
    project: Uuid,
    report: Memo<EvalImportReportPreview>,
    fields: Fields,
    mode: RwSignal<EvalImportMode>,
) -> impl IntoView {
    let queries = use_api_queries().ok();
    let tools = queries.as_ref().map(|queries| {
        let cache = queries.cache;
        queries
            .evaluation_tools
            .observe(move || cache.company_product_key(Some(project), None))
    });
    let catalog = queries.as_ref().map(|queries| {
        let cache = queries.cache;
        queries
            .catalog
            .observe(move || cache.project_key(Some(project)))
    });
    let tools = Memo::new(move |_| {
        let data = tools.and_then(|tools| tools.data());
        let company = data.map(|data| data.company);
        let own = company
            .iter()
            .flat_map(|company| catalog_tools(company).map(|view| view.tool));
        own.collect::<Vec<EvaluationTool>>()
    });
    let products = Memo::new(move |_| {
        let catalog = catalog.and_then(|catalog| catalog.data());
        catalog.map(|catalog| catalog.products).unwrap_or_default()
    });
    let duplicates = Memo::new(move |_| report.with(|report| report.duplicates > 0));
    let direct = Memo::new(move |_| report.with(|report| report.direct.is_some()));
    let of_product = Memo::new(move |_| {
        fields
            .meta
            .with(|meta| meta.scope == EvalImportScope::Product)
    });
    let date = |date: Option<chrono::NaiveDate>| date.map(|date| date.to_string());
    let repeated = move || {
        let node = NodeRef::<html::Select>::new();
        use_controlled_select(node, (move || mode.get().as_str().to_owned()).into());
        view! {
            <label class=FIELD>
                {ti("fields.mode", &[])}
                <select node_ref=node class=INPUT
                    on:change=move |event| mode.set(parse(event_target_value(&event)).unwrap_or_default())>
                    {choices("modes", ["skip", "update"])}
                </select>
            </label>
        }
    };
    let tool_options = view! {
        <option value="">{ti("fields.toolNone", &[])}</option>
        <For each=move || tools.get() key=|tool| *tool let:tool>
            <option value=tool.as_str()>{t(&format!("evaluation.tools.{}.label", tool.as_str()))}</option>
        </For>
    };
    view! {
        <div class="grid gap-2 sm:grid-cols-2">
            <Show when=move || duplicates.get()>{repeated()}</Show>
            {fields.select("tool", |meta| meta.tool.map(|tool| tool.as_str().to_owned()).unwrap_or_default(),
                |meta, value| meta.tool = parse(value), tool_options)}
            {fields.text("campaignType", |meta| &meta.campaign_type, |meta| &mut meta.campaign_type)}
            {fields.text("account", |meta| &meta.account_id, |meta| &mut meta.account_id)}
            {fields.input("currency", "text", Some("g4-currencies"), |meta| meta.currency.clone(),
                |meta, value| meta.currency = value.to_uppercase())}
            {fields.text("timeZone", |meta| &meta.time_zone, |meta| &mut meta.time_zone)}
            {fields.input("start", "date", None, move |meta| date(meta.period_start).unwrap_or_default(),
                |meta, value| meta.period_start = value.parse().ok())}
            {fields.input("end", "date", None, move |meta| date(meta.period_end).unwrap_or_default(),
                |meta, value| meta.period_end = value.parse().ok())}
            {fields.select("scope", |meta| meta.scope.as_str().to_owned(),
                |meta, value| meta.scope = parse(value).unwrap_or(meta.scope),
                choices("scopes", ["company", "product"]))}
            <Show when=move || of_product.get()>
                {fields.select("product", |meta| meta.product_id.clone(), |meta, value| meta.product_id = value, view! {
                    <option value="">{ti("fields.productNone", &[])}</option>
                    <For each=move || products.get() key=|own| (own.id, own.name.clone()) let:own>
                        <option value=own.id.to_string()>{own.name.clone()}</option>
                    </For>
                })}
            </Show>
            {fields.text("objectId", |meta| &meta.object_id, |meta| &mut meta.object_id)}
            {fields.text("conversion", |meta| &meta.conversion_definition, |meta| &mut meta.conversion_definition)}
            {fields.select("conversionKind",
                |meta| meta.conversion_kind.map(|kind: EvalImportConversionKind| kind.as_str().to_owned()).unwrap_or_default(),
                |meta, value| meta.conversion_kind = parse(value),
                choices("conversionKinds", ["none", "lead", "other"]))}
            {fields.select("sales", |meta: &EvalImportMeta| meta.sales_definition.as_str().to_owned(),
                |meta, value| meta.sales_definition = parse::<EvalImportSalesDefinition>(value).unwrap_or(meta.sales_definition),
                choices("sales", ["orders", "paid_sales"]))}
            <Show when=move || direct.get()>
                {fields.text("coverage", |meta| &meta.coverage, |meta| &mut meta.coverage)}
            </Show>
        </div>
    }
}
