//! The Gate 4 page: the tool groups of the company, then of the selected product. One tool of
//! either is active and shows its full card.

use std::time::Duration;

use guru_contracts::{EvaluationTool, EvaluationTools, GateDefinition, GateSlug, Product, Uuid};
use guru_ui::{Alert, DisclosurePreference, Skeleton, disclosure_preference};
use leptos::prelude::*;
use leptos_router::{
    NavigateOptions,
    hooks::{use_location, use_navigate},
};
use serde::{Deserialize, Serialize};

use super::active_tool::{
    ActiveView, Level, direct_registry_view, exact_report_target, lists,
    recommendation_iteration_id, report_fact_view, resolve_active,
};
use super::exact_direct_report::{ExactDirectReportUnavailable, observe_exact_report};
use super::links::{direct_registry_hash, report_fact_hash, webmaster_monitoring_hash};
use super::picker::EvaluationPicker;
use super::plan_fact::ProductForecastSource;
use super::tool_groups::{ToolGroups, Tools};
use crate::features::gates::GateHeader;
use crate::features::navigator::open_target::reveal_target;
use crate::features::navigator::targets::escape;
use crate::features::starting_point::company::error_message;
use crate::features::traffic::{latest, ui::gate_path};
use crate::forms::product_selection::use_selection_mutations;
use crate::i18n::t;
use crate::queries::use_api_queries;

/// A chosen tool of the company or a product, and whether its card was closed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Choice {
    view: ActiveView,
    closed: bool,
}

fn te(key: &str) -> String {
    t(&format!("evaluation.{key}"))
}

#[component]
pub fn EvaluationGate(gate: GateDefinition, project: Uuid) -> impl IntoView {
    let (queries, mutations) = match (use_api_queries(), use_selection_mutations()) {
        (Ok(queries), Ok(mutations)) => (queries, mutations),
        _ => return view! { <Alert>{t("errors.generic")}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || cache.project_key(Some(project));
    let own = queries.project.observe(key);
    let catalog = queries.catalog.observe(key);
    let saved = queries.selection.observe(key);
    // A choice that is still being saved is shown by every gate at once.
    let saving = key().map(|key| StoredValue::new_local(mutations.latest(key)));
    let saving = Memo::new(move |_| saving?.with_value(|latest| latest.get()));
    let selection = Memo::new(move |_| saving.get().or_else(|| saved.data()));
    let pending = Memo::new(move |_| saving.with(Option::is_none) && saved.is_pending());
    let saved_product = Memo::new(move |_| {
        let id = selection.get()?.product_id?;
        let products = catalog.data()?.products;
        products.iter().any(|own| own.id == id).then_some(id)
    });

    let location = use_location().hash;
    let hash = move || location.with(|hash| hash.trim_start_matches('#').to_owned());
    let exact = Memo::new(move |_| exact_report_target(&hash()));
    let exact_query = observe_exact_report(&queries, project, exact);
    let exact_report = Memo::new(move |_| {
        if exact.with(Option::is_none)
            || exact_query.fetching.get()
            || exact_query.failure().is_some()
        {
            return None;
        }
        exact_query.data()
    });
    let target_product =
        Memo::new(move |_| exact_report.with(|report| report.as_ref()?.page.product_id));
    let selected = Memo::new(move |_| target_product.get().or_else(|| saved_product.get()));
    let exact_open =
        Memo::new(move |_| exact.with(Option::is_none) || exact_report.with(Option::is_some));
    let navigate = StoredValue::new_local(use_navigate());
    let dismiss = Callback::new(move |()| {
        if exact.with_untracked(Option::is_some) {
            navigate.with_value(|navigate| {
                navigate(
                    &gate_path(project, GateSlug::Evaluation),
                    NavigateOptions {
                        replace: true,
                        ..Default::default()
                    },
                )
            });
        }
    });
    let tools = queries
        .evaluation_tools
        .observe(move || cache.company_product_key(Some(project), selected.get()));
    let failure = Memo::new(move |_| tools.failure().map(|error| error_message(&error)));
    let data = Memo::new(move |_| tools.data());

    let company = disclosure_preference::<Choice>(Some("company-active-tool"));
    let scope = disclosure_preference::<Level>(Some("active-tool-scope"));
    // Every product keeps its own choice.
    let owner = Owner::current().expect("a component");
    let product = move |id: Option<Uuid>| -> DisclosurePreference<Choice> {
        let id = id.map_or_else(|| "none".to_owned(), |id| id.to_string());
        let name = format!("product-active-tool:{id}");
        owner.with(|| disclosure_preference(Some(&name)))
    };
    let choice = Memo::new({
        let (company, scope, product) = (company.clone(), scope.clone(), product.clone());
        move |_| match (scope.get(), selected.get()) {
            (Some(Level::Product), Some(id)) => product(Some(id)).get(),
            _ => company.get(),
        }
    });

    // The tool that a link opened: shown without changing the choice.
    let linked_view = |hash: &str| {
        exact_report_target(hash)
            .is_none()
            .then(|| report_fact_view(hash).or_else(|| direct_registry_view(hash)))
            .flatten()
    };
    let linked = RwSignal::new(linked_view(&untrack(hash)));
    Effect::watch(hash, move |hash, _, _| linked.set(linked_view(hash)), false);
    let target = Memo::new(move |_| {
        let view = match exact.get() {
            Some(target) if exact_report.with(Option::is_some) => target.view,
            _ => linked.get()?,
        };
        let own = selected.get().map(|id| id.to_string());
        (view.scope == Level::Company || own.as_ref() == Some(&view.product_id)).then_some(view)
    });
    let monitoring = Memo::new(move |_| {
        hash() == webmaster_monitoring_hash()
            && target.with(|view| {
                view.as_ref() == Some(&ActiveView::company(EvaluationTool::YandexOrganic))
            })
    });
    let monitoring_unavailable = Memo::new(move |_| {
        monitoring.get()
            && data.with(|data| {
                data.as_ref()
                    .is_some_and(|tools| !lists(&tools.company, EvaluationTool::YandexOrganic))
            })
    });
    let active = Memo::new(move |_| {
        if monitoring_unavailable.get() {
            return None;
        }
        let own = selected.get().map(|id| id.to_string());
        let wanted = target
            .get()
            .or_else(|| choice.get().map(|choice| choice.view));
        data.with(|data| {
            let data = data.as_ref()?;
            resolve_active(wanted, own.as_deref(), &data.company, &data.product)
        })
    });
    let closed = Memo::new(move |_| {
        let shut = choice.get().filter(|choice| choice.closed);
        target.with(Option::is_none)
            && shut
                .is_some_and(|choice| active.with(|active| active.as_ref() == Some(&choice.view)))
    });
    let tools_ready = Memo::new(move |_| data.with(Option::is_some));
    Effect::new(move |_| {
        let hash = hash();
        let Some(registry) = direct_registry_view(&hash) else {
            return;
        };
        let product = selected.get();
        let scope = match registry.scope {
            Level::Company => None,
            Level::Product if product.is_some_and(|id| id.to_string() == registry.product_id) => {
                product
            }
            Level::Product => return,
        };
        if !tools_ready.get() {
            return;
        }
        let card = report_fact_hash(registry.tool, scope);
        reveal_target(
            format!("#{}", escape(&direct_registry_hash(scope))),
            Some(format!("#{}", escape(&card))),
            Duration::from_secs(6),
        );
    });
    Effect::new(move |_| {
        let hash = hash();
        if !exact_open.get() {
            return;
        }
        let own = selected.get().map(|id| id.to_string());
        let Some(source) = report_fact_view(&hash) else {
            return;
        };
        if source.scope == Level::Product && own.as_ref() != Some(&source.product_id) {
            return;
        }
        let object = own.filter(|_| source.scope == Level::Product);
        let parent = format!(
            "g4-report-fact/{}/{}",
            source.tool.as_str(),
            object.as_deref().unwrap_or("company")
        );
        if hash == webmaster_monitoring_hash() {
            if monitoring.get() && tools_ready.get() && !monitoring_unavailable.get() {
                reveal_target(
                    "#g4-wm-title".to_owned(),
                    Some(format!("#{}", escape(&parent))),
                    Duration::from_secs(6),
                );
            }
            return;
        }
        let aim = match recommendation_iteration_id(&hash) {
            Some(id) => format!("evaluation-iteration-{id}"),
            None => hash,
        };
        reveal_target(
            format!("#{}", escape(&aim)),
            Some(format!("#{}", escape(&parent))),
            Duration::from_secs(6),
        );
    });

    let own_name = Signal::derive(move || own.data().map(|own| own.name).unwrap_or_default());
    let select = Callback::new(move |view: ActiveView| {
        let selected = selected.get_untracked();
        let same = active.with_untracked(|active| active.as_ref() == Some(&view));
        let next = Choice {
            closed: exact.with_untracked(Option::is_none) && same && !closed.get_untracked(),
            view: view.clone(),
        };
        linked.set(None);
        dismiss.run(());
        scope.set(view.scope);
        match view.scope {
            Level::Company => company.set(next),
            Level::Product => product(selected).set(next),
        }
    });
    let groups = move |object: Option<Uuid>, name: Signal<String>| {
        let view_of = move |tool: EvaluationTool| match object {
            Some(id) => ActiveView::product(id.to_string(), tool),
            None => ActiveView::company(tool),
        };
        let part = move |data: EvaluationTools| match object {
            Some(_) => data.product,
            None => data.company,
        };
        let ready = Memo::new(move |_| data.with(Option::is_some));
        move || match failure.get() {
            Some(message) => view! { <Alert>{message}</Alert> }.into_any(),
            None if !ready.get() => view! { <Skeleton class_name="h-40" /> }.into_any(),
            None => {
                let tools = Tools {
                    project,
                    product: object,
                    selected: selected.into(),
                    name,
                    catalog: latest(move || data.get().map(part)),
                    active: Signal::derive(move || {
                        let active = active.get()?;
                        (active == view_of(active.tool)).then_some(active.tool)
                    }),
                    open: Signal::derive(move || !closed.get() && exact_open.get()),
                    exact: exact_report,
                    exact_hash: Signal::derive(hash),
                    select: Callback::new(move |tool| select.run(view_of(tool))),
                    reveal: Callback::new(move |tool| linked.set(Some(view_of(tool)))),
                };
                view! { <ToolGroups tools /> }.into_any()
            }
        }
    };
    let of_product = Callback::new(move |product: Option<Memo<Product>>| {
        let shown = match product {
            Some(product) => {
                let id = product.with_untracked(|product| product.id);
                let name = Signal::derive(move || product.with(|product| product.name.clone()));
                view! {
                    <div class="mb-3 flex flex-wrap items-baseline gap-2 text-sm">
                        <ProductForecastSource project product=id label=t("forecasting.overview.forecast") />
                    </div>
                    {groups(Some(id), name)}
                }.into_any()
            }
            None => view! { <p class="text-sm text-ink-muted">{te("picker.empty")}</p> }.into_any(),
        };
        view! { <div class="mt-4">{shown}</div> }.into_any()
    });
    let heading = |part: &str| {
        view! {
            <div class="mb-4">
                <h2 class="text-lg font-semibold">{te(part)}</h2>
                <p class="mt-1 text-sm text-ink-muted">{te(&format!("{part}Lead"))}</p>
            </div>
        }
    };
    view! {
        <div class="flex flex-col gap-10">
            <GateHeader gate project />
            {move || monitoring_unavailable.get().then(|| view! {
                <Alert>{te("webmaster.monitoringUnavailable")}</Alert>
            })}
            {move || exact.get().and_then(|target| {
                if target.params.is_some() && (exact_query.fetching.get() || exact_query.is_pending()) {
                    return Some(view! { <p role="status" class="text-sm text-ink-muted">{te("exactReport.loading")}</p> }.into_any());
                }
                (target.params.is_none() || exact_query.failure().is_some()).then(|| view! {
                    <ExactDirectReportUnavailable project target selected=saved_product.get() />
                }.into_any())
            })}
            <section data-gate-scope="company">
                {heading("company")}
                {groups(None, own_name)}
            </section>
            <section data-gate-scope="product">
                {heading("product")}
                <EvaluationPicker project catalog selection pending target=target_product on_choose=dismiss children=of_product />
            </section>
        </div>
    }
    .into_any()
}
