//! «Единый креатив». Port of `creative-editor.tsx`.

use guru_contracts::{
    CreativeApproval, CreativeContent, CreativeMediaKind, CreativeView, MessageStageView,
};
use guru_ui::{Alert, Button, ButtonVariant};
use leptos::prelude::*;

use super::message::Scope;
use super::model::{chosen_texts, first_draft, is_approved, is_video_file, is_web_address};
use crate::features::starting_point::company::error_message;
use crate::features::traffic::save::Save;
use crate::i18n::t;

const FIELD: &str = "rounded border border-line bg-surface px-2 py-1.5";

fn tc(key: &str) -> String {
    t(&format!("implementation.message.creative.{key}"))
}

/// Mounted anew for every approved version, so the draft starts from it.
#[component]
pub fn CreativeEditor(
    scope: Scope,
    data: Memo<CreativeView>,
    #[prop(into)] stages: Signal<Vec<MessageStageView>>,
) -> impl IntoView {
    let draft = RwSignal::new(data.with_untracked(first_draft));
    let save = Save::new(scope.project);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let body = data.with_untracked(|data| CreativeApproval {
            expected_version: data.approved.as_ref().map(|version| version.id),
            source_revision: data.source_revision.clone(),
            content: draft.get_untracked(),
        });
        save.send(
            async move |api| match scope.product {
                Some(product) => {
                    api.approve_product_creative(scope.project, product, &body)
                        .await
                }
                None => api.approve_company_creative(scope.project, &body).await,
            },
            move |queries, key, saved| queries.creative_saved(scope.of(key), saved),
            || {},
        );
    };
    let stale =
        Memo::new(move |_| data.with(|data| data.approved.as_ref().is_some_and(|v| v.stale)));
    let texts = Memo::new(move |_| stages.with(|stages| chosen_texts(stages)));
    let offered = Memo::new(move |_| texts.with(|texts| !texts.is_empty()));
    let old_variants = move || {
        offered.get().then(|| view! {
            <details>
                <summary class="cursor-pointer text-xs">{tc("oldVariants")}</summary>
                <div class="grid gap-1 mt-2">
                    <For each=move || texts.get() key=|item| item.clone() let:item>
                        {
                            let (text, label) = (item.1.clone(), item.1);
                            view! {
                                <Button variant=ButtonVariant::Secondary
                                    on:click=move |_| draft.update(|draft| draft.description = text.clone())>{label}</Button>
                            }
                        }
                    </For>
                </div>
            </details>
        })
    };
    let input = move |key: &'static str,
                      input_type: &'static str,
                      limit: Option<&'static str>,
                      get: fn(&CreativeContent) -> &String,
                      set: fn(&mut CreativeContent, String)| {
        view! {
            <label class="flex flex-col gap-1">
                {tc(key)}
                <input class=FIELD type=input_type required=true maxlength=limit
                    prop:value=move || draft.with(|draft| get(draft).clone())
                    on:input=move |event| draft.update(|draft| set(draft, event_target_value(&event))) />
            </label>
        }
    };
    let choose_kind = move |event| {
        let kind = if event_target_value(&event) == CreativeMediaKind::Video.as_str() {
            CreativeMediaKind::Video
        } else {
            CreativeMediaKind::Photo
        };
        draft.update(|draft| draft.media_kind = kind);
    };
    let kind = move |kind: CreativeMediaKind| {
        view! {
            <option value=kind.as_str() prop:selected=move || draft.with(|draft| draft.media_kind == kind)>
                {tc(kind.as_str())}
            </option>
        }
    };
    let link = Memo::new(move |_| {
        draft.with(|draft| is_web_address(&draft.media_url).then(|| draft.media_url.clone()))
    });
    let linked = Memo::new(move |_| link.with(Option::is_some));
    let media = data
        .with_untracked(|data| {
            data.approved
                .as_ref()
                .map(|version| version.content.clone())
        })
        .and_then(approved_media);
    let settled = move || {
        save.pending.get()
            || data.with(|data| draft.with(|draft| is_approved(draft, data.approved.as_ref())))
    };
    view! {
        <form class="flex flex-col gap-3 rounded-lg border border-line p-4" on:submit=submit>
            <h4 class="font-semibold">{tc("title")}</h4>
            <p class="text-ink-muted">{tc("hypothesis")}</p>
            {move || stale.get().then(|| view! { <p class="text-status-problem">{tc("stale")}</p> })}
            {old_variants}
            {input("headline", "text", Some("240"), |d| &d.headline, |d, text| d.headline = text)}
            <label class="flex flex-col gap-1">
                {tc("description")}
                <textarea class=FIELD required=true maxlength="10000" rows="4"
                    prop:value=move || draft.with(|draft| draft.description.clone())
                    on:input=move |event| draft.update(|draft| draft.description = event_target_value(&event)) />
            </label>
            {input("cta", "text", Some("240"), |d| &d.call_to_action, |d, text| d.call_to_action = text)}
            <label class="flex flex-col gap-1">
                {tc("mediaKind")}
                <select class=FIELD on:change=choose_kind>
                    {kind(CreativeMediaKind::Photo)}
                    {kind(CreativeMediaKind::Video)}
                </select>
            </label>
            {input("media", "url", None, |d| &d.media_url, |d, text| d.media_url = text)}
            {input("landing", "url", None, |d| &d.landing_url, |d, text| d.landing_url = text)}
            {move || linked.get().then(|| view! {
                <a class="text-xs underline" href=move || link.get() target="_blank" rel="noreferrer">{tc("openMedia")}</a>
            })}
            {media}
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <Button button_type="submit" class_name="self-start" attr:disabled=settled>{tc("approve")}</Button>
        </form>
    }
}

/// The approved photo, or a video that the page can play.
fn approved_media(content: CreativeContent) -> Option<AnyView> {
    match content.media_kind {
        CreativeMediaKind::Photo => Some(
            view! {
                <img src=content.media_url alt=content.headline loading="lazy"
                    class="max-h-64 max-w-full self-start rounded object-contain" />
            }
            .into_any(),
        ),
        CreativeMediaKind::Video => is_video_file(&content.media_url).then(|| {
            view! {
                <video src=content.media_url controls=true preload="none"
                    class="max-h-64 max-w-full self-start rounded">
                    <track kind="captions" />
                </video>
            }
            .into_any()
        }),
    }
}
