use std::collections::{BTreeMap, BTreeSet};

use guru_domain::direct_search_group::{
    DirectSearchAd, DirectSearchGroupSnapshot, DirectSearchKeyword, DirectSearchSitelink,
};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Yandex, YandexError, YandexResult, id_json, id_of};

fn text(value: &Value, key: &str) -> Option<String> {
    value[key].as_str().map(str::to_owned)
}

fn negatives(value: &Value) -> Option<Vec<String>> {
    match value.get("NegativeKeywords")? {
        Value::Null => Some(Vec::new()),
        list => strings(list.get("Items")?),
    }
}

fn strings(value: &Value) -> Option<Vec<String>> {
    value
        .as_array()?
        .iter()
        .map(|value| value.as_str().map(str::to_owned))
        .collect()
}

fn items<'a>(value: &'a Value, key: &str) -> YandexResult<&'a [Value]> {
    if !value["LimitedBy"].is_null() {
        return Err(YandexError::InventoryPartial);
    }
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or(YandexError::ApiSchema)
}

fn find_exact<'a>(value: &'a Value, key: &str, id: &str) -> YandexResult<Option<&'a Value>> {
    let rows = items(value, key)?;
    match rows {
        [] => Ok(None),
        [row] if id_of(&row["Id"]).as_deref() == Some(id) => Ok(Some(row)),
        _ => Err(YandexError::ApiSchema),
    }
}

fn group_items<'a>(
    answer: &'a Value,
    key: &str,
    campaign: &str,
    group: &str,
) -> YandexResult<&'a [Value]> {
    let rows = items(answer, key)?;
    let mut ids = BTreeSet::new();
    for row in rows {
        if id_of(&row["CampaignId"]).as_deref() != Some(campaign)
            || id_of(&row["AdGroupId"]).as_deref() != Some(group)
            || !id_of(&row["Id"]).is_some_and(|id| ids.insert(id))
        {
            return Err(YandexError::ApiSchema);
        }
    }
    Ok(rows)
}

fn variants(details: &Value, responsive: bool, key: &str, field: &str) -> Option<Vec<String>> {
    if responsive {
        return details
            .get(key)?
            .as_array()?
            .iter()
            .map(|value| text(value, field))
            .collect();
    }
    let mut values = vec![text(details, field)?];
    if field == "Title"
        && let Some(title) = text(details, "Title2").filter(|value| !value.is_empty())
    {
        values.push(title);
    }
    Some(values)
}

fn ad_details(row: &Value) -> &Value {
    ["ResponsiveAd", "TextAd", "DynamicTextAd", "ShoppingAd"]
        .into_iter()
        .find_map(|key| row.get(key).filter(|value| value.is_object()))
        .unwrap_or(&Value::Null)
}

fn extension_ids(ad: &Value) -> Option<Vec<String>> {
    match ad.get("AdExtensions")? {
        Value::Null => Some(Vec::new()),
        values => values
            .as_array()?
            .iter()
            .filter(|value| value["Type"] == "CALLOUT")
            .map(|value| id_of(&value["AdExtensionId"]).or_else(|| id_of(&value["Id"])))
            .collect(),
    }
}

fn extension_info(answer: &Value, ids: &[String]) -> Option<BTreeMap<String, String>> {
    items(answer, "AdExtensions")
        .ok()?
        .iter()
        .map(|row| {
            let id = id_of(&row["Id"])?;
            ids.contains(&id)
                .then_some((id, text(&row["Callout"], "CalloutText")?))
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Sitelink {
    title: String,
    href: Option<String>,
    description: Option<String>,
}

fn sitelink_info(
    answer: &Value,
    ids: &[String],
) -> Option<BTreeMap<String, Vec<DirectSearchSitelink>>> {
    items(answer, "SitelinksSets")
        .ok()?
        .iter()
        .map(|row| {
            let id = id_of(&row["Id"])?;
            if !ids.contains(&id) {
                return None;
            }
            let links = serde_json::from_value::<Vec<Sitelink>>(row["Sitelinks"].clone()).ok()?;
            Some((
                id,
                links
                    .into_iter()
                    .map(|link| DirectSearchSitelink {
                        title: link.title,
                        href: link.href,
                        description: link.description,
                    })
                    .collect(),
            ))
        })
        .collect()
}

fn unique_ids(values: impl Iterator<Item = String>) -> Vec<String> {
    values.collect::<BTreeSet<_>>().into_iter().collect()
}

impl Yandex {
    /// Read only the account, campaign, and group already selected in GURU.
    pub async fn direct_search_group(
        &self,
        token: &str,
        campaign: &str,
        group: &str,
        login: Option<&str>,
    ) -> YandexResult<DirectSearchGroupSnapshot> {
        let ids = |id: &str| id_json(&[id.to_owned()]);
        let group_reply = self
            .direct_call(
                token,
                "adgroups",
                json!({
                    "SelectionCriteria":{"Ids":ids(group)},
                    "FieldNames":["Id","CampaignId","Name","NegativeKeywords"]
                }),
                login,
            )
            .await?;
        let row = find_exact(&group_reply, "AdGroups", group)?
            .filter(|row| id_of(&row["CampaignId"]).as_deref() == Some(campaign))
            .ok_or(YandexError::ApiSchema)?;
        let group_name = text(row, "Name");
        let group_negatives = negatives(row);
        let ad_details = json!(["SitelinkSetId", "AdExtensions"]);
        let (campaign_reply, keyword_reply, ad_reply) = tokio::join!(
            self.direct_call(token, "campaigns", json!({
                "SelectionCriteria":{"Ids":ids(campaign)}, "FieldNames":["Id","NegativeKeywords"]
            }), login),
            self.direct_call(token, "keywords", json!({
                "SelectionCriteria":{"AdGroupIds":ids(group)},
                "FieldNames":["Id","CampaignId","AdGroupId","Keyword","State","Status"]
            }), login),
            self.direct_call(token, "ads", json!({
                "SelectionCriteria":{"AdGroupIds":ids(group)},
                "FieldNames":["Id","CampaignId","AdGroupId","Type","State","Status"],
                "TextAdFieldNames":["Title","Title2","Text","SitelinkSetId","AdExtensions"],
                "DynamicTextAdFieldNames":["Text","SitelinkSetId","AdExtensions"],
                "ResponsiveAdFieldNames":["Titles","Texts","SitelinkSetId","AdExtensions"],
                "ShoppingAdFieldNames":ad_details
            }), login),
        );
        let campaign_negatives = campaign_reply.ok().and_then(|answer| {
            find_exact(&answer, "Campaigns", campaign)
                .ok()
                .flatten()
                .and_then(negatives)
        });
        let keywords = keyword_reply.ok().and_then(|answer| {
            group_items(&answer, "Keywords", campaign, group)
                .ok()?
                .iter()
                .map(|row| {
                    Some(DirectSearchKeyword {
                        id: id_of(&row["Id"])?,
                        text: text(row, "Keyword")?,
                        state: text(row, "State"),
                        status: text(row, "Status"),
                    })
                })
                .collect()
        });
        let ads = match ad_reply {
            Ok(answer) => match group_items(&answer, "Ads", campaign, group) {
                Ok(rows) => Some(self.direct_group_ads(token, login, rows).await),
                Err(_) => None,
            },
            Err(_) => None,
        };
        Ok(DirectSearchGroupSnapshot {
            campaign_id: campaign.into(),
            group_id: group.into(),
            group_name,
            keywords,
            group_negatives,
            campaign_negatives,
            ads,
        })
    }

    async fn direct_group_ads(
        &self,
        token: &str,
        login: Option<&str>,
        rows: &[Value],
    ) -> Vec<DirectSearchAd> {
        let extension = unique_ids(
            rows.iter()
                .filter_map(|row| extension_ids(ad_details(row)))
                .flatten(),
        );
        let sitelink = unique_ids(
            rows.iter()
                .filter_map(|row| id_of(&ad_details(row)["SitelinkSetId"])),
        );
        let get_extensions = async {
            if extension.is_empty() {
                return BTreeMap::new();
            }
            self.direct_call(
                token,
                "adextensions",
                json!({
                    "SelectionCriteria":{"Ids":id_json(&extension)},
                    "FieldNames":["Id","Type"],
                    "CalloutFieldNames":["CalloutText"]
                }),
                login,
            )
            .await
            .ok()
            .and_then(|answer| extension_info(&answer, &extension))
            .unwrap_or_default()
        };
        let get_sitelinks =
            async {
                if sitelink.is_empty() {
                    return BTreeMap::new();
                }
                self.direct_call(token, "sitelinks", json!({
                "SelectionCriteria":{"Ids":id_json(&sitelink)}, "FieldNames":["Id","Sitelinks"]
            }), login).await.ok()
                .and_then(|answer| sitelink_info(&answer, &sitelink))
                .unwrap_or_default()
            };
        let (extensions, sitelinks) = tokio::join!(get_extensions, get_sitelinks);
        rows.iter()
            .filter_map(|row| {
                let details = ad_details(row);
                let responsive = row["ResponsiveAd"].is_object();
                Some(DirectSearchAd {
                    id: id_of(&row["Id"])?,
                    kind: text(row, "Type"),
                    responsive,
                    state: text(row, "State"),
                    status: text(row, "Status"),
                    titles: variants(details, responsive, "Titles", "Title"),
                    texts: variants(details, responsive, "Texts", "Text"),
                    callouts: extension_ids(details)
                        .and_then(|ids| ids.iter().map(|id| extensions.get(id).cloned()).collect()),
                    sitelinks: match details.get("SitelinkSetId") {
                        Some(Value::Null) => Some(Vec::new()),
                        Some(value) => id_of(value).and_then(|id| sitelinks.get(&id).cloned()),
                        None => None,
                    },
                })
            })
            .collect()
    }
}
