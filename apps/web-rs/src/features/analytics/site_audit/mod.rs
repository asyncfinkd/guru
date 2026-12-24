//! Gate 1 «Структура сайта — аудит · Компания» (docs/domain/01-gates-0-2.md).
//! Port of `SiteAuditBlock` in `site-audit.tsx` and `AuditBlock` in
//! `gate1-page.tsx`.

#[cfg(target_arch = "wasm32")]
mod block;
#[cfg(target_arch = "wasm32")]
mod blog;
#[cfg(target_arch = "wasm32")]
mod categories;
#[cfg(target_arch = "wasm32")]
mod category_products;
#[cfg(target_arch = "wasm32")]
mod cookie;
#[cfg(target_arch = "wasm32")]
mod cookie_widget;
#[cfg(target_arch = "wasm32")]
mod cta;
#[cfg(target_arch = "wasm32")]
mod delivery;
#[cfg(target_arch = "wasm32")]
mod elements;
#[cfg(target_arch = "wasm32")]
mod footer;
#[cfg(target_arch = "wasm32")]
mod generic;
#[cfg(target_arch = "wasm32")]
mod header;
#[cfg(target_arch = "wasm32")]
mod home;
#[cfg(target_arch = "wasm32")]
mod hub;
#[cfg(target_arch = "wasm32")]
mod image;
#[cfg(target_arch = "wasm32")]
mod landing;
#[cfg(target_arch = "wasm32")]
mod links;
#[cfg(target_arch = "wasm32")]
mod parts;
#[cfg(target_arch = "wasm32")]
mod product;
#[cfg(target_arch = "wasm32")]
mod product_card;
#[cfg(target_arch = "wasm32")]
mod product_parts;
#[cfg(target_arch = "wasm32")]
mod semantics;
#[cfg(target_arch = "wasm32")]
mod service;
#[cfg(target_arch = "wasm32")]
mod service_media;
#[cfg(target_arch = "wasm32")]
mod service_site;
#[cfg(target_arch = "wasm32")]
mod site;
#[cfg(target_arch = "wasm32")]
mod sources;
#[cfg(target_arch = "wasm32")]
mod state;
#[cfg(target_arch = "wasm32")]
mod text;
#[cfg(target_arch = "wasm32")]
mod tilda;
pub mod view;

#[cfg(target_arch = "wasm32")]
pub use block::{CompanyAuditGroup, ProductAuditGroup};
