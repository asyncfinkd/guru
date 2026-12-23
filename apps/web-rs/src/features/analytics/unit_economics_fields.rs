//! Typed Unit Economics input bindings. Each editable control is identified by
//! a `UnitField`; rows are addressed by their stable ID, so focus and typed
//! text follow the row when an earlier row is removed. `path` returns the
//! React/API input path used by server validation issues (`materials.0.cost`).

use guru_contracts::UnitModel;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialField {
    Name,
    Cost,
    Qty,
    Unit,
    Start,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LaborField {
    Name,
    Cost,
    Hours,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BudgetField {
    Name,
    Category,
    Amount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaseField {
    MaterialId,
    Width,
    Length,
    Usage,
    UsageUnit,
    Loss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkField {
    LaborId,
    Hours,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExtraField {
    Name,
    Cost,
    Qty,
    Unit,
    Usage,
    UsageUnit,
    Loss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IndividualField {
    Name,
    Amount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PricingField {
    Markup,
    Fees,
    Round,
    Actual,
    OrderUnits,
    OrderRevenue,
    OrderRefunds,
    TargetOrderProfit,
}

impl PricingField {
    pub fn key(self) -> &'static str {
        match self {
            Self::Markup => "markup",
            Self::Fees => "fees",
            Self::Round => "round",
            Self::Actual => "actual",
            Self::OrderUnits => "order_units",
            Self::OrderRevenue => "order_revenue",
            Self::OrderRefunds => "order_refunds",
            Self::TargetOrderProfit => "target_order_profit",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum UnitField {
    ProductName,
    ProductType,
    QualityLoss,
    Pricing(PricingField),
    Material(String, MaterialField),
    Labor(String, LaborField),
    Budget(String, BudgetField),
    Base(String, BaseField),
    Work(String, WorkField),
    Extra(String, ExtraField),
    Individual(String, IndividualField),
}

fn position<T>(rows: &[T], id: &str, row_id: impl Fn(&T) -> &str) -> Option<usize> {
    rows.iter().position(|row| row_id(row) == id)
}

// One accessor table generates both the shared and mutable slot lookups.
macro_rules! unit_slot {
    ($name:ident, $($mutability:ident)?) => {
    fn $name<'a>(&self, model: &'a $($mutability)? UnitModel) -> Option<&'a $($mutability)? String> {
        let p = &$($mutability)? model.product;
        Some(match self {
            Self::ProductName => &$($mutability)? p.name,
            Self::ProductType => &$($mutability)? p.kind,
            Self::QualityLoss => &$($mutability)? p.quality_loss,
            Self::Pricing(field) => {
                let pricing = &$($mutability)? model.pricing;
                match field {
                    PricingField::Markup => &$($mutability)? pricing.markup,
                    PricingField::Fees => &$($mutability)? pricing.fees,
                    PricingField::Round => &$($mutability)? pricing.round,
                    PricingField::Actual => &$($mutability)? pricing.actual,
                    PricingField::OrderUnits => &$($mutability)? pricing.order_units,
                    PricingField::OrderRevenue => &$($mutability)? pricing.order_revenue,
                    PricingField::OrderRefunds => &$($mutability)? pricing.order_refunds,
                    PricingField::TargetOrderProfit => &$($mutability)? pricing.target_order_profit,
                }
            }
            Self::Material(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? model.materials).find(|r| &r.id == id)?;
                match field {
                    MaterialField::Name => &$($mutability)? row.name,
                    MaterialField::Cost => &$($mutability)? row.cost,
                    MaterialField::Qty => &$($mutability)? row.qty,
                    MaterialField::Unit => &$($mutability)? row.unit,
                    MaterialField::Start => &$($mutability)? row.start,
                    MaterialField::End => &$($mutability)? row.end,
                }
            }
            Self::Labor(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? model.labor).find(|r| &r.id == id)?;
                match field {
                    LaborField::Name => &$($mutability)? row.name,
                    LaborField::Cost => &$($mutability)? row.cost,
                    LaborField::Hours => &$($mutability)? row.hours,
                }
            }
            Self::Budget(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? model.budgets).find(|r| &r.id == id)?;
                match field {
                    BudgetField::Name => &$($mutability)? row.name,
                    BudgetField::Category => &$($mutability)? row.category,
                    BudgetField::Amount => &$($mutability)? row.amount,
                }
            }
            Self::Base(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? p.base_materials).find(|r| &r.id == id)?;
                match field {
                    BaseField::MaterialId => &$($mutability)? row.material_id,
                    BaseField::Width => &$($mutability)? row.width,
                    BaseField::Length => &$($mutability)? row.length,
                    BaseField::Usage => &$($mutability)? row.usage,
                    BaseField::UsageUnit => &$($mutability)? row.usage_unit,
                    BaseField::Loss => &$($mutability)? row.loss,
                }
            }
            Self::Work(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? p.work).find(|r| &r.id == id)?;
                match field {
                    WorkField::LaborId => &$($mutability)? row.labor_id,
                    WorkField::Hours => &$($mutability)? row.hours,
                }
            }
            Self::Extra(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? p.extra_materials).find(|r| &r.id == id)?;
                match field {
                    ExtraField::Name => &$($mutability)? row.name,
                    ExtraField::Cost => &$($mutability)? row.cost,
                    ExtraField::Qty => &$($mutability)? row.qty,
                    ExtraField::Unit => &$($mutability)? row.unit,
                    ExtraField::Usage => &$($mutability)? row.usage,
                    ExtraField::UsageUnit => &$($mutability)? row.usage_unit,
                    ExtraField::Loss => &$($mutability)? row.loss,
                }
            }
            Self::Individual(id, field) => {
                let row = IntoIterator::into_iter(&$($mutability)? p.individual).find(|r| &r.id == id)?;
                match field {
                    IndividualField::Name => &$($mutability)? row.name,
                    IndividualField::Amount => &$($mutability)? row.amount,
                }
            }
        })
    }

    };
}

impl UnitField {
    /// The input path, or `None` once the row has been removed.
    pub fn path(&self, model: &UnitModel) -> Option<String> {
        let p = &model.product;
        Some(match self {
            Self::ProductName => "product.name".into(),
            Self::ProductType => "product.type".into(),
            Self::QualityLoss => "product.quality_loss".into(),
            Self::Pricing(field) => format!("pricing.{}", field.key()),
            Self::Material(id, field) => {
                let i = position(&model.materials, id, |r| &r.id)?;
                let key = match field {
                    MaterialField::Name => "name",
                    MaterialField::Cost => "cost",
                    MaterialField::Qty => "qty",
                    MaterialField::Unit => "unit",
                    MaterialField::Start => "start",
                    MaterialField::End => "end",
                };
                format!("materials.{i}.{key}")
            }
            Self::Labor(id, field) => {
                let i = position(&model.labor, id, |r| &r.id)?;
                let key = match field {
                    LaborField::Name => "name",
                    LaborField::Cost => "cost",
                    LaborField::Hours => "hours",
                };
                format!("labor.{i}.{key}")
            }
            Self::Budget(id, field) => {
                let i = position(&model.budgets, id, |r| &r.id)?;
                let key = match field {
                    BudgetField::Name => "name",
                    BudgetField::Category => "category",
                    BudgetField::Amount => "amount",
                };
                format!("budgets.{i}.{key}")
            }
            Self::Base(id, field) => {
                let i = position(&p.base_materials, id, |r| &r.id)?;
                let key = match field {
                    BaseField::MaterialId => "material_id",
                    BaseField::Width => "width",
                    BaseField::Length => "length",
                    BaseField::Usage => "usage",
                    BaseField::UsageUnit => "usage_unit",
                    BaseField::Loss => "loss",
                };
                format!("product.base_materials.{i}.{key}")
            }
            Self::Work(id, field) => {
                let i = position(&p.work, id, |r| &r.id)?;
                let key = match field {
                    WorkField::LaborId => "labor_id",
                    WorkField::Hours => "hours",
                };
                format!("product.work.{i}.{key}")
            }
            Self::Extra(id, field) => {
                let i = position(&p.extra_materials, id, |r| &r.id)?;
                let key = match field {
                    ExtraField::Name => "name",
                    ExtraField::Cost => "cost",
                    ExtraField::Qty => "qty",
                    ExtraField::Unit => "unit",
                    ExtraField::Usage => "usage",
                    ExtraField::UsageUnit => "usage_unit",
                    ExtraField::Loss => "loss",
                };
                format!("product.extra_materials.{i}.{key}")
            }
            Self::Individual(id, field) => {
                let i = position(&p.individual, id, |r| &r.id)?;
                let key = match field {
                    IndividualField::Name => "name",
                    IndividualField::Amount => "amount",
                };
                format!("product.individual.{i}.{key}")
            }
        })
    }

    unit_slot!(slot_ref,);
    unit_slot!(slot, mut);

    /// The controlled input value; a removed row reads as empty like React's `get`.
    pub fn get(&self, model: &UnitModel) -> String {
        self.slot_ref(model).cloned().unwrap_or_default()
    }

    /// The edited model. A removed row leaves the model unchanged.
    pub fn set(&self, model: &UnitModel, value: String) -> UnitModel {
        let mut next = model.clone();
        if let Some(slot) = self.slot(&mut next) {
            *slot = value;
        }
        next
    }
}

#[derive(Serialize)]
struct ExportProduct<'a> {
    name: &'a str,
    #[serde(rename = "type")]
    kind: &'a str,
    quality_loss: &'a str,
    base_materials: &'a [guru_contracts::unit_model::BaseMaterial],
    work: &'a [guru_contracts::unit_model::Work],
    extra_materials: &'a [guru_contracts::unit_model::ExtraMaterial],
    individual: &'a [guru_contracts::unit_model::Individual],
}

#[derive(Serialize)]
struct ExportModel<'a> {
    materials: &'a [guru_contracts::unit_model::Material],
    labor: &'a [guru_contracts::unit_model::Labor],
    budgets: &'a [guru_contracts::unit_model::Budget],
    product: ExportProduct<'a>,
    pricing: &'a guru_contracts::unit_model::Pricing,
}

/// `JSON.stringify(complete(model), null, 2)`: React's completed key order puts
/// the product's quality loss before its rows. The conflict draft is exported
/// through the same button before the saved version is loaded.
pub fn export_json(model: &UnitModel) -> String {
    let p = &model.product;
    serde_json::to_string_pretty(&ExportModel {
        materials: &model.materials,
        labor: &model.labor,
        budgets: &model.budgets,
        product: ExportProduct {
            name: &p.name,
            kind: &p.kind,
            quality_loss: &p.quality_loss,
            base_materials: &p.base_materials,
            work: &p.work,
            extra_materials: &p.extra_materials,
            individual: &p.individual,
        },
        pricing: &model.pricing,
    })
    .expect("serialize unit model")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::analytics::unit_economics_view::RowKind;

    #[test]
    fn row_bindings_follow_stable_ids_and_report_server_paths() {
        let mut model = UnitModel::default();
        RowKind::Materials.add(&mut model, "m-a".into());
        RowKind::Materials.add(&mut model, "m-b".into());
        RowKind::BaseMaterials.add(&mut model, "bm-a".into());
        let cost = UnitField::Material("m-b".into(), MaterialField::Cost);
        assert_eq!(cost.path(&model).as_deref(), Some("materials.1.cost"));
        model = cost.set(&model, "1,5".into());
        assert_eq!(model.materials[1].cost, "1,5");
        RowKind::Materials.remove(&mut model, "m-a");
        assert_eq!(cost.path(&model).as_deref(), Some("materials.0.cost"));
        assert_eq!(cost.get(&model), "1,5");
        let usage = UnitField::Base("bm-a".into(), BaseField::UsageUnit);
        assert_eq!(
            usage.path(&model).as_deref(),
            Some("product.base_materials.0.usage_unit")
        );
        assert_eq!(usage.get(&model), "шт.");
        let removed = UnitField::Material("m-a".into(), MaterialField::Cost);
        assert_eq!(removed.path(&model), None);
        assert_eq!(removed.get(&model), "");
        assert_eq!(removed.set(&model, "9".into()), model);
        let fees = UnitField::Pricing(PricingField::Fees);
        assert_eq!(fees.path(&model).as_deref(), Some("pricing.fees"));
        assert_eq!(fees.set(&model, "-".into()).pricing.fees, "-");
        assert_eq!(
            UnitField::ProductType.path(&model).as_deref(),
            Some("product.type")
        );
        assert_eq!(UnitField::ProductType.get(&model), "product");
    }

    #[test]
    fn exported_json_matches_react_completed_key_order() {
        let mut model = UnitModel::default();
        RowKind::Individual.add(&mut model, "i-1".into());
        model.product.quality_loss = "5".into();
        model.product.name = "Товар \"А\"".into();
        let text = export_json(&model);
        let product = text.find("\"product\"").unwrap();
        let quality = text.find("\"quality_loss\"").unwrap();
        let rows = text.find("\"base_materials\"").unwrap();
        assert!(product < quality && quality < rows);
        assert!(text.starts_with("{\n  \"materials\": [],\n  \"labor\": [],"));
        assert!(text.contains("\"name\": \"Товар \\\"А\\\"\""));
        assert!(text.contains(
            "\"individual\": [\n      {\n        \"id\": \"i-1\",\n        \"name\": \"\",\n        \"amount\": \"\"\n      }\n    ]"
        ));
        let parsed: UnitModel = serde_json::from_str(&text).unwrap();
        assert_eq!(parsed, model);
    }
}
