//! The values of the «VK» steps. Port of `vk-field.tsx`.

use guru_contracts::{TrafficReadiness, Uuid, VkCatalogUse, VkField, VkFields};
use leptos::prelude::*;

use super::save::Save;
use crate::features::starting_point::company::error_message;
use crate::forms::blur::on_leave;
use crate::forms::serial_save::js_trim;
use crate::i18n::t;

fn tv(key: &str) -> String {
    t(&format!("traffic.vkField.{key}"))
}

fn save_values(save: Save, project: Uuid, next: VkFields) {
    save.run(
        async move |api| api.set_vk_fields(project, &next).await,
        || {},
    );
}

#[component]
fn SaveError(save: Save) -> impl IntoView {
    move || {
        save.error.get().map(|error| {
            view! { <span class="text-xs text-status-problem">{error_message(&error)}</span> }
        })
    }
}

/// A text value saved on blur. Until the answer the field shows the saved value.
#[component]
fn TextValue(
    label: String,
    #[prop(into)] value: Signal<String>,
    #[prop(optional_no_strip)] placeholder: Option<String>,
    #[prop(optional)] multiline: bool,
    #[prop(into)] disabled: Signal<bool>,
    #[prop(into)] on_save: Callback<String>,
) -> impl IntoView {
    const CLASS: &str =
        "w-full max-w-md rounded-lg border border-line bg-surface px-2 py-1 text-sm";
    let draft = RwSignal::new(None::<String>);
    let shown = move || draft.get().unwrap_or_else(|| value.get());
    let blur = move |next: String| {
        if js_trim(&next) != value.get_untracked() {
            on_save.run(next);
        }
        draft.set(None);
    };
    view! {
        <label class="flex flex-col gap-1 text-xs">
            <span class="text-ink-muted">{label}</span>
            {if multiline {
                view! {
                    <textarea rows="3" class=CLASS prop:value=shown placeholder=placeholder disabled=disabled
                        on:input=move |event| draft.set(Some(event_target_value(&event)))
                        on:blur=move |event| on_leave(&event, blur)></textarea>
                }
                .into_any()
            } else {
                view! {
                    <input type="text" class=CLASS prop:value=shown placeholder=placeholder disabled=disabled
                        on:input=move |event| draft.set(Some(event_target_value(&event)))
                        on:blur=move |event| on_leave(&event, blur) />
                }
                .into_any()
            }}
        </label>
    }
}

/// «Название или ID кабинета», «ID пикселя / Top.Mail.ru» or «Результат проверки
/// каталога» of a step.
#[component]
pub fn VkFieldInput(project: Uuid, field: VkField, data: Memo<TrafficReadiness>) -> impl IntoView {
    let save = Save::new(project);
    let evidence = field == VkField::CatalogEvidence;
    let value = Memo::new(move |_| {
        data.with(|data| {
            let values = &data.vk;
            match field {
                VkField::VkAccount => &values.vk_account,
                VkField::PixelId => &values.pixel_id,
                VkField::CatalogEvidence => &values.catalog_evidence,
            }
            .clone()
            .unwrap_or_default()
        })
    });
    let on_save = move |next: String| {
        let mut values = data.with_untracked(|data| data.vk.clone());
        *match field {
            VkField::VkAccount => &mut values.vk_account,
            VkField::PixelId => &mut values.pixel_id,
            VkField::CatalogEvidence => &mut values.catalog_evidence,
        } = Some(next);
        save_values(save, project, values);
    };
    view! {
        <div class="flex flex-col gap-1">
            <TextValue label=tv(field.as_str()) value placeholder=evidence.then(|| tv("evidencePlaceholder"))
                multiline=evidence disabled=save.pending on_save />
            {evidence.then(|| view! { <small class="text-xs text-ink-muted">{tv("evidenceNote")}</small> })}
            <SaveError save />
        </div>
    }
}

/// «Каталог Tilda → VK нужен?» and «Причина «Не требуется»» above section 5.
#[component]
pub fn VkCatalogFields(project: Uuid, data: Memo<TrafficReadiness>) -> impl IntoView {
    let save = Save::new(project);
    let chosen = Memo::new(move |_| data.with(|data| data.vk.catalog_use));
    let reason =
        Memo::new(move |_| data.with(|data| data.vk.catalog_reason.clone().unwrap_or_default()));
    let change = move |edit: &dyn Fn(&mut VkFields)| {
        let mut values = data.with_untracked(|data| data.vk.clone());
        edit(&mut values);
        save_values(save, project, values);
    };
    let option = move |of: Option<VkCatalogUse>, key: &str| {
        view! {
            <option value=of.map_or("", VkCatalogUse::as_str) prop:selected=move || chosen.get() == of>
                {tv(&format!("catalog.{key}"))}
            </option>
        }
    };
    view! {
        <div class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <label class="flex flex-col gap-1 text-xs">
                <span class="text-ink-muted">{tv("catalogUse")}</span>
                <select class="w-64 rounded-lg border border-line bg-surface px-2 py-1 text-sm"
                    disabled=save.pending
                    on:change=move |event| {
                        let next = match event_target_value(&event).as_str() {
                            "yes" => Some(VkCatalogUse::Yes),
                            "no" => Some(VkCatalogUse::No),
                            _ => None,
                        };
                        // Controlled: the choice changes with the server's answer.
                        event_target::<web_sys::HtmlSelectElement>(&event)
                            .set_value(chosen.get_untracked().map_or("", VkCatalogUse::as_str));
                        change(&|values| values.catalog_use = next);
                    }>
                    {option(None, "undecided")}
                    {option(Some(VkCatalogUse::Yes), "yes")}
                    {option(Some(VkCatalogUse::No), "no")}
                </select>
            </label>
            <TextValue label=tv("catalogReason") value=reason placeholder=Some(tv("reasonPlaceholder"))
                disabled=save.pending
                on_save=move |next: String| change(&|values| values.catalog_reason = Some(next.clone())) />
            <small class="text-xs text-ink-muted">{tv("catalogNote")}</small>
            <SaveError save />
        </div>
    }
}
