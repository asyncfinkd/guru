//! The saved GURU ad and a Direct observation (Gate 3 «2 Запуск»).

use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = DirectAdField)]
pub enum Field {
    Title,
    Text,
    Destination,
    Parameters,
    Button,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = DirectAdComparisonStatus)]
pub enum Status {
    Matches,
    Differs,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = DirectAdComparisonReason)]
pub enum Reason {
    LocalMissing,
    SourceMissing,
    TemplateVsAddress,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, ToSchema)]
#[schema(as = DirectAdComparedField)]
pub struct Compared {
    pub field: Field,
    pub status: Status,
    pub local: Option<String>,
    pub direct: Option<String>,
    pub reason: Option<Reason>,
}

#[derive(Clone, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Values {
    pub title: Option<String>,
    pub text: Option<String>,
    pub href: Option<String>,
    /// The observed label or explicit native setting. Absence is an unknown value.
    pub button: Option<String>,
}

fn compare(
    field: Field,
    local: Option<String>,
    direct: Option<String>,
    result: impl FnOnce(&str, &str) -> Option<bool>,
) -> Compared {
    let (status, reason) = match (local.as_deref(), direct.as_deref()) {
        (None, _) => (Status::Unknown, Some(Reason::LocalMissing)),
        (_, None) => (Status::Unknown, Some(Reason::SourceMissing)),
        (Some(local), Some(direct)) => match result(local, direct) {
            Some(true) => (Status::Matches, None),
            Some(false) => (Status::Differs, None),
            None => (Status::Unknown, Some(Reason::TemplateVsAddress)),
        },
    };
    Compared {
        field,
        status,
        local,
        direct,
        reason,
    }
}

fn address(raw: &str) -> Option<Url> {
    let url = Url::parse(raw.trim()).ok()?;
    (matches!(url.scheme(), "https" | "http")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

fn destination(url: &Url) -> String {
    let mut url = url.clone();
    url.set_query(None);
    url.set_fragment(None);
    url.into()
}

fn sorted_pairs(url: &Url) -> Vec<(String, String)> {
    let mut values: Vec<_> = url.query_pairs().into_owned().collect();
    values.sort_unstable();
    values
}

/// Compare landing URLs after the caller removed known tracking parameters.
pub fn same_landing(left: &str, right: &str) -> bool {
    let (Some(left), Some(right)) = (address(left), address(right)) else {
        return false;
    };
    destination(&left) == destination(&right) && sorted_pairs(&left) == sorted_pairs(&right)
}

fn has_placeholders(value: &str) -> bool {
    value.contains('{')
        || value.contains('}')
        || value.contains("%7B")
        || value.contains("%7D")
        || value.contains("%7b")
        || value.contains("%7d")
}

/// The ad's page and query are independent checks. Keep query multiplicity and path casing.
pub fn fields(local: &Values, direct: &Values, with_button: bool) -> Vec<Compared> {
    let exact = |local: &str, direct: &str| Some(local.trim() == direct.trim());
    let local_url = local.href.as_deref().and_then(address);
    let direct_url = direct.href.as_deref().and_then(address);
    let mut rows = vec![
        compare(
            Field::Title,
            local.title.clone(),
            direct.title.clone(),
            exact,
        ),
        compare(Field::Text, local.text.clone(), direct.text.clone(), exact),
        compare(
            Field::Destination,
            local_url.as_ref().map(destination),
            direct_url.as_ref().map(destination),
            |local, direct| {
                (has_placeholders(local) == has_placeholders(direct)).then(|| local == direct)
            },
        ),
        compare(
            Field::Parameters,
            local_url
                .as_ref()
                .map(|url| url.query().unwrap_or_default().into()),
            direct_url
                .as_ref()
                .map(|url| url.query().unwrap_or_default().into()),
            |_, _| {
                let left = sorted_pairs(local_url.as_ref()?);
                let right = sorted_pairs(direct_url.as_ref()?);
                // A missing parameter is a verified difference, even when its expected value is dynamic.
                let same_keys = left
                    .iter()
                    .map(|(key, _)| key)
                    .eq(right.iter().map(|(key, _)| key));
                if !same_keys {
                    return Some(false);
                }
                let mixed = left
                    .iter()
                    .zip(&right)
                    .any(|((_, l), (_, r))| has_placeholders(l) != has_placeholders(r));
                (!mixed).then_some(left == right)
            },
        ),
    ];
    if with_button {
        rows.push(compare(
            Field::Button,
            local.button.clone(),
            direct.button.clone(),
            exact,
        ));
    }
    rows
}

/// A prepared Search field corresponds to any identical variant of the linked responsive ad.
pub fn compare_variants(field: Field, local: Option<String>, variants: &[String]) -> Compared {
    let labels: Vec<_> = variants
        .iter()
        .filter(|value| !value.trim().is_empty())
        .map(String::as_str)
        .collect();
    let direct = (!labels.is_empty()).then(|| labels.join(" · "));
    compare(field, local, direct, |local, _| {
        Some(labels.iter().any(|label| label.trim() == local.trim()))
    })
}

/// A single comparable text value. Multiple distinct variants have separate correspondence rules.
pub fn single(values: impl IntoIterator<Item = String>) -> Option<String> {
    let mut values = values.into_iter().filter(|value| !value.trim().is_empty());
    let first = values.next()?;
    values.all(|value| value == first).then_some(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate3_direct_ad_compares_destination_and_parameter_multiset() {
        let local = Values {
            href: Some("https://shop.example/Koza?utm_campaign={campaign_id}&ref=1&ref=2".into()),
            ..Values::default()
        };
        assert!(same_landing(
            "https://shop.example/Koza?ref=1&ref=2",
            "https://shop.example/Koza?ref=2&ref=1",
        ));
        let reordered = Values {
            href: Some(
                "https://shop.example/Koza?ref=2&utm_campaign=%7Bcampaign_id%7D&ref=1".into(),
            ),
            ..Values::default()
        };
        assert_eq!(fields(&local, &reordered, false)[3].status, Status::Matches);
        let missing = Values {
            href: Some("https://shop.example/Koza?ref=1&ref=2".into()),
            ..Values::default()
        };
        let compared = fields(&local, &missing, false);
        assert_eq!(compared[2].status, Status::Matches);
        assert_eq!(compared[3].status, Status::Differs);
        let other_page = Values {
            href: Some("https://shop.example/koza?ref=2&utm_campaign={campaign_id}&ref=1".into()),
            ..Values::default()
        };
        let compared = fields(&local, &other_page, false);
        assert_eq!(compared[2].status, Status::Differs);
        assert_eq!(compared[3].status, Status::Matches);
        let actual = Values {
            href: Some("https://shop.example/Koza?ref=2&utm_campaign=123&ref=1".into()),
            ..Values::default()
        };
        assert_eq!(
            fields(&local, &actual, false)[3].reason,
            Some(Reason::TemplateVsAddress)
        );
    }

    #[test]
    fn gate3_direct_ad_preserves_an_unknown_action_button() {
        let local = Values {
            button: Some("none".into()),
            ..Values::default()
        };
        let direct = Values {
            button: Some("order".into()),
            ..Values::default()
        };
        assert_eq!(fields(&local, &direct, true)[4].status, Status::Differs);
        assert_eq!(
            fields(&local, &Values::default(), true)[4].status,
            Status::Unknown
        );
        assert_eq!(single(["A".into(), "B".into()]), None);
        assert_eq!(single(["A".into(), "A".into()]), Some("A".into()));
    }
}
