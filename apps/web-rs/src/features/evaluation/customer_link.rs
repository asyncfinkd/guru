//! Operator-confirmed pseudonymous customer relationship for a ledger record.

use chrono::NaiveDateTime;
use guru_contracts::{BusinessLead, CustomerLink, EvaluationTool, Uuid};
use guru_ui::Button;
use leptos::{html, prelude::*};

use super::business_forms::{BusinessSubmission, FIELD, choice, form, optional_text, text};
use crate::i18n::t;
use crate::queries::{CompanyProductKey, use_api_queries};

const CHANNELS: [EvaluationTool; 28] = {
    use EvaluationTool::*;
    [
        YandexSearch,
        YandexRsya,
        YandexOrganic,
        GoogleSearch,
        GoogleDisplay,
        GoogleOrganic,
        YoutubeContent,
        YoutubeVideo,
        MetaAds,
        InstagramContent,
        FacebookContent,
        VkAds,
        VkContent,
        TelegramAds,
        TelegramSeeding,
        TelegramContent,
        Email,
        Site,
        Pr,
        ArticlesCases,
        YandexBusiness,
        GoogleBusiness,
        OnlineChat,
        OnlinePayment,
        AbandonedCart,
        ReviewCollection,
        Referral,
        Loyalty,
    ]
};

fn label(key: &str) -> String {
    t(&format!("lifecycle.{key}"))
}

#[component]
fn LinkField(name: &'static str, children: Children) -> impl IntoView {
    view! { <label class="flex flex-col gap-1">{label(name)}{children()}</label> }
}

#[component]
pub(super) fn CustomerLinkEditor(
    project: Uuid,
    product: Option<Uuid>,
    lead: BusinessLead,
    pending: Signal<bool>,
    save: Callback<BusinessSubmission>,
) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let cache = queries.cache;
    let lifecycle = queries.lifecycle.observe(move || {
        Some(CompanyProductKey {
            project: cache.project_key(Some(project))?,
            product_id: product,
        })
    });
    let lifecycle = Memo::new(move |_| lifecycle.data().filter(|data| !data.segments.is_empty()));
    (move || lifecycle.get().map(|options| {
        let form_node = NodeRef::<html::Form>::new();
        let original = lead.clone();
        let remove = lead.clone();
        let link = lead.customer_link.as_ref();
        let existing_job = link.and_then(|link| link.jtbd_id);
        let submit = move |event| {
            let Some((form, node)) = form(event) else { return; };
            let contact = text(&form, "first_contact_at");
            let (Ok(first_contact), Some(first_channel), Ok(segment_id)) = (
                NaiveDateTime::parse_from_str(&contact, "%Y-%m-%dT%H:%M"),
                choice(&form, "first_channel"), text(&form, "segment_id").parse(),
            ) else { return; };
            let jtbd_id = if product.is_some() { text(&form, "jtbd_id").parse().ok() } else { existing_job };
            let customer_link = CustomerLink {
                acquisition_cost: optional_text(&form, "acquisition_cost"),
                anonymous_id: text(&form, "anonymous_id"),
                contact_count: text(&form, "contact_count").parse().ok(),
                first_channel, first_contact_at: first_contact.and_utc(),
                followup_cost: optional_text(&form, "followup_cost"),
                jtbd_id, observed_through: text(&form, "observed_through").parse().ok(),
                segment_id, source: text(&form, "source"),
            };
            save.run(BusinessSubmission { lead: BusinessLead { customer_link: Some(customer_link), ..original.clone() }, form: node });
        };
        let remove_link = move |_| {
            if let Some(node) = form_node.get_untracked() {
                save.run(BusinessSubmission { lead: BusinessLead { customer_link: None, ..remove.clone() }, form: node });
            }
        };
        let linked = link.is_some();
        let anonymous_id = link.map(|link| link.anonymous_id.clone()).unwrap_or_default();
        let summary = linked.then(|| format!(" · {anonymous_id}"));
        let first_contact = link.map(|link| link.first_contact_at.format("%Y-%m-%dT%H:%M").to_string()).unwrap_or_default();
        let source = link.map(|link| link.source.clone()).unwrap_or_default();
        let observed_through = link.and_then(|link| link.observed_through).map(|date| date.to_string()).unwrap_or_default();
        let contact_count = link.and_then(|link| link.contact_count).map(|value| value.to_string()).unwrap_or_default();
        let channel = link.map(|link| link.first_channel);
        let segment_id = link.map(|link| link.segment_id);
        let amounts = [("acquisition_cost", link.and_then(|link| link.acquisition_cost.clone())), ("followup_cost", link.and_then(|link| link.followup_cost.clone()))];
        view! {
            <details class="rounded border border-line p-3">
                <summary class="cursor-pointer font-medium">{label("customer_link")}{summary}</summary>
                <p class="mt-2 text-xs text-ink-muted">{label("no_personal_data")}</p>
                <form node_ref=form_node class="mt-3 grid gap-2 sm:grid-cols-2" on:submit=submit>
                    <LinkField name="anonymous_id"><input name="anonymous_id" class=FIELD required maxlength="64" pattern=r"[A-Za-z0-9_.:\-]+" value=anonymous_id /></LinkField>
                    <LinkField name="first_contact_at"><input name="first_contact_at" type="datetime-local" class=FIELD required
                        value=first_contact /></LinkField>
                    <LinkField name="first_channel"><select name="first_channel" class=FIELD>
                        {CHANNELS.into_iter().map(|value| view! { <option value=value.as_str() selected=channel==Some(value)>{t(&format!("evaluation.tools.{}.label", value.as_str()))}</option> }).collect_view()}
                    </select></LinkField>
                    <LinkField name="segment"><select name="segment_id" required class=FIELD>
                        {options.segments.into_iter().map(|segment| view! { <option value=segment.id.to_string() selected=segment_id==Some(segment.id)>{segment.name}</option> }).collect_view()}
                    </select></LinkField>
                    {product.is_some().then(|| view! { <LinkField name="jtbd"><select name="jtbd_id" class=FIELD>
                        <option value="">{label("any_job")}</option>
                        {options.jobs.into_iter().map(|job| view! { <option value=job.id.to_string() selected=existing_job==Some(job.id)>{job.name}</option> }).collect_view()}
                    </select></LinkField> })}
                    <LinkField name="source"><input name="source" class=FIELD required value=source /></LinkField>
                    <LinkField name="observed_through"><input name="observed_through" type="date" class=FIELD value=observed_through /></LinkField>
                    <LinkField name="contact_count"><input name="contact_count" type="number" min="1" step="1" class=FIELD value=contact_count /></LinkField>
                    {amounts.into_iter().map(|(name, value)| view! {
                        <LinkField name><input name=name type="number" min="0" step="0.01" class=FIELD value=value.unwrap_or_default() /></LinkField>
                    }).collect_view()}
                    <div class="flex gap-2 sm:col-span-2">
                        <Button button_type="submit" attr:disabled=move || pending.get()>{label("save")}</Button>
                        {linked.then(|| view! { <Button attr:disabled=move || pending.get() on:click=remove_link>{label("remove_link")}</Button> })}
                    </div>
                </form>
            </details>
        }
    })).into_any()
}
