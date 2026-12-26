//! Campaign choice shared by the Search report panels and their fact sections.

use guru_contracts::{EvalImportSearchKind, EvalSearchPanel, Uuid};

pub(super) const SEARCH_PANELS: [EvalImportSearchKind; 2] =
    [EvalImportSearchKind::Queries, EvalImportSearchKind::Search];

/// An explicit choice of latest reports takes precedence over a campaign link
/// or the default inferred from the reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum SearchCampaignChoice {
    #[default]
    Latest,
    Campaign(Uuid),
}

impl SearchCampaignChoice {
    pub(super) fn campaign(self) -> Option<Uuid> {
        match self {
            Self::Latest => None,
            Self::Campaign(id) => Some(id),
        }
    }

    fn value(self) -> String {
        self.campaign()
            .map_or_else(|| "latest".into(), |id| id.to_string())
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Campaign {
    id: Uuid,
    account_id: String,
    campaign_id: String,
    name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SearchCampaigns {
    options: Vec<Campaign>,
    default: Option<Uuid>,
}

impl SearchCampaigns {
    pub(super) fn from_panels(panels: &[EvalSearchPanel]) -> Self {
        let mut options = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for report in panels.iter().flat_map(|panel| &panel.imports) {
            let Some(id) = report
                .registry_campaign_id
                .filter(|_| report.from_api && !report.superseded)
            else {
                continue;
            };
            if seen.insert(id) {
                options.push(Campaign {
                    id,
                    account_id: report.account_id.clone(),
                    campaign_id: report.campaign_id.clone(),
                    name: report.campaign_name.clone(),
                });
            }
        }
        let current_is_api = panels.iter().all(|panel| {
            panel
                .current
                .as_ref()
                .is_none_or(|current| current.import.from_api)
        });
        let default = if current_is_api {
            options
                .iter()
                .find(|campaign| {
                    SEARCH_PANELS.iter().all(|kind| {
                        panels.iter().any(|panel| {
                            panel.kind == *kind
                                && panel.imports.iter().any(|report| {
                                    !report.superseded
                                        && report.registry_campaign_id == Some(campaign.id)
                                })
                        })
                    })
                })
                .map(|campaign| campaign.id)
        } else {
            None
        };
        Self { options, default }
    }

    /// Keep a missing linked campaign selected, so it remains clear which scope
    /// its reports refer to. The picker offers Latest to leave that scope.
    pub(super) fn choose(
        &self,
        selected: Option<SearchCampaignChoice>,
        linked: Option<Uuid>,
    ) -> Option<SearchCampaignChoice> {
        selected.or_else(|| linked.or(self.default).map(SearchCampaignChoice::Campaign))
    }
}

mod picker {
    use guru_ui::use_controlled_select;
    use leptos::{html, prelude::*};

    use super::{SearchCampaignChoice, SearchCampaigns, Uuid};
    use crate::i18n::t;

    #[component]
    pub(in super::super) fn SearchCampaignPicker(
        campaigns: Memo<SearchCampaigns>,
        choice: Memo<Option<SearchCampaignChoice>>,
        on_select: Callback<SearchCampaignChoice>,
    ) -> impl IntoView {
        let current_value = Memo::new(move |_| choice.get().unwrap_or_default().value());
        let missing = Memo::new(move |_| {
            let id = choice.get().and_then(SearchCampaignChoice::campaign)?;
            campaigns
                .with(|list| (!list.options.iter().any(|campaign| campaign.id == id)).then_some(id))
        });
        let input = NodeRef::<html::Select>::new();
        use_controlled_select(input, (move || current_value.get()).into());
        let select = move |event| {
            let value = event_target_value(&event);
            // The caller can keep a dirty business editor open.
            if let Some(input) = input.get_untracked() {
                input.set_value(&current_value.get_untracked());
            }
            let selected = if value == "latest" {
                Some(SearchCampaignChoice::Latest)
            } else {
                Uuid::parse_str(&value)
                    .ok()
                    .map(SearchCampaignChoice::Campaign)
            };
            if let Some(selected) = selected {
                on_select.run(selected);
            }
        };
        view! {
            <Show when=move || missing.with(Option::is_some) || campaigns.with(|list| list.options.len() > 1)>
                <label class="flex flex-col gap-1 text-xs font-medium">
                    {t("evaluation.search.apiCampaign")}
                    <select class="rounded border border-line bg-surface px-2 py-1"
                        node_ref=input on:change=select>
                        <option value="latest">{t("evaluation.search.latestReports")}</option>
                        {move || missing.get().map(|id| view! {
                            <option value=id.to_string()>{id.to_string()}</option>
                        })}
                        {move || campaigns.get().options.into_iter().map(|campaign| {
                            let name = if campaign.name.is_empty() {
                                campaign.campaign_id.clone()
                            } else {
                                campaign.name
                            };
                            view! {
                                <option value=campaign.id.to_string()>
                                    {name}" · "{campaign.account_id}" · № "{campaign.campaign_id}
                                </option>
                            }
                        }).collect_view()}
                    </select>
                </label>
            </Show>
        }
    }
}

pub(super) use picker::SearchCampaignPicker;
