//! Gate 3 «Реализация».

#[cfg(target_arch = "wasm32")]
mod approved_campaign;
#[cfg(target_arch = "wasm32")]
mod blog;
#[cfg(target_arch = "wasm32")]
mod blog_article;
pub mod blog_model;
#[cfg(target_arch = "wasm32")]
mod blog_parts;
#[cfg(target_arch = "wasm32")]
mod calendar;
#[cfg(target_arch = "wasm32")]
mod calendar_cards;
#[cfg(target_arch = "wasm32")]
mod calendar_day;
#[cfg(target_arch = "wasm32")]
mod calendar_form;
pub mod calendar_model;
#[cfg(target_arch = "wasm32")]
mod campaign_card;
pub mod campaign_model;
pub mod company_groups_model;
#[cfg(target_arch = "wasm32")]
mod company_launch;
#[cfg(target_arch = "wasm32")]
mod company_launch_fields;
pub mod company_launch_model;
#[cfg(target_arch = "wasm32")]
mod company_paid_plan;
#[cfg(target_arch = "wasm32")]
mod company_rsya;
#[cfg(target_arch = "wasm32")]
mod company_search;
#[cfg(target_arch = "wasm32")]
mod creative;
#[cfg(target_arch = "wasm32")]
mod direct_comparison;
#[cfg(target_arch = "wasm32")]
mod direct_gallery;
#[cfg(target_arch = "wasm32")]
mod direct_links;
#[cfg(target_arch = "wasm32")]
mod direct_status;
#[cfg(target_arch = "wasm32")]
mod direct_strategy;
#[cfg(target_arch = "wasm32")]
mod draft_field;
#[cfg(target_arch = "wasm32")]
mod group_budget;
#[cfg(target_arch = "wasm32")]
mod later;
#[cfg(target_arch = "wasm32")]
mod material_form;
pub mod material_model;
#[cfg(target_arch = "wasm32")]
mod materials;
#[cfg(target_arch = "wasm32")]
mod message;
#[cfg(target_arch = "wasm32")]
mod message_logic;
pub mod model;
#[cfg(target_arch = "wasm32")]
mod order_limit;
#[cfg(target_arch = "wasm32")]
pub mod page;
#[cfg(any(test, target_arch = "wasm32"))]
mod paid_launch_target;
#[cfg(target_arch = "wasm32")]
mod paid_step;
#[cfg(target_arch = "wasm32")]
mod plan;
#[cfg(target_arch = "wasm32")]
mod plan_activity;
#[cfg(target_arch = "wasm32")]
mod plan_direction;
pub mod plan_model;
#[cfg(target_arch = "wasm32")]
mod product_tools;
#[cfg(target_arch = "wasm32")]
mod reveal;
#[cfg(target_arch = "wasm32")]
mod rsya;
#[cfg(target_arch = "wasm32")]
mod rsya_ads;
#[cfg(target_arch = "wasm32")]
mod rsya_audience;
#[cfg(target_arch = "wasm32")]
mod rsya_groups;
#[cfg(target_arch = "wasm32")]
mod rsya_images;
#[cfg(target_arch = "wasm32")]
mod rsya_launch;
#[cfg(target_arch = "wasm32")]
mod rsya_launch_group;
pub mod rsya_model;
#[cfg(target_arch = "wasm32")]
mod rsya_plan;
#[cfg(target_arch = "wasm32")]
mod rsya_strategy;
#[cfg(target_arch = "wasm32")]
mod search;
#[cfg(target_arch = "wasm32")]
mod search_direct;
#[cfg(target_arch = "wasm32")]
mod search_editor;
#[cfg(target_arch = "wasm32")]
mod search_forecast;
#[cfg(target_arch = "wasm32")]
mod search_groups;
#[cfg(target_arch = "wasm32")]
mod search_launch;
#[cfg(target_arch = "wasm32")]
mod search_launch_group;
#[cfg(target_arch = "wasm32")]
mod search_phrases;
#[cfg(target_arch = "wasm32")]
mod search_plan;
#[cfg(target_arch = "wasm32")]
mod search_summary;
#[cfg(target_arch = "wasm32")]
mod tool_fields;
#[cfg(target_arch = "wasm32")]
mod tool_numbers;
#[cfg(target_arch = "wasm32")]
mod tools;
#[cfg(target_arch = "wasm32")]
mod visualization;
#[cfg(target_arch = "wasm32")]
mod visualization_paid;
#[cfg(target_arch = "wasm32")]
mod visualization_week;
#[cfg(target_arch = "wasm32")]
mod vk;
#[cfg(target_arch = "wasm32")]
mod vk_creative;
#[cfg(target_arch = "wasm32")]
mod vk_stage;
