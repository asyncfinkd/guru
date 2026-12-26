use guru_contracts::Uuid;
use guru_ui::Alert;
use leptos::prelude::*;

use crate::features::evaluation::confirmed_business::{ConfirmedBusiness, business_periods};
use crate::features::starting_point::company::error_message;
use crate::queries::use_api_queries;

#[component]
pub(super) fn ForecastBusiness(project: Uuid, product: Option<Uuid>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let query = business_periods(&queries, project, product, false);
    view! { <ConfirmedBusiness project product query /> }.into_any()
}
