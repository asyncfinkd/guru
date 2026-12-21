//! Gate 1 «Юнит-экономика · Продукт/Услуга»: the Brown price calculator of one product
//! (legacy `GuruBrownCalculator` in `platform-relations.js`, page `prototip_roi_brown.html`).
//! Rules: docs/domain/01-gates-0-2.md «Юнит-экономика · Продукт/Услуга».
//!
//! Inputs are kept as typed (text); numbers are read the legacy way (`n`: empty → none, «,» → «.»).
//! The period and the sales plan come from the product's business goal («linked» calculator).

use chrono::NaiveDate;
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
const ADVERTISING: &str = "Реклама и продажи";

/// «Округление цены, ₽».
pub const ROUNDS: [u32; 4] = [10, 50, 100, 500];

const MAX_ROWS: usize = 200;
const MAX_TEXT: usize = 1000;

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

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InputError {
    #[error("Слишком много строк в расчёте")]
    TooManyRows,
    #[error("Слишком длинное значение")]
    TooLong,
    #[error("Выберите единицу измерения из списка")]
    Unit,
    #[error("Выберите категорию расходов из списка")]
    Category,
    #[error("Тип единицы: изделие или услуга")]
    Kind,
    #[error("У каждой строки должен быть идентификатор")]
    Id,
}

fn check_text(values: &[&str]) -> Result<(), InputError> {
    if values.iter().any(|v| v.chars().count() > MAX_TEXT) {
        return Err(InputError::TooLong);
    }
    Ok(())
}

fn check_unit(unit: &str) -> Result<(), InputError> {
    if UNITS.contains(&unit) {
        Ok(())
    } else {
        Err(InputError::Unit)
    }
}

fn check_id(id: &str) -> Result<(), InputError> {
    if id.trim().is_empty() || id.len() > 100 {
        Err(InputError::Id)
    } else {
        Ok(())
    }
}

/// Checks a model before saving: sizes, units, categories and the unit type.
pub fn validate(m: &Model) -> Result<(), InputError> {
    let p = &m.product;
    if [
        m.materials.len(),
        m.labor.len(),
        m.budgets.len(),
        p.base_materials.len(),
        p.work.len(),
        p.extra_materials.len(),
        p.individual.len(),
    ]
    .iter()
    .any(|n| *n > MAX_ROWS)
    {
        return Err(InputError::TooManyRows);
    }
    check_text(&[&p.name, &p.quality_loss])?;
    let pr = &m.pricing;
    check_text(&[
        &pr.markup,
        &pr.fees,
        &pr.round,
        &pr.actual,
        &pr.order_units,
        &pr.order_revenue,
        &pr.order_refunds,
        &pr.target_order_profit,
    ])?;
    if p.kind != "product" && p.kind != "service" {
        return Err(InputError::Kind);
    }
    for x in &m.materials {
        check_id(&x.id)?;
        check_text(&[&x.name, &x.cost, &x.qty, &x.start, &x.end])?;
        check_unit(&x.unit)?;
    }
    for x in &m.labor {
        check_id(&x.id)?;
        check_text(&[&x.name, &x.cost, &x.hours])?;
    }
    for x in &m.budgets {
        check_id(&x.id)?;
        check_text(&[&x.name, &x.amount])?;
        if !CATEGORIES.contains(&x.category.as_str()) {
            return Err(InputError::Category);
        }
    }
    for x in &p.base_materials {
        check_id(&x.id)?;
        check_text(&[&x.material_id, &x.width, &x.length, &x.usage, &x.loss])?;
        check_unit(&x.usage_unit)?;
    }
    for x in &p.work {
        check_id(&x.id)?;
        check_text(&[&x.labor_id, &x.hours])?;
    }
    for x in &p.extra_materials {
        check_id(&x.id)?;
        check_text(&[&x.name, &x.cost, &x.qty, &x.usage, &x.loss])?;
        check_unit(&x.unit)?;
        check_unit(&x.usage_unit)?;
    }
    for x in &p.individual {
        check_id(&x.id)?;
        check_text(&[&x.name, &x.amount])?;
    }
    Ok(())
}

/// The first opening of a product's calculator (legacy URL parameters `name`, `type`, `price`).
pub fn seeded(name: &str, service: bool, card_price: &str) -> Model {
    let mut m = Model::default();
    m.product.name = name.to_owned();
    m.product.kind = if service { "service" } else { "product" }.to_owned();
    m.pricing.actual = known_number(card_price);
    m
}

/// A plain price from a page («1 290 ₽» → «1290»), else empty (legacy `knownNumber`).
pub fn known_number(raw: &str) -> String {
    let mut s: String = raw
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{202f}')
        .collect();
    for suffix in ["₽", "руб.", "руб"] {
        if let Some(rest) = s.strip_suffix(suffix) {
            s = rest.to_owned();
            break;
        }
    }
    let s = s.replacen(',', ".", 1);
    let mut parts = s.splitn(2, '.');
    let whole = parts.next().unwrap_or("");
    let frac = parts.next();
    let digits = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    if digits(whole) && frac.is_none_or(digits) {
        s
    } else {
        String::new()
    }
}

/// The period and the sales plan from the product's business goal (`uv130GoalPlan`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
    /// «План продаж, ед.»: the sales target when the goal's metric is sales, else «Плановые продажи».
    pub volume: Option<f64>,
    /// The goal's metric is sales.
    pub sales: bool,
}

/// The volume legacy accepts: a whole number from 1 up to the safe integer limit.
pub fn plan_volume(v: Option<f64>) -> Option<f64> {
    v.filter(|v| v.fract() == 0.0 && *v >= 1.0 && *v <= 9_007_199_254_740_991.0)
}

/// Legacy `n`: empty → none; «,» reads as «.».
fn n(v: &str) -> f64 {
    let t = v.trim();
    if t.is_empty() {
        return f64::NAN;
    }
    t.replacen(',', ".", 1).parse().unwrap_or(f64::NAN)
}

/// Legacy `optional`: empty → 0.
fn optional(v: &str) -> f64 {
    if v.trim().is_empty() { 0.0 } else { n(v) }
}

/// Legacy `pct`: a percentage up to `max`, as a share.
fn pct(v: &str, max: f64) -> f64 {
    let x = optional(v);
    if x.is_nan() { x } else { x.min(max) / 100.0 }
}

/// Legacy `x || .05`: a zero or missing divisor becomes 5 %.
fn or_05(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() { 0.05 } else { v }
}

/// JS `Math.max`: none when either is none.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

/// A number above zero (none is not).
fn positive(v: f64) -> bool {
    v > 0.0
}

fn filled(v: &str) -> bool {
    !v.trim().is_empty()
}

fn fin(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn sum(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0, |s, x| s + x)
}

/// (group, factor) of a unit (legacy `UNIT_META`).
fn unit_meta(unit: &str) -> Option<(&'static str, f64)> {
    Some(match unit {
        "м" => ("length", 1.0),
        "м²" => ("area", 1.0),
        "кг" => ("mass", 1.0),
        "г" => ("mass", 0.001),
        "л" => ("volume", 1.0),
        "мл" => ("volume", 0.001),
        "шт." => ("piece", 1.0),
        "уп." => ("pack", 1.0),
        _ => return None,
    })
}

/// The units of the same group as `purchase` (the usage choices).
pub fn usage_units(purchase: &str) -> Vec<String> {
    let group = unit_meta(purchase).map(|m| m.0);
    UNITS
        .iter()
        .filter(|u| unit_meta(u).map(|m| m.0) == group)
        .map(|u| (*u).to_owned())
        .collect()
}

/// The usage unit actually applied: the chosen one when it is of the purchase's group, else the purchase unit.
fn usage_unit(selected: &str, purchase: &str) -> String {
    match (unit_meta(selected), unit_meta(purchase)) {
        (Some(s), Some(p)) if s.0 == p.0 => selected.to_owned(),
        _ => purchase.to_owned(),
    }
}

fn factor(unit: &str) -> f64 {
    unit_meta(unit).map_or(f64::NAN, |m| m.1)
}

/// Days of the period, both ends included (0 without a valid range).
pub fn period_days(plan: &Plan) -> i64 {
    match (plan.start, plan.end) {
        (Some(s), Some(e)) if e >= s => (e - s).num_days() + 1,
        _ => 0,
    }
}

/// What a check of the calculator is about (the label; the web words it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = UnitIssueCode)]
pub enum IssueCode {
    /// «Стоимость материала N».
    MaterialCost,
    /// «Количество материала N».
    MaterialQty,
    /// «Стоимость работы N».
    LaborCost,
    /// «Часы работы N».
    LaborHours,
    /// «Бюджет N».
    Budget,
    /// «Хотя бы одна статья себестоимости изделия или услуги».
    NoCost,
    /// «Выберите основной материал N».
    BasePick,
    /// «Расход основного материала N».
    BaseUsage,
    /// «Длина материала N».
    BaseLength,
    /// «Потери материала N».
    BaseLoss,
    /// «Выберите работу N».
    WorkPick,
    /// «Часы на изделие N».
    WorkHours,
    /// «Стоимость дополнительного материала N».
    ExtraCost,
    /// «Купленное количество N».
    ExtraQty,
    /// «Расход дополнительного материала N».
    ExtraUsage,
    /// «Потери дополнительного материала N».
    ExtraLoss,
    /// «Расход на единицу N».
    Individual,
    /// «Потери качества, ₽».
    Quality,
    /// «Сверьте готовую себестоимость и подробные статьи…».
    Overlap,
    /// «Период и план продаж для распределения общих расходов».
    BudgetPlan,
    /// «Комиссии и налоги, %».
    Fees,
    /// «Ваша плановая цена, ₽».
    Actual,
    /// «Итоговая цена за единицу, ₽».
    SalePrice,
    /// «Укажите даты периода: окончание не раньше начала.».
    Period,
    /// «План продаж, ед.».
    Volume,
    /// «Даты периода для распределения общих расходов».
    BudgetDates,
    /// «План продаж для распределения общих расходов».
    BudgetVolume,
    /// «Целевая наценка, %».
    Markup,
    /// «Даты расчётного периода» (only in the checklist).
    Dates,
}

/// A missing value (no `problem`) or a wrong one.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = UnitIssue)]
pub struct Issue {
    pub code: IssueCode,
    /// The row number (from 1) for row checks.
    pub number: Option<usize>,
    /// For a wrong number: «нужно число больше нуля» (true) or «нужно неотрицательное число».
    pub positive: Option<bool>,
    /// «, не больше N».
    pub max: Option<u32>,
    /// The input it belongs to (`materials.0.cost`, `pricing.fees`, …).
    pub path: Option<String>,
}

impl Issue {
    fn new(code: IssueCode) -> Issue {
        Issue {
            code,
            number: None,
            positive: None,
            max: None,
            path: None,
        }
    }
    fn row(code: IssueCode, i: usize) -> Issue {
        Issue {
            number: Some(i + 1),
            ..Issue::new(code)
        }
    }
    fn at(mut self, path: impl Into<String>) -> Issue {
        self.path = Some(path.into());
        self
    }
}

#[derive(Default)]
struct Checks {
    missing: Vec<Issue>,
    errors: Vec<Issue>,
}

impl Checks {
    /// Legacy `requireNumber`.
    fn number(&mut self, value: &str, issue: Issue, positive: bool, max: Option<u32>) {
        if !filled(value) {
            self.missing.push(issue);
            return;
        }
        let x = n(value);
        if !x.is_finite()
            || x < 0.0
            || (positive && x == 0.0)
            || max.is_some_and(|m| x > f64::from(m))
        {
            self.errors.push(Issue {
                positive: Some(positive),
                max,
                ..issue
            });
        }
    }
    fn gaps(&self) -> Vec<Issue> {
        self.missing.iter().chain(&self.errors).cloned().collect()
    }
}

/// «Закупленный материал» results.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = UnitMaterialResult)]
pub struct MaterialResult {
    /// «Стоимость единицы материала».
    pub unit_cost: Option<f64>,
    /// «Капитал в остатке».
    pub capital: Option<f64>,
}

/// A per-unit row result: its value and, for materials, the usage unit applied and the choices.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = UnitRowResult)]
pub struct RowResult {
    pub value: Option<f64>,
    /// The purchase unit (base materials: of the chosen material).
    pub purchase_unit: String,
    pub usage_unit: String,
    /// Usage units of the purchase unit's group.
    pub usage_units: Vec<String>,
    /// The material is bought by area: width × length instead of a usage.
    pub area: bool,
}

/// «Проверьте цену…» under «Финансовый результат» (legacy `priceStatus`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schema(as = UnitPriceStatus)]
pub enum PriceStatus {
    /// «Прибыль по вашей цене рассчитана. Для расчётной цены…».
    ProfitOnly,
    /// «Для решения по цене заполните недостающее и исправьте ошибки ввода.».
    Incomplete,
    /// «Проверьте расчётную цену X на рынке…».
    Check { amount: f64 },
    /// «Для сравнения цен нужна положительная плановая цена.».
    NotPositive,
    /// «Цена ниже безубыточности на X…» (alarm).
    BelowBreakEven { amount: f64 },
    /// «Затраты покрыты, целевая наценка не достигнута…».
    BelowMarkup { amount: f64 },
    /// «Целевая наценка достигнута. До округлённого ориентира: X…».
    BelowRecommended { amount: f64 },
    /// «Цена покрывает затраты и целевую наценку. Запас к расчётной цене: X…».
    Covers { amount: f64 },
}

/// «Не начато» / «В работе» / «Готово» of a calculator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = UnitStatus)]
pub enum Status {
    NotStarted,
    InProgress,
    Ready,
}

/// What the calculator shows for a model and a plan.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[schema(as = UnitCalculation)]
pub struct Calc {
    pub period_days: i64,
    /// «План продаж, ед.».
    pub volume: Option<f64>,
    /// «Годовой объём при том же темпе, ед.».
    pub annual: Option<f64>,
    pub materials: Vec<MaterialResult>,
    /// «Стоимость часа» per labor row.
    pub labor: Vec<Option<f64>>,
    /// «Бюджет на единицу» per budget row.
    pub budgets: Vec<Option<f64>>,
    pub base: Vec<RowResult>,
    pub work: Vec<Option<f64>>,
    pub extra: Vec<RowResult>,
    /// «Закупка материалов за период, ₽».
    pub total_buy: Option<f64>,
    /// «Капитал в запасах, ₽».
    pub inventory: Option<f64>,
    /// «Все общие бюджеты периода, ₽».
    pub budget_total: Option<f64>,
    /// «Из чего складывается себестоимость».
    pub main_cost: Option<f64>,
    pub work_cost: Option<f64>,
    pub budget_per: Option<f64>,
    pub extra_cost: Option<f64>,
    pub individual: Option<f64>,
    pub quality: Option<f64>,
    /// «Себестоимость одной продажи, ₽» (none until the cost is complete).
    pub full: Option<f64>,
    /// Why the cost is not complete.
    pub cost_gaps: Vec<Issue>,
    /// «Цена без убытка, ₽».
    pub break_even: Option<f64>,
    /// «Цена с целевой наценкой, ₽».
    pub markup_price: Option<f64>,
    pub markup_margin: Option<f64>,
    /// «Расчётная цена продажи, ₽».
    pub recommended: Option<f64>,
    /// Your price is set: the plan uses it.
    pub fixed_price: bool,
    /// The plan's price per sale.
    pub price: Option<f64>,
    /// «Выручка за период, ₽».
    pub plan_revenue: Option<f64>,
    /// «Прибыль за период, ₽».
    pub plan_profit: Option<f64>,
    /// «Маржинальность плана, %».
    pub plan_margin: Option<f64>,
    /// Why the profit is not computed («Для расчёта прибыли отсутствуют данные · …»).
    pub sale_gaps: Vec<Issue>,
    pub price_status: PriceStatus,
    /// The markup equals your price: «Сохранена наценка N%…».
    pub markup_matches_price: bool,
    /// «Расчёт готов».
    pub ready: bool,
    /// Wrong inputs shown (the period error is hidden while no date is set).
    pub errors: Vec<Issue>,
    /// «Для полного расчёта укажите:».
    pub checklist: Vec<Issue>,
    /// The values published to the forecast (none until ready).
    pub published: Option<Published>,
    /// Advertising cost limits for the explicitly confirmed planned order.
    pub order_economics: OrderEconomics,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct OrderEconomics {
    pub units: Option<f64>,
    pub revenue: Option<f64>,
    pub costs_before_advertising: Option<f64>,
    pub break_even_cpa: Option<f64>,
    pub target_profit: Option<f64>,
    pub allowed_cpa: Option<f64>,
}

fn confirmed_nonnegative(raw: &str) -> Option<f64> {
    fin(n(raw)).filter(|value| *value >= 0.0)
}

fn order_economics(pricing: &Pricing, unit_cost: f64, fees: f64) -> OrderEconomics {
    let units = plan_volume(fin(n(&pricing.order_units)));
    let revenue = units.and_then(|units| {
        if units == 1.0 {
            let price = confirmed_nonnegative(&pricing.actual).filter(|price| *price > 0.0)?;
            let refunds = confirmed_nonnegative(&pricing.order_refunds)?;
            (refunds <= price).then_some(price - refunds)
        } else {
            confirmed_nonnegative(&pricing.order_revenue)
        }
    });
    let costs_before_advertising = units.zip(revenue).and_then(|(units, revenue)| {
        fin(unit_cost * units + revenue * fees).filter(|cost| *cost >= 0.0)
    });
    let break_even_cpa = revenue
        .zip(costs_before_advertising)
        .map(|(revenue, costs)| revenue - costs);
    let target_profit = confirmed_nonnegative(&pricing.target_order_profit);
    let allowed_cpa = break_even_cpa
        .zip(target_profit)
        .map(|(margin, target)| margin - target);
    OrderEconomics {
        units,
        revenue,
        costs_before_advertising,
        break_even_cpa,
        target_profit,
        allowed_cpa,
    }
}

/// «Цена для прогноза» and «Маржинальность для прогноза, %».
#[derive(Debug, Clone, Copy, PartialEq, Serialize, ToSchema)]
#[schema(as = UnitPublished)]
pub struct Published {
    pub aov: f64,
    pub margin_percent: f64,
}

/// «Сверьте готовую себестоимость…» (legacy `hasCostOverlap` without a sourced row): a detailed cost and a
/// ready one named like the whole cost.
fn overlap(p: &Product) -> bool {
    let detailed =
        !p.base_materials.is_empty() || !p.work.is_empty() || !p.extra_materials.is_empty();
    detailed
        && p.individual
            .iter()
            .any(|r| whole_cost_name(&r.name) && n(&r.amount) > 0.0)
}

/// `/(себестоим|все.{0,8}затрат|готов.{0,8}затрат)/i`.
fn whole_cost_name(name: &str) -> bool {
    let s: Vec<char> = name.to_lowercase().chars().collect();
    let at = |i: usize, w: &str| {
        let w: Vec<char> = w.chars().collect();
        s.len() >= i + w.len() && s[i..i + w.len()] == w[..]
    };
    let near = |a: &str, b: &str| {
        let a_len = a.chars().count();
        (0..s.len()).any(|i| {
            at(i, a)
                && (0..=8).any(|gap| {
                    let j = i + a_len + gap;
                    !s[i + a_len..j.min(s.len())].contains(&'\n') && at(j, b)
                })
        })
    };
    (0..s.len()).any(|i| at(i, "себестоим")) || near("все", "затрат") || near("готов", "затрат")
}

/// Legacy `calculate` plus the page's derived values (`render`, `priceStatus`, `publishedEconomics`).
pub fn calculate(m: &Model, plan: &Plan) -> Calc {
    let p = &m.product;
    let pr = &m.pricing;
    let days = period_days(plan);
    let volume_text = plan.volume.map(|v| v.to_string()).unwrap_or_default();
    let volume = n(&volume_text);
    let annual = volume
        * if days > 0 {
            365.0 / days as f64
        } else {
            f64::NAN
        };

    let mats: Vec<(f64, f64)> = m
        .materials
        .iter()
        .map(|x| {
            let unit_cost = if n(&x.qty) > 0.0 {
                n(&x.cost) / n(&x.qty)
            } else {
                f64::NAN
            };
            let avg = (n(&x.start) + n(&x.end)) / 2.0;
            (unit_cost, avg * unit_cost)
        })
        .collect();
    let hour_costs: Vec<f64> = m
        .labor
        .iter()
        .map(|x| {
            if n(&x.hours) > 0.0 {
                n(&x.cost) / n(&x.hours)
            } else {
                f64::NAN
            }
        })
        .collect();
    let total_buy = sum(m.materials.iter().map(|x| n(&x.cost)));
    let inventory = sum(mats.iter().map(|x| x.1));
    let budget_total = sum(m.budgets.iter().map(|x| n(&x.amount)));
    let budget_per = if m.budgets.is_empty() {
        0.0
    } else if volume > 0.0 {
        budget_total / volume
    } else {
        f64::NAN
    };

    let base: Vec<(RowResult, f64)> = p
        .base_materials
        .iter()
        .map(|x| {
            let found = m.materials.iter().position(|y| y.id == x.material_id);
            let purchase = found
                .map_or("шт.", |i| m.materials[i].unit.as_str())
                .to_owned();
            let purchase = if purchase.is_empty() {
                "шт.".to_owned()
            } else {
                purchase
            };
            let area = unit_meta(&purchase).is_some_and(|m| m.0 == "area");
            let selected = if area {
                "м²".to_owned()
            } else if x.usage_unit.is_empty() {
                purchase.clone()
            } else {
                x.usage_unit.clone()
            };
            let usage = usage_unit(&selected, &purchase);
            let raw = if area {
                n(&x.width) * n(&x.length)
            } else {
                n(&x.usage)
            };
            let in_purchase = raw * factor(&usage) / factor(&purchase);
            let used = in_purchase / or_05(1.0 - pct(&x.loss, 95.0));
            let value = found.map_or(f64::NAN, |i| mats[i].0) * used;
            (
                RowResult {
                    value: fin(value),
                    usage_units: usage_units(&purchase),
                    purchase_unit: purchase,
                    usage_unit: usage,
                    area,
                },
                value,
            )
        })
        .collect();
    let work: Vec<f64> = p
        .work
        .iter()
        .map(|x| {
            let l = m.labor.iter().position(|y| y.id == x.labor_id);
            l.map_or(f64::NAN, |i| hour_costs[i]) * n(&x.hours)
        })
        .collect();
    let extra: Vec<(RowResult, f64)> = p
        .extra_materials
        .iter()
        .map(|x| {
            let cost = if n(&x.qty) > 0.0 {
                n(&x.cost) / n(&x.qty)
            } else {
                f64::NAN
            };
            let selected = if x.usage_unit.is_empty() {
                &x.unit
            } else {
                &x.usage_unit
            };
            let usage = usage_unit(selected, &x.unit);
            let in_purchase = n(&x.usage) * factor(&usage) / factor(&x.unit);
            let used = in_purchase / or_05(1.0 - pct(&x.loss, 95.0));
            let value = cost * used;
            (
                RowResult {
                    value: fin(value),
                    purchase_unit: x.unit.clone(),
                    usage_units: usage_units(&x.unit),
                    usage_unit: usage,
                    area: false,
                },
                value,
            )
        })
        .collect();

    let main_cost = sum(base.iter().map(|x| x.1));
    let work_cost = sum(work.iter().copied());
    let extra_cost = sum(extra.iter().map(|x| x.1));
    let individual = sum(p.individual.iter().map(|x| n(&x.amount)));
    let quality = optional(&p.quality_loss);
    let full = main_cost + work_cost + budget_per + extra_cost + individual + quality;

    let fee = pct(&pr.fees, 95.0);
    let markup = n(&pr.markup);
    let break_even = full / or_05(1.0 - fee);
    let markup_price = full * (1.0 + markup / 100.0) / or_05(1.0 - fee);
    let markup_net = markup_price * (1.0 - fee);
    let markup_margin = if markup_price > 0.0 {
        (markup_net - full) / markup_price
    } else {
        f64::NAN
    };
    let raw = js_max(break_even, markup_price);
    let round = n(&pr.round);
    let step = if ROUNDS.iter().any(|r| f64::from(*r) == round) {
        round
    } else {
        100.0
    };
    let recommended = (raw / step).ceil() * step;

    let used_materials: Vec<&str> = p
        .base_materials
        .iter()
        .map(|x| x.material_id.as_str())
        .collect();
    let used_labor: Vec<&str> = p.work.iter().map(|x| x.labor_id.as_str()).collect();
    let mut c = Checks::default();
    let inventory_checks = |c: &mut Checks, used: bool| {
        for (i, x) in m.materials.iter().enumerate() {
            if used_materials.contains(&x.id.as_str()) != used {
                continue;
            }
            c.number(
                &x.cost,
                Issue::row(IssueCode::MaterialCost, i).at(format!("materials.{i}.cost")),
                false,
                None,
            );
            c.number(
                &x.qty,
                Issue::row(IssueCode::MaterialQty, i).at(format!("materials.{i}.qty")),
                true,
                None,
            );
        }
        for (i, x) in m.labor.iter().enumerate() {
            if used_labor.contains(&x.id.as_str()) != used {
                continue;
            }
            c.number(
                &x.cost,
                Issue::row(IssueCode::LaborCost, i).at(format!("labor.{i}.cost")),
                false,
                None,
            );
            c.number(
                &x.hours,
                Issue::row(IssueCode::LaborHours, i).at(format!("labor.{i}.hours")),
                true,
                None,
            );
        }
    };
    inventory_checks(&mut c, true);
    for (i, x) in m.budgets.iter().enumerate() {
        c.number(
            &x.amount,
            Issue::row(IssueCode::Budget, i).at(format!("budgets.{i}.amount")),
            false,
            None,
        );
    }
    if p.base_materials.is_empty()
        && p.work.is_empty()
        && p.extra_materials.is_empty()
        && p.individual.is_empty()
    {
        c.missing.push(Issue::new(IssueCode::NoCost));
    }
    for (i, (x, (r, _))) in p.base_materials.iter().zip(&base).enumerate() {
        if !m.materials.iter().any(|y| y.id == x.material_id) {
            c.errors.push(Issue::row(IssueCode::BasePick, i));
        }
        c.number(
            if r.area { &x.width } else { &x.usage },
            Issue::row(IssueCode::BaseUsage, i),
            false,
            None,
        );
        if r.area {
            c.number(&x.length, Issue::row(IssueCode::BaseLength, i), false, None);
        }
        if filled(&x.loss) {
            c.number(&x.loss, Issue::row(IssueCode::BaseLoss, i), false, Some(95));
        }
    }
    for (i, x) in p.work.iter().enumerate() {
        if !m.labor.iter().any(|y| y.id == x.labor_id) {
            c.errors.push(Issue::row(IssueCode::WorkPick, i));
        }
        c.number(&x.hours, Issue::row(IssueCode::WorkHours, i), false, None);
    }
    for (i, x) in p.extra_materials.iter().enumerate() {
        c.number(&x.cost, Issue::row(IssueCode::ExtraCost, i), false, None);
        c.number(&x.qty, Issue::row(IssueCode::ExtraQty, i), true, None);
        c.number(&x.usage, Issue::row(IssueCode::ExtraUsage, i), false, None);
        if filled(&x.loss) {
            c.number(
                &x.loss,
                Issue::row(IssueCode::ExtraLoss, i),
                false,
                Some(95),
            );
        }
    }
    for (i, x) in p.individual.iter().enumerate() {
        c.number(
            &x.amount,
            Issue::row(IssueCode::Individual, i).at(format!("product.individual.{i}.amount")),
            false,
            None,
        );
    }
    if filled(&p.quality_loss) {
        c.number(
            &p.quality_loss,
            Issue::new(IssueCode::Quality).at("product.qualityLoss"),
            false,
            None,
        );
    }
    if overlap(p) {
        c.errors.push(Issue::new(IssueCode::Overlap));
    }
    let mut cost_gaps = c.gaps();
    if !m.budgets.is_empty() && (days == 0 || !positive(volume)) {
        cost_gaps.push(Issue::new(IssueCode::BudgetPlan));
    }
    let cost_ready = cost_gaps.is_empty() && full.is_finite();
    // The economic ceiling does not depend on planned advertising spend. A sales
    // volume is needed only to allocate non-advertising period expenses.
    let non_ad_budgets: Vec<_> = m
        .budgets
        .iter()
        .filter(|row| row.category != ADVERTISING)
        .collect();
    let non_ad_costs_complete = cost_gaps.iter().all(|gap| match gap.code {
        IssueCode::Budget => gap
            .number
            .and_then(|number| m.budgets.get(number - 1))
            .is_some_and(|budget| budget.category == ADVERTISING),
        IssueCode::BudgetPlan => non_ad_budgets.is_empty(),
        _ => false,
    });
    let non_ad_per = if non_ad_budgets.is_empty() {
        0.0
    } else {
        sum(non_ad_budgets.iter().map(|row| n(&row.amount))) / volume
    };
    let cost_before_advertising = if non_ad_costs_complete {
        main_cost + work_cost + extra_cost + individual + quality + non_ad_per
    } else {
        f64::NAN
    };

    c.number(
        &pr.fees,
        Issue::new(IssueCode::Fees).at("pricing.fees"),
        false,
        Some(95),
    );
    if filled(&pr.actual) {
        c.number(
            &pr.actual,
            Issue::new(IssueCode::Actual).at("pricing.actual"),
            true,
            None,
        );
    }
    let mut sale_gaps = c.gaps();
    if !filled(&pr.actual) {
        sale_gaps.push(Issue::new(IssueCode::SalePrice));
    }
    if days == 0 {
        c.errors
            .push(Issue::new(IssueCode::Period).at("business.periodEnd"));
    }
    c.number(
        &volume_text,
        Issue::new(IssueCode::Volume).at("business.volume"),
        true,
        None,
    );
    if !m.budgets.is_empty() {
        if days == 0 {
            sale_gaps.push(Issue::new(IssueCode::BudgetDates));
        }
        if !(positive(volume) && volume.is_finite()) {
            sale_gaps.push(Issue::new(IssueCode::BudgetVolume));
        }
    }
    let sale_price = n(&pr.actual);
    let net_profit = if sale_gaps.is_empty() {
        sale_price - sale_price * fee - full
    } else {
        f64::NAN
    };
    inventory_checks(&mut c, false);
    c.number(
        &pr.markup,
        Issue::new(IssueCode::Markup).at("pricing.markup"),
        false,
        None,
    );
    let ready = c.missing.is_empty() && c.errors.is_empty() && full.is_finite();
    let fees = n(&pr.fees);
    let break_even_ready = cost_ready && fees.is_finite() && (0.0..=95.0).contains(&fees);
    let markup_ready = break_even_ready && markup.is_finite() && markup >= 0.0;
    let ad_per = if volume > 0.0 {
        sum(m
            .budgets
            .iter()
            .filter(|x| x.category == ADVERTISING)
            .map(|x| n(&x.amount)))
            / volume
    } else {
        f64::NAN
    };

    let shown_full = if cost_ready { full } else { f64::NAN };
    let break_even = if break_even_ready {
        break_even
    } else {
        f64::NAN
    };
    let markup_price = if markup_ready { markup_price } else { f64::NAN };
    let markup_margin = if markup_ready {
        markup_margin
    } else {
        f64::NAN
    };
    let recommended_shown = if markup_ready { recommended } else { f64::NAN };

    // The page (`render`).
    let fixed_price = filled(&pr.actual);
    let price = if fixed_price {
        sale_price
    } else {
        recommended_shown
    };
    let unit_profit = if fixed_price {
        net_profit
    } else {
        price * (1.0 - fee) - shown_full
    };
    let has_plan = days > 0 && volume.is_finite() && volume > 0.0;
    let plan_revenue = if has_plan && price > 0.0 {
        price * volume
    } else {
        f64::NAN
    };
    let plan_profit = if has_plan {
        unit_profit * volume
    } else {
        f64::NAN
    };
    let plan_margin = if price > 0.0 {
        unit_profit / price * 100.0
    } else {
        f64::NAN
    };

    let price_status = if !recommended_shown.is_finite() && net_profit.is_finite() {
        PriceStatus::ProfitOnly
    } else if !recommended_shown.is_finite() {
        PriceStatus::Incomplete
    } else if !fixed_price {
        PriceStatus::Check {
            amount: recommended_shown,
        }
    } else if !sale_price.is_finite() || sale_price <= 0.0 {
        PriceStatus::NotPositive
    } else if sale_price < break_even {
        PriceStatus::BelowBreakEven {
            amount: break_even - sale_price,
        }
    } else if sale_price < markup_price {
        PriceStatus::BelowMarkup {
            amount: markup_price - sale_price,
        }
    } else if sale_price < recommended_shown {
        PriceStatus::BelowRecommended {
            amount: recommended_shown - sale_price,
        }
    } else {
        PriceStatus::Covers {
            amount: sale_price - recommended_shown,
        }
    };

    let dates_missing = plan.start.is_none() && plan.end.is_none();
    let errors: Vec<Issue> = c
        .errors
        .iter()
        .filter(|e| !(dates_missing && e.code == IssueCode::Period))
        .cloned()
        .collect();
    let mut checklist: Vec<Issue> = Vec::new();
    if dates_missing {
        checklist.push(Issue::new(IssueCode::Dates));
    }
    for x in &c.missing {
        if !checklist.contains(x) {
            checklist.push(x.clone());
        }
    }

    // `publishedEconomics`: your price, else the recommended one; the margin before advertising.
    let published = if ready {
        let aov = if fixed_price {
            sale_price
        } else {
            recommended_shown
        };
        let margin = if aov > 0.0 {
            (aov * (1.0 - fee) - (full - ad_per)) / aov * 100.0
        } else {
            f64::NAN
        };
        (aov > 0.0 && margin.is_finite()).then_some(Published {
            aov,
            margin_percent: margin,
        })
    } else {
        None
    };

    Calc {
        period_days: days,
        volume: fin(volume),
        annual: fin(annual),
        materials: mats
            .iter()
            .map(|x| MaterialResult {
                unit_cost: fin(x.0),
                capital: fin(x.1),
            })
            .collect(),
        labor: hour_costs.iter().map(|x| fin(*x)).collect(),
        budgets: m
            .budgets
            .iter()
            .map(|x| {
                fin(if volume > 0.0 {
                    n(&x.amount) / volume
                } else {
                    f64::NAN
                })
            })
            .collect(),
        base: base.into_iter().map(|x| x.0).collect(),
        work: work.iter().map(|x| fin(*x)).collect(),
        extra: extra.into_iter().map(|x| x.0).collect(),
        total_buy: fin(total_buy),
        inventory: fin(inventory),
        budget_total: fin(budget_total),
        main_cost: fin(main_cost),
        work_cost: fin(work_cost),
        budget_per: fin(budget_per),
        extra_cost: fin(extra_cost),
        individual: fin(individual),
        quality: fin(quality),
        full: fin(shown_full),
        cost_gaps,
        break_even: fin(break_even),
        markup_price: fin(markup_price),
        markup_margin: fin(markup_margin),
        recommended: fin(recommended_shown),
        fixed_price,
        price: fin(price),
        plan_revenue: fin(plan_revenue),
        plan_profit: fin(plan_profit),
        plan_margin: fin(plan_margin),
        sale_gaps,
        price_status,
        markup_matches_price: markup > 0.0 && markup == sale_price,
        ready,
        errors,
        checklist,
        published,
        order_economics: order_economics(
            pr,
            if (0.0..=95.0).contains(&fees) {
                cost_before_advertising
            } else {
                f64::NAN
            },
            fee,
        ),
    }
}

/// Legacy `readiness`: nothing entered → «Не начато»; a complete calculation → «Готово»; else «В работе».
/// A product without a saved calculator is «Не начато».
pub fn status(m: Option<&Model>, plan: &Plan) -> Status {
    let Some(m) = m else {
        return Status::NotStarted;
    };
    let p = &m.product;
    let rows = !m.materials.is_empty()
        || !m.labor.is_empty()
        || !m.budgets.is_empty()
        || !p.base_materials.is_empty()
        || !p.work.is_empty()
        || !p.extra_materials.is_empty()
        || !p.individual.is_empty();
    let pr = &m.pricing;
    let inputs = [&p.quality_loss, &pr.actual, &pr.fees, &pr.markup]
        .iter()
        .any(|v| filled(v))
        || (filled(&pr.round) && n(&pr.round) != 100.0);
    if !rows && !inputs {
        return Status::NotStarted;
    }
    if calculate(m, plan).ready {
        Status::Ready
    } else {
        Status::InProgress
    }
}

/// Legacy `uv130AggregateStatus`: none or all not started → «Не начато»; all ready → «Готово».
pub fn aggregate(statuses: &[Status]) -> Status {
    if statuses.iter().all(|s| *s == Status::NotStarted) {
        Status::NotStarted
    } else if statuses.iter().all(|s| *s == Status::Ready) {
        Status::Ready
    } else {
        Status::InProgress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(s: &str) -> Option<NaiveDate> {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
    }

    fn plan() -> Plan {
        Plan {
            start: date("2026-01-01"),
            end: date("2026-01-31"),
            volume: Some(100.0),
            sales: true,
        }
    }

    fn individual(name: &str, amount: &str) -> Individual {
        Individual {
            id: format!("i-{name}"),
            name: name.to_owned(),
            amount: amount.to_owned(),
        }
    }

    fn close(a: Option<f64>, b: f64) {
        let a = a.expect("a value");
        assert!((a - b).abs() < 1e-9, "{a} != {b}");
    }

    #[test]
    fn confirmed_order_limits_exclude_advertising_and_keep_unknown_target_distinct() {
        let mut m = Model::default();
        m.product.individual.push(individual("goods", "600"));
        m.budgets.push(Budget {
            id: "ads".into(),
            name: "ads".into(),
            category: ADVERTISING.into(),
            amount: "10000".into(),
        });
        m.pricing.actual = "2000".into();
        m.pricing.fees = "10".into();
        assert_eq!(calculate(&m, &plan()).order_economics.break_even_cpa, None);
        m.pricing.order_units = "1".into();
        m.pricing.order_refunds = "0".into();
        let limits = calculate(&m, &plan()).order_economics;
        close(limits.break_even_cpa, 1200.0);
        assert_eq!(limits.allowed_cpa, None);
        m.pricing.target_order_profit = "400".into();
        close(calculate(&m, &plan()).order_economics.allowed_cpa, 800.0);
        close(
            calculate(&m, &Plan::default()).order_economics.allowed_cpa,
            800.0,
        );
        m.pricing.actual = "2100".into();
        close(calculate(&m, &plan()).order_economics.allowed_cpa, 890.0);
        m.pricing.order_units = "2".into();
        assert_eq!(calculate(&m, &plan()).order_economics.allowed_cpa, None);
        m.pricing.order_revenue = "4000".into();
        close(calculate(&m, &plan()).order_economics.allowed_cpa, 2000.0);
        m.pricing.target_order_profit = "3000".into();
        close(calculate(&m, &plan()).order_economics.allowed_cpa, -600.0);
    }

    /// docs «Юнит-экономика · Продукт/Услуга · Brown formulas»: cost, break-even, markup price, rounding.
    #[test]
    fn brown_formulas() {
        let mut m = Model::default();
        m.product.individual.push(individual("Тесто", "300"));
        m.budgets.push(Budget {
            id: "b1".into(),
            name: "Реклама".into(),
            category: ADVERTISING.into(),
            amount: "5000".into(),
        });
        m.pricing.fees = "10".into();
        m.pricing.markup = "50".into();
        let c = calculate(&m, &plan());
        close(c.budget_per, 50.0);
        close(c.full, 350.0);
        close(c.break_even, 350.0 / 0.9);
        close(c.markup_price, 350.0 * 1.5 / 0.9);
        close(c.recommended, 600.0);
        assert!(c.ready);
        assert_eq!(c.price_status, PriceStatus::Check { amount: 600.0 });
        // No price of yours: the recommended one, margin before the advertising (50 per unit).
        let p = c.published.expect("published");
        close(Some(p.aov), 600.0);
        close(
            Some(p.margin_percent),
            (600.0 * 0.9 - 300.0) / 600.0 * 100.0,
        );
        close(c.plan_revenue, 60_000.0);
        close(c.plan_profit, (600.0 * 0.9 - 350.0) * 100.0);
        close(c.annual, 100.0 * 365.0 / 31.0);

        m.pricing.round = "500".into();
        close(calculate(&m, &plan()).recommended, 1000.0);
        m.pricing.actual = "400".into();
        let c = calculate(&m, &plan());
        assert!(matches!(c.price_status, PriceStatus::BelowMarkup { .. }));
        close(c.price, 400.0);
        m.pricing.actual = "300".into();
        assert!(matches!(
            calculate(&m, &plan()).price_status,
            PriceStatus::BelowBreakEven { .. }
        ));
    }

    /// docs «… · materials and work»: unit cost, usage with unit factors and losses, area materials.
    #[test]
    fn materials_and_work() {
        let mut m = Model::default();
        m.materials.push(Material {
            id: "m1".into(),
            name: "Мука".into(),
            cost: "1000".into(),
            qty: "10".into(),
            unit: "кг".into(),
            start: "2".into(),
            end: "4".into(),
        });
        m.materials.push(Material {
            id: "m2".into(),
            name: "Ткань".into(),
            cost: "500".into(),
            qty: "5".into(),
            unit: "м²".into(),
            ..Material::default()
        });
        m.labor.push(Labor {
            id: "l1".into(),
            name: "Повар".into(),
            cost: "60000".into(),
            hours: "120".into(),
        });
        m.product.base_materials.push(BaseMaterial {
            id: "bm1".into(),
            material_id: "m1".into(),
            usage: "200".into(),
            usage_unit: "г".into(),
            loss: "20".into(),
            ..BaseMaterial::default()
        });
        m.product.base_materials.push(BaseMaterial {
            id: "bm2".into(),
            material_id: "m2".into(),
            width: "0.5".into(),
            length: "2".into(),
            usage_unit: "кг".into(),
            loss: "0".into(),
            ..BaseMaterial::default()
        });
        m.product.work.push(Work {
            id: "w1".into(),
            labor_id: "l1".into(),
            hours: "0,5".into(),
        });
        let c = calculate(&m, &plan());
        close(c.materials[0].unit_cost, 100.0);
        close(c.materials[0].capital, 300.0);
        close(c.base[0].value, 100.0 * 0.2 / 0.8);
        assert_eq!(c.base[0].usage_units, vec!["кг", "г"]);
        assert!(c.base[1].area);
        assert_eq!(c.base[1].usage_unit, "м²");
        close(c.base[1].value, 100.0);
        close(c.labor[0], 500.0);
        close(c.work[0], 250.0);
        close(c.main_cost, 125.0);
        // Not ready: no fees and markup.
        assert!(!c.ready);
        let codes: Vec<IssueCode> = c.checklist.iter().map(|i| i.code).collect();
        assert_eq!(codes, vec![IssueCode::Fees, IssueCode::Markup]);
    }

    /// docs «… · checks»: missing and wrong inputs, the dates line, the overlap warning.
    #[test]
    fn checks() {
        let m = Model::default();
        let c = calculate(&m, &Plan::default());
        let codes: Vec<IssueCode> = c.checklist.iter().map(|i| i.code).collect();
        assert_eq!(
            codes,
            vec![
                IssueCode::Dates,
                IssueCode::NoCost,
                IssueCode::Fees,
                IssueCode::Volume,
                IssueCode::Markup
            ]
        );
        assert!(c.errors.is_empty());
        assert_eq!(c.price_status, PriceStatus::Incomplete);

        let mut m = Model::default();
        m.pricing.fees = "120".into();
        m.product
            .individual
            .push(individual("Себестоимость партии", "100"));
        m.product.work.push(Work {
            id: "w".into(),
            labor_id: "nope".into(),
            hours: "1".into(),
        });
        let c = calculate(&m, &plan());
        let codes: Vec<IssueCode> = c.errors.iter().map(|i| i.code).collect();
        assert_eq!(
            codes,
            vec![IssueCode::WorkPick, IssueCode::Overlap, IssueCode::Fees]
        );
        assert_eq!(c.errors[2].max, Some(95));
        assert!(whole_cost_name("Все прямые затраты"));
        assert!(whole_cost_name("ГОТОВЫЕ затраты"));
        assert!(!whole_cost_name("все очень-очень-долгие затраты"));
    }

    /// docs «… · status»: not started, in progress, ready; aggregate of a direction.
    #[test]
    fn readiness() {
        assert_eq!(status(None, &plan()), Status::NotStarted);
        let mut m = Model::default();
        assert_eq!(status(Some(&m), &plan()), Status::NotStarted);
        m.pricing.round = "50".into();
        assert_eq!(status(Some(&m), &plan()), Status::InProgress);
        m.product.individual.push(individual("Тесто", "300"));
        m.pricing.fees = "0".into();
        m.pricing.markup = "0".into();
        assert_eq!(status(Some(&m), &plan()), Status::Ready);
        assert_eq!(status(Some(&m), &Plan::default()), Status::InProgress);
        assert_eq!(aggregate(&[]), Status::NotStarted);
        assert_eq!(
            aggregate(&[Status::Ready, Status::NotStarted]),
            Status::InProgress
        );
        assert_eq!(aggregate(&[Status::Ready, Status::Ready]), Status::Ready);
    }

    /// docs «… · first opening»: the card price seeds «Ваша плановая цена»; old backups read.
    #[test]
    fn seed_and_backup() {
        assert_eq!(known_number("1 290 ₽"), "1290");
        assert_eq!(known_number("590,5 руб."), "590.5");
        assert_eq!(known_number("от 500"), "");
        let m = seeded("Маргарита", false, "590 ₽");
        assert_eq!(m.pricing.actual, "590");
        assert_eq!(m.product.kind, "product");
        let backup = r#"{"business":{"volume":5},"materials":[],"labor":[],"budgets":[],
            "product":{"name":"X","type":"service","baseMaterials":[{"id":"bm","materialId":"m","usage":2,"usageUnit":"кг","loss":0}],
            "work":[],"extraMaterials":[],"individual":[],"qualityLoss":""},"pricing":{"markup":"","fees":5,"round":100,"actual":""}}"#;
        let m: Model = serde_json::from_str(backup).expect("backup");
        assert_eq!(m.product.base_materials[0].material_id, "m");
        assert_eq!(m.product.base_materials[0].usage, "2");
        assert_eq!(m.pricing.fees, "5");
        assert!(validate(&m).is_ok());
        let mut bad = m.clone();
        bad.materials.push(Material {
            id: "x".into(),
            unit: "ведро".into(),
            ..Material::default()
        });
        assert_eq!(validate(&bad), Err(InputError::Unit));
        assert_eq!(plan_volume(Some(2.5)), None);
        assert_eq!(plan_volume(Some(10.0)), Some(10.0));
    }
}
