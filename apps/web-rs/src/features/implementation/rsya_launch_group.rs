//! «Шаг 2 · Группа N» of РСЯ and its «Шаг 3 · Объявление N». Port of
//! `LaunchGroup` in `rsya-launch.tsx` and of `RsyaAudienceConditions` in
//! `rsya-audience.tsx`.

use guru_contracts::{RsyaAudience, RsyaBuild, RsyaLaunchAd, RsyaLaunchGroup, Uuid};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::direct_links::{AdLinks, LinkScope};
use super::message::kept;
use super::rsya::{tr, tra};
use super::rsya_launch::{Row, tl};
use super::rsya_model::interests;
use super::tool_fields::ToolPill;
use crate::forms::serial_save::js_trim;
use crate::i18n::t;

fn ta(key: &str) -> String {
    t(&format!("implementation.rsyaAudience.{key}"))
}

fn row(key: &str) -> String {
    tl(&format!("groupRows.{key}"))
}

fn or(text: &str, other: impl FnOnce() -> String) -> String {
    if text.is_empty() {
        other()
    } else {
        text.to_owned()
    }
}

fn list(values: &[String]) -> String {
    or(&values.join(", "), || tl("none"))
}

pub fn autotargeting(value: Option<bool>) -> String {
    ta(match value {
        None => "unknown",
        Some(true) => "on",
        Some(false) => "off",
    })
}

/// The conditions of an audience; its segment falls back to the product's.
pub fn conditions(value: Option<&RsyaAudience>, segment: &str) -> impl IntoView + use<> {
    let text = |read: fn(&RsyaAudience) -> &String| {
        let text = value.map(|value| js_trim(read(value)));
        text.unwrap_or_default().to_owned()
    };
    let segment = or(&text(|of| &of.segment), || js_trim(segment).to_owned());
    let rows = [
        ("segment", segment),
        ("include", text(|of| &of.include)),
        ("exclude", text(|of| &of.exclude)),
        ("domains", text(|of| &of.domains)),
    ];
    let rows = rows.map(|(key, text)| {
        view! {
            <div>
                <dt class="font-medium">{ta(key)}</dt>
                <dd class="whitespace-pre-line break-words">{or(&text, || ta("unknown"))}</dd>
            </div>
        }
    });
    view! { <dl class="grid gap-2">{rows.collect_view()}</dl> }
}

fn dont_fill() -> AnyView {
    view! { <span class="text-ink-muted">{row("dontFill")}</span> }.into_any()
}

/// The audience that a company's group is launched with.
#[component]
pub fn AudienceSummary(value: Option<RsyaAudience>, segment: String) -> impl IntoView {
    let keywords = value.as_ref().and_then(|of| of.keywords.as_deref());
    let phrases = or(js_trim(keywords.unwrap_or_default()), || {
        ta(if keywords == Some("") {
            "phrasesOff"
        } else {
            "phrasesUnknown"
        })
    });
    let auto = ta(match value.as_ref().and_then(|of| of.autotargeting) {
        None => "unknown",
        Some(true) => "on",
        Some(false) => "off",
    });
    view! {
        <section class="flex flex-col gap-2 rounded-lg border border-line p-3 text-xs">
            <h6 class="font-semibold">{ta("prepared")}</h6>
            <p class="whitespace-pre-line break-words">{ta("keywords")}" ·"{" "}{phrases}</p>
            <p>{ta("autotargeting")}" ·"{" "}{auto}</p>
            {conditions(value.as_ref(), &segment)}
        </section>
    }
}

/// Everything of a group that is only read; it is drawn anew when it changes.
fn rows(data: &RsyaBuild, group: &RsyaLaunchGroup) -> impl IntoView + use<> {
    let launch = &data.launch;
    let audience = group.audience.as_ref();
    let own = data.groups.iter().find(|of| of.id == group.id);
    let own = own.map(|of| js_trim(&of.interests)).unwrap_or_default();
    let count = interests(own);
    let keywords = or(&group.keywords, || {
        let off = audience.and_then(|of| of.keywords.as_deref()) == Some("");
        ta(if off { "phrasesOff" } else { "phrasesUnknown" })
    });
    let interests = if count > 0 {
        let count = [("count", count.to_string())];
        view! {
            <span>{tra("launch.groupRows.interestsCount", &count)}</span>
            <span class="whitespace-pre-line break-all">{own.to_owned()}</span>
        }
        .into_any()
    } else {
        dont_fill()
    };
    let none = || tl("none");
    let geography = or(&launch.geography, none);
    let target = autotargeting(audience.and_then(|of| of.autotargeting));
    let conditions = conditions(audience, &data.segment);
    let (sitelinks, callouts) = (list(&group.sitelinks), list(&group.callouts));
    let url = or(&launch.utm_template, || launch.recommended_utm.clone());
    let final_url = or(&launch.final_url, none);
    let ads = group.ads.iter().map(|of| ad(of, final_url.clone()));
    let ads = ads.collect_view();
    view! {
        <Row number=1 title=row("geography")><span>{geography}</span></Row>
        <Row number=2 title=row("scenario")><span>{ta("prepared")}</span></Row>
        <Row number=3 title=row("autotargeting")>{target}</Row>
        <Row number=4 title=row("keywords")><span class="whitespace-pre-line">{keywords}</span></Row>
        <Row number=5 title=row("minus")>{dont_fill()}</Row>
        <Row number=6 title=row("interests")>{interests}</Row>
        <Row number=7 title=row("segments")>{conditions}</Row>
        <Row number=8 title=row("sitelinks")><span>{sitelinks}</span></Row>
        <Row number=9 title=row("callouts")><span>{callouts}</span></Row>
        <Row number=10 title=row("url")><span class="break-all">{url}</span></Row>
        <Row number=11 title=row("adjustments")>{dont_fill()}</Row>
        {ads}
    }
}

fn ad(ad: &RsyaLaunchAd, link: String) -> impl IntoView + use<> {
    let counted = |key: &str, values: &[String]| {
        let count = [("count", values.len().to_string())];
        (tra(&format!("launch.adRows.{key}"), &count), list(values))
    };
    let texts = [
        counted("headings", &ad.headings),
        counted("texts", &ad.texts),
        counted("images", &ad.images),
    ];
    let texts = (2..).zip(texts).map(|(number, (title, text))| {
        view! { <Row number title><span>{text}</span></Row> }
    });
    let texts = texts.collect_view();
    let cta = tr(&format!("ads.ctaOptions.{}", ad.cta.as_str()));
    let title = tra("launch.adTitle", &[("number", ad.number.to_string())]);
    view! {
        <div class="mt-2 flex flex-col rounded-lg border border-dashed border-line px-3 py-1">
            <span class="py-1 text-xs font-medium">{title}</span>
            <Row number=1 title=tl("adRows.link")><span class="break-all">{link}</span></Row>
            {texts}
            <Row number=5 title=tl("adRows.cta")><span>{cta}</span></Row>
        </div>
    }
}

#[component]
pub fn LaunchGroup(data: Memo<RsyaBuild>, id: Uuid, links: LinkScope) -> impl IntoView {
    let group = kept(move || {
        data.with(|data| {
            let mut groups = data.launch.groups.iter();
            groups.find(|group| group.id == id).cloned()
        })
    });
    let status = Memo::new(move |_| group.with(|group| group.status));
    let title = move || {
        let number = group.with(|group| group.number.to_string());
        tra("launch.groupTitle", &[("number", number)])
    };
    // A link is read anew once the ads or their page look different.
    let context = Memo::new(move |_| {
        data.with(|data| {
            let page = or(&data.launch.final_url, || data.launch.landing_url.clone());
            group.with(|group| serde_json::to_string(&(page, &group.ads)).unwrap_or_default())
        })
    });
    view! {
        <Disclosure preference=format!("rsya-launch-group:{id}") class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-3 py-2 text-xs">
                <span class="font-medium">{title}</span>
                <span class="text-ink-muted">{move || group.with(|group| group.name.clone())}</span>
                <span class="ml-auto">
                    <ToolPill status label=Signal::derive(move || tr(&format!("status.{}", status.get().as_str()))) />
                </span>
            </summary>
            <div class="flex flex-col border-t border-line px-3 pb-2">
                {move || data.with(|data| group.with(|group| rows(data, group)))}
                <AdLinks scope=links context />
            </div>
        </Disclosure>
    }
}
