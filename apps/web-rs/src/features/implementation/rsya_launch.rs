//! «Запуск» of РСЯ: what to set in Direct, the campaign first, then each group and ad.

use guru_contracts::{
    CompanyLaunchPlacement, EvaluationTool, ProductPaidTools, RsyaCampaignIssue, RsyaField,
    RsyaLaunch,
};
use leptos::prelude::*;

use super::approved_campaign::ApprovedCampaign;
use super::direct_links::LinkScope;
use super::direct_strategy::StrategySummary;
use super::message::kept;
use super::paid_launch_target::{RSYA_PLAN, rsya_issue};
use super::rsya::{Rsya, launch_scope, tr, tra};
use super::rsya_launch_group::LaunchGroup;
use super::rsya_plan::RsyaPlanForm;
use super::rsya_strategy::{Exclusions, FieldInput, Strategy};
use super::tool_fields::{Choice, LABEL, Pick};
use super::tool_numbers::rub;

const QUIET: &str = "text-ink-muted";
const PROMOTIONS: [&str; 4] = ["скидка", "выгода", "кешбэк", "подарок"];

pub fn tl(key: &str) -> String {
    tr(&format!("launch.{key}"))
}

/// A numbered row of the launch: «N. Title» and its value.
#[component]
pub fn Row(
    number: u32,
    #[prop(into)] title: Signal<String>,
    #[prop(optional)] id: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        <div id=(!id.is_empty()).then_some(id) class="grid gap-1 border-t border-line py-2 sm:grid-cols-[14rem_1fr]">
            <span class="text-xs font-medium">{number}". "{move || title.get()}</span>
            <div class="flex min-w-0 flex-col gap-1 text-xs">{children()}</div>
        </div>
    }
}

fn campaign_issue(issue: &RsyaCampaignIssue) -> String {
    use RsyaCampaignIssue as I;
    let key = match issue {
        I::Placement { index } => {
            let args = [("number", index.to_string())];
            return tra("launch.issues.placement", &args);
        }
        I::Geography => "geography",
        I::Volume => "volume",
        I::Search => "search",
        I::Budget => "budget",
        I::Counter => "counter",
        I::Goal => "goal",
        I::Price => "price",
    };
    tl(&format!("issues.{key}"))
}

#[component]
pub fn RsyaLaunchStep(rsya: Rsya, data: Memo<ProductPaidTools>) -> impl IntoView {
    let tool = Memo::new(move |_| data.with(|data| data.rsya.clone()));
    let launch = Memo::new(move |_| tool.with(|tool| tool.launch.clone()));
    let read = move |of: fn(&RsyaLaunch) -> &String| {
        Memo::new(move |_| launch.with(|launch| of(launch).clone()))
    };
    let landing = read(|of| &of.landing_url);
    let template = read(|of| &of.utm_template);
    let recommended = read(|of| &of.recommended_utm);
    let final_url = read(|of| &of.final_url);
    let start = read(|of| &of.launch_date);
    let suggested = read(|of| &of.suggested_start);
    let shown_start = Signal::derive(move || {
        let start = start.get();
        if start.is_empty() {
            suggested.get()
        } else {
            start
        }
    });
    let budget = move || {
        let budget = launch.with(|of| of.panel.budget);
        tra("launch.budgetContext", &[("budget", rub(budget, 0))])
    };
    let ready = move || {
        let (ready, total) = launch.with(|of| (of.count.groups_ready, of.groups.len()));
        let args = [("ready", ready.to_string()), ("total", total.to_string())];
        tra("launch.groupsReady", &args)
    };
    let issues = Memo::new(move |_| launch.with(|of| of.campaign_issues.clone()));
    let issues = move || {
        issues.with(|issues| {
            let lines = issues
                .iter()
                .map(|issue| view! { <li id=rsya_issue(issue)>{campaign_issue(issue)}</li> });
            (!issues.is_empty()).then(|| view! {
                <div class="flex flex-col gap-1 rounded-lg border border-dashed border-line px-3 py-2 text-xs">
                    <span class="font-medium">{tl("issuesTitle")}</span>
                    <ul class="list-disc pl-5 text-ink-muted">{lines.collect_view()}</ul>
                </div>
            })
        })
    };
    let skip = |number: u32, title: &str| {
        view! {
            <Row number title=tl(title)>
                <span class="font-medium text-ink-muted">{tl("skip")}</span>
            </Row>
        }
    };
    let page = move || {
        let page = landing.get();
        if page.is_empty() {
            tl("pageNone")
        } else {
            page
        }
    };
    let outdated = Memo::new(move |_| template.with(|of| recommended.with(|to| of != to)));
    let accept = move || {
        outdated.get().then(|| {
            let accept = move |_| rsya.field(RsyaField::UtmTemplate, recommended.get_untracked());
            view! {
                <button type="button" class="self-start text-accent underline" on:click=accept>
                    {tl("urlUse")}
                </button>
            }
        })
    };
    let address = move || {
        let address = final_url.get();
        if address.is_empty() {
            "—".to_owned()
        } else {
            address
        }
    };
    let approved = Memo::new(move |_| {
        tool.with(|tool| {
            let id = tool.plan.approved.as_ref()?.id;
            Some((tool.plan.source.product_id, id))
        })
    });
    let some = Memo::new(move |_| approved.with(Option::is_some));
    let campaign = move || {
        some.get().then(|| {
            let of = kept(move || approved.get());
            view! {
                <ApprovedCampaign project=rsya.project placement=EvaluationTool::YandexRsya
                    product=Signal::derive(move || of.get().0) version=Signal::derive(move || of.get().1) />
            }
        })
    };
    // Another approved version or start day starts the plan's form anew.
    let form = Memo::new(move |_| {
        let key = tool.with(|tool| {
            let approved = tool.plan.approved.as_ref();
            (tool.plan.source.product_id, approved.map(|of| of.id))
        });
        (key, start.get())
    });
    let plan = Memo::new(move |_| tool.with(|tool| tool.plan.clone()));
    let dont_fill = |label: &str| view! { <span>{tl(label)}": "{tl("groupRows.dontFill")}</span> };
    let totals = move || {
        let (total, fixed) = launch.with(|of| (of.groups.len(), of.count.fixed));
        let args = [("total", total.to_string()), ("fixed", fixed.to_string())];
        tra("launch.groupTotals", &args)
    };
    let groups = Memo::new(move |_| {
        launch.with(|of| of.groups.iter().map(|group| group.id).collect::<Vec<_>>())
    });
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-wrap gap-4 text-xs"><span>{budget}</span><span>{ready}</span></div>
            {issues}
            <section class="flex flex-col">
                <h5 class="pb-2 font-semibold">{tl("campaignStep")}</h5>
                <Row id="product-rsya-launch-page" number=1 title=tl("page")><span class="break-all">{page}</span></Row>
                <Row number=2 title=tl("name")>
                    <FieldInput rsya field=RsyaField::CampaignName value=read(|of| &of.campaign_name)
                        placeholder=read(|of| &of.suggested_name) />
                </Row>
                {skip(3, "company")}
                <Row number=4 title=tl("placements")><span>{tl("placementsValue")}</span></Row>
                <Row number=5 title=tl("strategy")>
                    <StrategySummary scope=launch_scope(rsya, tool)>
                        <Strategy rsya tool start=shown_start />
                    </StrategySummary>
                </Row>
                {skip(6, "calls")}
                <Row id=RSYA_PLAN number=7 title=tl("dates")>
                    <label class=LABEL>
                        <span class=QUIET>{tl("start")}</span>
                        <FieldInput rsya field=RsyaField::LaunchDate value=shown_start date=true />
                        <span class=QUIET>{tl("startHint")}</span>
                    </label>
                    <For each=move || [form.get()] key=Clone::clone let:of>
                        <RsyaPlanForm rsya plan start_date=of.1 />
                    </For>
                    {campaign}
                </Row>
                {skip(8, "schedule")}
                <Row number=9 title=tl("url")>
                    <FieldInput rsya field=RsyaField::UtmTemplate value=template placeholder=recommended />
                    <span class="break-all text-ink-muted">{tl("urlRecommended")}": "{move || recommended.get()}</span>
                    {accept}
                    <span class="break-all">{tr("ads.finalUrl")}": "{address}</span>
                </Row>
                <Row number=10 title=tl("promotion")><Promotion rsya launch /></Row>
                {skip(11, "recommendations")}
                <Row number=12 title=tl("advanced")>
                    {dont_fill("adjustments")}
                    {dont_fill("minus")}
                    <span>{tl("monitoring")}": "{tl("monitoringValue")}</span>
                    <span class="font-medium">{tl("exclusions")}</span>
                    <Exclusions rsya launch />
                </Row>
            </section>
            <section id="product-rsya-launch-groups" class="flex flex-col gap-2">
                <h5 class="font-semibold">{tl("groupStep")}</h5>
                <span class="text-xs text-ink-muted">{totals}</span>
                <label class="flex flex-col gap-1 text-xs">
                    <span class=QUIET>{tl("geography")}</span>
                    <FieldInput rsya field=RsyaField::Geography value=read(|of| &of.geography)
                        placeholder=Signal::derive(|| tl("geographyPlaceholder")) />
                </label>
                <For each=move || groups.get() key=|id| *id let:id>
                    <LaunchGroup data=tool id links=LinkScope {
                        project: rsya.project,
                        product: Some(rsya.product),
                        placement: CompanyLaunchPlacement::Rsya,
                        group: id,
                    } />
                </For>
            </section>
        </div>
    }
}

#[component]
fn Promotion(rsya: Rsya, launch: Memo<RsyaLaunch>) -> impl IntoView {
    let kind = Signal::derive(move || launch.with(|of| of.promotion.kind.clone()));
    let options = Signal::derive(|| {
        let none = (String::new(), tl("promotionNone"));
        let kinds = PROMOTIONS.map(|kind| (kind.to_owned(), kind.to_owned()));
        std::iter::once(none).chain(kinds).collect::<Vec<Choice>>()
    });
    type Field = (RsyaField, &'static str, bool, fn(&RsyaLaunch) -> &String);
    let fields: [Field; 6] = [
        (
            RsyaField::PromotionDescription,
            "promotionDescription",
            false,
            |of| &of.promotion.description,
        ),
        (
            RsyaField::PromotionDiscount,
            "promotionDiscount",
            false,
            |of| &of.promotion.discount,
        ),
        (RsyaField::PromotionCode, "promotionCode", false, |of| {
            &of.promotion.code
        }),
        (RsyaField::PromotionFrom, "promotionFrom", true, |of| {
            &of.promotion.from
        }),
        (RsyaField::PromotionTo, "promotionTo", true, |of| {
            &of.promotion.to
        }),
        (RsyaField::PromotionUrl, "promotionUrl", false, |of| {
            &of.promotion.url
        }),
    ];
    let fields = fields.map(|(field, label, date, read)| {
        let value = Memo::new(move |_| launch.with(|of| read(of).clone()));
        view! {
            <label class=LABEL>
                <span class=QUIET>{tl(label)}</span>
                <FieldInput rsya field value date />
            </label>
        }
    });
    view! {
        <label class=LABEL>
            <span class=QUIET>{tl("promotionType")}</span>
            <Pick value=kind options on_pick=move |value| rsya.field(RsyaField::PromotionType, value) />
        </label>
        {fields.collect_view()}
    }
}
