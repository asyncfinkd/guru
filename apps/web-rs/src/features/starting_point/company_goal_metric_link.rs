//! «Выберите показатель»: the way from another page to the metric of the main
//! goal. Port of `company-goal-metric-link.tsx`.

use std::time::Duration;

use guru_contracts::Uuid;
use leptos::prelude::*;
use leptos_router::components::A;

use crate::features::navigator::open_target::reveal_target;
use crate::i18n::t;

const PARENT: &str = "#gate0-block-project-goal";

#[component]
pub fn CompanyGoalMetricLink(project: Uuid) -> impl IntoView {
    let show = move |_| {
        reveal_target(
            format!("{PARENT} [data-goal-primary] [data-field=\"metric\"]"),
            Some(PARENT.to_owned()),
            Duration::from_secs(6),
        );
    };
    view! {
        <A href=format!("/projects/{project}/gates/starting-point{PARENT}") on:click=show
            attr:class="text-sm font-medium text-brand underline-offset-2 hover:underline">
            {t("startingPoint.goal.chooseMetric")}
        </A>
    }
}
