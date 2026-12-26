//! «Объявление N» of a РСЯ group: headings, texts, images, the button, callouts
//! and sitelinks of one combinatorial ad. Port of `rsya-ads.tsx`.

use guru_contracts::{
    BlockStatus, ProductPaidTools, RsyaAdIssue, RsyaAdList, RsyaAdView, RsyaCta, RsyaGroupEdit,
    RsyaSitelinkField, RsyaTextIssue, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::blog_model::occurrences;
use super::message::kept;
use super::plan::SMALL;
use super::rsya::{Rsya, tr, tra};
use super::rsya_groups::ADS;
use super::rsya_images::{AdImages, RsyaImages};
use super::tool_fields::{Choice, LABEL, Leave, LeaveField, MUTED, Pick, ToolPill};
use crate::forms::serial_save::js_trim;

const CALLOUTS: usize = 50;
const SITELINKS: usize = 8;

pub fn tad(key: &str) -> String {
    tr(&format!("ads.{key}"))
}

fn numbered(key: &str, number: usize) -> String {
    tra(&format!("ads.{key}"), &[("number", number.to_string())])
}

fn with_count(key: &str, count: usize) -> String {
    tra(&format!("ads.{key}"), &[("count", count.to_string())])
}

fn filled(texts: &[String]) -> usize {
    let texts = texts.iter().filter(|text| !js_trim(text).is_empty());
    texts.count()
}

/// The text of a Direct limit issue.
fn text_issue(issue: &RsyaTextIssue) -> String {
    use RsyaTextIssue as I;
    let over = |over: &u32| vec![("over", over.to_string())];
    let (key, args) = match issue {
        I::Required => ("required", vec![]),
        I::Shorten { over: by } => ("shorten", over(by)),
        I::ShortenRegular { over: by } => ("shorten_regular", over(by)),
        I::Narrow { over: by } => ("narrow", over(by)),
        I::LongWord { max, word } => (
            "long_word",
            vec![("max", max.to_string()), ("word", word.clone())],
        ),
        I::ShortenUrl { over: by } => ("shorten_url", over(by)),
        I::UrlInvalid => ("url_invalid", vec![]),
        I::ShortenCallout { over: by } => ("shorten_callout", over(by)),
        I::SitelinkChars => ("sitelink_chars", vec![]),
        I::ShortenDescription { over: by } => ("shorten_description", over(by)),
    };
    tra(&format!("text.{key}"), &args)
}

/// The text of an ad issue.
pub fn ad_issue(issue: &RsyaAdIssue) -> String {
    use RsyaAdIssue as I;
    let plain = |key: &str| tr(&format!("adIssue.{key}"));
    let at = |key: &str, number: Option<u32>, issue: String| {
        let number = number.map(|number| ("number", number.to_string()));
        let args: Vec<_> = number.into_iter().chain([("issue", issue)]).collect();
        tra(&format!("adIssue.{key}"), &args)
    };
    match issue {
        I::NoHeading => plain("no_heading"),
        I::NoText => plain("no_text"),
        I::NoImage => plain("no_image"),
        I::CalloutsDesktop => plain("callouts_desktop"),
        I::CalloutsMobile => plain("callouts_mobile"),
        I::TooMany { what } => plain(&format!("too_many.{}", what.as_str())),
        I::Heading { index, issue } => at("heading", Some(*index), text_issue(issue)),
        I::Text { index, issue } => at("text", Some(*index), text_issue(issue)),
        I::Callout { index, issue } => at("callout", Some(*index), text_issue(issue)),
        I::Sitelink { index, issue } => at("sitelink", Some(*index), text_issue(issue)),
        I::Landing { issue } => at("landing", None, text_issue(issue)),
        I::Image { index, issue } => {
            let issue = tr(&format!("image.{}", issue.as_str()));
            at("image", Some(*index), issue)
        }
    }
}

/// The edits of one ad.
#[derive(Clone, Copy)]
struct Edit {
    rsya: Rsya,
    group: Uuid,
    ad: StoredValue<String>,
}

impl Edit {
    fn run(self, edit: impl FnOnce(String) -> RsyaGroupEdit) {
        self.rsya.edit(self.group, edit(self.ad.get_value()));
    }

    fn item(self, list: RsyaAdList, index: usize, value: String) {
        let index = index as u32;
        self.run(|ad| RsyaGroupEdit::Item {
            ad,
            index,
            list,
            value,
        });
    }

    fn remove(self, list: RsyaAdList, index: usize) {
        let index = index as u32;
        self.run(|ad| RsyaGroupEdit::ItemRemove { ad, index, list });
    }
}

#[component]
pub fn RsyaAd(
    rsya: Rsya,
    data: Memo<ProductPaidTools>,
    group: Uuid,
    view: Memo<RsyaAdView>,
    number: Signal<usize>,
    /// The ads of the group.
    count: Signal<usize>,
) -> impl IntoView {
    let id = view.with_untracked(|view| view.ad.id.clone());
    let edit = Edit {
        rsya,
        group,
        ad: StoredValue::new(id.clone()),
    };
    let ready = Memo::new(move |_| view.with(|view| view.ready));
    let status = move || {
        if ready.get() {
            BlockStatus::Ready
        } else {
            BlockStatus::InProgress
        }
    };
    let landing = Memo::new(move |_| data.with(|data| data.rsya.launch.landing_url.clone()));
    let final_url = Memo::new(move |_| data.with(|data| data.rsya.launch.final_url.clone()));
    let or = |text: String, other: &dyn Fn() -> String| {
        if text.is_empty() { other() } else { text }
    };
    let headings = Memo::new(move |_| view.with(|view| view.ad.headings.clone()));
    let texts = Memo::new(move |_| view.with(|view| view.ad.texts.clone()));
    let images = Memo::new(move |_| {
        view.with(|view| AdImages {
            id: view.ad.id.clone(),
            images: view.ad.images.clone(),
            preview: view.ad.preview_image.clone(),
        })
    });
    let checks = Memo::new(move |_| {
        view.with(|view| view.images.iter().cloned().map(Some).collect::<Vec<_>>())
    });
    let cta = move || view.with(|view| view.ad.cta.as_str().to_owned());
    let options = Signal::derive(|| {
        let options = [
            RsyaCta::None,
            RsyaCta::Auto,
            RsyaCta::LearnMore,
            RsyaCta::GoToSite,
            RsyaCta::Order,
        ];
        let options = options.map(|of| {
            let of = of.as_str();
            (of.to_owned(), tad(&format!("ctaOptions.{of}")))
        });
        options.into_iter().collect::<Vec<Choice>>()
    });
    let pick = move |picked: String| {
        if let Ok(value) = serde_json::from_value::<RsyaCta>(picked.into()) {
            edit.run(|ad| RsyaGroupEdit::Cta { ad, value });
        }
    };
    let advice = move || {
        let category = data.with(|data| data.rsya.cta_category);
        let category = tad(&format!("ctaCategory.{}", category.as_str()));
        tra("ads.ctaRecommendation", &[("category", category)])
    };
    let (full, single) = (move || count.get() >= ADS, move || count.get() <= 1);
    let issues = Memo::new(move |_| view.with(|view| view.issues.clone()));
    let problems = move || {
        issues.with(|issues| {
            let lines = issues
                .iter()
                .map(|issue| view! { <li>{ad_issue(issue)}</li> });
            (!issues.is_empty()).then(|| {
                view! {
                    <ul class="list-disc pl-5 text-xs text-ink-muted">{lines.collect_view()}</ul>
                }
            })
        })
    };
    view! {
        <section class="flex flex-col gap-3 rounded-lg border border-line px-3 py-3">
            <div class="flex flex-wrap items-center gap-2">
                <span class="font-medium">{move || numbered("title", number.get())}</span>
                <ToolPill status=Signal::derive(status)
                    label=Signal::derive(move || tad(if ready.get() { "ready" } else { "inProgress" })) />
                <span class="ml-auto flex gap-2">
                    <button type="button" class=SMALL disabled=full
                        on:click=move |_| edit.run(|ad| RsyaGroupEdit::AdDuplicate { ad })>
                        {tad("duplicate")}
                    </button>
                    <button type="button" class=SMALL aria-label=tad("remove") disabled=single
                        on:click=move |_| edit.run(|ad| RsyaGroupEdit::AdRemove { ad })>
                        "×"
                    </button>
                </span>
            </div>
            <div class="flex flex-col gap-1 text-xs">
                <span class="text-ink-muted">{tad("landing")}</span>
                <span class="break-all">{move || or(landing.get(), &|| tad("landingNone"))}</span>
            </div>
            <TextList edit list=RsyaAdList::Headings values=headings max=7 />
            <TextList edit list=RsyaAdList::Texts values=texts max=3 />
            <RsyaImages project=rsya.project ad=images checks ready=Callback::new(move |()| rsya.ready_edit(group)) />
            <Disclosure preference=format!("rsya-ad:{id}") class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 text-xs font-medium">{tad("extras")}</summary>
                <div class="flex flex-col gap-3 border-t border-line px-3 py-2">
                    <label class=LABEL>
                        <span class=MUTED>{tad("cta")}</span>
                        <Pick value=Signal::derive(cta) options on_pick=pick />
                        <span class=MUTED>{tad("ctaHint")}</span>
                        <span class=MUTED>{advice}</span>
                    </label>
                    <Callouts edit view />
                    <Sitelinks edit view />
                    <div class="flex flex-col gap-1 text-xs">
                        <span class="text-ink-muted">{tad("finalUrl")}</span>
                        <span class="break-all">{move || or(final_url.get(), &|| "—".to_owned())}</span>
                    </div>
                </div>
            </Disclosure>
            {problems}
        </section>
    }
}

/// «Заголовки · n/7» and «Тексты · n/3». The rows are told apart by their text,
/// repeated ones by their occurrence.
#[component]
fn TextList(edit: Edit, list: RsyaAdList, values: Memo<Vec<String>>, max: usize) -> impl IntoView {
    let (one, add) = if list == RsyaAdList::Headings {
        ("heading", "addHeading")
    } else {
        ("text", "addText")
    };
    let keys = Memo::new(move |_| values.with(|values| occurrences(values)));
    let many = Memo::new(move |_| values.with(|values| values.len() > 1));
    let row = move |key: (String, usize)| {
        let value = Signal::stored(key.0.clone());
        let at = kept(move || keys.with(|keys| keys.iter().position(|of| *of == key)));
        let label = Signal::derive(move || numbered(one, at.get() + 1));
        let remove = move || {
            many.get().then(|| {
                view! {
                    <button type="button" class=SMALL aria-label=tad("removeItem")
                        on:click=move |_| edit.remove(list, at.get_untracked())>
                        "×"
                    </button>
                }
            })
        };
        view! {
            <div class="flex items-center gap-2">
                <LeaveField kind=Leave::Plain value label placeholder=label
                    on_save=move |value| edit.item(list, at.get_untracked(), value) />
                {remove}
            </div>
        }
    };
    let more = move || {
        values.with(|values| values.len() < max).then(|| {
            view! {
                <button type="button" class=format!("{SMALL} self-start")
                    on:click=move |_| edit.run(|ad| RsyaGroupEdit::ItemAdd { ad, list })>
                    {tad(add)}
                </button>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-1">
            <span class="text-xs font-medium">
                {move || with_count(list.as_str(), values.with(|values| filled(values)))}
            </span>
            <For each=move || keys.get() key=Clone::clone children=row />
            {more}
        </div>
    }
}

/// Empty rows that only this page knows: a text typed into one stores it.
#[derive(Clone, Copy)]
struct Extra(RwSignal<usize>);

impl Extra {
    fn stored(self) {
        self.0.update(|extra| *extra = extra.saturating_sub(1));
    }

    fn add(
        self,
        shown: impl Fn() -> bool + Send + Sync + 'static,
        key: &'static str,
    ) -> impl IntoView {
        move || {
            shown().then(|| {
                view! {
                    <button type="button" class=format!("{SMALL} self-start")
                        on:click=move |_| self.0.update(|extra| *extra += 1)>
                        {tad(key)}
                    </button>
                }
            })
        }
    }
}

fn optional(empty: impl Fn() -> bool + Send + Sync + 'static) -> impl IntoView {
    move || empty().then(|| view! { <span class=MUTED>{tad("optional")}</span> })
}

/// «Уточнения · n/50»: the stored callouts and the empty rows.
#[component]
fn Callouts(edit: Edit, view: Memo<RsyaAdView>) -> impl IntoView {
    let extra = Extra(RwSignal::new(0));
    let stored = Memo::new(move |_| view.with(|view| view.ad.callouts.clone()));
    let length = Memo::new(move |_| view.with(|view| view.callout_length));
    let count = Memo::new(move |_| stored.with(|stored| filled(stored)));
    let keys = Memo::new(move |_| {
        let mut rows = stored.get();
        rows.extend(std::iter::repeat_n(String::new(), extra.0.get()));
        rows.truncate(CALLOUTS);
        occurrences(&rows)
    });
    let row = move |key: (String, usize)| {
        let value = Signal::stored(key.0.clone());
        let at = kept(move || keys.with(|keys| keys.iter().position(|of| *of == key)));
        let own = Memo::new(move |_| at.get() < stored.with(Vec::len));
        let save = move |value| {
            edit.item(RsyaAdList::Callouts, at.get_untracked(), value);
            if !own.get_untracked() {
                extra.stored();
            }
        };
        let remove = move || {
            own.get().then(|| {
                view! {
                    <button type="button" class=SMALL aria-label=tad("removeItem")
                        on:click=move |_| edit.remove(RsyaAdList::Callouts, at.get_untracked())>
                        "×"
                    </button>
                }
            })
        };
        view! {
            <div class="flex items-center gap-2">
                <LeaveField kind=Leave::Plain value on_save=save
                    placeholder=Signal::derive(move || numbered("callout", at.get() + 1)) />
                {remove}
            </div>
        }
    };
    let summary = move || {
        (count.get() > 0).then(|| {
            view! {
                <span class=MUTED>
                    {move || with_count("calloutSummary", count.get())}" ·"" "
                    {move || tra("ads.calloutLength", &[("length", length.get().to_string())])}
                </span>
            }
        })
    };
    view! {
        <div class="flex flex-col gap-1">
            <span class="text-xs font-medium">{move || with_count("callouts", count.get())}</span>
            {optional(move || keys.with(Vec::is_empty))}
            <For each=move || keys.get() key=Clone::clone children=row />
            {extra.add(move || keys.with(|keys| keys.len() < CALLOUTS), "addCallout")}
            {summary}
        </div>
    }
}

/// The title, the address and the description of a sitelink.
type Link = [String; 3];

/// «Быстрые ссылки · n/8»: a repeated address is flagged.
#[component]
fn Sitelinks(edit: Edit, view: Memo<RsyaAdView>) -> impl IntoView {
    let extra = Extra(RwSignal::new(0));
    let stored = Memo::new(move |_| {
        view.with(|view| {
            let links = view.ad.sitelinks.iter();
            let links = links.map(|of| [&of.title, &of.url, &of.description].map(String::clone));
            links.collect::<Vec<Link>>()
        })
    });
    let count =
        move || stored.with(|links| links.iter().filter(|link| filled(&link[..]) > 0).count());
    let keys = Memo::new(move |_| {
        let mut rows = stored.get();
        rows.extend(std::iter::repeat_n(Link::default(), extra.0.get()));
        rows.truncate(SITELINKS);
        occurrences(&rows)
    });
    let row = move |key: (Link, usize)| {
        let [title, url, description] = key.0.clone();
        let at = kept(move || keys.with(|keys| keys.iter().position(|of| *of == key)));
        let own = Memo::new(move |_| at.get() < stored.with(Vec::len));
        let double = Memo::new(move |_| {
            view.with(|view| view.sitelink_duplicates.get(at.get()).copied().flatten())
        });
        let field = move |field: RsyaSitelinkField, value: String, hint: &str| {
            let save = move |value| {
                let index = at.get_untracked() as u32;
                edit.run(|ad| RsyaGroupEdit::Sitelink {
                    ad,
                    field,
                    index,
                    value,
                });
                if !own.get_untracked() {
                    extra.stored();
                }
            };
            view! {
                <LeaveField kind=Leave::Plain value=Signal::stored(value) placeholder=tad(hint) on_save=save />
            }
        };
        let flagged = move || {
            double.get().map(|number| {
                view! { <span class=MUTED>{numbered("sitelinkDuplicate", number as usize)}</span> }
            })
        };
        let remove = move || {
            own.get().then(|| {
                view! {
                    <button type="button" class=format!("{SMALL} self-start")
                        on:click=move |_| edit.remove(RsyaAdList::Sitelinks, at.get_untracked())>
                        {tad("removeItem")}
                    </button>
                }
            })
        };
        view! {
            <div class="flex flex-col gap-1 rounded-lg border border-line px-2 py-2">
                <div class="grid gap-1 sm:grid-cols-3">
                    {field(RsyaSitelinkField::Title, title, "sitelinkTitle")}
                    {field(RsyaSitelinkField::Url, url, "sitelinkUrl")}
                    {field(RsyaSitelinkField::Description, description, "sitelinkDescription")}
                </div>
                {flagged}
                {remove}
            </div>
        }
    };
    view! {
        <div class="flex flex-col gap-1">
            <span class="text-xs font-medium">{move || with_count("sitelinks", count())}</span>
            {optional(move || keys.with(Vec::is_empty))}
            <For each=move || keys.get() key=Clone::clone children=row />
            {extra.add(move || keys.with(|keys| keys.len() < SITELINKS), "addSitelink")}
        </div>
    }
}
