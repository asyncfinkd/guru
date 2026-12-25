//! «Добавить действие» and «Редактировать мероприятие». Port of `EventForm` in
//! `marketing-calendar-cards.tsx`.

use guru_contracts::{CalendarEventCard, CalendarEventInput, CalendarEventType, Uuid};
use guru_ui::{Button, Disclosure, SelectField, TextAreaField, TextField};
use leptos::{html, prelude::*};
use wasm_bindgen::JsCast;

use super::calendar::{Calendar, options, tk};
use super::calendar_cards::report_failure;
use super::calendar_model::new_draft;
use crate::features::traffic::save::Save;

const TYPES: [CalendarEventType; 5] = [
    CalendarEventType::Campaign,
    CalendarEventType::Content,
    CalendarEventType::Review,
    CalendarEventType::Internal,
    CalendarEventType::External,
];

#[component]
pub(super) fn EventForm(
    calendar: Calendar,
    #[prop(optional)] event: Option<Memo<CalendarEventCard>>,
    initial: CalendarEventInput,
) -> impl IntoView {
    let project = calendar.project;
    let draft = RwSignal::new(initial);
    let save = Save::new(project);
    report_failure(save, calendar.feedback);
    let submit = move |submitted: leptos::ev::SubmitEvent| {
        submitted.prevent_default();
        let mut body = draft.get_untracked();
        let Some(event) = event else {
            // The day and the product of the page as they are now.
            let date = calendar.data.with_untracked(|data| data.view.date);
            let owner = untrack(|| calendar.owner());
            calendar.send(
                save,
                async move |api| api.add_calendar_event(project, &body).await,
                move || {
                    calendar.feedback.set(tk("messages.saved"));
                    draft.set(new_draft(date, owner, CalendarEventType::Internal));
                },
            );
            return;
        };
        let (id, revision) = event.with_untracked(|event| (event.id, event.revision.clone()));
        body.revision = Some(revision);
        calendar.send(
            save,
            async move |api| api.edit_calendar_event(project, id, &body).await,
            move || calendar.feedback.set(tk("messages.saved")),
        );
    };
    let text = move |read: fn(&CalendarEventInput) -> &String| {
        move || draft.with(|draft| read(draft).clone())
    };
    let set = move |write: fn(&mut CalendarEventInput) -> &mut String| {
        Callback::new(move |value: String| draft.update(|draft| *write(draft) = value))
    };
    let types = TYPES.map(|kind| (kind.as_str(), tk(&format!("type.{}", kind.as_str()))));
    let tools = Memo::new(move |_| calendar.data.with(|data| data.view.form_tools.clone()));
    let has_products = Memo::new(move |_| calendar.data.with(|data| !data.products.is_empty()));
    let id = event.map(|event| event.with_untracked(|event| event.id));
    // An external event needs its source.
    let missing = Signal::derive(move || {
        draft.with(|draft| {
            draft.r#type == CalendarEventType::External.as_str() && draft.source.is_empty()
        })
    });
    view! {
        <form class="flex flex-col gap-3" on:submit=submit>
            <label class="flex flex-col gap-1 text-sm">
                <span class="font-medium">{tk("form.title")}</span>
                <input name="title" required=true maxlength="220" class="h-10 rounded-lg border border-line bg-surface px-3"
                    prop:value=text(|draft| &draft.title)
                    on:input=move |event| draft.update(|draft| draft.title = event_target_value(&event)) />
            </label>
            <TextField label=tk("form.date") input_type="date" attr:required=true
                value=text(|draft| &draft.date) on_change=set(|draft| &mut draft.date) />
            <TextField label=tk("form.preparation") input_type="date"
                value=text(|draft| &draft.preparation) on_change=set(|draft| &mut draft.preparation) />
            <SelectField label=tk("form.type") value=text(|draft| &draft.r#type)
                on_change=set(|draft| &mut draft.r#type)>{options(&types)}</SelectField>
            <SelectField label=tk("form.tool") value=text(|draft| &draft.tool) on_change=set(|draft| &mut draft.tool)>
                <option value="">{tk("form.noTool")}</option>
                <For each=move || tools.get() key=|tool| tool.clone() let:tool>
                    <option value=tool.clone()>{tk(&format!("tools.{tool}"))}</option>
                </For>
            </SelectField>
            <TextField label=tk("form.format") attr:maxlength="160"
                value=text(|draft| &draft.format) on_change=set(|draft| &mut draft.format) />
            {move || has_products.get().then(|| view! { <Products calendar draft id /> })}
            <SelectField label=tk("form.repeat")
                value=move || if draft.with(|draft| draft.yearly) { "yearly" } else { "" }.to_owned()
                on_change=Callback::new(move |value| draft.update(|draft| draft.yearly = value == "yearly"))>
                <option value="">{tk("form.once")}</option>
                <option value="yearly">{tk("form.yearly")}</option>
            </SelectField>
            <TextAreaField label=tk("form.details") attr:maxlength="1000"
                value=text(|draft| &draft.details) on_change=set(|draft| &mut draft.details) />
            <Disclosure preference="marketing-calendar-cards:EventForm" open=missing>
                <summary class="cursor-pointer text-sm">{tk("form.source")}</summary>
                <div class="mt-2 flex flex-col gap-3">
                    <TextField label=tk("form.href") input_type="url"
                        value=text(|draft| &draft.source) on_change=set(|draft| &mut draft.source) />
                    <TextField label=tk("form.checked") input_type="date"
                        value=text(|draft| &draft.checked) on_change=set(|draft| &mut draft.checked) />
                    <TextField label=tk("form.geography") attr:maxlength="160"
                        value=text(|draft| &draft.geography) on_change=set(|draft| &mut draft.geography) />
                </div>
            </Disclosure>
            <div>
                <Button button_type="submit" attr:disabled=move || save.pending.get()>
                    {tk(if event.is_some() { "form.save" } else { "form.create" })}
                </Button>
            </div>
        </form>
    }
}

/// «Продукты или услуги»: none means the company.
#[component]
fn Products(
    calendar: Calendar,
    draft: RwSignal<CalendarEventInput>,
    id: Option<Uuid>,
) -> impl IntoView {
    let products = Memo::new(move |_| calendar.data.with(|data| data.products.clone()));
    let select = NodeRef::<html::Select>::new();
    let choose = move |_| {
        let Some(select) = select.get_untracked() else {
            return;
        };
        let chosen = select.selected_options();
        let chosen = (0..chosen.length()).filter_map(|at| {
            let option = chosen.item(at)?;
            let option = option.dyn_into::<web_sys::HtmlOptionElement>().ok()?;
            option.value().parse().ok()
        });
        draft.update(|draft| draft.product_ids = chosen.collect());
    };
    let hint = format!(
        "calendar-products-hint-{}",
        id.map_or_else(|| "new".to_owned(), |id| id.to_string())
    );
    view! {
        <label class="flex flex-col gap-1 text-sm">
            <span class="font-medium">{tk("form.products")}</span>
            <select node_ref=select multiple=true size="4" aria-describedby=hint.clone()
                class="rounded-lg border border-line bg-surface px-2 py-1" on:change=choose>
                <For each=move || products.get() key=|product| (product.id, product.name.clone()) let:product>
                    <option value=product.id.to_string()
                        prop:selected=move || draft.with(|draft| draft.product_ids.contains(&product.id))>
                        {product.name}
                    </option>
                </For>
            </select>
            <small id=hint class="text-xs text-ink-muted">{tk("form.productsHint")}</small>
        </label>
    }
}
