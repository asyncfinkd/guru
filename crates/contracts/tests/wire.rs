use guru_contracts::*;
use serde_json::{Value, json};
use utoipa::{PartialSchema, ToSchema};

fn assert_shared_schema<T: ToSchema + PartialSchema>(schemas: &Value, name: &str) {
    assert_eq!(T::name(), name);
    assert_eq!(
        serde_json::to_value(T::schema()).unwrap(),
        schemas[name],
        "{name}"
    );
}

#[test]
fn shared_model_types_match_the_server_openapi_schemas() {
    let contract: Value =
        serde_json::from_str(include_str!("../../../packages/api-client/openapi.json")).unwrap();
    let schemas = &contract["components"]["schemas"];
    assert_shared_schema::<UnitModel>(schemas, "UnitModel");
    assert_shared_schema::<UnitBaseMaterial>(schemas, "UnitBaseMaterial");
    assert_shared_schema::<UnitBudget>(schemas, "UnitBudget");
    assert_shared_schema::<UnitExtraMaterial>(schemas, "UnitExtraMaterial");
    assert_shared_schema::<UnitIndividual>(schemas, "UnitIndividual");
    assert_shared_schema::<UnitLabor>(schemas, "UnitLabor");
    assert_shared_schema::<UnitMaterial>(schemas, "UnitMaterial");
    assert_shared_schema::<UnitPricing>(schemas, "UnitPricing");
    assert_shared_schema::<UnitProduct>(schemas, "UnitProduct");
    assert_shared_schema::<UnitWork>(schemas, "UnitWork");
}

#[test]
fn legacy_unit_model_and_nullable_wire_fields_keep_exact_semantics() {
    let model: UnitModel = serde_json::from_value(json!({"materials":[{"id":1,"cost":1200}],"product":{"baseMaterials":[{"id":"base","materialId":1,"width":12.5}],"type":"service"},"pricing":{"actual":2000,"fees":"12,5"}})).unwrap();
    assert_eq!(model.materials[0].id, "1");
    assert_eq!(model.materials[0].unit, "шт.");
    assert_eq!(model.product.kind, "service");
    assert_eq!(model.product.base_materials[0].material_id, "1");
    assert_eq!(model.product.base_materials[0].width, "12.5");
    assert_eq!(model.pricing.round, "100");
    assert_eq!(model.pricing.actual, "2000");
    assert_eq!(model.pricing.fees, "12,5");
    let canonical = serde_json::to_value(model).unwrap();
    assert_eq!(canonical["product"]["type"], "service");
    assert_eq!(
        canonical["product"]["base_materials"][0]["material_id"],
        "1"
    );
    let empty: ProductSelection = serde_json::from_value(json!({})).unwrap();
    assert_eq!(
        serde_json::to_value(empty).unwrap(),
        json!({"category_id":null,"product_id":null,"uncategorized":false})
    );
    let price: UnitPriceStatus =
        serde_json::from_value(json!({"kind":"below_break_even","amount":125.5})).unwrap();
    assert_eq!(price, UnitPriceStatus::BelowBreakEven { amount: 125.5 });
    assert_eq!(
        serde_json::to_value(price).unwrap(),
        json!({"kind":"below_break_even","amount":125.5})
    );
    assert!(serde_json::from_value::<UnitPriceStatus>(json!({"kind":"below_break_even"})).is_err());
}
