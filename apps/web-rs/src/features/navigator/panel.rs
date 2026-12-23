//! «Навигатор» in the project sidebar (React `features/navigator/navigator-panel.tsx`):
//! the route selection form and «Быстрые маршруты». The active goal route and the
//! two quick routes are in `routes.rs`.

use guru_contracts::NavigatorGoal;

use super::{ActiveRoute, FormState, Level, NavigatorState, View};

fn view_name(view: View) -> &'static str {
    match view {
        View::Form => "form",
        View::Route => "route",
        View::Company => "company",
        View::Product => "product",
    }
}

/// The disclosure scope around the active goal and quick routes.
/// The goal form has no disclosures of its own.
pub fn disclosure_scope(state: &NavigatorState, product: Option<&str>) -> String {
    let goal = match state.view {
        View::Route => state
            .active
            .as_ref()
            .map(|active| active.goal.as_str())
            .unwrap_or_default(),
        _ => "",
    };
    format!(
        "navigator:{}:{}:{goal}",
        view_name(state.view),
        product.unwrap_or("company")
    )
}

/// Goals grouped by subgroup in first-seen order (`None` → ungrouped).
pub fn group_goals(goals: &[NavigatorGoal]) -> Vec<(String, Vec<(String, String)>)> {
    let mut groups: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for goal in goals {
        let group = goal.group.clone().unwrap_or_default();
        let entry = (goal.key.clone(), goal.title.clone());
        match groups.iter_mut().find(|(name, _)| *name == group) {
            Some((_, list)) => list.push(entry),
            None => groups.push((group, vec![entry])),
        }
    }
    groups
}

/// The «Яндекс Директ · Поиск» quick button: the catalog route at the product level.
pub fn open_search(state: &mut NavigatorState, product_ids: &[String]) {
    let candidate = state
        .active
        .as_ref()
        .and_then(|active| active.product_id.clone())
        .or_else(|| state.form.product_id.clone())
        .or_else(|| state.quick_product_id.clone());
    let product = candidate.filter(|id| product_ids.contains(id));
    state.form = FormState {
        direction: Some("practice".into()),
        goal: Some("direct".into()),
        level: Some(Level::Product),
        product_id: product.clone(),
    };
    match product {
        Some(product_id) => {
            state.view = View::Route;
            state.active = Some(ActiveRoute {
                goal: "direct".into(),
                level: Level::Product,
                product_id: Some(product_id),
            });
        }
        None => state.view = View::Form,
    }
}

#[cfg(target_arch = "wasm32")]
mod ui {
    use super::super::FormEdit;
    use super::*;
    use super::{Level, View};
    use crate::i18n::t;
    use guru_contracts::{Navigator, Product, Uuid};
    use guru_ui::{Disclosure, DisclosureScope, use_controlled_select};
    use leptos::{html, prelude::*};
    use leptos_router::components::A;

    const FIELD: &str = "w-full rounded-md border border-line bg-surface px-2 py-1.5 text-xs text-ink focus-visible:outline-2 focus-visible:outline-brand";
    pub const BTN: &str = "rounded-md bg-brand px-3 py-1.5 text-xs font-medium text-on-brand hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand disabled:cursor-not-allowed disabled:opacity-50";
    pub const LINK_BTN: &str = "text-left text-xs text-brand underline-offset-2 hover:underline focus-visible:outline-2 focus-visible:outline-brand aria-pressed:font-semibold";

    pub fn nav(key: &str) -> String {
        t(&format!("navigator.{key}"))
    }

    /// The product whose units the server reads for the current view.
    fn product_for(state: &NavigatorState) -> Option<String> {
        match state.view {
            View::Route => state
                .active
                .as_ref()
                .filter(|active| active.level == Level::Product)
                .and_then(|active| active.product_id.clone()),
            View::Product => state.quick_product_id.clone(),
            View::Form if state.form.level == Some(Level::Product) => state.form.product_id.clone(),
            _ => None,
        }
    }

    use crate::{
        features::navigator::{
            NavigatorStore,
            routes::{GoalRoute, QuickRoute, RouteContext},
        },
        queries::{ProjectKey, use_api_queries},
    };

    #[component]
    pub fn ControlledSelect(
        #[prop(into)] value: Signal<String>,
        on_change: Callback<String>,
        children: ChildrenFn,
    ) -> impl IntoView {
        let node = NodeRef::<html::Select>::new();
        use_controlled_select(node, TextProp::from(move || value.get()));
        view! {
            <select node_ref=node class=FIELD prop:value=move || value.get()
                on:change=move |event| on_change.run(event_target_value(&event))>
                {children()}
            </select>
        }
    }

    #[component]
    pub fn NavigatorPanel(project_id: String, project: Option<ProjectKey>) -> impl IntoView {
        let Ok(queries) = use_api_queries() else {
            return ().into_any();
        };
        let store = NavigatorStore::for_project(&project_id);
        let state = {
            let store = store.clone();
            Memo::new(move |_| store.state())
        };
        let catalog = queries.catalog.observe(move || project);
        let products = Memo::new(move |_| catalog.data().map(|c| c.products).unwrap_or_default());
        let product_ids = Memo::new(move |_| {
            products
                .get()
                .iter()
                .map(|product| product.id.to_string())
                .collect::<Vec<_>>()
        });
        let valid = Memo::new(move |_| {
            product_for(&state.get()).filter(|id| product_ids.get().contains(id))
        });
        let cache = queries.cache;
        let data = queries.navigator.observe(move || {
            let product = valid.get().and_then(|id| id.parse::<Uuid>().ok());
            cache.navigator_key(project.map(|project| project.project_id), product)
        });
        let data = Memo::new(move |_| data.data());
        let update = {
            let store = store.clone();
            Callback::new(move |change: Box<dyn FnOnce(&mut NavigatorState)>| store.update(change))
        };
        // Like React's keyed scope: another view, product or goal mounts the area
        // again; editing the form or moving along a route keeps its controls
        // mounted and focused. Only a keyed row replaces the elements: a view of the
        // same type is rebuilt in place.
        let shown = Memo::new(move |_| {
            let state = state.get();
            let scope = disclosure_scope(&state, valid.get().as_deref());
            let view = match state.view {
                View::Route if state.active.is_none() => View::Form,
                view => view,
            };
            (scope, view)
        });
        let project_id = StoredValue::new(project_id);
        let context = RouteContext {
            project: project.map(|project| project.project_id),
            state,
            data,
            products,
            update,
        };
        let set_view = move |view: View| {
            update.run(Box::new(move |state: &mut NavigatorState| {
                state.view = view
            }));
        };
        view! {
        <section aria-labelledby="navigator-title" class="mb-6 flex flex-col gap-3 rounded-xl border border-line bg-canvas p-3">
            <h2 id="navigator-title" class="text-sm font-semibold">{nav("title")}</h2>
            <For each=move || [shown.get()] key=|(scope, _)| scope.clone() let((name, view))>
                <DisclosureScope name>
                    {match view {
                        View::Form => view! { <GoalForm project_id=project_id.get_value() state data products update /> }.into_any(),
                        View::Route => view! { <GoalRoute context /> }.into_any(),
                        View::Company => view! { <QuickRoute context level=Level::Company /> }.into_any(),
                        View::Product => view! { <QuickRoute context level=Level::Product /> }.into_any(),
                    }}
                </DisclosureScope>
            </For>
            <Disclosure preference="navigator-panel:NavigatorPanel" class_name="rounded-lg border border-line bg-surface px-3 py-2 text-xs">
                <summary class="cursor-pointer font-medium">{nav("quick.title")}</summary>
                <div class="mt-2 flex flex-col gap-1.5">
                    <button type="button" class=LINK_BTN aria-pressed=move || (state.get().view == View::Company).to_string()
                        on:click=move |_| set_view(View::Company)>{nav("quick.company")}</button>
                    <button type="button" class=LINK_BTN aria-pressed=move || (state.get().view == View::Product).to_string()
                        on:click=move |_| set_view(View::Product)>{nav("quick.product")}</button>
                    <button type="button" class=LINK_BTN
                        aria-pressed=move || {
                            let current = state.get();
                            (current.view == View::Route && current.active.as_ref().is_some_and(|active| active.goal == "direct" && active.level == Level::Product)).to_string()
                        }
                        on:click=move |_| {
                            let ids = product_ids.get_untracked();
                            update.run(Box::new(move |state: &mut NavigatorState| open_search(state, &ids)));
                        }>{nav("quick.search")}</button>
                </div>
            </Disclosure>
        </section>
    }
    .into_any()
    }

    pub type Update = Callback<Box<dyn FnOnce(&mut NavigatorState)>>;

    #[component]
    fn GoalForm(
        project_id: String,
        state: Memo<NavigatorState>,
        data: Memo<Option<Navigator>>,
        products: Memo<Vec<Product>>,
        update: Update,
    ) -> impl IntoView {
        let form = Memo::new(move |_| state.get().form);
        let direction = Memo::new(move |_| {
            let form = form.get();
            data.get()?
                .directions
                .into_iter()
                .find(|direction| Some(&direction.key) == form.direction.as_ref())
        });
        let goal = Memo::new(move |_| {
            let form = form.get();
            direction
                .get()?
                .goals
                .into_iter()
                .find(|goal| Some(&goal.key) == form.goal.as_ref())
        });
        let edit = move |change: FormEdit| {
            update.run(Box::new(move |state: &mut NavigatorState| {
                state.form.edit(change)
            }));
        };
        let ready = Memo::new(move |_| {
            let ids = products
                .get()
                .iter()
                .map(|product| product.id.to_string())
                .collect::<Vec<_>>();
            form.get().can_open(&ids)
        });
        let outcome = Memo::new(move |_| {
            let goal = goal.get()?;
            match form.get().level? {
                Level::Company => Some(goal.company.outcome),
                Level::Product => goal.product.map(|route| route.outcome),
            }
            .filter(|outcome| !outcome.is_empty())
        });
        let passport = StoredValue::new(format!("/projects/{project_id}/passport"));
        let some = |value: String| (!value.is_empty()).then_some(value);
        view! {
            <form class="flex flex-col gap-2.5" aria-label=nav("form.legend") on:submit=move |event| {
                event.prevent_default();
                if !ready.get_untracked() { return; }
                let ids = products.get_untracked().iter().map(|product| product.id.to_string()).collect::<Vec<_>>();
                update.run(Box::new(move |state: &mut NavigatorState| { state.open_form_route(&ids); }));
            }>
                <label class="flex flex-col gap-1 text-xs">
                    <span class="font-medium text-ink-muted">{nav("form.direction")}</span>
                    <ControlledSelect value=Signal::derive(move || form.get().direction.unwrap_or_default())
                        on_change=Callback::new(move |value| edit(FormEdit::Direction(some(value))))>
                        <option value="">{nav("form.chooseDirection")}</option>
                        {move || data.get().map(|data| data.directions.into_iter().map(|direction| view! {
                            <option value=direction.key>{direction.title}</option>
                        }).collect_view())}
                    </ControlledSelect>
                </label>
                {move || direction.get().map(|direction| view! {
                    <label class="flex flex-col gap-1 text-xs">
                        <span class="font-medium text-ink-muted">{nav("form.goal")}</span>
                        <ControlledSelect value=Signal::derive(move || form.get().goal.unwrap_or_default())
                            on_change=Callback::new(move |value| edit(FormEdit::Goal(some(value))))>
                            <option value="">{nav("form.chooseGoal")}</option>
                            {group_goals(&direction.goals).into_iter().map(|(group, goals)| {
                                let options = goals.into_iter().map(|(key, title)| view! { <option value=key>{title}</option> }).collect_view();
                                if group.is_empty() { options.into_any() } else { view! { <optgroup label=group>{options}</optgroup> }.into_any() }
                            }).collect_view()}
                        </ControlledSelect>
                    </label>
                })}
                <Show when=move || goal.get().is_some()>
                    <label class="flex flex-col gap-1 text-xs">
                        <span class="font-medium text-ink-muted">{nav("form.level")}</span>
                        <ControlledSelect value=Signal::derive(move || match form.get().level { Some(Level::Company) => "company".into(), Some(Level::Product) => "product".into(), None => String::new() })
                            on_change=Callback::new(move |value: String| edit(FormEdit::Level(match value.as_str() { "company" => Some(Level::Company), "product" => Some(Level::Product), _ => None })))>
                            <option value="">{nav("form.chooseLevel")}</option>
                            <option value="company">{nav("levels.company")}</option>
                            <option value="product">{nav("levels.product")}</option>
                        </ControlledSelect>
                    </label>
                </Show>
                <Show when=move || goal.get().is_some() && form.get().level == Some(Level::Product)>
                    <div class="flex flex-col gap-1 text-xs">
                        <Show when=move || !products.get().is_empty() fallback=move || view! {
                            <span class="font-medium text-ink-muted">{nav("form.product")}</span>
                            <p class="text-ink-muted">{nav("form.noProducts")}</p>
                            <A href=passport.get_value() attr:class=LINK_BTN>{nav("form.openCatalog")}</A>
                        }>
                            <label class="flex flex-col gap-1">
                                <span class="font-medium text-ink-muted">{nav("form.product")}</span>
                                <ControlledSelect value=Signal::derive(move || form.get().product_id.unwrap_or_default())
                                    on_change=Callback::new(move |value| edit(FormEdit::Product(some(value))))>
                                    <option value="">{nav("form.chooseProduct")}</option>
                                    {move || products.get().into_iter().map(|product| view! {
                                        <option value=product.id.to_string()>{product.name}</option>
                                    }).collect_view()}
                                </ControlledSelect>
                            </label>
                        </Show>
                    </div>
                </Show>
                {move || outcome.get().map(|outcome| view! {
                    <p class="text-xs text-ink-muted"><span class="font-medium">{format!("{}: ", nav("form.outcome"))}</span>{outcome}</p>
                })}
                <button type="submit" class=BTN disabled=move || !ready.get()>{nav("form.open")}</button>
                <Show when=move || state.get().active.is_some()>
                    <button type="button" class=LINK_BTN on:click=move |_| {
                        update.run(Box::new(|state: &mut NavigatorState| state.view = View::Route));
                    }>{nav("form.backToRoute")}</button>
                </Show>
            </form>
        }
    }
}
#[cfg(target_arch = "wasm32")]
pub use ui::NavigatorPanel;
#[cfg(target_arch = "wasm32")]
pub(super) use ui::{BTN, ControlledSelect, LINK_BTN, Update, nav};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_shortcut_reuses_a_valid_product_or_opens_the_form() {
        let ids = vec!["p1".to_owned()];
        let mut state = NavigatorState {
            quick_product_id: Some("p1".into()),
            ..Default::default()
        };
        open_search(&mut state, &ids);
        assert_eq!(state.view, View::Route);
        assert_eq!(
            state.active.as_ref().unwrap().product_id.as_deref(),
            Some("p1")
        );
        let mut missing = NavigatorState {
            quick_product_id: Some("gone".into()),
            ..Default::default()
        };
        open_search(&mut missing, &ids);
        assert_eq!(missing.view, View::Form);
        assert_eq!(missing.form.goal.as_deref(), Some("direct"));
        assert_eq!(missing.form.product_id, None);
        assert_eq!(disclosure_scope(&missing, None), "navigator:form:company:");
        assert_eq!(
            disclosure_scope(&state, Some("p1")),
            "navigator:route:p1:direct"
        );
    }
}
