//! «Платные инструменты продукта» in the product's plan: the platform rows and
//! their cards. Port of `product-paid-tools.tsx`.

use guru_api_client::ApiClient;
use guru_contracts::{
    BlockStatus, MasterCampaignFieldInput, MasterCampaignSegmentInput, ProductPaidTools,
    ToolStatus, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::{prelude::*, wasm_bindgen::JsCast};

use super::campaign_card::{CampaignCard, CampaignSaves, Tool};
use super::campaign_model::Campaign;
use super::message::kept;
use super::rsya::RsyaCard;
use super::search::SearchCard;
use super::tool_fields::{MUTED, ToolPill};
use super::vk::VkRow;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::forms::serial_save::Serial;
use crate::i18n::t;
use crate::queries::{ProductKey, use_api_queries};

const K: &str = "implementation.paidTools";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Row {
    Search,
    Networks,
    Vk,
}

/// A channel of Gate 0 is left out only when it is marked «не нужен».
fn shows(data: &ProductPaidTools, key: &str) -> bool {
    let mut channels = data.channels.iter();
    let channel = channels.find(|channel| channel.key == key);
    channel.and_then(|channel| channel.status) != Some(ToolStatus::NotNeeded)
}

/// The Direct placements swap places when both are available.
fn rows(data: &ProductPaidTools) -> Vec<Row> {
    let (search, rsya) = (shows(data, "direct-search"), shows(data, "direct-rsya"));
    let direct = search.then_some(Row::Search);
    let networks = (rsya || shows(data, "direct-master")).then_some(Row::Networks);
    let vk = shows(data, "vk-target").then_some(Row::Vk);
    let rows = if search && rsya {
        [direct, vk, networks]
    } else {
        [networks, vk, direct]
    };
    rows.into_iter().flatten().collect()
}

/// «Поиск · Gate 0: Работает · материалы» of a Direct card.
fn subtitle(data: &ProductPaidTools, tool: &str) -> String {
    let key = format!("direct-{tool}");
    let channel = data.channels.iter().find(|channel| channel.key == key);
    let status = match channel.and_then(|channel| channel.status) {
        Some(status) => t(&format!(
            "startingPoint.marketing.statuses.{}",
            status.as_str()
        )),
        None => t(&format!("{K}.gate0None")),
    };
    let parts = [
        t(&format!("{K}.cards.{tool}.kind")),
        ta(&format!("{K}.gate0"), &[("status", &status)]),
        channel.map(|of| of.materials.clone()).unwrap_or_default(),
    ];
    let parts = parts.into_iter().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" · ")
}

#[component]
pub fn ProductTools(project: Uuid, product: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.paid_tools.observe(move || {
        cache.project_key(Some(project)).map(|project| ProductKey {
            project,
            product_id: product,
        })
    });
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || data.get());
            view! { <Tools project product data /> }
        })
    };
    view! {
        <Disclosure id="g4-product-paid-tools"
            class_name="g4-platform-guide rounded-xl border border-line bg-surface">
            <summary class="cursor-pointer px-4 py-3 text-sm font-medium">{t(&format!("{K}.title"))}</summary>
            <div class="flex flex-col gap-3 border-t border-line px-4 py-3 text-sm">
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-24" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </div>
        </Disclosure>
    }
    .into_any()
}

#[component]
fn Tools(project: Uuid, product: Uuid, data: Memo<ProductPaidTools>) -> impl IntoView {
    // Search, РСЯ and Master all return the complete paid tools state.
    let queue = Serial::new();
    let shown = Memo::new(move |_| data.with(rows));
    let vk = Memo::new(move |_| shown.with(|rows| rows.contains(&Row::Vk)));
    let row = move |row: Row| match row {
        Row::Search => {
            let subtitle = Signal::derive(move || data.with(|data| subtitle(data, "search")));
            view! { <SearchCard project product data queue subtitle /> }.into_any()
        }
        Row::Networks => view! { <Networks project product data queue /> }.into_any(),
        Row::Vk => view! { <VkRow project product /> }.into_any(),
    };
    let retargeting = move || {
        let card = |key: &str| t(&format!("{K}.cards.retarget.{key}"));
        vk.get().then(|| {
            view! {
                <div id="g4-product-vk-retargeting"
                    class="flex items-center justify-between gap-3 rounded-lg border border-line px-3 py-2">
                    <div class="flex flex-col">
                        <span class="font-medium">{card("title")}</span>
                        <span class=MUTED>{card("subtitle")}</span>
                        <span class="text-xs text-ink-faint">{card("materials")}</span>
                    </div>
                    <ToolPill status=BlockStatus::NotRequired label=t(&format!("{K}.noImplementation")) />
                </div>
            }
        })
    };
    view! {
        <For each=move || shown.get() key=|row| *row children=row />
        {retargeting}
    }
}

/// «Яндекс Директ | РСЯ | Баннер, видео | ›».
#[component]
fn Networks(
    project: Uuid,
    product: Uuid,
    data: Memo<ProductPaidTools>,
    queue: Serial,
) -> impl IntoView {
    let rsya = Memo::new(move |_| data.with(|data| shows(data, "direct-rsya")));
    let master = Memo::new(move |_| data.with(|data| shows(data, "direct-master")));
    let only_rsya = Memo::new(move |_| rsya.get() && !master.get());
    let status = Memo::new(move |_| data.with(|data| data.rsya.status));
    let nav = |key: &str| t(&format!("{K}.nav.rsya.{key}"));
    let pill = move || {
        only_rsya.get().then(|| {
            let label =
                Signal::derive(move || t(&format!("{K}.rsya.status.{}", status.get().as_str())));
            view! { <ToolPill status label /> }
        })
    };
    let card = move || {
        rsya.get().then(|| {
            let subtitle = Signal::derive(move || data.with(|data| subtitle(data, "rsya")));
            view! { <RsyaCard project product data queue subtitle /> }
        })
    };
    // The only card opens with its row; it is revealed, not remembered as open.
    let reveal = Callback::new(move |open: bool| {
        if !open || !only_rsya.get_untracked() {
            return;
        }
        let card = document().get_element_by_id("g4-product-direct-rsya");
        if let Some(card) =
            card.and_then(|card| card.dyn_into::<web_sys::HtmlDetailsElement>().ok())
        {
            card.set_open(true);
        }
    });
    view! {
        <Disclosure preference="direct-networks" class_name="rounded-lg border border-line" on_manual_toggle=reveal>
            <summary class="flex cursor-pointer flex-wrap items-center gap-3 px-3 py-2">
                <span class="font-medium">{nav("platform")}</span>
                <span class="text-ink-muted">{nav("tool")}</span>
                <span class="text-ink-muted">{nav("formats")}</span>
                <span class="ml-auto flex items-center gap-3">
                    {pill}
                    <span aria-hidden="true">"›"</span>
                </span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-3 py-2">
                {card}
                {move || master.get().then(|| view! { <Master project product data rsya queue /> })}
            </div>
        </Disclosure>
    }
}

/// «Яндекс Директ / Мастер кампаний · Продукт/Услуга».
#[component]
fn Master(
    project: Uuid,
    product: Uuid,
    data: Memo<ProductPaidTools>,
    rsya: Memo<bool>,
    queue: Serial,
) -> impl IntoView {
    let (field, segment) = (Save::queued(project, queue), Save::queued(project, queue));
    let campaign = Memo::new(move |_| Campaign::from(data.with(|data| data.master.clone())));
    let key = move |project| ProductKey {
        project,
        product_id: product,
    };
    let saves = CampaignSaves {
        field: Callback::new(move |(of, value)| {
            let body = MasterCampaignFieldInput { field: of, value };
            field.send(
                async move |api: ApiClient| api.set_master_field(project, product, &body).await,
                move |queries, project, saved| queries.master_saved(key(project), saved),
                || {},
            );
        }),
        segment: Callback::new(move |segment_id| {
            let body = MasterCampaignSegmentInput { segment_id };
            segment.send(
                async move |api: ApiClient| api.set_master_segment(project, product, &body).await,
                move |queries, project, saved| queries.master_saved(key(project), saved),
                || {},
            );
        }),
    };
    let error = Signal::derive(move || field.error.get().or_else(|| segment.error.get()));
    view! {
        <CampaignCard tool=Tool::Master project data=campaign saves error
            open=Signal::derive(move || !rsya.get()) />
    }
}
