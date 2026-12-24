//! «Версии утверждённого креатива»: the materials prepared for the plan. Port of
//! `creative-materials.tsx`.

use guru_contracts::{ApprovedCreative, MaterialInput, MaterialPlan, MaterialView, Uuid};
use guru_ui::{Alert, Button, Skeleton};
use leptos::prelude::*;

use super::material_form::{MaterialForm, platform_name, tc};
use super::message::{Scope, kept, tm};
use super::plan::{plan_anchor, tp};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::save::Save;
use crate::i18n::t;
use crate::queries::use_api_queries;

#[component]
pub fn CreativeMaterials(scope: Scope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries.creative_materials.observe(move || {
        cache
            .project_key(Some(scope.project))
            .map(|key| scope.of(key))
    });
    let data = Memo::new(move |_| query.data());
    let error = Memo::new(move |_| query.error());
    // React shows only the error, also when an earlier answer is known.
    let failed = Memo::new(move |_| error.with(Option::is_some));
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let list = move || {
        if failed.get() {
            let message = move || error.with(|error| error.as_ref().map(error_message));
            return view! { <Alert>{message}</Alert> }.into_any();
        }
        if !loaded.get() {
            return view! { <Skeleton class_name="h-20" /> }.into_any();
        }
        view! { <MaterialList scope data=kept(move || data.get()) /> }.into_any()
    };
    list.into_any()
}

#[component]
fn MaterialList(scope: Scope, data: Memo<MaterialPlan>) -> impl IntoView {
    let adding = RwSignal::new(false);
    let save = Save::new(scope.project);
    let submit = Callback::new(move |body: MaterialInput| {
        save.send(
            async move |api| match scope.product {
                Some(product) => {
                    api.save_product_material(scope.project, product, &body)
                        .await
                }
                None => api.save_company_material(scope.project, &body).await,
            },
            move |queries, key, saved| queries.material_saved(scope.of(key), saved),
            move || {
                adding.try_set(false);
            },
        );
    });
    let creative = Memo::new(move |_| {
        data.with(|data| {
            let creative = data.creative.as_ref()?;
            (!creative.stale && !data.options.is_empty()).then(|| creative.clone())
        })
    });
    let ready = Memo::new(move |_| creative.with(|creative| creative.as_ref().map(|c| c.id)));
    let materials = Memo::new(move |_| {
        data.with(|data| data.materials.iter().map(|m| m.id).collect::<Vec<_>>())
    });
    let new_form = move || ready.get().filter(|_| adding.get());
    let offer = move || {
        if ready.with(Option::is_none) {
            return view! { <p class="text-ink-muted">{tc("approveFirst")}</p> }.into_any();
        }
        view! {
            <Button class_name="self-start" on:click=move |_| adding.update(|adding| *adding = !*adding)>
                {tc("addMaterial")}
            </Button>
        }
        .into_any()
    };
    view! {
        <section id=format!("{}-materials", plan_anchor(scope)) class="flex flex-col gap-3">
            <h4 class="font-semibold">{tc("materials")}</h4>
            {offer}
            <For each=new_form key=|id| *id let:_id>
                {creative.get_untracked().map(|creative| view! {
                    <MaterialForm scope data creative pending=save.pending save=submit />
                })}
            </For>
            <For each=move || materials.get() key=|id| *id let:id>
                <MaterialCard scope data creative ready pending=save.pending save=submit
                    material=kept(move || {
                        data.with(|data| data.materials.iter().find(|m| m.id == id).cloned())
                    }) />
            </For>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        </section>
    }
}

#[component]
fn MaterialCard(
    scope: Scope,
    data: Memo<MaterialPlan>,
    material: Memo<MaterialView>,
    creative: Memo<Option<ApprovedCreative>>,
    /// The creative that a version can be prepared from.
    ready: Memo<Option<Uuid>>,
    pending: RwSignal<bool>,
    save: Callback<MaterialInput>,
) -> impl IntoView {
    let id = material.with_untracked(|material| material.id);
    let headline = move || material.with(|m| m.content.headline.clone());
    let row = move || material.with(|m| tp(&format!("rows.{}.label", m.content.row.as_str())));
    let platform = move || material.with(|m| platform_name(&m.content.platform));
    let date = move || material.with(|m| m.date.to_string());
    let status = move || material.with(|m| t(&format!("calendar.status.{}", m.status)));
    let stage = Memo::new(move |_| material.with(|m| m.content.stage.or(m.recommended_stage)));
    let stage_title = move || {
        stage.get().map(|stage| {
            let title = tm(&format!("stages.{}.title", stage.as_str()));
            view! { {" "}{"·"}{" "}{title} }
        })
    };
    let stale = Memo::new(move |_| material.with(|m| m.stale));
    // Another saved version or another creative starts a new form.
    let form = move || {
        ready
            .get()
            .map(|creative| (material.with(|m| m.revision), creative))
    };
    let locked = Memo::new(move |_| ready.with(Option::is_none));
    let texts = move || {
        locked.get().then(|| view! {
            <p class="whitespace-pre-wrap">{move || material.with(|m| m.content.description.clone())}</p>
            <p>{move || material.with(|m| m.content.call_to_action.clone())}</p>
            <a href=move || material.with(|m| m.content.media_url.clone()) target="_blank" rel="noreferrer" class="underline">
                {tc("openMedia")}
            </a>
        })
    };
    view! {
        <details id=format!("creative-material-{id}") class="rounded-lg border border-line p-3">
            <summary class="cursor-pointer">
                // The same text nodes as in React: the glyphs are placed for each.
                <strong>{headline}</strong>{" ·"}{" "}{row}{" ·"}{" "}{platform}{" "}{"· "}{date}{" · "}{status}{stage_title}
                {move || stale.get().then(|| view! { <span class="text-status-problem">" · "{tc("stale")}</span> })}
            </summary>
            <div class="mt-3 flex flex-col gap-2">
                <For each=form key=|key| *key let:_key>
                    {creative.get_untracked().map(|creative| view! {
                        <MaterialForm scope data creative material pending save />
                    })}
                </For>
                {texts}
            </div>
        </details>
    }
}
