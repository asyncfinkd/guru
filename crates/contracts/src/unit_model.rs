//! Shared Unit Economics input DTOs preserve server defaults and old backup wire forms.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use utoipa::ToSchema;

/// Units of a purchase and of a usage.
pub const UNITS: [&str; 8] = ["м", "м²", "кг", "г", "л", "мл", "шт.", "уп."];

/// «Категория» of a period budget. The second one is advertising: the forecast subtracts it separately.
pub const CATEGORIES: [&str; 4] = [
    "Производственные расходы",
    "Реклама и продажи",
    "Управление и администрация",
    "Другие расходы",
];

/// «Округление цены, ₽».
pub const ROUNDS: [u32; 4] = [10, 50, 100, 500];

/// A value as typed: numbers from an old backup become text.
fn text<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) => s,
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        _ => return Err(D::Error::custom("expected a value")),
    })
}

fn piece() -> String {
    "шт.".to_owned()
}

fn hundred() -> String {
    "100".to_owned()
}

fn product_kind() -> String {
    "product".to_owned()
}

fn production() -> String {
    CATEGORIES[0].to_owned()
}

fn zero() -> String {
    "0".to_owned()
}

/// «Закупленные материалы за период»: one purchased material.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitMaterial)]
pub struct Material {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    /// «Закупка за период, ₽».
    #[serde(default, deserialize_with = "text")]
    pub cost: String,
    /// «Куплено за период».
    #[serde(default, deserialize_with = "text")]
    pub qty: String,
    #[serde(default = "piece", deserialize_with = "text")]
    pub unit: String,
    /// «Остаток на начало».
    #[serde(default, deserialize_with = "text")]
    pub start: String,
    /// «Остаток на конец».
    #[serde(default, deserialize_with = "text")]
    pub end: String,
}

/// «Работа за период»: an employee or an operation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitLabor)]
pub struct Labor {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    /// «Полная стоимость за период, ₽».
    #[serde(default, deserialize_with = "text")]
    pub cost: String,
    /// «Производительные часы за период, ч».
    #[serde(default, deserialize_with = "text")]
    pub hours: String,
}

/// «Бюджет периода».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitBudget)]
pub struct Budget {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    #[serde(default = "production", deserialize_with = "text")]
    pub category: String,
    #[serde(default, deserialize_with = "text")]
    pub amount: String,
}

/// «Материал из общей базы» used by one unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitBaseMaterial)]
pub struct BaseMaterial {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, alias = "materialId", deserialize_with = "text")]
    pub material_id: String,
    #[serde(default, deserialize_with = "text")]
    pub width: String,
    #[serde(default, deserialize_with = "text")]
    pub length: String,
    #[serde(default, deserialize_with = "text")]
    pub usage: String,
    #[serde(default = "piece", alias = "usageUnit", deserialize_with = "text")]
    pub usage_unit: String,
    /// «Технологические потери, %».
    #[serde(default = "zero", deserialize_with = "text")]
    pub loss: String,
}

/// «Работа из общей базы» spent on one unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitWork)]
pub struct Work {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, alias = "laborId", deserialize_with = "text")]
    pub labor_id: String,
    #[serde(default, deserialize_with = "text")]
    pub hours: String,
}

/// «Дополнительный материал».
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitExtraMaterial)]
pub struct ExtraMaterial {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    #[serde(default, deserialize_with = "text")]
    pub cost: String,
    #[serde(default, deserialize_with = "text")]
    pub qty: String,
    #[serde(default = "piece", deserialize_with = "text")]
    pub unit: String,
    #[serde(default, deserialize_with = "text")]
    pub usage: String,
    #[serde(default = "piece", alias = "usageUnit", deserialize_with = "text")]
    pub usage_unit: String,
    #[serde(default = "zero", deserialize_with = "text")]
    pub loss: String,
}

/// «Индивидуальный расход»: a ready cost per unit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitIndividual)]
pub struct Individual {
    #[serde(deserialize_with = "text")]
    pub id: String,
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    /// «Стоимость на одну единицу, ₽».
    #[serde(default, deserialize_with = "text")]
    pub amount: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitProduct)]
pub struct Product {
    /// «Название в расчёте».
    #[serde(default, deserialize_with = "text")]
    pub name: String,
    /// «Тип единицы»: `product` (Изделие) or `service` (Услуга).
    #[serde(default = "product_kind", rename = "type", deserialize_with = "text")]
    pub kind: String,
    #[serde(default, alias = "baseMaterials")]
    pub base_materials: Vec<BaseMaterial>,
    #[serde(default)]
    pub work: Vec<Work>,
    #[serde(default, alias = "extraMaterials")]
    pub extra_materials: Vec<ExtraMaterial>,
    #[serde(default)]
    pub individual: Vec<Individual>,
    /// «Потери качества, ₽/ед.».
    #[serde(default, alias = "qualityLoss", deserialize_with = "text")]
    pub quality_loss: String,
}

impl Default for Product {
    fn default() -> Self {
        Product {
            name: String::new(),
            kind: product_kind(),
            base_materials: Vec::new(),
            work: Vec::new(),
            extra_materials: Vec::new(),
            individual: Vec::new(),
            quality_loss: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitPricing)]
pub struct Pricing {
    /// «Целевая наценка, %».
    #[serde(default, deserialize_with = "text")]
    pub markup: String,
    /// «Комиссии и налоги, %».
    #[serde(default, deserialize_with = "text")]
    pub fees: String,
    /// «Округление цены, ₽».
    #[serde(default = "hundred", deserialize_with = "text")]
    pub round: String,
    /// «Ваша плановая цена, ₽».
    #[serde(default, deserialize_with = "text")]
    pub actual: String,
    #[serde(default, deserialize_with = "text")]
    pub order_units: String,
    #[serde(default, deserialize_with = "text")]
    pub order_revenue: String,
    #[serde(default, deserialize_with = "text")]
    pub order_refunds: String,
    #[serde(default, deserialize_with = "text")]
    pub target_order_profit: String,
}

impl Default for Pricing {
    fn default() -> Self {
        Pricing {
            markup: String::new(),
            fees: String::new(),
            round: hundred(),
            actual: String::new(),
            order_units: String::new(),
            order_revenue: String::new(),
            order_refunds: String::new(),
            target_order_profit: String::new(),
        }
    }
}

/// The calculator record of one product. The period and the sales plan are not part of it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[schema(as = UnitModel)]
pub struct Model {
    #[serde(default)]
    pub materials: Vec<Material>,
    #[serde(default)]
    pub labor: Vec<Labor>,
    #[serde(default)]
    pub budgets: Vec<Budget>,
    #[serde(default)]
    pub product: Product,
    #[serde(default)]
    pub pricing: Pricing,
}
