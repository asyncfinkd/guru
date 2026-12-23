//! Gate 1 «Юнит-экономика · Продукт/Услуга». Port of
//! `apps/web/src/features/analytics/unit-economics.tsx`: the header over the
//! directions, the Brown calculator with serial autosave/draft recovery, and
//! «Источники выбранного продукта». Every class, element and string follows
//! the React reference; formulas come from the typed API calculation.

use guru_api_client::ApiError;
use guru_contracts::{
    BusinessPeriodView, EvaluationTool, ProductFoundation, ProductUnitEconomics, UnitCalculation,
    UnitEconomics, UnitEconomicsProduct, UnitIssue, UnitModel, UnitPriceStatus, UnitStatus, Uuid,
};
use guru_ui::{
    Alert, Card, Disclosure, DisclosureScope, Skeleton, StatusKind, StatusPill, confirm,
    disclosure_preference,
};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use wasm_bindgen::JsCast;

use super::customer_lifecycle::LifecycleSummary;
use super::unit_economics_fields::{
    BaseField, BudgetField, ExtraField, IndividualField, LaborField, MaterialField, PricingField,
    UnitField, WorkField, export_json,
};
use super::unit_economics_view::{
    CATEGORIES, ROUNDS, RowKind, UNITS, ViewState, amount, csv, download, errors_by_path,
    goal_date, issue_text, markup_factor, money, new_row_id, number, view_state,
};
use crate::forms::unit_economics_autosave::UnitEconomicsAutosave;
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, QueryView, use_api_queries};

const PK: &str = "analytics.unitEconomics";
const INPUT_CLASS: &str = "w-full rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink aria-[invalid=true]:border-status-problem";
const SMALL_BUTTON: &str = "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50";
const SMALL_BUTTON_FIT: &str =
    "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 w-fit";
const SMALL_BUTTON_PROBLEM: &str =
    "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 text-status-problem";
const SMALL_BUTTON_LABEL: &str =
    "rounded-lg border border-line px-3 py-1.5 text-xs disabled:opacity-50 cursor-pointer";

fn tk(key: &str) -> String {
    t(&format!("{PK}.{key}"))
}

fn ta(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        &format!("{PK}.{key}"),
        Options {
            args,
            ..Default::default()
        },
    )
}

fn tr(key: &str, args: &[(&str, &str)]) -> String {
    translate(
        key,
        Options {
            args,
            ..Default::default()
        },
    )
}

fn issue(issue: &UnitIssue) -> String {
    issue_text(issue, PK, tr)
}

fn error_message(error: &ApiError) -> String {
    error
        .server_message()
        .map(str::to_owned)
        .unwrap_or_else(|| t("errors.generic"))
}

fn status_pill(status: UnitStatus) -> impl IntoView {
    let kind = match status {
        UnitStatus::NotStarted => StatusKind::NotStarted,
        UnitStatus::InProgress => StatusKind::InProgress,
        UnitStatus::Ready => StatusKind::Ready,
    };
    view! { <StatusPill status=kind label=t(&format!("startingPoint.status.{}", status.as_str())) /> }
}

fn sig(f: impl Fn() -> String + Send + Sync + 'static) -> Signal<String> {
    Signal::derive(f)
}

/// The selected product's block; the shell supplies the gate page around it.
#[component]
pub fn UnitEconomicsBlock(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let list = queries
        .unit_economics
        .observe(move || cache.project_key(Some(project)));
    let phase = Memo::new(move |_| {
        if list.error().is_some() {
            0
        } else if list.data().is_some() {
            2
        } else {
            1
        }
    });
    (move || match phase.get() {
        0 => view! { <Alert>{move || list.error().map(|e| error_message(&e)).unwrap_or_default()}</Alert> }
            .into_any(),
        1 => view! { <Skeleton class_name="h-24 w-full rounded-xl" /> }.into_any(),
        _ => view! { <BlockBody project product list /> }.into_any(),
    })
    .into_any()
}

fn all_products(data: &UnitEconomics) -> impl Iterator<Item = &UnitEconomicsProduct> {
    data.directions
        .iter()
        .flat_map(|direction| direction.products.iter())
        .chain(data.ungrouped.iter())
}

#[component]
fn BlockBody(project: Uuid, product: Uuid, list: QueryView<UnitEconomics>) -> impl IntoView {
    let data = Memo::new(move |previous: Option<&UnitEconomics>| {
        list.data()
            .or_else(|| previous.cloned())
            .expect("mounted with data")
    });
    let selected =
        Memo::new(move |_| data.with(|data| all_products(data).find(|p| p.id == product).cloned()));
    let has_selected = Memo::new(move |_| selected.with(Option::is_some));
    let show_all = RwSignal::new(false);
    let open = disclosure_preference::<String>(Some("unit-economics-open-product"));
    let open_product = {
        let open = open.clone();
        Signal::derive(move || open.get().unwrap_or_else(|| product.to_string()))
    };
    let set_open = Callback::new(move |id: String| open.set(id));
    let progress = sig(move || {
        data.with(|d| {
            ta(
                "progress",
                &[
                    ("readyDirections", &d.ready_directions.to_string()),
                    ("directions", &d.directions.len().to_string()),
                    ("readyProducts", &d.ready_products.to_string()),
                    ("products", &d.products.to_string()),
                ],
            )
        })
    });
    view! {
        <Card class_name="p-0" id="unit-economics-block".to_string()>
            <Disclosure preference="unit-economics:UnitEconomicsBlock" class_name="group" open=true>
                <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-5 py-4">
                    <span>
                        <span class="block font-semibold">{tk("title")}</span>
                        <small class="text-xs text-ink-muted">{progress}</small>
                    </span>
                    {move || status_pill(data.with(|d| d.status))}
                </summary>
                <div class="flex flex-col gap-4 border-t border-line px-5 py-4">
                    <label class="flex items-start gap-2 text-sm">
                        <input type="checkbox" class="mt-1" prop:checked=move || show_all.get()
                            on:change=move |ev| show_all.set(event_target_checked(&ev)) />
                        <span>
                            <span class="block font-medium">{tk("showAll")}</span>
                            <small class="text-xs text-ink-muted">{tk("showAllHint")}</small>
                        </span>
                    </label>
                    {move || if show_all.get() {
                        view! { <Directions project data open=open_product set_open /> }.into_any()
                    } else if has_selected.get() {
                        view! {
                            <ProductRow project product_id=product
                                info=Signal::derive(move || selected.get())
                                open=Signal::stored(true) on_toggle=Callback::new(|_| {}) fixed=true />
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                    <Show when=move || has_selected.get()>
                        <LifecycleSummary project product=Some(product) stage="advocate" />
                    </Show>
                </div>
            </Disclosure>
        </Card>
    }
}

#[derive(Clone, PartialEq)]
struct Group {
    id: String,
    name: String,
    status: Option<UnitStatus>,
    products: Vec<UnitEconomicsProduct>,
}

fn groups(data: &UnitEconomics) -> Vec<Group> {
    let mut groups: Vec<Group> = data
        .directions
        .iter()
        .map(|d| Group {
            id: d.id.to_string(),
            name: d.name.clone(),
            status: Some(d.status),
            products: d.products.clone(),
        })
        .collect();
    if !data.ungrouped.is_empty() {
        groups.push(Group {
            id: String::new(),
            name: tk("noDirection"),
            status: None,
            products: data.ungrouped.clone(),
        });
    }
    groups
}

#[component]
fn Directions(
    project: Uuid,
    data: Memo<UnitEconomics>,
    open: Signal<String>,
    set_open: Callback<String>,
) -> impl IntoView {
    let groups = Memo::new(move |_| data.with(groups));
    view! {
        <div class="flex flex-col gap-3">
            <For each=move || groups.with(|g| g.iter().map(|g| g.id.clone()).collect::<Vec<_>>())
                key=|id| id.clone() let:id>
                {
                    let group = {
                        let id = id.clone();
                        Memo::new(move |_| groups.with(|g| g.iter().find(|g| g.id == id).cloned()))
                    };
                    view! {
                        <section class="rounded-xl border border-line">
                            <header class="flex items-center justify-between gap-3 px-4 py-3">
                                <span class="text-sm font-semibold">{move || group.with(|g| g.as_ref().map(|g| g.name.clone()).unwrap_or_default())}</span>
                                {move || group.with(|g| g.as_ref().and_then(|g| g.status)).map(status_pill)}
                            </header>
                            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                                {move || if group.with(|g| g.as_ref().is_some_and(|g| g.products.is_empty())) {
                                    view! { <p class="text-sm text-ink-muted">{tk("noProducts")}</p> }.into_any()
                                } else {
                                    view! {
                                        <For each=move || group.with(|g| g.as_ref().map(|g| g.products.iter().map(|p| p.id).collect::<Vec<_>>()).unwrap_or_default())
                                            key=|id| *id let:product_id>
                                            <ProductRow project product_id
                                                info=Signal::derive(move || group.with(|g| g.as_ref().and_then(|g| g.products.iter().find(|p| p.id == product_id).cloned())))
                                                open=Signal::derive(move || open.get() == product_id.to_string())
                                                on_toggle=Callback::new(move |_| {
                                                    let id = product_id.to_string();
                                                    set_open.run(if open.get_untracked() == id { String::new() } else { id });
                                                }) />
                                        </For>
                                    }.into_any()
                                }}
                            </div>
                        </section>
                    }
                }
            </For>
        </div>
    }
}

#[component]
fn ProductRow(
    project: Uuid,
    product_id: Uuid,
    info: Signal<Option<UnitEconomicsProduct>>,
    open: Signal<bool>,
    on_toggle: Callback<()>,
    #[prop(optional)] fixed: bool,
) -> impl IntoView {
    let name = sig(move || info.with(|p| p.as_ref().map(|p| p.name.clone()).unwrap_or_default()));
    let direction = sig(move || {
        info.with(|p| match p.as_ref().map(|p| p.direction.as_str()) {
            Some(direction) if !direction.is_empty() => ta("direction", &[("name", direction)]),
            _ => tk("noDirection"),
        })
    });
    let is_open = Memo::new(move |_| open.get());
    view! {
        <div class="flex flex-col gap-3">
            <div class="flex flex-wrap items-center justify-between gap-3 rounded-lg bg-surface-muted px-3 py-2">
                <span>
                    <span class="block text-sm font-medium">{name}</span>
                    <small class="text-xs text-ink-muted">{direction}</small>
                </span>
                <span class="flex items-center gap-2">
                    {move || info.with(|p| p.as_ref().map(|p| p.status)).map(status_pill)}
                    {(!fixed).then(|| view! {
                        <button type="button" class=SMALL_BUTTON on:click=move |_| on_toggle.run(())>
                            {move || if is_open.get() { tk("close") } else { tk("open") }}
                        </button>
                    })}
                </span>
            </div>
            <Show when=move || is_open.get()>
                <Calculator project product=product_id />
            </Show>
        </div>
    }
}

#[component]
fn Calculator(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let user = queries.me.observe(move || Some(cache.auth_epoch()));
    let server = queries
        .product_unit_economics
        .observe(move || cache.product_key(Some(project), Some(product)));
    #[derive(Clone, Copy, PartialEq)]
    enum Phase {
        Error,
        Loading,
        Ready(Uuid),
    }
    let phase = Memo::new(move |_| {
        if server.error().is_some() || user.error().is_some() {
            Phase::Error
        } else {
            match (server.data().is_some(), user.data()) {
                (true, Some(user)) => Phase::Ready(user.id),
                _ => Phase::Loading,
            }
        }
    });
    let queries = StoredValue::new_local(queries);
    (move || match phase.get() {
        Phase::Error => view! {
            <Alert>{move || server.error().or_else(|| user.error()).map(|e| error_message(&e)).unwrap_or_default()}</Alert>
        }
        .into_any(),
        Phase::Loading => view! { <Skeleton class_name="h-40 w-full rounded-xl" /> }.into_any(),
        Phase::Ready(user) => view! {
            <CalculatorEditor queries=queries.get_value() user project product server />
        }
        .into_any(),
    })
    .into_any()
}

/// Shared handles of one mounted calculator. The model is the recovered or
/// current local draft, otherwise the confirmed server model.
#[derive(Clone, Copy)]
struct Editor {
    data: Memo<ProductUnitEconomics>,
    model: Memo<UnitModel>,
    save: StoredValue<UnitEconomicsAutosave, LocalStorage>,
}

impl Editor {
    fn change(self, model: UnitModel, immediate: bool) {
        let version = self.data.with_untracked(|d| d.version);
        self.save
            .with_value(|save| save.change(model, version, immediate));
    }
    fn set(self, field: &UnitField, value: String, immediate: bool) {
        let next = self.model.with_untracked(|m| field.set(m, value));
        self.change(next, immediate);
    }
    fn add(self, kind: RowKind) {
        let mut next = self.model.get_untracked();
        kind.add(&mut next, new_row_id(kind));
        self.change(next, true);
    }
    fn remove(self, kind: RowKind, id: &str) {
        let mut next = self.model.get_untracked();
        kind.remove(&mut next, id);
        self.change(next, true);
    }
    fn calc<R>(self, f: impl FnOnce(&UnitCalculation) -> R) -> R {
        self.data.with(|d| f(&d.calc))
    }
    fn money(
        self,
        f: impl Fn(&UnitCalculation) -> Option<f64> + Send + Sync + 'static,
    ) -> Signal<String> {
        sig(move || money(self.calc(&f)).unwrap_or_else(|| tk("nodata")))
    }
}

#[component]
fn CalculatorEditor(
    queries: ApiQueries,
    user: Uuid,
    project: Uuid,
    product: Uuid,
    server: QueryView<ProductUnitEconomics>,
) -> impl IntoView {
    let cache = queries.cache;
    let key = cache
        .product_key(Some(project), Some(product))
        .expect("calculator session key");
    let epoch = key.project.session.epoch;
    let saved_queries = queries.clone();
    let snapshot_queries = queries.clone();
    let save = UnitEconomicsAutosave::new(
        queries.api(),
        user,
        project,
        product,
        move || cache.is_current(epoch),
        move |saved| saved_queries.unit_economics_saved(key, saved),
        move |current| {
            snapshot_queries
                .product_unit_economics
                .set_saved(key, current)
        },
    );
    let save = StoredValue::new_local(save);
    on_cleanup(move || save.with_value(UnitEconomicsAutosave::close));
    let data = Memo::new(move |previous: Option<&ProductUnitEconomics>| {
        server
            .data()
            .or_else(|| previous.cloned())
            .expect("mounted with data")
    });
    let model = Memo::new(move |_| save.with_value(|s| data.with(|d| s.model(&d.model))));
    let ed = Editor { data, model, save };
    provide_context(ed);

    let import_error = RwSignal::new(None::<String>);
    let failure = Memo::new(move |_| {
        save.with_value(|s| {
            s.error()
                .map(|e| (e.status() == Some(409), error_message(&e)))
        })
    });
    let saving = Memo::new(move |_| save.with_value(UnitEconomicsAutosave::saving));
    let save_status = sig(move || {
        tk(if failure.with(Option::is_some) {
            "check.unsaved"
        } else if saving.get() {
            "check.saving"
        } else {
            "check.saved"
        })
    });

    view! {
        <div class="flex flex-col gap-4">
            {move || import_error.get().map(|message| view! { <Alert>{message}</Alert> })}
            {move || failure.get().map(|(conflict, message)| view! {
                <Alert>
                    <p>{if conflict { tk("check.saveConflict") } else { message }}</p>
                    <button type="button" class=SMALL_BUTTON on:click=move |_| save.with_value(|s| if conflict { s.use_saved() } else { s.retry() })>
                        {tk(if conflict { "check.discardDraft" } else { "check.retrySave" })}
                    </button>
                </Alert>
            })}
            <PlanFields project />
            <CostFields />
            <PriceFields />
            <ResultsPhase />
            <ValidationPhase project product save_status import_error />
            <Sources project product />
        </div>
    }
    .into_any()
}

fn editor() -> Editor {
    expect_context::<Editor>()
}

#[component]
fn Field(
    field: UnitField,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] hint: Signal<String>,
    #[prop(optional)] text: bool,
    #[prop(optional, into)] placeholder: Option<String>,
) -> impl IntoView {
    let ed = editor();
    let error = {
        let field = field.clone();
        Memo::new(move |_| {
            let path = ed.model.with(|m| field.path(m))?;
            ed.calc(|c| {
                errors_by_path(&c.errors)
                    .get(path.as_str())
                    .map(|i| issue(i))
            })
        })
    };
    let value = field.clone();
    view! {
        <label class="flex flex-col gap-1 text-sm">
            <span class="font-medium">{label}</span>
            <small class=move || if error.with(Option::is_some) { "text-xs text-status-problem" } else { "text-xs text-ink-muted" }>
                {move || error.get().unwrap_or_else(|| hint.get())}
            </small>
            <input class=INPUT_CLASS type=if text { "text" } else { "number" }
                min=(!text).then_some("0") step=(!text).then_some("any") inputmode=(!text).then_some("decimal")
                aria-invalid=move || if error.with(Option::is_some) { "true" } else { "false" }
                placeholder=placeholder
                prop:value=move || ed.model.with(|m| value.get(m))
                on:input=move |ev| ed.set(&field, event_target_value(&ev), false) />
        </label>
    }
}

#[component]
fn Select(
    field: UnitField,
    #[prop(into)] label: Signal<String>,
    #[prop(into)] hint: Signal<String>,
    #[prop(into)] options: Signal<Vec<(String, String)>>,
) -> impl IntoView {
    let ed = editor();
    let value = {
        let field = field.clone();
        Memo::new(move |_| ed.model.with(|m| field.get(m)))
    };
    view! {
        <label class="flex flex-col gap-1 text-sm">
            <span class="font-medium">{label}</span>
            <small class="text-xs text-ink-muted">{hint}</small>
            <select class=INPUT_CLASS prop:value=move || value.get()
                on:change=move |ev| ed.set(&field, event_target_value(&ev), true)>
                {move || options.get().into_iter().map(|(v, l)| {
                    let selected = v.clone();
                    view! { <option value=v prop:selected=move || value.get() == selected>{l}</option> }
                }).collect_view()}
            </select>
        </label>
    }
}

fn unit_options(units: &[String]) -> Vec<(String, String)> {
    units.iter().map(|u| (u.clone(), u.clone())).collect()
}

fn all_units() -> Vec<String> {
    UNITS.iter().map(|u| (*u).to_owned()).collect()
}

fn hint(key: &str) -> String {
    tk(&format!("hints.{key}"))
}

#[component]
fn ResultBox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] hint: Signal<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(optional)] strong: bool,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-1 rounded-lg bg-surface-muted px-3 py-2">
            <span class="text-sm font-medium">{label}</span>
            <small class="text-xs text-ink-muted">{hint}</small>
            <output class=if strong { "text-lg font-semibold" } else { "text-sm font-semibold" }>{value}</output>
        </div>
    }
}

#[component]
fn Phase(
    #[prop(into)] title: String,
    #[prop(optional, into)] note: Option<Signal<String>>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-3 rounded-xl border border-line px-4 py-4">
            <h2 class="text-base font-semibold">{title}</h2>
            {note.map(|note| move || {
                let text = note.get();
                (!text.is_empty()).then(|| view! { <p class="text-sm text-ink-muted">{text}</p> })
            })}
            {children()}
        </section>
    }
}

#[component]
fn Sub(
    #[prop(into)] title: String,
    #[prop(optional, into)] summary: Option<Signal<String>>,
    children: Children,
) -> impl IntoView {
    view! {
        <Disclosure preference="unit-economics:Sub" class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-2 px-3 py-2 text-sm font-semibold">
                <span>{title}</span>
                {summary.map(|summary| move || {
                    let text = summary.get();
                    (!text.is_empty()).then(|| view! { <span class="text-xs font-normal text-ink-muted">{text}</span> })
                })}
            </summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">{children()}</div>
        </Disclosure>
    }
}

#[component]
fn GroupBox(
    #[prop(into)] title: String,
    #[prop(optional, into)] hint: Option<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            <h4 class="text-sm font-semibold">{title}</h4>
            {hint.map(|hint| view! { <p class="text-xs text-ink-muted">{hint}</p> })}
            {children()}
        </div>
    }
}

#[component]
fn Line(
    #[prop(into)] title: Signal<String>,
    kind: RowKind,
    id: String,
    children: Children,
) -> impl IntoView {
    let ed = editor();
    view! {
        <article class="flex flex-col gap-3 rounded-lg border border-line px-3 py-3">
            <div class="flex items-center justify-between gap-2">
                <h4 class="text-sm font-medium">{title}</h4>
                <button type="button" class=SMALL_BUTTON_PROBLEM on:click=move |_| ed.remove(kind, &id)>{tk("remove")}</button>
            </div>
            {children()}
        </article>
    }
}

#[component]
fn AddButton(kind: RowKind, #[prop(into)] label: String) -> impl IntoView {
    let ed = editor();
    view! { <button type="button" class=SMALL_BUTTON_FIT on:click=move |_| ed.add(kind)>{label}</button> }
}

/// Stable row IDs of one editable list, in display order.
fn row_ids(ed: Editor, rows: fn(&UnitModel) -> Vec<String>) -> impl Fn() -> Vec<String> + Clone {
    move || ed.model.with(rows)
}

fn row_index(ed: Editor, rows: fn(&UnitModel) -> Vec<String>, id: String) -> Memo<Option<usize>> {
    Memo::new(move |_| ed.model.with(|m| rows(m).iter().position(|r| *r == id)))
}

macro_rules! ids {
    ($($path:ident).+) => {
        |m: &UnitModel| m.$($path).+.iter().map(|r| r.id.clone()).collect::<Vec<_>>()
    };
}

#[component]
fn PlanFields(project: Uuid) -> impl IntoView {
    let ed = editor();
    let nodata = tk("nodata");
    let plan = move |f: fn(&ProductUnitEconomics) -> Option<String>| {
        let nodata = nodata.clone();
        sig(move || ed.data.with(f).unwrap_or_else(|| nodata.clone()))
    };
    let navigate = use_navigate();
    let open_goal = move |_| {
        if !jump("product-goal") {
            navigate(
                &format!("/projects/{project}/gates/starting-point#gate0-block-product-goal"),
                Default::default(),
            );
        }
    };
    view! {
        <Phase title=tk("plan.title") note=Signal::stored(tk("plan.note"))>
            <div class="grid gap-3 sm:grid-cols-3">
                <ResultBox label=tk("plan.start") hint=tk("plan.startHint") value=plan(|d| goal_date(d.plan.start)) />
                <ResultBox label=tk("plan.end") hint=tk("plan.endHint") value=plan(|d| goal_date(d.plan.end)) />
                <ResultBox label=tk("plan.volume")
                    hint=sig(move || tk(if ed.data.with(|d| d.plan.sales) { "plan.volumeSales" } else { "plan.volumeOther" }))
                    value=plan(|d| amount(d.plan.volume)) />
            </div>
            <div>
                <button type="button" class=SMALL_BUTTON on:click=open_goal>{tk("plan.openGoal")}</button>
            </div>
            <Sub title=tk("plan.settings")>
                <div class="grid gap-3 sm:grid-cols-3">
                    <Field field=UnitField::ProductName label=tk("plan.name") hint=tk("plan.nameHint") text=true />
                    <Select field=UnitField::ProductType label=tk("plan.type") hint=tk("plan.typeHint")
                        options=vec![("product".to_owned(), tk("plan.product")), ("service".to_owned(), tk("plan.service"))] />
                    <ResultBox label=tk("plan.annual") hint=tk("plan.annualHint") value=plan(|d| amount(d.calc.annual)) />
                </div>
            </Sub>
        </Phase>
    }
}

/// Open a Gate 0 block on the current page; false when it is not rendered here.
fn jump(key: &str) -> bool {
    let Some(element) = document().get_element_by_id(&format!("gate0-block-{key}")) else {
        return false;
    };
    if let Some(details) = element.dyn_ref::<web_sys::HtmlDetailsElement>() {
        details.set_open(true);
    }
    let options = web_sys::ScrollIntoViewOptions::new();
    options.set_behavior(web_sys::ScrollBehavior::Smooth);
    options.set_block(web_sys::ScrollLogicalPosition::Start);
    element.scroll_into_view_with_scroll_into_view_options(&options);
    true
}

#[component]
fn CostFields() -> impl IntoView {
    let ed = editor();
    let individual = ids!(product.individual);
    view! {
        <Phase title=tk("cost.title") note=Signal::stored(tk("cost.note"))>
            <h3 class="text-sm font-semibold">{tk("cost.perUnit")}</h3>
            <For each=row_ids(ed, individual) key=|id| id.clone() let:id>
                <Line title=tk("cost.individual") kind=RowKind::Individual id=id.clone()>
                    <div class="grid gap-3 sm:grid-cols-2">
                        <Field field=UnitField::Individual(id.clone(), IndividualField::Name) label=tk("cost.name") hint=hint("name") text=true />
                        <Field field=UnitField::Individual(id.clone(), IndividualField::Amount) label=tk("cost.individualAmount") hint=hint("amount") />
                    </div>
                </Line>
            </For>
            <AddButton kind=RowKind::Individual label=tk("cost.addIndividual") />
            <DetailedCostInputs />
            <Sub title=tk("cost.quality") summary=sig(move || {
                if ed.model.with(|m| m.product.quality_loss.trim().is_empty()) {
                    tk("cost.qualityUnset")
                } else {
                    money(ed.calc(|c| c.quality)).unwrap_or_else(|| tk("nodata"))
                }
            })>
                <div class="max-w-sm">
                    <Field field=UnitField::QualityLoss label=tk("cost.qualityLoss") hint=tk("cost.qualityHint") />
                </div>
            </Sub>
            <OverheadCostFields />
            <ResultBox label=tk("cost.full")
                hint=sig(move || ed.calc(|c| if c.cost_gaps.is_empty() {
                    tk("cost.fullHint")
                } else {
                    c.cost_gaps.iter().map(issue).collect::<Vec<_>>().join(" · ")
                }))
                value=ed.money(|c| c.full) strong=true />
            <Sub title=tk("cost.breakdown")>
                <div class="grid gap-3 sm:grid-cols-3">
                    <ResultBox label=tk("cost.mainCost") hint=tk("cost.mainCostHint") value=ed.money(|c| c.main_cost) />
                    <ResultBox label=tk("cost.workCost") hint=tk("cost.workCostHint") value=ed.money(|c| c.work_cost) />
                    <ResultBox label=tk("cost.budgetPerTotal") hint=tk("cost.budgetPerTotalHint") value=ed.money(|c| c.budget_per) />
                    <ResultBox label=tk("cost.extraTotal") hint=tk("cost.extraTotalHint") value=ed.money(|c| c.extra_cost) />
                    <ResultBox label=tk("cost.individualTotal") hint=tk("cost.individualTotalHint") value=ed.money(|c| c.individual) />
                    <ResultBox label=tk("cost.qualityTotal") hint=tk("cost.qualityTotalHint") value=ed.money(|c| c.quality) />
                </div>
            </Sub>
        </Phase>
    }
}

#[component]
fn OverheadCostFields() -> impl IntoView {
    let ed = editor();
    let budgets = ids!(budgets);
    let categories = || -> Vec<(String, String)> {
        CATEGORIES
            .iter()
            .map(|c| ((*c).to_owned(), (*c).to_owned()))
            .collect()
    };
    view! {
        <Sub title=tk("cost.overhead") summary=sig(move || {
            if ed.model.with(|m| m.budgets.is_empty()) {
                tk("cost.overheadNone")
            } else {
                money(ed.calc(|c| c.budget_total)).unwrap_or_else(|| tk("nodata"))
            }
        })>
            <p class="text-xs text-ink-muted">{tk("cost.overheadHint")}</p>
            <For each=row_ids(ed, budgets) key=|id| id.clone() let:id>
                {
                    let index = row_index(ed, budgets, id.clone());
                    let row_id = id.clone();
                    view! {
                        <Line title=tk("cost.budgetCard") kind=RowKind::Budgets id=id.clone()>
                            <div class="grid gap-3 sm:grid-cols-3">
                                <Field field=UnitField::Budget(id.clone(), BudgetField::Name) label=tk("cost.name") hint=hint("name") text=true />
                                <Select field=UnitField::Budget(id.clone(), BudgetField::Category) label=tk("cost.category") hint=tk("cost.categoryHint") options=categories() />
                                <Field field=UnitField::Budget(id.clone(), BudgetField::Amount) label=tk("cost.budgetAmount") hint=hint("amount") />
                            </div>
                            <ResultBox
                                label=sig(move || ed.model.with(|m| {
                                    let row = m.budgets.iter().find(|r| r.id == row_id);
                                    let name = row.map(|r| if r.name.is_empty() { r.category.as_str() } else { r.name.as_str() }).unwrap_or_default();
                                    ta("cost.budgetPer", &[("name", name)])
                                }))
                                hint=tk("cost.budgetPerHint")
                                value=ed.money(move |c| index.get().and_then(|i| c.budgets.get(i).copied().flatten())) />
                        </Line>
                    }
                }
            </For>
            <AddButton kind=RowKind::Budgets label=tk("cost.addBudget") />
            <ResultBox label=tk("cost.budgetTotal") hint=tk("cost.budgetTotalHint") value=ed.money(|c| c.budget_total) />
        </Sub>
    }
}

/// «Чистый расход на единицу» with its unit, limited to the purchase unit's group.
#[component]
fn UsageCombo(qty: UnitField, unit: UnitField, units: Signal<Vec<String>>) -> impl IntoView {
    view! {
        <Field field=qty label=tk("cost.usage") hint=hint("usage") />
        <Select field=unit label=tk("cost.unit") hint=hint("usageUnit") options=Signal::derive(move || unit_options(&units.get())) />
    }
}

#[component]
fn DetailedCostInputs() -> impl IntoView {
    let ed = editor();
    let materials = ids!(materials);
    let labor = ids!(labor);
    let base = ids!(product.base_materials);
    let work = ids!(product.work);
    let extra = ids!(product.extra_materials);
    let row_name = move |name: String, index: Option<usize>| {
        if name.is_empty() {
            index.map(|i| (i + 1).to_string()).unwrap_or_default()
        } else {
            name
        }
    };
    view! {
        <Sub title=tk("cost.detailed") summary=sig(move || {
            let count = ed.model.with(|m| m.product.base_materials.len() + m.product.work.len() + m.product.extra_materials.len());
            ta("cost.detailedCount", &[("count", &count.to_string())])
        })>
            <GroupBox title=tk("cost.materials") hint=tk("cost.materialsHint")>
                <For each=row_ids(ed, materials) key=|id| id.clone() let:id>
                    {
                        let index = row_index(ed, materials, id.clone());
                        let (name_id, unit_id) = (id.clone(), id.clone());
                        let unit = Memo::new(move |_| ed.model.with(|m| m.materials.iter().find(|r| r.id == unit_id).map(|r| r.unit.clone()).unwrap_or_default()));
                        let name = Memo::new(move |_| row_name(ed.model.with(|m| m.materials.iter().find(|r| r.id == name_id).map(|r| r.name.clone()).unwrap_or_default()), index.get()));
                        let n = sig(move || ta("cost.material", &[("n", &index.get().map(|i| i + 1).unwrap_or_default().to_string())]));
                        view! {
                            <Line title=n kind=RowKind::Materials id=id.clone()>
                                <div class="grid gap-3 sm:grid-cols-3">
                                    <Field field=UnitField::Material(id.clone(), MaterialField::Name) label=tk("cost.name") hint=hint("name") text=true />
                                    <Field field=UnitField::Material(id.clone(), MaterialField::Cost) label=tk("cost.materialCost") hint=hint("cost") />
                                    <Field field=UnitField::Material(id.clone(), MaterialField::Qty) label=tk("cost.materialQty") hint=hint("qty") />
                                    <Select field=UnitField::Material(id.clone(), MaterialField::Unit) label=tk("cost.unit") hint=hint("unit") options=unit_options(&all_units()) />
                                    <Field field=UnitField::Material(id.clone(), MaterialField::Start) label=sig(move || ta("cost.materialStart", &[("unit", &unit.get())])) hint=hint("start") />
                                    <Field field=UnitField::Material(id.clone(), MaterialField::End) label=sig(move || ta("cost.materialEnd", &[("unit", &unit.get())])) hint=hint("end") />
                                </div>
                                <div class="grid gap-3 sm:grid-cols-2">
                                    <ResultBox label=sig(move || ta("cost.unitCost", &[("name", &name.get())])) hint=tk("cost.unitCostHint")
                                        value=ed.money(move |c| index.get().and_then(|i| c.materials.get(i)).and_then(|r| r.unit_cost)) />
                                    <ResultBox label=sig(move || ta("cost.capital", &[("name", &name.get())])) hint=tk("cost.capitalHint")
                                        value=ed.money(move |c| index.get().and_then(|i| c.materials.get(i)).and_then(|r| r.capital)) />
                                </div>
                            </Line>
                        }
                    }
                </For>
                <AddButton kind=RowKind::Materials label=tk("cost.addMaterial") />
            </GroupBox>

            <GroupBox title=tk("cost.labor")>
                <For each=row_ids(ed, labor) key=|id| id.clone() let:id>
                    {
                        let index = row_index(ed, labor, id.clone());
                        let name_id = id.clone();
                        view! {
                            <Line title=tk("cost.laborCard") kind=RowKind::Labor id=id.clone()>
                                <div class="grid gap-3 sm:grid-cols-3">
                                    <Field field=UnitField::Labor(id.clone(), LaborField::Name) label=tk("cost.name") hint=hint("name") text=true />
                                    <Field field=UnitField::Labor(id.clone(), LaborField::Cost) label=tk("cost.laborCost") hint=hint("cost") />
                                    <Field field=UnitField::Labor(id.clone(), LaborField::Hours) label=tk("cost.laborHours") hint=hint("hours") />
                                </div>
                                <ResultBox
                                    label=sig(move || {
                                        let name = row_name(ed.model.with(|m| m.labor.iter().find(|r| r.id == name_id).map(|r| r.name.clone()).unwrap_or_default()), index.get());
                                        ta("cost.hourCost", &[("name", &name)])
                                    })
                                    hint=tk("cost.hourCostHint")
                                    value=ed.money(move |c| index.get().and_then(|i| c.labor.get(i).copied().flatten())) />
                            </Line>
                        }
                    }
                </For>
                <AddButton kind=RowKind::Labor label=tk("cost.addLabor") />
            </GroupBox>

            <GroupBox title=tk("cost.base")>
                <For each=row_ids(ed, base) key=|id| id.clone() let:id>
                    {
                        let index = row_index(ed, base, id.clone());
                        let area = Memo::new(move |_| ed.calc(|c| index.get().and_then(|i| c.base.get(i)).is_some_and(|r| r.area)));
                        let units = Signal::derive(move || ed.calc(|c| index.get().and_then(|i| c.base.get(i)).filter(|r| !r.usage_units.is_empty()).map(|r| r.usage_units.clone())).unwrap_or_else(all_units));
                        let materials_options = Signal::derive(move || {
                            let mut options = vec![(String::new(), tk("cost.pickMaterialEmpty"))];
                            ed.model.with(|m| options.extend(m.materials.iter().map(|r| (r.id.clone(), if r.name.is_empty() { tk("noName") } else { r.name.clone() }))));
                            options
                        });
                        let combo_id = id.clone();
                        view! {
                            <Line title=tk("cost.baseCard") kind=RowKind::BaseMaterials id=id.clone()>
                                <div class="grid gap-3 sm:grid-cols-3">
                                    <Select field=UnitField::Base(id.clone(), BaseField::MaterialId) label=tk("cost.pickMaterial") hint=hint("materialId") options=materials_options />
                                    {move || if area.get() {
                                        view! {
                                            <Field field=UnitField::Base(combo_id.clone(), BaseField::Width) label=tk("cost.width") hint=hint("width") />
                                            <Field field=UnitField::Base(combo_id.clone(), BaseField::Length) label=tk("cost.length") hint=hint("length") />
                                        }.into_any()
                                    } else {
                                        view! {
                                            <UsageCombo qty=UnitField::Base(combo_id.clone(), BaseField::Usage) unit=UnitField::Base(combo_id.clone(), BaseField::UsageUnit) units />
                                        }.into_any()
                                    }}
                                    <Field field=UnitField::Base(id.clone(), BaseField::Loss) label=tk("cost.baseLoss") hint=hint("loss") />
                                </div>
                                <ResultBox label=sig(move || ta("cost.baseValue", &[("n", &index.get().map(|i| i + 1).unwrap_or_default().to_string())]))
                                    hint=tk("cost.baseValueHint")
                                    value=ed.money(move |c| index.get().and_then(|i| c.base.get(i)).and_then(|r| r.value)) />
                            </Line>
                        }
                    }
                </For>
                <AddButton kind=RowKind::BaseMaterials label=tk("cost.addBase") />
            </GroupBox>

            <GroupBox title=tk("cost.work")>
                <For each=row_ids(ed, work) key=|id| id.clone() let:id>
                    {
                        let index = row_index(ed, work, id.clone());
                        let labor_options = Signal::derive(move || {
                            let mut options = vec![(String::new(), tk("cost.pickLaborEmpty"))];
                            ed.model.with(|m| options.extend(m.labor.iter().map(|r| (r.id.clone(), if r.name.is_empty() { tk("noName") } else { r.name.clone() }))));
                            options
                        });
                        view! {
                            <Line title=tk("cost.workCard") kind=RowKind::Work id=id.clone()>
                                <div class="grid gap-3 sm:grid-cols-2">
                                    <Select field=UnitField::Work(id.clone(), WorkField::LaborId) label=tk("cost.pickLabor") hint=hint("laborId") options=labor_options />
                                    <Field field=UnitField::Work(id.clone(), WorkField::Hours) label=tk("cost.workHours") hint=hint("hours") />
                                </div>
                                <ResultBox label=sig(move || ta("cost.workValue", &[("n", &index.get().map(|i| i + 1).unwrap_or_default().to_string())]))
                                    hint=tk("cost.workValueHint")
                                    value=ed.money(move |c| index.get().and_then(|i| c.work.get(i).copied().flatten())) />
                            </Line>
                        }
                    }
                </For>
                <AddButton kind=RowKind::Work label=tk("cost.addWork") />
            </GroupBox>

            <GroupBox title=tk("cost.extra")>
                <For each=row_ids(ed, extra) key=|id| id.clone() let:id>
                    {
                        let index = row_index(ed, extra, id.clone());
                        let units = Signal::derive(move || ed.calc(|c| index.get().and_then(|i| c.extra.get(i)).filter(|r| !r.usage_units.is_empty()).map(|r| r.usage_units.clone())).unwrap_or_else(all_units));
                        view! {
                            <Line title=tk("cost.extraCard") kind=RowKind::ExtraMaterials id=id.clone()>
                                <div class="grid gap-3 sm:grid-cols-3">
                                    <Field field=UnitField::Extra(id.clone(), ExtraField::Name) label=tk("cost.name") hint=hint("name") text=true />
                                    <Field field=UnitField::Extra(id.clone(), ExtraField::Cost) label=tk("cost.extraCost") hint=hint("cost") />
                                    <Field field=UnitField::Extra(id.clone(), ExtraField::Qty) label=tk("cost.extraQty") hint=hint("qty") />
                                    <Select field=UnitField::Extra(id.clone(), ExtraField::Unit) label=tk("cost.unit") hint=hint("unit") options=unit_options(&all_units()) />
                                    <UsageCombo qty=UnitField::Extra(id.clone(), ExtraField::Usage) unit=UnitField::Extra(id.clone(), ExtraField::UsageUnit) units />
                                    <Field field=UnitField::Extra(id.clone(), ExtraField::Loss) label=tk("cost.extraLoss") hint=hint("loss") />
                                </div>
                                <ResultBox label=sig(move || ta("cost.extraValue", &[("n", &index.get().map(|i| i + 1).unwrap_or_default().to_string())]))
                                    hint=tk("cost.baseValueHint")
                                    value=ed.money(move |c| index.get().and_then(|i| c.extra.get(i)).and_then(|r| r.value)) />
                            </Line>
                        }
                    }
                </For>
                <AddButton kind=RowKind::ExtraMaterials label=tk("cost.addExtra") />
            </GroupBox>

            <div class="grid gap-3 sm:grid-cols-2">
                <ResultBox label=tk("cost.totalBuy") hint=tk("cost.totalBuyHint") value=ed.money(|c| c.total_buy) />
                <ResultBox label=tk("cost.inventory") hint=tk("cost.inventoryHint") value=ed.money(|c| c.inventory) />
            </div>
        </Sub>
    }
}

#[component]
fn PriceFields() -> impl IntoView {
    let ed = editor();
    let rounds: Vec<(String, String)> = ROUNDS
        .iter()
        .map(|r| (r.to_string(), format!("{r} ₽")))
        .collect();
    let markup_hint = sig(move || {
        let factor = ed.model.with(markup_factor);
        match factor {
            Some((markup, factor)) if ed.calc(|c| c.markup_matches_price) => ta(
                "price.markupSaved",
                &[("markup", &markup), ("factor", &factor)],
            ),
            _ => tk("price.markupHint"),
        }
    });
    let order = |key: &'static str| {
        view! {
            <Field field=UnitField::Pricing(match key {
                "order_units" => PricingField::OrderUnits,
                "order_revenue" => PricingField::OrderRevenue,
                "order_refunds" => PricingField::OrderRefunds,
                _ => PricingField::TargetOrderProfit,
            }) label=tk(&format!("order.{key}")) hint=tk(&format!("order.{key}Hint")) />
        }
    };
    view! {
        <Phase title=tk("price.title") note=Signal::stored(tk("price.note"))>
            <div class="grid gap-3 sm:grid-cols-2">
                <Field field=UnitField::Pricing(PricingField::Markup) label=tk("price.markup") hint=markup_hint />
                <Field field=UnitField::Pricing(PricingField::Fees) label=tk("price.fees") hint=tk("price.feesHint") />
                <Select field=UnitField::Pricing(PricingField::Round) label=tk("price.round") hint=tk("price.roundHint") options=rounds />
                <Field field=UnitField::Pricing(PricingField::Actual) label=tk("price.actual") hint=tk("price.actualHint") placeholder=tk("price.actualPlaceholder") />
            </div>
            <Sub title=tk("order.title")>
                <div class="grid gap-3 sm:grid-cols-2">
                    {order("order_units")}
                    {order("order_revenue")}
                    {order("order_refunds")}
                    {order("target_order_profit")}
                    <ResultBox label=tk("order.revenue") hint=tk("order.title") value=ed.money(|c| c.order_economics.revenue) />
                    <ResultBox label=tk("order.costs_before_advertising") hint=tk("order.title") value=ed.money(|c| c.order_economics.costs_before_advertising) />
                    <ResultBox label=tk("order.break_even_cpa") hint=tk("order.title") value=ed.money(|c| c.order_economics.break_even_cpa) />
                    <ResultBox label=tk("order.allowed_cpa") hint=tk("order.title") value=ed.money(|c| c.order_economics.allowed_cpa) />
                </div>
            </Sub>
            <div class="grid gap-3 sm:grid-cols-2">
                <ResultBox label=tk("price.breakEven") hint=tk("price.breakEvenHint") value=ed.money(|c| c.break_even) />
                <ResultBox label=tk("price.markupPrice") hint=tk("price.markupPriceHint") value=ed.money(|c| c.markup_price) />
            </div>
            <ResultBox label=tk("price.recommended") hint=tk("price.recommendedHint") value=ed.money(|c| c.recommended) strong=true />
        </Phase>
    }
}

fn price_status(status: &UnitPriceStatus) -> (&'static str, Option<f64>) {
    match status {
        UnitPriceStatus::ProfitOnly => ("profit_only", None),
        UnitPriceStatus::Incomplete => ("incomplete", None),
        UnitPriceStatus::Check { amount } => ("check", Some(*amount)),
        UnitPriceStatus::NotPositive => ("not_positive", None),
        UnitPriceStatus::BelowBreakEven { amount } => ("below_break_even", Some(*amount)),
        UnitPriceStatus::BelowMarkup { amount } => ("below_markup", Some(*amount)),
        UnitPriceStatus::BelowRecommended { amount } => ("below_recommended", Some(*amount)),
        UnitPriceStatus::Covers { amount } => ("covers", Some(*amount)),
    }
}

#[component]
fn ResultsPhase() -> impl IntoView {
    let ed = editor();
    let note = sig(move || {
        ed.calc(|c| {
            let price = money(c.price).unwrap_or_else(|| tk("nodata"));
            if c.plan_profit.is_some() {
                ta(
                    if c.fixed_price {
                        "result.planned"
                    } else {
                        "result.plannedRecommended"
                    },
                    &[("price", &price)],
                )
            } else if !c.sale_gaps.is_empty() {
                let gaps = c
                    .sale_gaps
                    .iter()
                    .map(issue)
                    .collect::<Vec<_>>()
                    .join(" · ");
                ta("result.gaps", &[("gaps", &gaps)])
            } else {
                tk("result.needPlan")
            }
        })
    });
    let status = Memo::new(move |_| {
        ed.calc(|c| {
            let (kind, value) = price_status(&c.price_status);
            // React passes `money(amount)` (or '') to every status message.
            let amount = value
                .map(|v| money(Some(v)).unwrap_or_default())
                .unwrap_or_default();
            (
                kind,
                ta(&format!("result.status.{kind}"), &[("amount", &amount)]),
            )
        })
    });
    view! {
        <Phase title=tk("result.title") note=note>
            <div class="grid gap-3 sm:grid-cols-3">
                <ResultBox label=tk("result.revenue") hint=tk("result.revenueHint") value=ed.money(|c| c.plan_revenue) />
                <ResultBox label=tk("result.profit") hint=tk("result.profitHint") value=ed.money(|c| c.plan_profit) />
                <ResultBox label=tk("result.margin") hint=tk("result.marginHint")
                    value=sig(move || ed.calc(|c| c.plan_margin.and_then(|m| amount(Some(m)).map(|a| format!("{a}%")))).unwrap_or_else(|| tk("nodata"))) />
            </div>
            <p class=move || match status.get().0 {
                "below_break_even" => "rounded-lg border px-3 py-2 text-sm border-status-problem/40 text-status-problem",
                "covers" => "rounded-lg border px-3 py-2 text-sm border-status-ready/40 text-status-ready",
                _ => "rounded-lg border px-3 py-2 text-sm border-line text-ink-muted",
            }>{move || status.get().1}</p>
        </Phase>
    }
}

fn report_fact_hash(tool: &str, product: Uuid, page_key: Option<&str>) -> String {
    let base = format!("g4-report-fact/{tool}/{product}");
    match page_key {
        Some(key) => format!("{base}/{}", String::from(js_sys::encode_uri_component(key))),
        None => base,
    }
}

#[component]
fn DestinationLinks(project: Uuid, product: Uuid) -> impl IntoView {
    let css = "text-left font-medium text-brand underline underline-offset-2";
    let navigate = use_navigate();
    let finance = navigate.clone();
    let finance_hash = report_fact_hash("yandex_search", product, Some("finance"));
    view! {
        <div class="flex flex-col items-start gap-1 text-sm">
            <p class="text-ink-muted">{tk("check.use2")}</p>
            <button type="button" class=css on:click=move |_| finance(
                &format!("/projects/{project}/gates/evaluation#{finance_hash}"), Default::default())>
                {tk("check.financeLink")}
            </button>
            <p class="text-ink-muted">{tk("check.use3")}</p>
            <button type="button" class=css on:click=move |_| navigate(
                &format!("/projects/{project}/gates/forecasting#command-inputs"), Default::default())>
                {tk("check.forecastLink")}
            </button>
        </div>
    }
}

async fn read_import(file: web_sys::File) -> Result<UnitModel, String> {
    let text = wasm_bindgen_futures::JsFuture::from(file.text())
        .await
        .map_err(|e| js_message(&e))?
        .as_string()
        .unwrap_or_default();
    let parsed = js_sys::JSON::parse(&text).map_err(|e| js_message(&e))?;
    if !parsed.is_object() || js_sys::Array::is_array(&parsed) {
        return Err(tk("check.invalidImport"));
    }
    serde_json::from_str::<UnitModel>(&text).map_err(|e| e.to_string())
}

fn js_message(error: &wasm_bindgen::JsValue) -> String {
    error
        .dyn_ref::<js_sys::Error>()
        .map(|e| String::from(e.message()))
        .or_else(|| error.as_string())
        .unwrap_or_default()
}

#[component]
fn ValidationPhase(
    project: Uuid,
    product: Uuid,
    save_status: Signal<String>,
    import_error: RwSignal<Option<String>>,
) -> impl IntoView {
    let ed = editor();
    let state = Memo::new(move |_| ed.calc(view_state));
    let errors = Memo::new(move |_| ed.calc(|c| c.errors.iter().map(issue).collect::<Vec<_>>()));
    let checklist =
        Memo::new(move |_| ed.calc(|c| c.checklist.iter().map(issue).collect::<Vec<_>>()));
    let goal_note = Memo::new(move |_| {
        ed.data.with(|d| {
            d.plan.start.is_none() || d.plan.end.is_none() || d.plan.volume.is_none_or(|v| v == 0.0)
        })
    });
    let export_json_file = move |_| {
        let text = ed.model.with_untracked(export_json);
        let _ = download("price-calculator.json", &text, "application/json");
    };
    let export_csv = move |_| {
        let text = ed.data.with_untracked(|d| csv(d, PK, t));
        let _ = download("price-calculator.csv", &text, "text/csv;charset=utf-8");
    };
    let import = move |ev: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&ev);
        let file = input.files().and_then(|files| files.get(0));
        input.set_value("");
        if let Some(file) = file {
            import_error.set(None);
            leptos::task::spawn_local(async move {
                match read_import(file).await {
                    Ok(model) => ed.change(model, true),
                    Err(message) => {
                        import_error.set(Some(ta("check.importError", &[("message", &message)])))
                    }
                }
            });
        }
    };
    let _ = project;
    view! {
        <Phase title=tk("check.title")>
            <span role="status" class=move || match state.get() {
                ViewState::Ready => "w-fit rounded-full border px-2 py-0.5 text-xs font-medium border-status-ready/40 text-status-ready",
                ViewState::Error => "w-fit rounded-full border px-2 py-0.5 text-xs font-medium border-status-problem/40 text-status-problem",
                ViewState::Empty => "w-fit rounded-full border px-2 py-0.5 text-xs font-medium border-line text-ink-muted",
            }>
                {move || tk(match state.get() {
                    ViewState::Ready => "check.ready",
                    ViewState::Error => "check.error",
                    ViewState::Empty => "check.empty",
                })}
            </span>
            {move || errors.get().into_iter().map(|text| view! {
                <p role="alert" class="rounded-lg border border-status-problem/40 px-3 py-2 text-sm text-status-problem">{text}</p>
            }).collect_view()}
            {move || {
                let items = checklist.get();
                if !items.is_empty() {
                    let note = if goal_note.get() { tk("check.goalNote") } else { String::new() };
                    view! {
                        <p class="text-sm text-ink-muted">{note}{tk("check.need")}</p>
                        <ul class="list-disc pl-5 text-sm">
                            {items.into_iter().map(|text| view! { <li>{text}</li> }).collect_view()}
                        </ul>
                    }.into_any()
                } else if errors.with(Vec::is_empty) {
                    view! { <p class="text-sm text-ink-muted">{tk("check.onlyEntered")}</p> }.into_any()
                } else {
                    ().into_any()
                }
            }}
            <Sub title=tk("check.use")>
                <p class="text-sm text-ink-muted">{tk("check.use1")}</p>
                <DestinationLinks project product />
            </Sub>
            <p role="status" class="text-xs text-ink-muted print:hidden">{save_status}</p>
            <div class="print:hidden">
                <h3 class="mb-2 text-sm font-semibold">{tk("check.tools")}</h3>
                <div class="flex flex-wrap gap-2">
                    <button type="button" class=SMALL_BUTTON on:click=export_json_file>{tk("check.exportJson")}</button>
                    <label class=SMALL_BUTTON_LABEL>
                        {tk("check.importJson")}
                        <input type="file" accept="application/json,.json" class="hidden" on:change=import />
                    </label>
                    <button type="button" class=SMALL_BUTTON on:click=export_csv>{tk("check.exportCsv")}</button>
                    <button type="button" class=SMALL_BUTTON on:click=move |_| { let _ = window().print(); }>{tk("check.print")}</button>
                    <button type="button" class=SMALL_BUTTON_PROBLEM on:click=move |_| {
                        if confirm(&tk("check.resetConfirm")) {
                            ed.change(UnitModel::default(), true);
                        }
                    }>{tk("check.reset")}</button>
                </div>
            </div>
        </Phase>
    }
}

/// «Источники выбранного продукта» under the calculator.
#[component]
fn Sources(project: Uuid, product: Uuid) -> impl IntoView {
    let ed = editor();
    let queries = use_api_queries().ok();
    let foundation = queries.as_ref().map(|queries| {
        let cache = queries.cache;
        queries
            .product_foundation
            .observe(move || cache.product_key(Some(project), Some(product)))
    });
    let foundation_value = move |f: fn(&ProductFoundation) -> String| {
        foundation.and_then(|q| q.data()).map(|data| f(&data))
    };
    type Row = (&'static str, Box<dyn Fn() -> Option<String> + Send + Sync>);
    let rows: Vec<Row> = vec![
        (
            "cpa",
            Box::new(move || money(ed.calc(|c| c.order_economics.allowed_cpa))),
        ),
        (
            "segment",
            Box::new(move || {
                foundation_value(|f| {
                    f.segments
                        .iter()
                        .map(|s| s.value.as_str())
                        .filter(|v| !v.is_empty())
                        .collect::<Vec<_>>()
                        .join("; ")
                })
            }),
        ),
        (
            "jtbd",
            Box::new(move || {
                foundation_value(|f| {
                    f.jtbd
                        .iter()
                        .map(|j| j.text.as_str())
                        .filter(|v| !v.is_empty())
                        .collect::<Vec<_>>()
                        .join("; ")
                })
            }),
        ),
        (
            "intent",
            Box::new(move || foundation_value(|f| f.intent.value.clone())),
        ),
        (
            "card",
            Box::new(move || Some(ed.data.with(|d| d.card_price.clone()))),
        ),
        (
            "aov",
            Box::new(move || ed.calc(|c| c.published.as_ref().and_then(|p| amount(Some(p.aov))))),
        ),
        (
            "margin",
            Box::new(move || {
                ed.calc(|c| {
                    c.published
                        .as_ref()
                        .and_then(|p| amount(Some(p.margin_percent)))
                })
            }),
        ),
    ];
    view! {
        <section class="rounded-xl border border-line px-4 py-3">
            <h3 class="mb-3 text-sm font-semibold">{tk("sources.title")}</h3>
            <dl class="grid gap-3 sm:grid-cols-2">
                {rows.into_iter().map(|(key, value)| view! {
                    <div>
                        <dt class="text-sm font-medium">{tk(&format!("sources.{key}"))}</dt>
                        <dd class="text-xs text-ink-muted">{tk(&format!("sources.{key}Hint"))}</dd>
                        <dd class="text-sm">{move || value().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()).unwrap_or_else(|| tk("notSet"))}</dd>
                    </div>
                }).collect_view()}
            </dl>
            <LeadEconomicLimits project product />
        </section>
    }
}

/// `fmt` from the evaluation import helpers: ru-RU grouping with up to two decimals.
fn fmt(value: Option<&str>) -> String {
    match value {
        None | Some("") => "—".into(),
        Some(text) => {
            let number = number(text);
            if number.is_finite() {
                amount(Some(number)).unwrap_or_default()
            } else {
                text.to_owned()
            }
        }
    }
}

fn wire<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// A lead cost limit is meaningful only with its original placement and completed cohort.
#[component]
fn LeadEconomicLimits(project: Uuid, product: Uuid) -> impl IntoView {
    let business = use_api_queries().ok().map(|queries| {
        let cache = queries.cache;
        queries
            .business
            .observe(move || cache.business_key(Some(project), Some(product), false))
    });
    let rows = Memo::new(move |_| {
        business
            .and_then(|q| q.data())
            .unwrap_or_default()
            .into_iter()
            .filter(|row: &BusinessPeriodView| {
                row.period.economics.is_some() && row.period.context.product_id == Some(product)
            })
            .collect::<Vec<_>>()
    });
    view! {
        <div class="space-y-2 text-xs">
            <h4 class="font-medium">{tk("order.allowed_cpl")}</h4>
            <Show when=move || rows.with(Vec::is_empty)>
                <p class="text-ink-muted">{tk("order.cohort_unknown")}</p>
            </Show>
            {move || rows.get().into_iter().map(|row| {
                let c = row.period.context;
                let e = row.period.economics.expect("filtered economics");
                let placement = wire::<EvaluationTool>(&c.target.placement);
                let href = format!("/projects/{project}/gates/evaluation#{}", report_fact_hash(&placement, product, Some("finance")));
                let cpl = match e.allowed_cpl.as_deref() {
                    None => "—".to_owned(),
                    Some(value) => format!("{} {}", fmt(Some(value)), c.currency),
                };
                let conversion = &e.conversion;
                let cohort = ta("order.cohort", &[
                    ("qualified", &conversion.qualified.to_string()),
                    ("paid", &conversion.paid.to_string()),
                    ("pending", &conversion.pending.to_string()),
                    ("multiple_orders", &conversion.multiple_orders.to_string()),
                    ("unverified", &conversion.unverified.to_string()),
                ]);
                let gap = e.goal_cpl_difference.clone().map(|gap| {
                    let positive = number(&gap) > 0.0;
                    let text = ta("order.cpl_plan_gap", &[("gap", &fmt(Some(&gap)))]);
                    view! {
                        <span class=if positive { "text-status-problem" } else { "text-ink-muted" }>{" · "}{text}</span>
                    }
                });
                view! {
                    <p class="text-ink-muted">
                        <a class="text-brand underline-offset-2 hover:underline" href=href>
                            {t(&format!("evaluation.tools.{placement}.label"))}{" · "}{c.campaign.clone()}
                        </a>
                        {format!(" · {} — {} · {cpl} · {cohort}", c.period_start, c.period_end)}
                        {gap}
                    </p>
                }
            }).collect_view()}
        </div>
    }
}

/// The product scope used by the disclosure keys inside the product section.
#[component]
pub fn ProductScope(product: Uuid, children: Children) -> impl IntoView {
    view! { <DisclosureScope name=format!("product:{product}")>{children()}</DisclosureScope> }
}
