//! «Яндекс Директ → Поиск» and the campaign shared by its report panels.

use guru_contracts::{EvalSearchImport, Uuid};
use guru_ui::Alert;
use leptos::prelude::*;

use super::import_flow::Shown;
use super::search_controls::{
    SEARCH_PANELS, SearchCampaignChoice, SearchCampaignPicker, SearchCampaigns,
};
use super::search_facts::{SearchDirectGoals, SearchGalleryFacts};
use super::search_import::SearchReportImport;
use super::search_reports::SearchPanel;
use super::tool_groups::Tools;
use crate::features::starting_point::company::error_message;
use crate::queries::use_api_queries;

#[component]
pub(super) fn SearchWorkspace(
    tools: Tools,
    #[prop(optional)] linked_campaign: Option<Signal<Option<Uuid>>>,
    #[prop(optional)] can_change: Option<Callback<(), bool>>,
    #[prop(optional_no_strip)] diagnostics: Option<Callback<EvalSearchImport, AnyView>>,
    #[prop(optional)] campaign_content: Option<Callback<Memo<Option<Uuid>>, AnyView>>,
) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let data = queries
        .evaluation_data
        .observe(move || cache.company_product_key(Some(tools.project), tools.product));
    let data = Memo::new(move |_| data.data());
    let shown = Shown {
        project: tools.project,
        product: tools.product,
        selected: tools.selected,
    };
    let selected = RwSignal::new(None::<SearchCampaignChoice>);
    let campaigns = Memo::new(move |_| {
        data.with(|data| {
            SearchCampaigns::from_panels(data.as_ref().map_or(&[], |data| data.search.as_slice()))
        })
    });
    let choice = Memo::new(move |_| {
        let linked = linked_campaign.and_then(|linked| linked.get());
        campaigns.with(|campaigns| campaigns.choose(selected.get(), linked))
    });
    let active = Memo::new(move |_| choice.get().and_then(SearchCampaignChoice::campaign));
    view! {
        <div class="flex flex-col gap-3" data-evaluation-search-workspace="true">
            <SearchCampaignPicker campaigns choice on_select=Callback::new(move |next| {
                if can_change.is_none_or(|guard| guard.run(())) {
                    selected.set(Some(next));
                }
            }) />
            <SearchDirectGoals data campaign=active />
            <SearchGalleryFacts data campaign=active />
            <For each=move || SEARCH_PANELS.map(|kind| (kind, choice.get()))
                key=|key| *key
                children=move |(kind, choice)| {
                    let panel = Memo::new(move |_| data.with(|data| {
                        data.as_ref()?.search.iter().find(|panel| panel.kind == kind).cloned()
                    }));
                    let import_control: Children = Box::new(move || {
                        view! { <SearchReportImport shown kind /> }.into_any()
                    });
                    view! {
                        <SearchPanel tools kind campaign=choice.and_then(SearchCampaignChoice::campaign)
                            panel import_control diagnostics />
                    }
                }
            />
            {campaign_content.map(|content| content.run(active))}
        </div>
    }.into_any()
}
