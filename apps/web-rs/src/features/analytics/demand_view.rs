//! View helpers of «Спрос · Компания». Port of `analytics/demand-view.ts`.
//! Pure, no IO.

use guru_contracts::DemandRow;

use crate::features::starting_point::keyword_csv::{cell, slug};
use crate::forms::serial_save::{decimal_or_null, js_trim};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DemandSort {
    None,
    #[default]
    Desc,
    Asc,
}

impl DemandSort {
    pub const ALL: [Self; 3] = [Self::None, Self::Desc, Self::Asc];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Desc => "desc",
            Self::Asc => "asc",
        }
    }

    /// The stored or chosen value; anything unknown is the default order.
    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|sort| sort.as_str() == value)
            .unwrap_or_default()
    }
}

/// «Примерное количество запросов» as a number; empty or non-numeric → `None`.
pub fn query_number(value: &str) -> Option<f64> {
    let text = decimal_or_null(value)?;
    #[cfg(target_arch = "wasm32")]
    let number = Some(super::unit_economics_view::number(&text));
    #[cfg(not(target_arch = "wasm32"))]
    let number = text.parse::<f64>().ok();
    number.filter(|number| number.is_finite())
}

/// Sort by queries (index 1); empty values last, ties keep the list order.
pub fn sort_rows(rows: &[DemandRow], sort: DemandSort) -> Vec<&DemandRow> {
    use std::cmp::Ordering;
    let mut sorted: Vec<_> = rows
        .iter()
        .map(|row| {
            let number = row.values.get(1).and_then(|value| query_number(value));
            (row, number)
        })
        .collect();
    if sort != DemandSort::None {
        sorted.sort_by(|(_, a), (_, b)| match (a, b) {
            (Some(a), Some(b)) => {
                let order = a.partial_cmp(b).unwrap_or(Ordering::Equal);
                if sort == DemandSort::Asc {
                    order
                } else {
                    order.reverse()
                }
            }
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
        });
    }
    sorted.into_iter().map(|(row, _)| row).collect()
}

/// The headers and one line per word with its values; CRLF.
pub fn demand_csv<'a>(
    headers: &[String],
    rows: impl IntoIterator<Item = (&'a String, &'a Vec<String>)>,
) -> String {
    let line = |cells: Vec<&str>| cells.into_iter().map(cell).collect::<Vec<_>>().join(",");
    let mut lines = vec![line(headers.iter().map(String::as_str).collect())];
    lines.extend(
        rows.into_iter()
            .filter(|(phrase, _)| !js_trim(phrase).is_empty())
            .map(|(phrase, values)| {
                line(
                    std::iter::once(phrase)
                        .chain(values)
                        .map(|value| js_trim(value))
                        .collect(),
                )
            }),
    );
    lines.join("\r\n")
}

/// `brand-demand-company-<slug>.csv`.
pub fn demand_file_name(project_name: &str, project_id: &str) -> String {
    format!(
        "brand-demand-company-{}.csv",
        slug(project_name, project_id)
    )
}

/// The cases of `demand-view.test.ts`.
/// Places of the rows of `KeyedRows`: the previous keys without the removed ones. New keys take the removed places
/// and then the end: `<For>` never moves a row for such a change.
pub fn slots(previous: &[String], order: &[String]) -> Vec<String> {
    let mut added = order.iter().filter(|key| !previous.contains(key));
    let mut slots: Vec<_> = previous
        .iter()
        .filter_map(|key| {
            if order.contains(key) {
                Some(key)
            } else {
                added.next()
            }
        })
        .cloned()
        .collect();
    slots.extend(added.cloned());
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(phrase: &str, values: &[&str]) -> DemandRow {
        DemandRow {
            frequency: None,
            intent: None,
            key: phrase.into(),
            phrase: phrase.into(),
            relevance: None,
            values: values.iter().map(|value| (*value).into()).collect(),
        }
    }

    #[test]
    fn company_demand_sorts_by_queries_empty_last_stable_ties() {
        let rows = [
            row("a", &["", ""]),
            row("b", &["", "5"]),
            row("c", &["", "1 000"]),
            row("d", &["", "5"]),
            row("e", &["", "x"]),
        ];
        let order = |sort| {
            sort_rows(&rows, sort)
                .iter()
                .map(|row| row.phrase.as_str())
                .collect::<String>()
        };
        assert_eq!(order(DemandSort::Desc), "cbdae");
        assert_eq!(order(DemandSort::Asc), "bdcae");
        assert_eq!(order(DemandSort::None), "abcde");
        assert_eq!(query_number("1,5"), Some(1.5));
        assert_eq!(query_number(" \u{a0}"), None);
        assert_eq!(query_number("Infinity"), None);
        assert_eq!(DemandSort::parse("asc"), DemandSort::Asc);
        assert_eq!(DemandSort::parse(""), DemandSort::Desc);
    }

    #[test]
    fn company_demand_exports_csv() {
        let headers = ["Ключевое слово".to_owned(), "Цена клика, руб.".to_owned()];
        let rows = [row(" пицца", &["12 "]), row(" ", &["1"])];
        assert_eq!(
            demand_csv(&headers, rows.iter().map(|row| (&row.phrase, &row.values))),
            "Ключевое слово,\"Цена клика, руб.\"\r\nпицца,12"
        );
        assert_eq!(
            demand_file_name("Моя Пицца!", "id"),
            "brand-demand-company-моя-пицца.csv"
        );
        assert_eq!(demand_file_name("!!", "id"), "brand-demand-company-id.csv");
    }

    #[test]
    fn mounted_rows_keep_their_places() {
        let keys = |keys: &str| keys.chars().map(String::from).collect::<Vec<_>>();
        for (previous, order, expected) in [
            ("", "cab", "cab"),
            ("abc", "cba", "abc"),
            ("abc", "ca", "ac"),
            // Replaced, replaced and added, replaced and removed.
            ("abc", "cxa", "axc"),
            ("abc", "xycaz", "axcyz"),
            ("abcd", "xda", "axd"),
        ] {
            assert_eq!(slots(&keys(previous), &keys(order)), keys(expected));
        }
    }
}
