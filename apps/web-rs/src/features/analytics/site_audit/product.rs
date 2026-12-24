//! The page of «Карточка товара · Продукт/Услуга», drawn as the visitor sees it.
//! Port of `site-audit-product.tsx`.

use guru_contracts::{
    BlockStatus, Decision, ProductPageAudit, ProductPageCopyBlock, ProductPageCopyInput,
    ProductPageCrumb, ProductPageSection, ProductPageSectionState, SiteAudit,
    SiteAuditDecisionInput, SiteAuditFieldInput, Uuid,
};
use guru_ui::Disclosure;
use leptos::context::Provider;
use leptos::prelude::*;

use super::cta::ProductCtas;
use super::parts::{DecisionBoxes, SectionFrame, SectionLook};
use super::product_parts::{Conditions, CopyFromCard, Gallery, MeaningPhoto, Reviews};
use super::semantics::PageSemantics;
use super::site::{SITE_H1, SITE_H2, SiteFrame, SiteHint, SitePhoto};
use super::state::{Audit, ts, use_audit};
use super::text::{SiteCaption, SiteCtaField, Text};
use super::view::{is_cta_key, phone_mask};
use crate::forms::serial_save::js_trim;

pub fn tp(key: &str) -> String {
    ts(&format!("product.{key}"))
}

/// The page and how its texts are saved.
#[derive(Clone, Copy)]
pub struct Product {
    pub audit: Audit,
    pub id: Uuid,
    pub page: Memo<ProductPageAudit>,
}

impl Product {
    /// A value of the page which changes only with itself.
    pub fn pick<T: PartialEq + Send + Sync + 'static>(
        self,
        read: impl Fn(&ProductPageAudit) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.page.with(&read))
    }

    pub fn value(self, key: impl Into<String>) -> Memo<String> {
        let key = key.into();
        self.pick(move |page| page.fields.get(&key).cloned().unwrap_or_default())
    }

    fn default(self, key: &'static str) -> Memo<String> {
        self.pick(move |page| page.defaults.get(key).cloned().unwrap_or_default())
    }

    /// The text, or what stands for an empty one.
    fn shown(self, key: &'static str) -> Memo<String> {
        let (value, default) = (self.value(key), self.default(key));
        Memo::new(move |_| {
            let own = value.with(|value| js_trim(value).to_owned());
            if own.is_empty() { default.get() } else { own }
        })
    }

    pub fn set(self, key: impl Into<String>, value: String) {
        let id = self.id;
        let body = SiteAuditFieldInput {
            key: key.into(),
            value,
        };
        self.audit
            .saver()
            .save(async move |api, project| api.set_product_page_field(project, id, &body).await);
    }

    fn state(self, section: ProductPageSection) -> Memo<Option<ProductPageSectionState>> {
        self.pick(move |page| {
            page.sections
                .iter()
                .find(|of| of.section == section)
                .cloned()
        })
    }

    fn decisions(self, section: ProductPageSection, title: String) -> AnyView {
        let state = self.state(section);
        let decision = Memo::new(move |_| state.with(|state| state.as_ref()?.decision));
        let (audit, id) = (self.audit, self.id);
        let decide = move |decision: Option<Decision>| {
            audit.saver().save(async move |api, project| {
                let body = SiteAuditDecisionInput { decision };
                api.set_product_page_decision(project, id, section, &body)
                    .await
            });
        };
        view! { <DecisionBoxes site=true title decision on_change=decide /> }.into_any()
    }

    fn copy(self, block: ProductPageCopyBlock, from: Uuid) {
        let id = self.id;
        self.audit.saver().save(async move |api, project| {
            let body = ProductPageCopyInput { block, from };
            api.copy_product_page_block(project, id, &body).await
        });
    }

    fn field(self, key: &'static str) -> AnyView {
        self.draw(key, Look::default())
    }

    fn area(self, key: &'static str) -> AnyView {
        self.draw(
            key,
            Look {
                multiline: true,
                ..Look::default()
            },
        )
    }

    /// A title whose empty text says so.
    fn title(self, key: &'static str, class: &'static str) -> AnyView {
        let look = Look {
            empty: Some(tp("titleEmpty")),
            class,
            ..Look::default()
        };
        self.draw(key, look)
    }

    /// A setting which every page has.
    fn setting(self, key: &'static str) -> AnyView {
        let look = Look {
            base: "home.fields",
            multiline: key != "page_title",
            ..Look::default()
        };
        self.draw(key, look)
    }

    fn draw(self, key: &'static str, look: Look) -> AnyView {
        let Look {
            base,
            multiline,
            empty,
            class,
        } = look;
        let text = |part: &str| ts(&format!("{base}.{key}.{part}"));
        let default = self.default(key);
        let placeholder = Signal::derive(move || {
            let shown = empty.clone().unwrap_or_else(|| default.get());
            if shown.is_empty() {
                " ".to_owned()
            } else {
                shown
            }
        });
        view! {
            <Text id=format!("product-card-field-{key}") label=text("label") hint=Some(text("hint")) value=self.value(key)
                placeholder multiline input_class=class site=true pick_cta=is_cta_key(key)
                on_save=move |value: String| self.set(key, value) />
        }
        .into_any()
    }
}

struct Look {
    base: &'static str,
    multiline: bool,
    /// The placeholder instead of the default text.
    empty: Option<String>,
    class: &'static str,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            base: "product.fields",
            multiline: false,
            empty: None,
            class: "",
        }
    }
}

#[component]
pub fn ProductPage(product: Uuid) -> impl IntoView {
    use ProductPageSection as S;
    let audit = use_audit();
    let page = Memo::new(move |previous: Option<&ProductPageAudit>| {
        let find = |data: &SiteAudit| {
            let mut pages = data.products.iter();
            pages.find(|page| page.product_id == product).cloned()
        };
        audit
            .data
            .with(find)
            .or_else(|| previous.cloned())
            .expect("mounted with a page")
    });
    let of = Product {
        audit,
        id: product,
        page,
    };
    let ctas = ProductCtas(of.pick(|page| page.cta_choices.clone()).into());
    // `n` is the number of a page block; a setting has none and its own label.
    let section = move |section: S, n: Option<u8>, tilda: Option<String>, body: AnyView| {
        let key = section.as_str();
        let state = of.state(section);
        let status = Memo::new(move |_| {
            state.with(|state| state.as_ref().map_or(BlockStatus::InProgress, |s| s.status))
        });
        let title = if n.is_some() {
            tp(&format!("sections.{key}"))
        } else {
            ts(&format!("home.sections.{key}"))
        };
        let heading = n.map_or_else(|| title.clone(), |n| format!("{n}. {title}"));
        let tilda = tilda.unwrap_or_else(|| {
            state.with_untracked(|state| {
                let codes = state.as_ref().map(|state| state.tilda.as_str());
                let codes = codes.filter(|codes| !codes.is_empty());
                codes
                    .map(|codes| format!("Tilda: {codes}"))
                    .unwrap_or_default()
            })
        });
        let label = Signal::derive(move || {
            (status.get() == BlockStatus::NotRequired).then(|| ts("notCounted"))
        });
        let look = if n.is_some() {
            SectionLook::Block
        } else {
            SectionLook::Setting
        };
        view! {
            <SectionFrame attr:id=format!("product-card-section-{key}") title=heading tilda status label
                block=format!("product:{key}") look>
                {body}
                {of.decisions(section, title)}
            </SectionFrame>
        }
    };
    let name = of.pick(|page| page.name.clone());
    let queries = of.state(S::PageSemantics);
    let queries = Memo::new(move |_| {
        queries.with(|state| state.as_ref().map_or(BlockStatus::InProgress, |s| s.status))
    });
    // The name is a part of the remembered fold, as in React.
    let semantics = move || {
        view! {
            <PageSemantics page=format!("product:{product}") name=name.get() product=product status=queries>
                {of.decisions(S::PageSemantics, ts("semantics.title"))}
            </PageSemantics>
        }
    };
    let gallery = view! {
        <SiteFrame>
            <SiteHint text=tp("photos.galleryCaption") />
            <Gallery of />
        </SiteFrame>
    };
    let creation = view! { <SiteFrame>{of.area("creation")}</SiteFrame> };
    let related = view! {
        <SiteFrame>
            <div class="flex min-w-0 flex-col">
                <SiteHint text=tp("related.caption") />
                <div class="grid gap-3 @md:grid-cols-3">
                    {[(); 3].map(|()| view! { <SitePhoto title=tp("related.image") class="min-h-[130px]" /> })}
                </div>
            </div>
        </SiteFrame>
    };
    let heading = ["page_title", "page_description"].map(|key| of.setting(key));
    let seo = ["seo_title", "seo_description", "seo_keywords"].map(|key| of.setting(key));
    view! {
        <Provider value=ctas>
            <div class="flex flex-col gap-3.5">
                {section(S::Hero, Some(1), None, hero(of))}
                {section(S::Gallery, Some(2), None, gallery.into_any())}
                {section(S::Delivery, Some(3), None, delivery(of))}
                {section(S::Meaning, Some(4), None, meaning(of))}
                {section(S::Creation, Some(5), None, creation.into_any())}
                {section(S::Reviews, Some(6), None, reviews(of))}
                {section(S::FinalCta, Some(7), None, view! { <SiteFrame><FinalCta of /></SiteFrame> }.into_any())}
                {section(S::Related, Some(8), None, related.into_any())}
                {semantics}
                {section(S::PageHeading, None, Some(ts("home.tilda.page_heading")), heading.into_any())}
                {section(S::Seo, None, Some(tp("seoTilda")), seo.into_any())}
            </div>
        </Provider>
    }
}

/// «Текст пути»: Главная → Каталог → Категория → Товар.
fn crumbs(path: Vec<ProductPageCrumb>) -> impl IntoView {
    let last = path.len().saturating_sub(1);
    let crumb = move |(i, crumb): (usize, ProductPageCrumb)| {
        let label = crumb.name.unwrap_or_else(|| {
            tp(if i == 2 {
                "path.noCategory"
            } else {
                "path.noProduct"
            })
        });
        let label = match crumb.href.filter(|href| !href.is_empty()) {
            Some(href) => view! {
                <a href=href target="_blank" rel="noopener noreferrer" class="hover:underline">{label}</a>
            }
            .into_any(),
            None => {
                view! { <span aria-current=(i == last).then_some("page")>{label}</span> }.into_any()
            }
        };
        view! {
            <span class="flex items-center gap-1.5">
                {(i > 0).then(|| view! { <span aria-hidden="true" class="text-ink-muted">"→"</span> })}
                {label}
            </span>
        }
    };
    path.into_iter().enumerate().map(crumb).collect_view()
}

/// «1. Герой товара».
fn hero(of: Product) -> AnyView {
    let path = of.pick(|page| page.path.clone());
    let button = move |key: &'static str, label: &str, secondary: bool| {
        view! {
            <SiteCtaField label=tp(label) value=of.shown(key) placeholder=of.default(key) secondary
                on_save=move |value: String| of.set(key, value) />
        }
    };
    // Unlike the others, an empty H1 has no text for it.
    let h1 = Look {
        empty: Some(" ".to_owned()),
        class: SITE_H1,
        ..Look::default()
    };
    view! {
        <SiteFrame>
            <div class="flex min-w-0 flex-col">
                <SiteCaption label=tp("path.title") hint=Some(tp("path.hint")) />
                <nav aria-label=tp("path.label")
                    class="mt-[5px] flex min-h-[42px] flex-wrap items-center gap-1.5 rounded-lg border border-line bg-surface px-[11px] py-[9px] text-sm leading-[1.45] font-extrabold">
                    {move || crumbs(path.get())}
                </nav>
            </div>
            <div class="grid min-w-0 items-start gap-[clamp(20px,4vw,48px)] @3xl:grid-cols-[minmax(270px,0.92fr)_minmax(0,1.08fr)]">
                <Gallery of hero=true />
                <div class="flex min-w-0 flex-col gap-[15px]">
                    {of.draw("h1", h1)}
                    <div id="product-card-price">{of.field("price")}</div>
                    <div class="flex flex-col gap-[7px]">
                        <SiteHint text=tp("heroCta") />
                        <div class="flex flex-wrap gap-[9px]">
                            {button("button_primary", "primaryButton", false)}
                            {button("button_secondary", "secondaryButton", true)}
                        </div>
                    </div>
                    <div id="product-card-description"
                        class="relative pl-[18px] before:absolute before:top-[7px] before:left-[3px] before:content-['•']">
                        {of.area("short_description")}
                    </div>
                </div>
            </div>
        </SiteFrame>
    }
    .into_any()
}

/// «3. Доставка / оплата / гарантия».
fn delivery(of: Product) -> AnyView {
    const BLOCK: ProductPageCopyBlock = ProductPageCopyBlock::Delivery;
    view! {
        <SiteFrame>
            <section id="product-card-conditions" class="flex min-w-0 flex-col gap-4">
                <CopyFromCard block=BLOCK sources=of.pick(|page| page.delivery_sources.clone())
                    filled=of.pick(|page| page.delivery_filled) on_copy=move |from| of.copy(BLOCK, from) />
                <h2>{of.title("delivery_title", SITE_H2)}</h2>
                {of.area("delivery_description")}
                <Conditions of />
            </section>
        </SiteFrame>
    }
    .into_any()
}

/// «4. Смысл товара».
fn meaning(of: Product) -> AnyView {
    const BLOCK: ProductPageCopyBlock = ProductPageCopyBlock::Meaning;
    view! {
        <SiteFrame>
            <div class="flex min-w-0 flex-col gap-3">
                <CopyFromCard block=BLOCK sources=of.pick(|page| page.meaning_sources.clone())
                    filled=of.pick(|page| page.meaning_filled) on_copy=move |from| of.copy(BLOCK, from) />
                {of.title("meaning_title", "")}
                <div id="product-card-result">{of.area("meaning_text")}</div>
                <MeaningPhoto of />
                {of.field("meaning_button")}
            </div>
        </SiteFrame>
    }
    .into_any()
}

/// «6. Отзывы» with «Есть отзывы/кейсы».
fn reviews(of: Product) -> AnyView {
    const KEY: &str = "reviews_has_cases";
    let value = of.value(KEY);
    let answer = move |key: &'static str| {
        let pressed = move || {
            if value.with(|value| value == key) {
                "true"
            } else {
                "false"
            }
        };
        view! {
            <button type="button" aria-pressed=pressed on:click=move |_| of.set(KEY, key.to_owned())
                class="min-h-7 rounded-full border border-ink-faint/60 bg-surface px-2.5 py-1 aria-pressed:border-ink-faint aria-pressed:bg-ink/[0.08] aria-pressed:text-ink">
                {tp(key)}
            </button>
        }
    };
    view! {
        <SiteFrame>
            <div class="flex min-w-0 flex-col gap-3">
                {of.title("reviews_title", "")}
                <Reviews of />
            </div>
        </SiteFrame>
        <div role="group" aria-label=tp("hasCases")
            class="flex flex-wrap items-center gap-1.5 border-t border-line px-0.5 pt-3 text-[11px] font-extrabold text-ink-muted">
            <strong class="mr-[3px] font-black">{tp("hasCases")}</strong>
            {["yes", "no"].map(answer)}
            {move || value.with(String::is_empty).then(|| view! { <span class="text-ink-faint">{tp("unset")}</span> })}
        </div>
    }
    .into_any()
}

/// «7. Финальный CTA»: the form as the visitor sees it, which sends nothing, then
/// «Редактировать тексты и CTA».
#[component]
fn FinalCta(of: Product) -> impl IntoView {
    const INPUT: &str = "min-h-[42px] w-full min-w-0 rounded-lg border border-line bg-surface px-[11px] py-[9px] text-sm leading-[1.45] font-extrabold text-ink placeholder:text-ink-muted";
    let consent = of.pick(|page| page.consent_url.clone());
    let document = of.shown("final_cta_consent_link");
    let document = move || {
        let url = consent.get();
        if url.is_empty() {
            return view! { <span class="ml-7 text-xs text-ink-muted">{tp("final.noConsentUrl")}</span> }
                .into_any();
        }
        view! {
            <a href=url target="_blank" rel="noopener noreferrer"
                class="ml-7 self-start text-xs text-ink-muted hover:underline">
                {document}
            </a>
        }
        .into_any()
    };
    let mask = move |event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let typed = input.value();
        let masked = phone_mask(&typed);
        if masked != typed {
            input.set_value(&masked);
        }
    };
    view! {
        <section class="flex min-w-0 flex-col gap-5">
            <div role="group" aria-label=ts("site.preview")
                class="mx-auto flex w-full max-w-[900px] flex-col items-center gap-[clamp(20px,3vw,36px)] py-[clamp(24px,4vw,56px)]">
                <h2 class="max-w-full text-center text-[clamp(24px,2.2vw,32px)] leading-[1.2] font-bold tracking-[-0.025em] [overflow-wrap:anywhere]">
                    {of.shown("final_heading")}
                </h2>
                <p class="max-w-[760px] text-center text-[clamp(16px,1.5vw,20px)] leading-normal font-extrabold text-ink-muted">
                    {of.shown("final_cta_description")}
                </p>
                <div class="mt-3 flex w-full max-w-[680px] flex-col gap-6">
                    <label class="flex min-w-0 flex-col">
                        <span class="sr-only">{tp("final.name")}</span>
                        <input type="text" autocomplete="off" class=INPUT placeholder=of.shown("final_cta_name") />
                    </label>
                    <label class="flex min-w-0 flex-col gap-[5px]">
                        <span class="text-[11px] leading-snug font-semibold">{of.shown("final_cta_phone")}</span>
                        <input type="tel" inputmode="tel" autocomplete="off" maxlength="18" class=INPUT
                            placeholder=tp("final.phonePlaceholder") on:input=mask />
                    </label>
                    <label class="flex min-w-0 flex-col">
                        <span class="sr-only">{tp("final.topic")}</span>
                        <textarea rows="1" class=format!("{INPUT} min-h-[52px] resize-y")
                            placeholder=of.shown("final_cta_topic")></textarea>
                    </label>
                    <div class="flex flex-col gap-1.5 text-[13px] leading-[1.45] font-extrabold">
                        <label class="flex cursor-pointer items-start gap-2.5">
                            <input type="checkbox" class="size-[18px] flex-none accent-ink" />
                            <span>{of.shown("final_cta_consent")}</span>
                        </label>
                        {document}
                    </div>
                    <button type="button" class="mt-2 min-h-12 min-w-[210px] cursor-default self-center rounded-lg border border-ink bg-ink px-6 py-3 text-[15px] font-bold text-surface">
                        {of.shown("final_cta_button")}
                    </button>
                </div>
            </div>
            <Disclosure preference="site-audit-product:FinalCta" class_name="w-full border-t border-line">
                <summary class="w-max max-w-full cursor-pointer list-none py-3 text-xs font-bold text-ink-muted [&::-webkit-details-marker]:hidden">
                    {tp("final.edit")}
                </summary>
                <div class="grid gap-3 pt-2 pb-4 min-[651px]:grid-cols-2 [&>*:first-child]:col-span-full [&>*:last-child]:col-span-full [&>*:nth-child(2)]:col-span-full">
                    {of.title("final_heading", "")}
                    {of.area("final_cta_description")}
                    {[
                        "final_cta_name",
                        "final_cta_phone",
                        "final_cta_topic",
                        "final_cta_consent",
                        "final_cta_consent_link",
                        "final_cta_button",
                        "final_cta_destination",
                    ].map(|key| of.field(key))}
                </div>
            </Disclosure>
        </section>
    }
}
