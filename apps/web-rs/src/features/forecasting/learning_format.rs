//! The links of the learning chain and their values. Port of
//! `learning-format.ts`.

use guru_contracts::{LearningBand, LearningLink};

use super::targets::day;
use crate::features::evaluation::format::fmt_digits;
use crate::i18n::t;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Money,
    Count,
    Rate,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Money => "money",
            Self::Count => "count",
            Self::Rate => "rate",
        }
    }
}

/// The chain in order: a link, its unit and its 5A stage.
pub const LINKS: [(LearningLink, Kind, Option<&str>); 6] = [
    (LearningLink::Budget, Kind::Money, None),
    (LearningLink::Impressions, Kind::Count, Some("aware")),
    (LearningLink::Ctr, Kind::Rate, Some("appeal")),
    (LearningLink::SiteConversion, Kind::Rate, Some("act")),
    (LearningLink::SaleConversion, Kind::Rate, Some("act")),
    (LearningLink::AverageCheck, Kind::Money, Some("act")),
];

pub fn link_info(link: LearningLink) -> (Kind, Option<&'static str>) {
    let own = LINKS.into_iter().find(|(own, ..)| *own == link);
    own.map_or((Kind::Count, None), |(_, kind, stage)| (kind, stage))
}

pub fn none() -> String {
    t("forecasting.learning.nodata")
}

/// A rate in % (two decimals under 1 %), money in whole ₽, a count with two
/// decimals under 10; `none` when there is no number.
pub fn fmt_or(value: Option<f64>, kind: Kind, none: &str) -> String {
    let Some(value) = value.filter(|value| value.is_finite()) else {
        return none.to_owned();
    };
    let number = |value: f64, digits| fmt_digits(Some(&value.to_string()), digits);
    match kind {
        Kind::Rate => {
            let percent = value * 100.0;
            format!("{}%", number(percent, if percent < 1.0 { 2 } else { 1 }))
        }
        Kind::Money => format!("{} ₽", number(value, 0)),
        Kind::Count => number(value, if value < 10.0 { 2 } else { 0 }),
    }
}

pub fn fmt(value: Option<f64>, kind: Kind) -> String {
    fmt_or(value, kind, &none())
}

/// «P10 – P50 – P90», else «P50 (диапазон: недостаточно данных)».
pub fn range_text(band: Option<&LearningBand>, kind: Kind) -> String {
    let finite = |value: Option<f64>| value.filter(|value| value.is_finite());
    let Some((band, p50)) = band.and_then(|band| Some((band, finite(band.p50)?))) else {
        return none();
    };
    let p50 = fmt(Some(p50), kind);
    match (finite(band.p10), finite(band.p90)) {
        (Some(p10), Some(p90)) => {
            format!(
                "{} – {p50} – {}",
                fmt(Some(p10), kind),
                fmt(Some(p90), kind)
            )
        }
        _ => super::learning::tl("noRange", &[("p50", &p50)]),
    }
}

/// The day of a date or of an ISO time.
pub fn date(value: &str, none: &str) -> String {
    let own = value.get(..10).and_then(day);
    own.unwrap_or_else(|| none.to_owned())
}
