//! The destinations confirmed for a Direct campaign, group, or ad.

use guru_contracts::{
    EvalLandingInput, EvalLandingLevel, EvalLandingPage, EvalLandingResult, EvalLandingTarget,
    EvalRegistryRow, EvaluationTool, Uuid,
};
use guru_ui::{Alert, Disclosure, use_controlled_select};
use leptos::html;
use leptos::leptos_dom::helpers::{event_target_checked, event_target_value};
use leptos::prelude::*;

use super::format::{fmt, fmt_date};
use crate::features::starting_point::company::error_message;
use crate::i18n::{t, ta};
use crate::queries::{CampaignLandingsKey, CampaignLandingsParams, use_api_queries};

const PATH: &str = "evaluation.blocks.registry.landings";
const INPUT: &str = "w-full rounded-md border border-line bg-surface px-2 py-1";
const BUTTON: &str = "self-start rounded-md border border-line px-2 py-1 disabled:opacity-50";

fn tr(key: &str) -> String {
    t(&format!("{PATH}.{key}"))
}

fn target_key(target: &EvalLandingTarget) -> String {
    format!("{}:{}", target.level.as_str(), target.id)
}

#[component]
pub fn RegistryLandings(project: Uuid, campaign: EvalRegistryRow) -> impl IntoView {
    let Some(campaign_id) = campaign.id else {
        return matches!(
            campaign.tool,
            Some(EvaluationTool::YandexSearch | EvaluationTool::YandexRsya)
        )
        .then(|| view! { <p class="text-ink-muted">{tr("needsAccountReport")}</p> })
        .into_any();
    };
    let placements = campaign.direct_placements;
    let Some(first) = placements.first().copied() else {
        return ().into_any();
    };
    let placements = StoredValue::new(placements);
    let placement = RwSignal::new(first);
    let open = RwSignal::new(false);
    view! {
        <Disclosure preference="registry-landings:RegistryLandings" class_name="mt-1 min-w-56"
            on_toggle=Callback::new(move |next| open.set(next))>
            <summary class="cursor-pointer text-accent">{tr("title")}</summary>
            <Show when=move || open.get()>
                <div class="mt-2 flex flex-col gap-2">
                    <label class="flex flex-col gap-1">
                        {tr("placement")}
                        <select class=INPUT prop:value=move || placement.get().as_str()
                            on:change=move |event| {
                                let selected = event_target_value(&event);
                                if let Some(value) = placements.with_value(|values| values.iter().copied().find(|value| value.as_str() == selected)) {
                                    placement.set(value);
                                }
                            }>
                            {placements.with_value(|values| values.iter().map(|value| view! {
                                <option value=value.as_str()>{t(&format!("evaluation.tools.{}.label", value.as_str()))}</option>
                            }).collect_view())}
                        </select>
                    </label>
                    {move || view! { <LandingDetails project campaign=campaign_id placement=placement.get() /> }}
                </div>
            </Show>
        </Disclosure>
    }.into_any()
}

#[component]
fn LandingDetails(project: Uuid, campaign: Uuid, placement: EvaluationTool) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return view! { <Alert>{t("errors.generic")}</Alert> }.into_any();
    };
    let cache = queries.cache;
    let direct = RwSignal::new(false);
    let key = move || {
        Some(CampaignLandingsKey {
            scope: cache.project_key(Some(project))?,
            params: CampaignLandingsParams {
                campaign,
                placement,
                from_direct: direct.get(),
            },
        })
    };
    let query = queries.campaign_landings.observe(key);
    let queries = StoredValue::new_local(queries);
    let selected = RwSignal::new(String::new());
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let save = Callback::new(move |input: EvalLandingInput| {
        let Some(key) = key() else {
            return;
        };
        let queries = queries.get_value();
        pending.set(true);
        error.set(None);
        leptos::task::spawn_local(async move {
            match queries
                .api()
                .confirm_campaign_landing(
                    project,
                    campaign,
                    placement,
                    key.params.from_direct.then_some(true),
                    &input,
                )
                .await
            {
                Ok(data) => queries.campaign_landing_saved(key, data),
                Err(failure) => {
                    error.try_set(Some(error_message(&failure)));
                }
            }
            pending.try_set(false);
        });
    });
    (move || {
        if query.is_pending() { return view! { <p role="status">{tr("loading")}</p> }.into_any(); }
        if let Some(failure) = query.failure() {
            return view! {
                <Alert>{error_message(&failure)}</Alert>
                {direct.get().then(|| view! {
                    <button type="button" class=BUTTON on:click=move |_| direct.set(false)>{tr("backToReport")}</button>
                })}
            }.into_any();
        }
        let Some(data) = query.data() else { return ().into_any(); };
        let pages = StoredValue::new(data.pages);
        let targets = StoredValue::new(data.targets);
        let target = Memo::new(move |_| targets.with_value(|targets| selected.with(|selected| {
            targets.iter().find(|entry| target_key(entry) == *selected).or_else(|| targets.first()).cloned()
        })));
        let select = NodeRef::<html::Select>::new();
        use_controlled_select(select, Signal::derive(move || target.with(|target| target.as_ref().map(target_key).unwrap_or_default())).into());
        view! {
            <button type="button" class=BUTTON disabled=move || pending.get() on:click=move |_| {
                error.set(None);
                direct.update(|current| *current = !*current);
            }>{if direct.get() { tr("backToReport") } else { tr("readDirect") }}</button>
            <Show when=move || target.with(Option::is_some)>
                <label class="flex flex-col gap-1">
                    {tr("level")}
                    <select class=INPUT node_ref=select disabled=move || pending.get() on:change=move |event| {
                        error.set(None);
                        selected.set(event_target_value(&event));
                    }>
                        {targets.with_value(|targets| targets.iter().map(|entry| view! {
                            <option value=target_key(entry)>{ta(&format!("{PATH}.levels.{}", entry.level.as_str()), &[("id", &entry.id)])}</option>
                        }).collect_view())}
                    </select>
                </label>
                {move || target.get().map(|target| view! { <ConfirmationForm target pages=pages.get_value() pending save /> })}
            </Show>
            {move || error.get().map(|message| view! { <Alert>{message}</Alert> })}
            <p class="text-ink-muted">{tr("detailOnly")}</p>
            {(!data.results.is_empty()).then(|| view! {
                <ul class="flex flex-col gap-1">{data.results.into_iter().map(landing_result).collect_view()}</ul>
            })}
        }.into_any()
    }).into_any()
}

#[component]
fn ConfirmationForm(
    target: EvalLandingTarget,
    pages: Vec<EvalLandingPage>,
    pending: RwSignal<bool>,
    save: Callback<EvalLandingInput>,
) -> impl IntoView {
    let options = if let [reported] = target.source_urls.as_slice() {
        pages
            .into_iter()
            .filter(|page| page.url == *reported)
            .collect::<Vec<_>>()
    } else {
        pages
    };
    let count = target.source_urls.len();
    let initial = target
        .confirmed
        .as_ref()
        .map(|value| value.page_key.clone())
        .or(target.suggested_page)
        .unwrap_or_default();
    let page = RwSignal::new(initial);
    let url = RwSignal::new(String::new());
    let same_destination = RwSignal::new(false);
    let options = StoredValue::new(options);
    let eligible = Memo::new(move |_| {
        options.with_value(|rows| page.with(|key| rows.iter().any(|entry| entry.key == *key)))
    });
    let level = target.level;
    let ready = move || {
        eligible.get()
            && count < 2
            && (count == 1 || url.with(|url| !url.trim().is_empty()))
            && (level == EvalLandingLevel::Ad || same_destination.get())
    };
    let confirmed = target.confirmed.map(|confirmation| {
        let label = ta(
            &format!("{PATH}.confirmed"),
            &[("url", &confirmation.page_url)],
        );
        let effective = confirmation.effective_from.map(|date| {
            format!(
                " · {}",
                ta(
                    &format!("{PATH}.effective"),
                    &[("date", &fmt_date(Some(date)))]
                )
            )
        });
        view! { <p class="break-all">{label}{effective}</p> }
    });
    let entity = target.id;
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !pending.get_untracked() && ready() {
            save.run(EvalLandingInput {
                level,
                entity_id: entity.clone(),
                page_key: page.get_untracked(),
                checked_url: url
                    .with_untracked(|url| (!url.trim().is_empty()).then(|| url.trim().to_owned())),
                same_destination: Some(same_destination.get_untracked()),
            });
        }
    };
    let select = NodeRef::<html::Select>::new();
    use_controlled_select(
        select,
        Signal::derive(move || {
            if eligible.get() {
                page.get()
            } else {
                String::new()
            }
        })
        .into(),
    );
    view! {
        <form class="flex flex-col gap-1" on:submit=submit>
            {confirmed}
            {(count > 0).then(|| view! {
                <ul class="list-disc break-all pl-4 text-ink-muted">
                    {target.source_urls.into_iter().map(|url| view! { <li>{url}</li> }).collect_view()}
                </ul>
            })}
            {if count > 1 { view! { <p>{tr("multiple")}</p> }.into_any() } else {
                view! {
                    {(count == 0).then(|| view! {
                        <a class="self-start text-accent underline" href="https://direct.yandex.ru/" target="_blank" rel="noreferrer">{tr("openDirect")}</a>
                        <label class="flex flex-col gap-1">
                            {tr("checkedUrl")}
                            <input type="url" required class=INPUT prop:value=move || url.get() disabled=move || pending.get()
                                on:input=move |event| url.set(event_target_value(&event)) />
                        </label>
                    })}
                    <label class="flex flex-col gap-1">
                        {tr("page")}
                        <select required class=INPUT node_ref=select disabled=move || pending.get()
                            on:change=move |event| page.set(event_target_value(&event))>
                            <option value="">{tr("choose")}</option>
                            {options.with_value(|options| options.iter().map(|entry| {
                                let name = if entry.name.is_empty() { tr("company") } else { entry.name.clone() };
                                view! { <option value=entry.key.clone()>{name}{" · "}{entry.url.clone()}</option> }
                            }).collect_view())}
                        </select>
                    </label>
                    {options.with_value(Vec::is_empty).then(|| view! { <p>{tr("missingPage")}</p> })}
                    {(level != EvalLandingLevel::Ad).then(|| view! {
                        <label class="flex items-start gap-1">
                            <input type="checkbox" prop:checked=move || same_destination.get() disabled=move || pending.get()
                                on:change=move |event| same_destination.set(event_target_checked(&event)) />
                            {tr("entireObject")}
                        </label>
                    })}
                    <button type="submit" class=BUTTON disabled=move || pending.get() || !ready()>{tr("confirm")}</button>
                }.into_any()
            }}
        </form>
    }
}

fn landing_result(result: EvalLandingResult) -> impl IntoView {
    view! {
        <li class="rounded border border-line px-2 py-1">
            <p class="break-all font-medium">{result.page_url}</p>
            <p>{fmt_date(Some(result.period_start))}{" — "}{fmt_date(Some(result.period_end))}</p>
            <p class="text-ink-muted">{result.source}</p>
            <p>{ta(&format!("{PATH}.spend"), &[("spend", &fmt(result.spend.as_deref())), ("currency", &result.currency)])}</p>
            <p>{ta(&format!("{PATH}.clicks"), &[("clicks", &fmt(result.clicks.as_deref()))])}</p>
        </li>
    }
}
