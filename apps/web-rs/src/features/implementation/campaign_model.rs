//! The campaign card that «Мастер кампаний» and «Таргет · VK Реклама» share.

use guru_contracts::{
    BlockStatus, MasterCampaignCard, MasterCampaignField, MasterCampaignLabel, Uuid, VkAdsTarget,
    VkAdsTargetField,
};

/// A value and its shown text.
type Named = (String, String);

#[derive(Debug, Clone, PartialEq)]
pub struct Campaign {
    pub status: BlockStatus,
    pub label: MasterCampaignLabel,
    pub default_name: String,
    pub default_objective: Option<String>,
    pub landing_url: String,
    pub segment: Option<Uuid>,
    pub segments: Vec<Named>,
    pub jtbd: Vec<Named>,
    /// «Кто», «Потребность», JTBD and «Ценность».
    pub summary: [String; 4],
    pub targeting: Vec<MasterCampaignField>,
    values: Vec<(MasterCampaignField, String)>,
}

impl Campaign {
    pub fn value(&self, field: MasterCampaignField) -> String {
        let mut values = self.values.iter();
        let found = values.find(|(of, _)| *of == field);
        found.map(|(_, value)| value.clone()).unwrap_or_default()
    }
}

/// Both cards have the same fields under two generated types.
macro_rules! campaign {
    ($card:expr, $field:expr) => {{
        use MasterCampaignField as F;
        let card = $card;
        let choice = |value: Option<&'static str>| value.unwrap_or_default().to_owned();
        let mut values = vec![
            (F::Decision, choice(card.decision.map(|of| of.as_str()))),
            (
                F::LaunchStatus,
                choice(card.launch_status.map(|of| of.as_str())),
            ),
            (F::CampaignName, card.campaign_name),
            (F::Objective, card.objective),
            (F::Budget, card.budget),
            (F::Utm, card.utm),
            (F::Creative, card.creative),
            (F::Notes, card.notes),
            (F::Jtbd, card.jtbd_key),
        ];
        let targeting = card.targeting.into_iter();
        let targeting: Vec<_> = targeting.map(|of| ($field(of.field), of.value)).collect();
        let shown = targeting.iter().map(|(field, _)| *field).collect();
        values.extend(targeting);
        let segments = card.segments.into_iter();
        let jtbd = card.jtbd_options.into_iter();
        Campaign {
            status: card.status,
            label: card.label,
            default_name: card.default_name,
            default_objective: card.default_objective,
            landing_url: card.landing_url,
            segment: card.segment_id,
            segments: segments.map(|of| (of.id.to_string(), of.name)).collect(),
            jtbd: jtbd.map(|of| (of.key, of.text)).collect(),
            summary: card
                .summary
                .map(|of| [of.who, of.need, of.jtbd, of.value])
                .unwrap_or_default(),
            targeting: shown,
            values,
        }
    }};
}

impl From<MasterCampaignCard> for Campaign {
    fn from(card: MasterCampaignCard) -> Self {
        campaign!(card, |field| field)
    }
}

impl From<VkAdsTarget> for Campaign {
    fn from(card: VkAdsTarget) -> Self {
        campaign!(card, shared)
    }
}

/// The fields of the two cards, which the server keeps apart.
const FIELDS: [(MasterCampaignField, VkAdsTargetField); 18] = {
    use {MasterCampaignField as M, VkAdsTargetField as V};
    [
        (M::Decision, V::Decision),
        (M::LaunchStatus, V::LaunchStatus),
        (M::CampaignName, V::CampaignName),
        (M::Objective, V::Objective),
        (M::Budget, V::Budget),
        (M::Utm, V::Utm),
        (M::Creative, V::Creative),
        (M::Notes, V::Notes),
        (M::Jtbd, V::Jtbd),
        (M::Geography, V::Geography),
        (M::Age, V::Age),
        (M::Gender, V::Gender),
        (M::SearchQueries, V::SearchQueries),
        (M::Interests, V::Interests),
        (M::Communities, V::Communities),
        (M::CustomerBases, V::CustomerBases),
        (M::SiteVisitors, V::SiteVisitors),
        (M::Lookalikes, V::Lookalikes),
    ]
};

fn shared(field: VkAdsTargetField) -> MasterCampaignField {
    let mut fields = FIELDS.iter();
    let found = fields.find(|(_, vk)| *vk == field);
    found.expect("every field has its pair").0
}

pub fn vk_field(field: MasterCampaignField) -> VkAdsTargetField {
    let mut fields = FIELDS.iter();
    let found = fields.find(|(master, _)| *master == field);
    found.expect("every field has its pair").1
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn both_cards_name_their_fields_alike() {
        for (master, vk) in FIELDS {
            assert_eq!(master.as_str(), vk.as_str());
            assert_eq!((shared(vk), vk_field(master)), (master, vk));
        }
    }

    #[test]
    fn a_card_gives_its_values_by_field() {
        let card = json!({
            "status": "in_progress", "label": "status", "decision": "prepare",
            "launch_status": null, "campaign_name": "Кофе", "default_name": "", "objective": "",
            "default_objective": null, "landing_url": "", "budget": "10", "utm": "",
            "creative": "", "notes": "", "jtbd_key": "primary", "segment_id": null,
            "segments": [], "jtbd_options": [{"key": "primary", "text": "Утро"}],
            "summary": {"who": "a", "need": "b", "jtbd": "c", "value": "d"},
            "targeting": [{"field": "geography", "value": "Москва"}],
        });
        let vk: VkAdsTarget = serde_json::from_value(card.clone()).unwrap();
        let master: MasterCampaignCard = serde_json::from_value(card).unwrap();
        let campaign = Campaign::from(vk);
        assert_eq!(campaign, Campaign::from(master));
        for (field, value) in [
            (MasterCampaignField::Decision, "prepare"),
            (MasterCampaignField::LaunchStatus, ""),
            (MasterCampaignField::Budget, "10"),
            (MasterCampaignField::Geography, "Москва"),
        ] {
            assert_eq!(campaign.value(field), value);
        }
        assert_eq!(campaign.targeting, [MasterCampaignField::Geography]);
        assert_eq!(campaign.summary, ["a", "b", "c", "d"]);
    }
}
