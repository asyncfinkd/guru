//! «Прогноз группы». Port of `Forecast` in `search-groups.tsx`.

use guru_contracts::{
    SearchAssessment, SearchContentEdit, SearchCpaSummary, SearchDesiredDetail, SearchGroupView,
    SearchRowStatus, SearchScenarioKey,
};
use leptos::prelude::*;

use super::draft_field::DraftField;
use super::search_editor::{Edit, Section, te, tea};
use super::search_summary::scenario;
use super::tool_fields::{Choice, INPUT, Pick};
use super::tool_numbers::{num, rub};

const CELL: &str = "px-1 py-1";
const SCENARIOS: [SearchScenarioKey; 3] = [
    SearchScenarioKey::Cautious,
    SearchScenarioKey::Base,
    SearchScenarioKey::Optimistic,
];

fn status(of: SearchRowStatus) -> String {
    te(&format!("rowStatus.{}", of.as_str()))
}

fn desired(detail: &SearchDesiredDetail) -> String {
    use SearchDesiredDetail as D;
    let (key, args) = match detail {
        D::NoLeads => ("no_leads", vec![]),
        D::NoClicks => ("no_clicks", vec![]),
        D::NoCpa => ("no_cpa", vec![]),
        D::InsufficientDemand { clicks, required } => (
            "insufficient_demand",
            vec![
                ("clicks", num(Some(*clicks), 0)),
                ("required", num(Some(*required), 0)),
            ],
        ),
        D::Enough {
            budget,
            clicks,
            leads,
            required,
            scenario: of,
        } => (
            "enough",
            vec![
                ("leads", num(Some(*leads), 1)),
                ("scenario", scenario(*of)),
                ("budget", rub(Some(*budget), 0)),
                ("clicks", num(Some(*clicks), 0)),
                ("required", num(Some(*required), 0)),
            ],
        ),
    };
    tea(&format!("desiredDetail.{key}"), &args)
}

#[component]
pub fn Forecast(group: Memo<SearchGroupView>, edit: Edit) -> impl IntoView {
    let data = Memo::new(move |_| group.with(|group| group.assessment.clone()));
    let read = move |read: fn(&SearchAssessment) -> String| move || data.with(read);
    let coverage = read(|a| {
        let (count, of) = (a.forecast.count, &a.forecast.coverage);
        let args = [
            ("impressions", of.impressions.to_string()),
            ("clicks", of.clicks.to_string()),
            ("budget", of.budget.to_string()),
            ("count", count.to_string()),
        ];
        tea("coverage", &args)
    });
    let row = move |key: &str, value: AnyView, shown: fn(&SearchAssessment) -> SearchRowStatus| {
        view! {
            <tr class="border-t border-line align-top">
                <td class=CELL>{te(&format!("rows.{key}"))}</td>
                <td class="px-1 py-1 text-ink-muted">{te(&format!("official.{key}"))}</td>
                <td class=CELL>{value}</td>
                <td class=CELL>{move || status(data.with(shown))}</td>
            </tr>
        }
    };
    let faint = |text: AnyView| view! { <span class="block text-ink-faint">{text}</span> };
    let clicks = view! {
        {read(|a| num(a.forecast.clicks, 1))}
        {faint(te("clicksReference").into_any())}
    };
    let budget_note = read(|a| match a.forecast.budget {
        Some(_) => {
            let count = a.forecast.coverage.budget.to_string();
            tea("budgetAuto", &[("count", count)])
        }
        None => te("budgetFill"),
    });
    let budget = view! {
        {read(|a| rub(a.forecast.budget, 2))}
        {faint(budget_note.into_any())}
    };
    let risk = read(|a| match &a.risk {
        Some(risk) => {
            let args = [
                ("budget", rub(Some(risk.budget), 2)),
                ("share", num(Some(risk.share), 1)),
                ("count", risk.count.to_string()),
            ];
            tea("riskValue", &args)
        }
        None => "—".to_owned(),
    });
    let scenarios = move || {
        let rows = data.with(|a| a.scenarios.clone()).into_iter().map(|of| {
            view! {
                <tr>
                    <td class="px-1">{scenario(of.scenario)}</td>
                    <td class="px-1">{of.rate.to_string()}"%"</td>
                    <td class="px-1">{num(of.conversions, 1)}</td>
                    <td class="px-1">{rub(of.cpa, 2)}</td>
                </tr>
            }
        });
        rows.collect_view()
    };
    let cpa_note = read(|a| match a.cpa_summary {
        SearchCpaSummary::Compared { .. } => String::new(),
        SearchCpaSummary::NotCalculated => te("cpaSummary.not_calculated"),
        SearchCpaSummary::NoData => te("cpaSummary.no_data"),
    });
    let heads = |prefix: &str, class: &'static str, keys: [&str; 4]| {
        let heads = keys.map(|key| view! { <th class=class>{te(&format!("{prefix}.{key}"))}</th> });
        view! { <tr>{heads.into_iter().collect_view()}</tr> }
    };
    let scenario_table = view! {
        <table class="w-full">
            <thead class="text-ink-muted">
                {heads("scol", "px-1 text-left font-normal", ["scenario", "rate", "leads", "cpa"])}
            </thead>
            <tbody>{scenarios}</tbody>
        </table>
        {faint(cpa_note.into_any())}
    };
    let phrases = read(|a| tea("phrasesUsed", &[("count", a.phrase_count.to_string())]));
    let errors = move || {
        let errors = data.with(|a| a.errors.clone()).into_iter().map(|error| {
            view! {
                <p class="text-xs text-status-problem">{te(&format!("errors.{}", error.as_str()))}</p>
            }
        });
        errors.collect_view()
    };
    view! {
        <Section title=te("forecastTitle") lead=te("forecastLead")>
            <div class="flex flex-wrap items-center gap-2 text-xs">
                <span class="text-ink-muted">{coverage}</span>
                <span class="ml-auto rounded-full border border-line px-2 py-0.5">
                    {read(|a| te(&format!("overall.{}", a.overall.as_str())))}
                </span>
            </div>
            <div class="overflow-x-auto">
                <table class="w-full text-xs">
                    <thead class="text-left text-ink-muted">
                        {heads("fcol", "px-1 py-1 font-normal", ["metric", "official", "yours", "status"])}
                    </thead>
                    <tbody>
                        {row("impressions", read(|a| num(a.forecast.impressions, 0)).into_any(), |a| a.impressions_status)}
                        {row("clicks", clicks.into_any(), |a| a.clicks_status)}
                        {row("budget", budget.into_any(), |a| a.budget_status)}
                        {row("risk", risk.into_any(), |a| a.risk_status)}
                        {row("cpc", read(|a| rub(a.average_cpc, 2)).into_any(), |a| a.average_cpc_status)}
                        {row("scenarios", scenario_table.into_any(), |a| a.cpa_status)}
                        {row("desired", view! { <Desired group edit /> }.into_any(), |a| a.desired_status)}
                        {row("phrases", phrases.into_any(), |a| a.phrase_status)}
                    </tbody>
                </table>
            </div>
            {errors}
        </Section>
    }
}

#[component]
fn Desired(group: Memo<SearchGroupView>, edit: Edit) -> impl IntoView {
    let leads = Signal::derive(move || group.with(|group| group.desired_leads.clone()));
    let chosen =
        Signal::derive(move || group.with(|group| group.desired_scenario.as_str().to_owned()));
    let options = SCENARIOS.map(|of| (of.as_str().to_owned(), scenario(of)));
    let options: Vec<Choice> = options.into();
    let pick = move |picked: String| {
        let mut scenarios = SCENARIOS.into_iter();
        if let Some(value) = scenarios.find(|of| of.as_str() == picked) {
            edit.run(SearchContentEdit::DesiredScenario { value });
        }
    };
    let detail = move || group.with(|group| desired(&group.assessment.desired_detail));
    view! {
        <div class="flex flex-col gap-1">
            <DraftField value=leads label=te("desiredLeads") disabled=edit.locked
                on_save=move |value| edit.run(SearchContentEdit::DesiredLeads { value }) />
            <label class="flex flex-col gap-0.5">
                <span class="text-xs text-ink-muted">{te("desiredScenario")}</span>
                <Pick class=INPUT value=chosen options=Signal::stored(options)
                    disabled=edit.locked on_pick=pick />
            </label>
            <span class="text-ink-faint">{detail}</span>
        </div>
    }
}
