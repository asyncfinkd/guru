//! Pure GURU domain logic. No IO, no async, no database.
//!
//! Every rule here is documented in `docs/domain/*`; tests reference the doc section.

pub mod audience;
pub mod brand;
pub mod catalog;
pub mod comparison;
pub mod demand;
pub mod description;
pub mod foundation;
pub mod gate;
pub mod gate0;
pub mod goal;
pub mod implementation_message;
pub mod implementation_tools;
pub mod intent;
pub mod keyword;
pub mod legal_check;
pub mod legal_protection;
pub mod marketing;
pub mod marketing_view;
pub mod metrika_company;
pub mod money;
pub mod offer;
pub mod passport_metrics;
pub mod platform;
pub mod positioning;
pub mod product;
pub mod product_comparison;
pub mod product_demand;
pub mod product_goal;
pub mod product_traffic;
pub mod product_yandex;
pub mod profile;
pub mod project;
pub mod segment;
pub mod sidebar;
pub mod site_audit;
pub mod site_audit_blog;
pub mod site_audit_categories;
pub mod site_audit_chrome;
pub mod site_audit_cookie;
pub mod site_audit_delivery;
pub mod site_audit_footer;
pub mod site_audit_generic;
pub mod site_audit_semantics;
pub mod site_audit_tilda;
pub mod site_check;
pub mod site_image;
pub mod site_product_page;
pub mod text;
pub mod traffic_services;
pub mod unit_economics;
pub mod usp;
pub mod vk_company;
pub mod webmaster_company;

pub use gate::{GateDefinition, GateSlug, LegacyGateId};
