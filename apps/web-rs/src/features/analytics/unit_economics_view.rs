//! Unit Economics presentation and editing helpers. Calculator results come
//! from the existing typed API; the shared input DTO supplies its defaults.

use std::collections::HashMap;

use chrono::NaiveDate;
use guru_contracts::unit_model::{
    BaseMaterial, Budget, ExtraMaterial, Individual, Labor, Material, Work,
};
use guru_contracts::{UnitCalculation, UnitIssue, UnitModel};

pub use guru_contracts::unit_model::{CATEGORIES, ROUNDS, UNITS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewState {
    Ready,
    Error,
    Empty,
}

pub fn view_state(calc: &UnitCalculation) -> ViewState {
    if calc.ready {
        ViewState::Ready
    } else if calc.errors.is_empty() {
        ViewState::Empty
    } else {
        ViewState::Error
    }
}

pub fn goal_date(value: Option<NaiveDate>) -> Option<String> {
    value.map(|date| date.format("%d.%m.%Y").to_string())
}

pub fn errors_by_path(errors: &[UnitIssue]) -> HashMap<&str, &UnitIssue> {
    let mut result = HashMap::new();
    for issue in errors {
        if let Some(path) = issue.path.as_deref().filter(|path| !path.is_empty()) {
            result.entry(path).or_insert(issue);
        }
    }
    result
}

pub fn issue_text(
    issue: &UnitIssue,
    prefix: &str,
    translate: impl Fn(&str, &[(&str, &str)]) -> String,
) -> String {
    let code = issue.code.as_str();
    let number = issue
        .number
        .map(|number| number.to_string())
        .unwrap_or_default();
    let label = translate(&format!("{prefix}.issue.{code}"), &[("n", &number)]);
    let Some(positive) = issue.positive else {
        return label;
    };
    let kind = if positive { "positive" } else { "nonNegative" };
    let what = translate(&format!("{prefix}.issue.{kind}"), &[]);
    let max = issue
        .max
        .map(|max| translate(&format!("{prefix}.issue.max"), &[("max", &max.to_string())]))
        .unwrap_or_default();
    format!("{label}: {what}{max}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Materials,
    Labor,
    Budgets,
    BaseMaterials,
    Work,
    ExtraMaterials,
    Individual,
}

impl RowKind {
    pub fn id_prefix(self) -> &'static str {
        match self {
            Self::Materials => "m",
            Self::Labor => "l",
            Self::Budgets => "b",
            Self::BaseMaterials => "bm",
            Self::Work => "w",
            Self::ExtraMaterials => "em",
            Self::Individual => "i",
        }
    }

    pub fn add(self, model: &mut UnitModel, id: String) {
        match self {
            Self::Materials => model.materials.push(Material {
                id,
                unit: "шт.".into(),
                ..Default::default()
            }),
            Self::Labor => model.labor.push(Labor {
                id,
                ..Default::default()
            }),
            Self::Budgets => model.budgets.push(Budget {
                id,
                category: CATEGORIES[0].into(),
                ..Default::default()
            }),
            Self::BaseMaterials => model.product.base_materials.push(BaseMaterial {
                id,
                usage_unit: "шт.".into(),
                loss: "0".into(),
                ..Default::default()
            }),
            Self::Work => model.product.work.push(Work {
                id,
                ..Default::default()
            }),
            Self::ExtraMaterials => model.product.extra_materials.push(ExtraMaterial {
                id,
                unit: "шт.".into(),
                usage_unit: "шт.".into(),
                loss: "0".into(),
                ..Default::default()
            }),
            Self::Individual => model.product.individual.push(Individual {
                id,
                ..Default::default()
            }),
        }
    }

    pub fn remove(self, model: &mut UnitModel, id: &str) {
        match self {
            Self::Materials => model.materials.retain(|row| row.id != id),
            Self::Labor => model.labor.retain(|row| row.id != id),
            Self::Budgets => model.budgets.retain(|row| row.id != id),
            Self::BaseMaterials => model.product.base_materials.retain(|row| row.id != id),
            Self::Work => model.product.work.retain(|row| row.id != id),
            Self::ExtraMaterials => model.product.extra_materials.retain(|row| row.id != id),
            Self::Individual => model.product.individual.retain(|row| row.id != id),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::Cell;

    use guru_contracts::{ProductUnitEconomics, UnitModel};
    use js_sys::{Array, Date, Intl::NumberFormat, Number, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = Number)]
        fn js_number(value: &str) -> f64;
    }

    use super::RowKind;

    thread_local! {
        static AMOUNT: NumberFormat = number_format(0);
        static MONEY: NumberFormat = number_format(2);
        static SEQUENCE: Cell<u32> = const { Cell::new(0) };
    }

    fn number_format(minimum: u8) -> NumberFormat {
        let locales = Array::of1(&JsValue::from_str("ru-RU"));
        let options = Object::new();
        Reflect::set(&options, &"minimumFractionDigits".into(), &minimum.into())
            .expect("number format minimum");
        Reflect::set(&options, &"maximumFractionDigits".into(), &2.into())
            .expect("number format maximum");
        NumberFormat::new(&locales, &options)
    }

    fn formatted(
        format: &'static std::thread::LocalKey<NumberFormat>,
        value: Option<f64>,
    ) -> Option<String> {
        let value = value.filter(|value| value.is_finite())?;
        format.with(|format| {
            format
                .format()
                .call1(&JsValue::UNDEFINED, &value.into())
                .ok()?
                .as_string()
        })
    }

    /// JavaScript `Number(text)`, including its empty-string and whitespace rules.
    pub fn number(text: &str) -> f64 {
        js_number(text)
    }

    pub fn money(value: Option<f64>) -> Option<String> {
        formatted(&MONEY, value).map(|text| format!("{text} ₽"))
    }
    pub fn amount(value: Option<f64>) -> Option<String> {
        formatted(&AMOUNT, value)
    }

    pub fn markup_factor(model: &UnitModel) -> Option<(String, String)> {
        let markup = js_number(&model.pricing.markup.replacen(',', ".", 1));
        Some((amount(Some(markup))?, amount(Some(1.0 + markup / 100.0))?))
    }

    fn base36(value: f64) -> String {
        Number::from(value)
            .to_string_with_radix(36)
            .expect("base 36")
            .into()
    }

    pub fn new_row_id(kind: RowKind) -> String {
        let seq = SEQUENCE.with(|sequence| {
            let value = sequence.get();
            sequence.set(value.wrapping_add(1));
            value
        });
        format!(
            "{}-{}-{}",
            kind.id_prefix(),
            base36(Date::now()),
            base36(seq.into())
        )
    }

    pub fn download(name: &str, text: &str, mime: &str) -> Result<(), JsValue> {
        let document = web_sys::window()
            .and_then(|window| window.document())
            .ok_or_else(|| JsValue::from_str("missing document"))?;
        let anchor = document
            .create_element("a")?
            .dyn_into::<web_sys::HtmlAnchorElement>()?;
        let options = web_sys::BlobPropertyBag::new();
        options.set_type(mime);
        let blob =
            web_sys::Blob::new_with_str_sequence_and_options(&Array::of1(&text.into()), &options)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        anchor.set_href(&url);
        anchor.set_download(name);
        anchor.click();
        web_sys::Url::revoke_object_url(&url)
    }

    fn number_text(value: Option<f64>) -> String {
        value
            .map(|value| {
                Number::from(value)
                    .to_string_with_radix(10)
                    .expect("decimal number")
                    .into()
            })
            .unwrap_or_default()
    }

    fn cell(value: &str) -> String {
        format!("\"{}\"", value.replace('"', "\"\""))
    }

    pub fn csv(
        data: &ProductUnitEconomics,
        prefix: &str,
        translate: impl Fn(&str) -> String,
    ) -> String {
        let c = &data.calc;
        let model = &data.model;
        let rows = [
            ("name", model.product.name.clone()),
            (
                "from",
                data.plan
                    .start
                    .map(|date| date.to_string())
                    .unwrap_or_default(),
            ),
            (
                "to",
                data.plan
                    .end
                    .map(|date| date.to_string())
                    .unwrap_or_default(),
            ),
            ("days", c.period_days.to_string()),
            ("volume", number_text(c.volume)),
            ("totalBuy", number_text(c.total_buy)),
            ("inventory", number_text(c.inventory)),
            ("budgetTotal", number_text(c.budget_total)),
            ("mainCost", number_text(c.main_cost)),
            ("workCost", number_text(c.work_cost)),
            ("budgetPer", number_text(c.budget_per)),
            ("extraCost", number_text(c.extra_cost)),
            ("individual", number_text(c.individual)),
            ("quality", number_text(c.quality)),
            ("full", number_text(c.full)),
            ("markup", model.pricing.markup.clone()),
            ("markupMargin", number_text(c.markup_margin)),
            ("breakEven", number_text(c.break_even)),
            ("markupPrice", number_text(c.markup_price)),
            ("recommended", number_text(c.recommended)),
        ];
        let header = translate(&format!("{prefix}.csv.header"));
        let lines = rows
            .iter()
            .map(|(key, value)| {
                format!(
                    "{};{}",
                    cell(&translate(&format!("{prefix}.csv.{key}"))),
                    cell(value)
                )
            })
            .collect::<Vec<_>>()
            .join("\r\n");
        format!("\u{feff}{header}\r\n{lines}")
    }
}

#[cfg(target_arch = "wasm32")]
pub use browser::{amount, csv, download, markup_factor, money, new_row_id, number};

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::UnitIssueCode;

    #[test]
    fn goal_dates_and_first_error_match_reference() {
        assert_eq!(
            goal_date(NaiveDate::from_ymd_opt(2026, 1, 31)).as_deref(),
            Some("31.01.2026")
        );
        assert_eq!(goal_date(None), None);
        let first = UnitIssue {
            code: UnitIssueCode::Fees,
            max: Some(95),
            number: None,
            path: Some("pricing.fees".into()),
            positive: Some(false),
        };
        let second = UnitIssue {
            code: UnitIssueCode::Markup,
            ..first.clone()
        };
        let issues = [first, second];
        assert_eq!(
            errors_by_path(&issues)["pricing.fees"].code,
            UnitIssueCode::Fees
        );
        let text = issue_text(&issues[0], "p", |key, args| match key {
            "p.issue.fees" => format!("Fees{}", args[0].1),
            "p.issue.nonNegative" => "nonnegative".into(),
            "p.issue.max" => format!(", max {}", args[0].1),
            _ => panic!("unexpected key {key}"),
        });
        assert_eq!(text, "Fees: nonnegative, max 95");
    }

    #[test]
    fn every_row_kind_matches_reference_defaults_and_removes_only_the_id() {
        let mut model = UnitModel::default();
        assert_eq!(model.pricing.round, "100");
        assert_eq!(model.product.kind, "product");
        let kinds = [
            RowKind::Materials,
            RowKind::Labor,
            RowKind::Budgets,
            RowKind::BaseMaterials,
            RowKind::Work,
            RowKind::ExtraMaterials,
            RowKind::Individual,
        ];
        for kind in kinds {
            kind.add(&mut model, "one".into());
            kind.add(&mut model, "two".into());
        }
        assert_eq!(model.materials[0].unit, "шт.");
        assert_eq!(model.budgets[0].category, CATEGORIES[0]);
        assert_eq!(model.product.base_materials[0].loss, "0");
        assert_eq!(model.product.extra_materials[0].usage_unit, "шт.");
        model.materials[1].cost = "500".into();
        model.product.base_materials[1].usage = "2".into();
        for kind in kinds {
            kind.remove(&mut model, "one");
        }
        assert_eq!(model.materials[0].cost, "500");
        assert_eq!(model.product.base_materials[0].usage, "2");
        for kind in kinds {
            kind.remove(&mut model, "two");
        }
        assert_eq!(model, UnitModel::default());
    }
}
