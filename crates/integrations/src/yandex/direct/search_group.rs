use std::collections::{BTreeMap, BTreeSet};

use guru_domain::direct_gallery::{DirectGalleryAd, DirectGalleryFeed};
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
    [
        "ResponsiveAd",
        "TextAd",
        "DynamicTextAd",
        "ShoppingAd",
        "ListingAd",
    ]
    .into_iter()
    .find_map(|key| row.get(key).filter(|value| value.is_object()))
    .unwrap_or(&Value::Null)
}

fn gallery_ad(
    row: &Value,
    details: &Value,
    feeds: &BTreeMap<String, DirectGalleryFeed>,
) -> Option<DirectGalleryAd> {
    row["Type"]
        .as_str()
        .or_else(|| row["ResponsiveAd"].is_object().then_some("RESPONSIVE_AD"))?;
    let image = details.get("AdImages").and_then(|images| match images {
        Value::Null => Some(false),
        value => value["Items"].as_array().map(|items| {
            items.iter().any(|image| {
                image["ImageHash"]
                    .as_str()
                    .is_some_and(|hash| !hash.is_empty())
                    && image["Status"] != "REJECTED"
            })
        }),
    });
    let price = details.get("PriceExtension").and_then(|price| match price {
        Value::Null => Some(false),
        value => value["Price"].as_i64().map(|amount| amount > 0),
    });
    let qualifiers = details["PriceExtension"]["PriceQualifier"].as_str();
    let scopes = details["GenerationScopes"].as_array();
    let listing_ad = row["ListingAd"].is_object();
    let feed_id = id_of(&details["FeedId"]);
    let feed = feed_id.as_ref().and_then(|id| feeds.get(id)).cloned();
    let has_filter = |name| match details.get(name)? {
        Value::Null => Some(false),
        filter => filter["Items"].as_array().map(|items| !items.is_empty()),
    };
    Some(DirectGalleryAd {
        href: text(details, "Href").filter(|url| !url.is_empty()),
        href_matches: None,
        image,
        price,
        price_note: qualifiers.filter(|kind| *kind != "NONE").map(str::to_owned),
        moderation_note: text(row, "StatusClarification").filter(|note| !note.is_empty()),
        feed_id,
        feed_processing: text(details, "FeedProcessingStatus"),
        generate_offers: scopes.map(|list| list.iter().any(|scope| scope == "OFFER")),
        generate_catalogs: scopes
            .map(|list| list.iter().any(|scope| scope == "LISTING"))
            .or_else(|| listing_ad.then_some(true)),
        filter_configured: None,
        offer_filter_configured: if listing_ad {
            None
        } else {
            has_filter("FeedFilterConditions")
        },
        catalog_filter_configured: has_filter(if listing_ad {
            "FeedFilterConditions"
        } else {
            "ListingFeedFilterConditions"
        }),
        feed,
    })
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
        let shopping_fields = json!([
            "SitelinkSetId",
            "AdExtensions",
            "FeedId",
            "GenerationScopes",
            "FeedFilterConditions",
            "ListingFeedFilterConditions",
            "FeedProcessingStatus"
        ]);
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
                "FieldNames":["Id","CampaignId","AdGroupId","Type","State","Status","StatusClarification"],
                "TextAdFieldNames":["Title","Title2","Text","SitelinkSetId","AdExtensions"],
                "DynamicTextAdFieldNames":["Text","SitelinkSetId","AdExtensions"],
                "ResponsiveAdFieldNames":["Titles","Texts","Href","SitelinkSetId","AdExtensions","AdImages","PriceExtension"],
                "ShoppingAdFieldNames":shopping_fields,
                "ListingAdFieldNames":["SitelinkSetId","AdExtensions","FeedId","FeedFilterConditions","FeedProcessingStatus"]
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
        let feed_ids = unique_ids(
            rows.iter()
                .filter_map(|row| id_of(&ad_details(row)["FeedId"])),
        );
        let get_feeds = async {
            if feed_ids.is_empty() || feed_ids.len() > 30 {
                return BTreeMap::new();
            }
            let Some(answer) = self.direct_call(
                token,
                "feeds",
                json!({"SelectionCriteria":{"Ids":id_json(&feed_ids)}, "FieldNames":["Id","Status","UpdatedAt"]}),
                login,
            ).await.ok() else {
                return BTreeMap::new();
            };
            items(&answer, "Feeds")
                .unwrap_or_default()
                .iter()
                .filter_map(|row| {
                    let id = id_of(&row["Id"]).filter(|id| feed_ids.contains(id))?;
                    Some((
                        id.clone(),
                        DirectGalleryFeed {
                            id,
                            status: text(row, "Status"),
                            updated_at: text(row, "UpdatedAt"),
                        },
                    ))
                })
                .collect()
        };
        let (extensions, sitelinks, feeds) = tokio::join!(get_extensions, get_sitelinks, get_feeds);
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
                    gallery: gallery_ad(row, details, &feeds),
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

#[cfg(test)]
mod tests {
    use super::*;
    use guru_domain::direct_gallery::DirectGalleryTarget::{Catalog, Product};

    #[test]
    fn shopping_ad_filters_stay_with_their_own_generation_types() {
        let filter =
            json!({"Items":[{"Operand":"categoryId","Operator":"EQUALS_ANY","Arguments":["12"]}]});
        let empty = json!({"Items":[]});
        for (offers, catalogs, expected) in [
            (Value::Null, filter.clone(), (false, true)),
            (filter, empty, (true, false)),
        ] {
            let row = json!({"Type":"SHOPPING_AD","ShoppingAd":{
                "GenerationScopes":["OFFER","LISTING"],
                "FeedFilterConditions":offers,
                "ListingFeedFilterConditions":catalogs
            }});
            let gallery = gallery_ad(&row, ad_details(&row), &BTreeMap::new()).unwrap();
            assert_eq!(gallery.generate_offers, Some(true));
            assert_eq!(gallery.generate_catalogs, Some(true));
            assert_eq!(gallery.filter_for(Product), Some(expected.0));
            assert_eq!(gallery.filter_for(Catalog), Some(expected.1));
        }
    }

    #[test]
    fn standalone_listing_and_old_snapshots_do_not_claim_offer_filters() {
        let row = json!({"Type":"LISTING_AD","ListingAd":{
            "FeedFilterConditions":{"Items":[{"Operand":"categoryId","Operator":"EQUALS_ANY","Arguments":["12"]}]}
        }});
        let gallery = gallery_ad(&row, ad_details(&row), &BTreeMap::new()).unwrap();
        assert_eq!(gallery.filter_for(Catalog), Some(true));
        assert_eq!(gallery.filter_for(Product), None);

        let old: DirectGalleryAd =
            serde_json::from_value(json!({"filter_configured":true})).unwrap();
        assert_eq!(old.filter_for(Catalog), None);
        assert_eq!(old.filter_for(Product), None);
    }
}
