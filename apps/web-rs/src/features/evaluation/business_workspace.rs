//! Shared acquisition and finance views for the Search and РСЯ workspaces.

use chrono::NaiveDate;
use guru_api_client::ApiError;
use guru_contracts::{
    EvalExactDirectReport, EvalSearchImport, EvaluationBlock, EvaluationDataView, EvaluationTool,
    Product, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;
use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};

use super::analysis_readouts::BridgeImportHistory;
use super::business_editor::{BusinessDraft, BusinessLedgerEditor, ProfitConfirmation};
use super::business_history::ReadOnlyEvents;
use super::business_outcomes::{
    EconomicDiagnostic, Outcomes, OutcomesMode, SoldProducts, business_text, money,
};
use super::business_selection::BusinessScope;
use super::confirmed_business::{
    PeriodIdentity, PeriodPicker, SharedPeriods, business_periods, catalog_products, period_key,
    shared_periods,
};
use super::decision::{DecisionBody, decision_rows};
use super::links::page_fact_hash;
use super::search_workspace::SearchWorkspace;
use super::tool_groups::Tools;
use crate::features::analytics::customer_lifecycle::LifecycleSummary;
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::use_api_queries;

#[derive(Clone, Copy)]
pub struct BusinessWorkspace {
    project: Uuid,
    product: Option<Uuid>,
    campaign: Signal<Option<Uuid>>,
    selection: SharedPeriods,
    products: Memo<Vec<Product>>,
    acquisition: Memo<bool>,
    editable: Memo<Option<String>>,
    draft: BusinessDraft,
}

impl BusinessWorkspace {
    pub fn new(
        project: Uuid,
        product: Option<Uuid>,
        placement: EvaluationTool,
        campaign: Signal<Option<Uuid>>,
        fragment: Signal<String>,
        exact: Signal<Option<EvalExactDirectReport>>,
    ) -> Result<Self, ApiError> {
        let queries = use_api_queries()?;
        let scope = Signal::derive(move || BusinessScope {
            product,
            placement: Some(placement),
            campaign: campaign.get(),
            editable: true,
        });
        let selection = shared_periods(
            business_periods(&queries, project, product, true),
            scope,
            fragment,
            exact,
        );
        let acquisition = Memo::new(move |_| {
            selection.period.with(|period| {
                period.as_ref().is_some_and(|period| {
                    product.is_none_or(|id| period.context.product_id == Some(id))
                })
            })
        });
        let editable = Memo::new(move |_| {
            selection.periods.with(|periods| {
                periods
                    .current
                    .as_ref()
                    .filter(|current| !current.read_only_variant.unwrap_or_default())
                    .map(|current| period_key(&current.period.context.target))
            })
        });
        Ok(Self {
            project,
            product,
            campaign,
            selection,
            products: catalog_products(&queries, project),
            acquisition,
            editable,
            draft: BusinessDraft::default(),
        })
    }

    pub fn confirm_change(self) -> bool {
        if !self.draft.confirm_change() {
            return false;
        }
        self.selection.clear_selection();
        true
    }

    fn unavailable(self) -> &'static str {
        if self.selection.periods.with(|periods| periods.locked) {
            "exactUnavailable"
        } else {
            "linkedUnavailable"
        }
    }
}

#[component]
pub fn BusinessLeads(workspace: BusinessWorkspace) -> impl IntoView {
    let BusinessWorkspace {
        project,
        product,
        campaign,
        selection,
        products,
        acquisition,
        editable,
        draft,
    } = workspace;
    let SharedPeriods {
        periods,
        period,
        failure,
        loaded,
        ..
    } = selection;
    let can_edit = move || acquisition.get() && editable.with(Option::is_some);
    let anchor = move || periods.with(|periods| periods.anchor.clone());
    (move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <p id=anchor role="status">{business_text("loading")}</p> }.into_any();
        }
        view! {
            <section id=anchor class="flex min-w-0 flex-col gap-3 text-sm" aria-label=business_text("title")
                data-business-report-id=move || period.with(|period| period.as_ref().map(|period| period.context.target.report_id.to_string()))
                data-business-campaign-id=move || period.with(|period| period.as_ref().map(|period| period.context.target.campaign_id.to_string()))
            >
                <Show when=move || periods.with(|periods| periods.unavailable)>
                    <p role="status" class="text-status-work">{move || business_text(workspace.unavailable())}</p>
                </Show>
                <PeriodPicker selection confirm_change=Callback::new(move |()| workspace.confirm_change()) />
                <Show when=move || period.with(Option::is_some)>
                    {move || periods.with(|periods| periods.current.clone()).map(|period| {
                        let context = &period.period.context;
                        let attribution = if context.attribution.is_empty() {
                            String::new()
                        } else {
                            ta("evaluation.business.attribution", &[("value", &context.attribution)])
                        };
                        let cohort = business_text("cohort");
                        let timezone = context.time_zone.clone();
                        view! { <PeriodIdentity period /><p class="break-words text-xs text-ink-muted">{attribution}" "{cohort}" "{timezone}</p> }
                    })}
                    {move || period.get().filter(|_| acquisition.get()).map(|period| view! { <Outcomes period mode=OutcomesMode::Business /> })}
                    <Show when=move || editable.with(Option::is_some)>
                        <LifecycleSummary project product />
                    </Show>
                    {move || period.get().map(|period| view! { <SoldProducts period product products=products.get() /> })}
                    <Show when=move || !can_edit()>
                        <ReadOnlyEvents period products product />
                    </Show>
                    <For each=move || period.get().filter(|period| can_edit() && period.profit_basis.is_some())
                        key=|period| (period_key(&period.context.target), period.profit_basis.clone())
                        children=move |period| view! { <ProfitConfirmation project product period draft /> } />
                    <For each=move || editable.get().filter(|_| acquisition.get())
                        key=String::clone
                        children=move |_| view! { <BusinessLedgerEditor project product period products draft /> } />
                </Show>
                <Show when=move || periods.with(|periods| periods.current.is_none() && (!periods.unavailable || (!periods.locked && !periods.has_options)))>
                    <p class="text-sm text-ink-muted">{move || business_text(if campaign.with(Option::is_some) { "noCampaignPeriod" } else { "noPeriod" })}</p>
                </Show>
            </section>
        }.into_any()
    }).into_any()
}

#[component]
pub fn BusinessFinance(workspace: BusinessWorkspace) -> impl IntoView {
    let BusinessWorkspace {
        campaign,
        selection,
        acquisition,
        ..
    } = workspace;
    let SharedPeriods {
        periods,
        period,
        failure,
        loaded,
        ..
    } = selection;
    (move || {
        if let Some(error) = failure.get() {
            return view! { <Alert>{error_message(&error)}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <p role="status">{business_text("loading")}</p> }.into_any();
        }
        let info = periods.with(|periods| periods.current.clone());
        let Some(info) = info else {
            let message = if periods.with(|periods| periods.unavailable) {
                workspace.unavailable()
            } else if campaign.with(Option::is_some) {
                "noCampaignPeriod"
            } else {
                "noFacts"
            };
            return view! { <p class="text-sm text-ink-muted">{business_text(message)}</p> }.into_any();
        };
        let report = info.period.context.target.report_id.to_string();
        let campaign_id = info.period.context.target.campaign_id.to_string();
        let anchor = periods.with(|periods| periods.anchor.clone()).unwrap_or_default();
        let href = format!("#{anchor}");
        view! {
            <section class="flex min-w-0 flex-col gap-3 text-sm" aria-label=business_text("financeSelection")
                data-business-report-id=report data-business-campaign-id=campaign_id>
                <PeriodIdentity period=info />
                {move || period.get().map(|period| {
                    if acquisition.get() {
                        return view! { <Outcomes period mode=OutcomesMode::Finance /> }.into_any();
                    }
                    let sales = period.scope_sales;
                    let currency = period.context.currency;
                    let received = money(sales.as_ref().and_then(|sales| sales.received.as_deref()), &currency);
                    let cost = money(sales.as_ref().and_then(|sales| sales.paid_order_cost.as_deref()), &currency);
                    view! {
                        <dl class="grid grid-cols-2 gap-3">
                            <div class="min-w-0 break-words"><dt class="text-xs text-ink-muted">{business_text("received")}</dt><dd>{received}</dd></div>
                            <div class="min-w-0 break-words"><dt class="text-xs text-ink-muted">{business_text("paid_order_cost")}</dt><dd>{cost}</dd></div>
                        </dl>
                    }.into_any()
                })}
                <a class="self-start text-brand underline" href=href on:click=move |event| {
                    event.prevent_default();
                    if let Some(target) = document().get_element_by_id(&anchor) {
                        let mut container = target.closest("details").ok().flatten();
                        while let Some(details) = container {
                            let _ = details.set_attribute("open", "");
                            container = details.parent_element().and_then(|parent| parent.closest("details").ok().flatten());
                        }
                        let options = ScrollIntoViewOptions::new();
                        options.set_block(ScrollLogicalPosition::Start);
                        target.scroll_into_view_with_scroll_into_view_options(&options);
                    }
                }>{business_text("toLeads")}</a>
            </section>
        }.into_any()
    }).into_any()
}

#[derive(Clone, Copy)]
pub struct EconomicScope {
    pub placement: EvaluationTool,
    pub campaign: Option<Uuid>,
    pub report: Option<Uuid>,
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

#[component]
pub fn ScopedEconomicDiagnostics(
    project: Uuid,
    product: Option<Uuid>,
    scope: Signal<EconomicScope>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let business = business_periods(&queries, project, product, false);
    (move || {
        let scope = scope.get();
        let rows = business.data().unwrap_or_default().into_iter()
            .filter_map(|view| {
                let period = view.period;
                let context = period.context;
                let target = &context.target;
                (target.placement == scope.placement
                    && scope.campaign.is_none_or(|campaign| campaign == target.campaign_id)
                    && scope.report.is_none_or(|report| report == target.report_id)
                    && scope.start.is_none_or(|start| start == context.period_start)
                    && scope.end.is_none_or(|end| end == context.period_end))
                    .then_some((context, period.economics?))
            })
            .collect::<Vec<_>>();
        if rows.is_empty() {
            return view! { <p class="text-xs text-ink-muted">{t("analytics.unitEconomics.order.check_source")}</p> }.into_any();
        }
        view! {
            <div class="space-y-2">
                {rows.into_iter().map(|(context, economics)| {
                    view! {
                        <div>
                            <p class="text-xs text-ink-muted">
                                {context.page_url}{" · "}{context.campaign}{" ·"}{" "}
                                {context.period_start.to_string()}{" — "}{context.period_end.to_string()}
                            </p>
                            <EconomicDiagnostic economics currency=context.currency />
                        </div>
                    }
                }).collect_view()}
            </div>
        }.into_any()
    }).into_any()
}

pub(super) fn rsya_business_blocks(
    project: Uuid,
    product: Option<Uuid>,
    data: Memo<Option<EvaluationDataView>>,
    exact: Signal<Option<EvalExactDirectReport>>,
) -> Callback<EvaluationBlock, Option<AnyView>> {
    let location = leptos_router::hooks::use_location();
    let campaign = Signal::derive(move || {
        exact.with(|report| report.as_ref().map(|report| report.campaign_id))
    });
    let workspace = BusinessWorkspace::new(
        project,
        product,
        EvaluationTool::YandexRsya,
        campaign,
        location.hash.into(),
        exact,
    )
    .map_err(|error| error_message(&error));
    let workspace = StoredValue::new(workspace);
    let tool = EvaluationTool::YandexRsya;
    let decisions = decision_rows(data, tool, None);
    Callback::new(move |block| {
        if block == EvaluationBlock::Decision {
            return Some(view! {
                <DecisionBody rows=decisions product tool />
                {move || decisions.with(|rows| rows.iter().filter(|row| row.report_id.is_some())
                    .map(|row| {
                        let scope = EconomicScope {
                            placement: row.placement,
                            campaign: row.campaign_id.parse().ok(),
                            report: row.report_id,
                            start: Some(row.period_start),
                            end: Some(row.period_end),
                        };
                        view! { <ScopedEconomicDiagnostics project product scope=Signal::derive(move || scope) /> }
                    }).collect_view())}
            }.into_any());
        }
        if !matches!(block, EvaluationBlock::Bridge | EvaluationBlock::Finance) {
            return None;
        }
        let workspace = match workspace.get_value() {
            Ok(workspace) => workspace,
            Err(error) => return Some(view! { <Alert>{error}</Alert> }.into_any()),
        };
        Some(match block {
            EvaluationBlock::Bridge => view! {
                <BusinessLeads workspace />
                <BridgeImportHistory data direct=true />
            }
            .into_any(),
            EvaluationBlock::Finance => view! { <BusinessFinance workspace /> }.into_any(),
            _ => unreachable!(),
        })
    })
}

#[component]
fn SearchBusinessSections(workspace: BusinessWorkspace) -> impl IntoView {
    let finance = page_fact_hash(EvaluationTool::YandexSearch, workspace.product, "finance");
    view! {
        <Disclosure preference="evaluation-search:business" class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{business_text("title")}</summary>
            <div class="border-t border-line p-3"><BusinessLeads workspace /></div>
        </Disclosure>
        <Disclosure id=finance preference="evaluation-search:finance" class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{t("evaluation.blocks.finance.title")}</summary>
            <div class="border-t border-line p-3"><BusinessFinance workspace /></div>
        </Disclosure>
    }
}

#[component]
pub(super) fn SearchBusinessWorkspace(
    tools: Tools,
    #[prop(optional)] report: Option<EvalExactDirectReport>,
) -> impl IntoView {
    let project = tools.project;
    let product = tools.product;
    let fragment = leptos_router::hooks::use_location().hash.into();
    let placement = EvaluationTool::YandexSearch;
    if let Some(report) = report {
        let campaign_id = report.campaign_id;
        let report = StoredValue::new(report);
        let exact = Signal::derive(move || Some(report.get_value()));
        return match BusinessWorkspace::new(
            project,
            product,
            placement,
            Signal::derive(move || Some(campaign_id)),
            fragment,
            exact,
        ) {
            Ok(workspace) => view! {
                <div class="flex flex-col gap-3" data-evaluation-search-workspace="">
                    <SearchBusinessSections workspace />
                </div>
            }
            .into_any(),
            Err(error) => view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
        };
    }

    let workspace = StoredValue::new(None::<BusinessWorkspace>);
    let campaign_content = Callback::new(move |campaign: Memo<Option<Uuid>>| {
        match BusinessWorkspace::new(
            project,
            product,
            placement,
            campaign.into(),
            fragment,
            Signal::derive(|| None),
        ) {
            Ok(current) => {
                workspace.set_value(Some(current));
                view! { <SearchBusinessSections workspace=current /> }.into_any()
            }
            Err(error) => view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
        }
    });
    let campaign_scope = BusinessScope {
        product,
        placement: Some(placement),
        ..BusinessScope::default()
    };
    let linked_campaign =
        Signal::derive(move || fragment.with(|hash| campaign_scope.linked_campaign(hash)));
    let can_change = Callback::new(move |()| {
        workspace.with_value(|workspace| workspace.is_none_or(BusinessWorkspace::confirm_change))
    });
    let diagnostics = Callback::new(move |report: EvalSearchImport| {
        let scope = EconomicScope {
            placement,
            campaign: None,
            report: Some(report.id),
            start: None,
            end: None,
        };
        view! { <ScopedEconomicDiagnostics project product scope=Signal::derive(move || scope) /> }
            .into_any()
    });
    view! { <SearchWorkspace tools linked_campaign can_change campaign_content diagnostics=Some(diagnostics) /> }.into_any()
}
