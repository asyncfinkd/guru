//! One section of «Страница услуги» drawn as the page the visitor sees, every
//! text typed in place with its «Статус элемента». Port of
//! `site-audit-service-site.tsx`.

use guru_contracts::Uuid;
use leptos::prelude::*;

use super::elements::{Draw, SiteFlagged};
use super::service_media::{ServiceMedia, ServiceMediaCards};
use super::site::{SITE_BOX, SITE_FIELD, SITE_H1, SITE_H2, SMALL_BUTTON, SiteFrame};
use super::state::{ts, ts_args};
use super::text::{PageTexts, SiteCtaField, SiteInput};
use super::view::{join_site_cards, phone_mask, site_cards};

/// A small muted label of a card («Кейс 1», «Шаг 2»…).
const EYEBROW: &str =
    "text-[11px] leading-snug font-extrabold tracking-[0.04em] text-ink-muted uppercase";
/// A field typed on the brand-coloured final band.
const ON_BRAND: &str = "w-full min-w-0 rounded-lg border border-on-brand/40 bg-transparent text-on-brand placeholder:text-on-brand/70 placeholder:font-normal";

fn tp(key: &str) -> String {
    ts(&format!("service.site.{key}"))
}

/// «Кейс 1» of a card by its place.
fn numbered(key: &'static str, at: Signal<usize>) -> impl IntoView {
    let text = move || {
        let n = (at.get() + 1).to_string();
        ts_args(&format!("service.site.{key}"), &[("n", &n)])
    };
    view! { <span class=EYEBROW>{text}</span> }
}

type Head = fn(Signal<usize>) -> AnyView;

/// How a list text is drawn as cards.
#[derive(Clone, Copy)]
struct CardsLook {
    /// Empty cards are shown while the list is shorter.
    min: usize,
    grid: &'static str,
    /// What stands above the text of a card, or before it in a row.
    head: Head,
    /// Rows of a list (checklist, FAQ) instead of cards.
    row: bool,
    /// The «+» after the text of a row.
    plus: bool,
    add: &'static str,
    /// The first card is marked.
    first: bool,
    text: &'static str,
}

const LOOK: CardsLook = CardsLook {
    min: 3,
    grid: "",
    head: |_| ().into_any(),
    row: false,
    plus: false,
    add: "add",
    first: false,
    text: "",
};

#[derive(Clone, Copy)]
struct Page {
    texts: PageTexts,
    product: Uuid,
    /// The catalog name: the H1 placeholder.
    name: Memo<String>,
}

impl Page {
    fn label(key: &str) -> String {
        ts(&format!("service.fields.{key}.label"))
    }

    fn hint(key: &str) -> String {
        ts(&format!("service.fields.{key}.hint"))
    }

    /// A text with its caption and status; `draw` puts it in place.
    fn draw(self, key: &'static str, inverse: bool, draw: Draw) -> AnyView {
        view! {
            <SiteFlagged texts=self.texts name=key label=Self::label(key) hint=Self::hint(key) inverse draw />
        }
        .into_any()
    }

    /// The text itself, drawn as a page element by `class`.
    fn input(key: &'static str, class: String, multiline: bool) -> Draw {
        Box::new(move |value, on_save| {
            view! {
                <SiteInput label=Self::label(key) value placeholder=Self::hint(key) multiline class=class.clone() on_save />
            }
            .into_any()
        })
    }

    fn text(self, key: &'static str, class: String, multiline: bool) -> AnyView {
        self.draw(key, false, Self::input(key, class, multiline))
    }

    /// The text inside other elements of the page.
    fn inside(
        self,
        key: &'static str,
        class: String,
        around: impl Fn(AnyView) -> AnyView + Send + 'static,
    ) -> AnyView {
        let input = Self::input(key, class, false);
        self.draw(
            key,
            false,
            Box::new(move |value, save| around(input(value, save))),
        )
    }

    /// A badge as wide as its text.
    fn badge(self, key: &'static str, width: &'static str) -> AnyView {
        self.inside(
            key,
            format!(
                "{SITE_BOX} field-sizing-content max-w-full {width} rounded-full px-4 py-1.5 text-[13px] font-semibold"
            ),
            |input| view! { <span class="flex">{input}</span> }.into_any(),
        )
    }

    fn h2(self, key: &'static str) -> AnyView {
        self.text(key, format!("{SITE_BOX} w-full {SITE_H2}"), false)
    }

    fn lead(self, key: &'static str, center: &str) -> AnyView {
        self.text(
            key,
            format!(
                "{SITE_BOX} w-full resize-y min-h-[42px] px-[11px] py-[9px] text-[clamp(16px,1.5vw,20px)] leading-normal font-semibold text-ink-muted {center}"
            ),
            true,
        )
    }

    /// A CTA of the page: its text typed in the button.
    fn button(self, key: &'static str) -> AnyView {
        self.cta(key, false)
    }

    /// `last`: on the final band.
    fn cta(self, key: &'static str, last: bool) -> AnyView {
        self.draw(
            key,
            last,
            Box::new(move |value, on_save| {
                view! {
                    <span class=if last { "flex justify-center" } else { "flex" }>
                        <SiteCtaField label=Self::label(key) value placeholder=Self::hint(key) inverse=last on_save />
                    </span>
                }
                .into_any()
            }),
        )
    }

    fn cards(self, key: &'static str, look: CardsLook) -> AnyView {
        self.draw(
            key,
            false,
            Box::new(move |value, on_save| {
                view! { <Cards label=Self::label(key) placeholder=Self::hint(key) value on_save look /> }
                    .into_any()
            }),
        )
    }

    /// A list whose cards also have photos.
    fn media_cards(
        self,
        key: &'static str,
        field: &'static str,
        title: &'static str,
        pair: bool,
        look: CardsLook,
    ) -> AnyView {
        self.draw(
            key,
            false,
            Box::new(move |source, _| {
                view! {
                    <ServiceMediaCards texts=self.texts product=self.product source field label=Self::label(key)
                        title=tp(title) placeholder=Self::hint(key) min=look.min grid=look.grid pair head=look.head />
                }
                .into_any()
            }),
        )
    }

    fn media(self, field: &'static str, title: &str, pair: bool) -> AnyView {
        view! { <ServiceMedia texts=self.texts product=self.product field title=tp(title) pair /> }
            .into_any()
    }

    fn hero(self) -> AnyView {
        let (h1, name) = ("h1", self.name);
        let title: Draw = Box::new(move |value, on_save| {
            view! {
                <SiteInput label=Self::label(h1) value placeholder=name multiline=true
                    class=format!("{SITE_BOX} w-full resize-none {SITE_H1}") on_save />
            }
            .into_any()
        });
        let proof = "service_social_proof";
        let proof_text: Draw = Box::new(move |value, on_save| {
            view! {
                <span class="flex">
                    <SiteInput label=Self::label(proof) value placeholder=format!("★ {}", Self::hint(proof)) on_save
                        class=format!("{SITE_BOX} field-sizing-content max-w-full min-w-[22ch] rounded-full bg-status-work/10! px-4 py-1.5 text-[13px] font-semibold") />
                </span>
            }
            .into_any()
        });
        view! {
            <div class="grid min-w-0 grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)] items-center gap-[clamp(18px,3vw,40px)] max-[860px]:grid-cols-1">
                <div class="flex min-w-0 flex-col gap-[18px] text-left">
                    {self.draw(proof, false, proof_text)}
                    {self.draw(h1, false, title)}
                    {self.lead("service_subhead", "")}
                    {self.button("service_hero_button")}
                    {self.inside(
                        "service_mini_block",
                        format!("{SITE_BOX} w-full min-w-0 px-2.5 py-1 text-[13px] font-semibold text-ink-muted"),
                        |input| view! {
                            <span class="flex items-center gap-2 text-[13px] font-semibold text-ink-muted">
                                <span aria-hidden="true" class="text-[15px] text-status-ready">"✓"</span>
                                {input}
                            </span>
                        }.into_any(),
                    )}
                </div>
                {self.media("service_hero_media", "heroPhoto", true)}
            </div>
        }
        .into_any()
    }

    fn pains(self) -> AnyView {
        let look = CardsLook {
            grid: "@2xl:grid-cols-3",
            head: |_| {
                view! {
                    <span class=EYEBROW>
                        {tp("pain")}" "
                        <span class="text-status-ready">"→ "{tp("solution")}</span>
                    </span>
                }
                .into_any()
            },
            ..LOOK
        };
        view! {
            {self.h2("service_pain_title")}
            {self.cards("service_pain_solutions", look)}
            {self.button("service_pain_button")}
        }
        .into_any()
    }

    fn cases(self) -> AnyView {
        let cases = CardsLook {
            min: 2,
            grid: "@xl:grid-cols-2",
            head: |at| numbered("case", at).into_any(),
            ..LOOK
        };
        let reviews = CardsLook {
            head: |at| {
                view! {
                    <span class="flex items-center gap-3">
                        <span aria-hidden="true" class="size-12 flex-none rounded-full border border-line bg-ink/[0.07]"></span>
                        {numbered("review", at)}
                    </span>
                }
                .into_any()
            },
            text: "italic",
            ..cases
        };
        view! {
            {self.badge("service_cases_format", "min-w-[18ch]")}
            {self.media_cards("service_cases", "service_cases_media", "caseImage", true, cases)}
            {self.cards("service_reviews", reviews)}
        }
        .into_any()
    }

    fn process(self) -> AnyView {
        let steps = CardsLook {
            grid: "@2xl:grid-cols-[repeat(auto-fit,minmax(180px,1fr))]",
            head: |at| {
                view! {
                    <span class="flex items-center gap-2.5">
                        <span class="grid size-8 flex-none place-items-center rounded-full bg-brand text-[13px] font-bold text-on-brand">
                            {move || at.get() + 1}
                        </span>
                        {numbered("step", at)}
                    </span>
                }
                .into_any()
            },
            ..LOOK
        };
        let video = self.inside("service_video", SITE_FIELD.to_owned(), |input| {
            view! {
                <div class="flex w-full max-w-[560px] min-w-0 flex-col gap-2.5">
                    <span class="grid aspect-video w-full place-items-center rounded-[14px] border border-line bg-ink/[0.07]">
                        <span aria-hidden="true" class="grid size-14 place-items-center rounded-full bg-surface pl-1 text-xl text-ink shadow-sm">
                            "▶"
                        </span>
                    </span>
                    {input}
                </div>
            }
            .into_any()
        });
        view! {
            {self.h2("service_process_title")}
            {self.cards("service_process_steps", steps)}
            {video}
            {self.media("service_process_media", "processPhoto", false)}
            {self.button("service_process_buttons")}
        }
        .into_any()
    }

    fn packages(self) -> AnyView {
        let look = CardsLook {
            grid: "@2xl:grid-cols-3",
            head: |at| numbered("package", at).into_any(),
            ..LOOK
        };
        view! {
            <div class="mx-auto flex w-full max-w-[760px] flex-col gap-4 text-center">
                {self.text("service_packages_title", format!("{SITE_BOX} w-full {SITE_H2} text-center"), false)}
                {self.lead("service_packages_subtitle", "text-center")}
                {self.text("service_packages", format!("{SITE_FIELD} min-h-[52px] resize-y text-center"), true)}
            </div>
            {self.cards("service_package_cards", look)}
        }
        .into_any()
    }

    fn price(self) -> AnyView {
        let options = CardsLook {
            min: 2,
            grid: "@xl:grid-cols-2",
            head: |at| numbered("option", at).into_any(),
            first: true,
            text: "text-[17px]! font-semibold",
            ..LOOK
        };
        let payment = CardsLook {
            min: 2,
            row: true,
            add: "addItem",
            head: |_| {
                view! { <span aria-hidden="true" class="pt-2.5 text-[15px] font-bold text-status-ready">"✓"</span> }
                    .into_any()
            },
            ..LOOK
        };
        let bonus = self.inside(
            "service_bonus",
            format!("{SITE_BOX} w-full min-h-9 border-transparent! bg-transparent! px-1.5 py-1 text-[15px] font-semibold"),
            |input| {
                view! {
                    <span class="flex min-w-0 items-center gap-2.5 rounded-[11px] border border-status-work/50 bg-status-work/10 px-3 py-2">
                        <span class="flex-none rounded-full border border-status-work/70 bg-surface px-2 py-0.5 text-[11px] font-extrabold text-status-work">
                            {tp("bonus")}
                        </span>
                        {input}
                    </span>
                }
                .into_any()
            },
        );
        let calculator = self.inside("service_calculator", SITE_FIELD.to_owned(), |input| {
            view! {
                <div class="flex min-w-0 flex-col gap-3 rounded-[14px] border border-dashed border-ink-faint/70 bg-canvas p-4">
                    <span aria-hidden="true" class="flex items-center gap-3">
                        <span class="h-1.5 flex-1 rounded-full bg-line">
                            <span class="block h-full w-2/5 rounded-full bg-brand"></span>
                        </span>
                        <span class="rounded-md border border-line bg-surface px-2.5 py-1 text-[13px] font-bold">{tp("calculator")}</span>
                    </span>
                    {input}
                </div>
            }
            .into_any()
        });
        view! {
            {self.h2("service_price_title")}
            {self.cards("service_price", options)}
            {bonus}
            {self.cards("service_payment", payment)}
            {calculator}
            {self.button("service_price_buttons")}
        }
        .into_any()
    }

    fn questions(self) -> AnyView {
        let look = CardsLook {
            row: true,
            plus: true,
            add: "addQuestion",
            head: |at| {
                let text = move || {
                    let n = (at.get() + 1).to_string();
                    ts_args("service.site.question", &[("n", &n)])
                };
                view! { <span class="pt-2.5 text-[13px] font-extrabold text-ink-muted tabular-nums">{text}</span> }
                    .into_any()
            },
            ..LOOK
        };
        view! {
            {self.cards("service_faq", look)}
            {self.button("service_faq_button")}
        }
        .into_any()
    }

    fn contacts(self) -> AnyView {
        let phone = "service_contact_phone";
        let phone_text: Draw = Box::new(move |value, on_save| {
            view! {
                <SiteInput label=Self::label(phone) value placeholder=tp("phonePlaceholder") on_save
                    class=format!("{SITE_BOX} w-full min-h-11 px-[11px] py-1 text-[clamp(20px,2vw,26px)] font-bold tracking-[-0.01em] text-brand") />
            }
            .into_any()
        });
        let form = self.text(
            "service_contact_form",
            format!("{SITE_FIELD} min-h-[52px] resize-y"),
            true,
        );
        view! {
            <div class="grid min-w-0 items-start gap-[clamp(20px,4vw,48px)] @2xl:grid-cols-[minmax(0,1.1fr)_minmax(0,0.9fr)]">
                <ContactForm>{form}</ContactForm>
                <div class="flex min-w-0 flex-col gap-5">
                    {self.draw(phone, false, phone_text)}
                    {self.badge("service_contact_messengers", "min-w-[20ch]")}
                    {self.text("service_contact_hours", format!("{SITE_FIELD} text-ink-muted"), false)}
                </div>
            </div>
        }
        .into_any()
    }

    fn cross(self) -> AnyView {
        let look = CardsLook {
            grid: "@xl:grid-cols-2 @3xl:grid-cols-3",
            ..LOOK
        };
        let offer = "service_final_offer";
        let offer = self.draw(
            offer,
            true,
            Self::input(
                offer,
                format!("{ON_BRAND} resize-none {SITE_H2} text-center"),
                true,
            ),
        );
        let trust = "service_final_trust";
        let trust = self.draw(
            trust,
            true,
            Self::input(
                trust,
                format!("{ON_BRAND} min-h-[42px] px-[11px] py-[9px] text-center text-[15px] font-semibold"),
                false,
            ),
        );
        view! {
            <div class="flex min-w-0 flex-col items-stretch rounded-[14px] bg-brand px-[clamp(14px,4vw,56px)] py-[clamp(24px,4vw,52px)] text-on-brand">
                <div class="mx-auto flex w-full max-w-[760px] flex-col gap-[18px] text-center">
                    {offer}
                    {trust}
                    {self.cta("service_final_button", true)}
                </div>
            </div>
            <h3 class="text-[clamp(20px,1.8vw,24px)] leading-[1.2] font-bold tracking-[-0.02em]">{tp("otherServices")}</h3>
            {self.media_cards("service_other_services", "service_related_media", "serviceImage", false, look)}
        }
        .into_any()
    }
}

#[component]
pub fn ServiceSection(
    section: String,
    product: Uuid,
    name: Memo<String>,
    texts: PageTexts,
) -> impl IntoView {
    let page = Page {
        texts,
        product,
        name,
    };
    let body = match section.as_str() {
        "service_hero" => page.hero(),
        "service_pain_solution" => page.pains(),
        "service_cases" => page.cases(),
        "service_process" => page.process(),
        "service_packages" => page.packages(),
        "service_price" => page.price(),
        "service_faq" => page.questions(),
        "service_contacts" => page.contacts(),
        "service_cross" => page.cross(),
        _ => return ().into_any(),
    };
    view! { <SiteFrame>{body}</SiteFrame> }.into_any()
}

/// «Форма»: its text, then the form as the visitor fills it. Nothing is sent.
#[component]
fn ContactForm(children: Children) -> impl IntoView {
    let mask = move |event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let typed = input.value();
        let masked = phone_mask(&typed);
        if masked != typed {
            input.set_value(&masked);
        }
    };
    view! {
        <div class="flex min-w-0 flex-col rounded-[14px] border border-line bg-surface p-5 max-[760px]:p-3.5 gap-4">
            {children()}
            <div role="group" aria-label=ts("site.preview") class="flex flex-col gap-3">
                <label class="flex min-w-0 flex-col">
                    <span class="sr-only">{tp("name")}</span>
                    <input type="text" autocomplete="off" class=SITE_FIELD placeholder=tp("name") />
                </label>
                <label class="flex min-w-0 flex-col">
                    <span class="sr-only">{tp("phone")}</span>
                    <input type="tel" inputmode="tel" autocomplete="off" maxlength="18" class=SITE_FIELD
                        placeholder=tp("phonePlaceholder") on:input=mask />
                </label>
                <label class="flex min-w-0 flex-col">
                    <span class="sr-only">{tp("message")}</span>
                    <textarea rows="2" class=format!("{SITE_FIELD} resize-y") placeholder=tp("message")></textarea>
                </label>
                <button type="button" class="min-h-11 cursor-default self-start rounded-lg border border-brand bg-brand px-6 py-2.5 text-[15px] font-bold text-on-brand">
                    {tp("send")}
                </button>
            </div>
        </div>
    }
}

/// The shown cards of a list: a card is known by its text and, among equal
/// texts, by its number.
fn keyed(items: Vec<String>) -> Vec<(String, usize)> {
    let mut keys: Vec<(String, usize)> = Vec::with_capacity(items.len());
    for item in items {
        let same = keys.iter().filter(|(text, _)| *text == item).count();
        keys.push((item, same));
    }
    keys
}

/// A list text as the page's cards: each typed in place, × removes it, «+
/// Добавить карточку» adds an empty one. The list stays one text.
#[component]
fn Cards(
    label: String,
    placeholder: String,
    value: Memo<String>,
    on_save: Callback<String>,
    look: CardsLook,
) -> impl IntoView {
    let extra = RwSignal::new(0_usize);
    let items = Memo::new(move |_| value.with(|value| site_cards(value)));
    let count = Memo::new(move |_| items.with(Vec::len));
    let shown = Memo::new(move |_| {
        let mut shown = items.get();
        let blank = look.min.saturating_sub(shown.len()) + extra.get();
        shown.resize(shown.len() + blank, String::new());
        keyed(shown)
    });
    let commit = move |edit: &dyn Fn(&mut Vec<String>)| {
        let shown = shown.get_untracked().into_iter();
        let mut next: Vec<String> = shown.map(|(text, _)| text).collect();
        edit(&mut next);
        extra.set(0);
        let joined = join_site_cards(&next);
        if joined != items.with_untracked(|items| join_site_cards(items)) {
            on_save.run(joined);
        }
    };
    let strings = StoredValue::new((label, placeholder));
    let card = move |key: (String, usize)| {
        let text = key.0.clone();
        let at = Memo::new(move |previous: Option<&usize>| {
            let at = shown.with(|shown| shown.iter().position(|of| *of == key));
            at.or(previous.copied()).unwrap_or_default()
        });
        let (label, placeholder) = strings.get_value();
        let named = label.clone();
        let label = StoredValue::new(label);
        let removable = Memo::new(move |_| {
            let (at, count) = (at.get(), count.get());
            at < count || at >= count.max(look.min)
        });
        let remove = move |_| {
            let at = at.get_untracked();
            if at < count.get_untracked() {
                commit(&|next| {
                    next.remove(at);
                });
            } else {
                extra.update(|extra| *extra = extra.saturating_sub(1));
            }
        };
        let remove = move || {
            removable.get().then(|| {
                let name = move || {
                    let n = (at.get() + 1).to_string();
                    label.with_value(|label| {
                        ts_args("service.site.remove", &[("label", label), ("n", &n)])
                    })
                };
                let button = view! {
                    <button type="button" aria-label=name on:click=remove
                        class=format!("{SMALL_BUTTON} size-7 flex-none self-start px-0 text-[15px]")>
                        "×"
                    </button>
                };
                if look.row {
                    button.into_any()
                } else {
                    view! {
                        <span class="absolute top-3 right-3 max-[760px]:top-2 max-[760px]:right-2">{button}</span>
                    }
                    .into_any()
                }
            })
        };
        let save = move |text: String| {
            let at = at.get_untracked();
            commit(&|next| {
                if let Some(card) = next.get_mut(at) {
                    card.clone_from(&text);
                }
            });
        };
        let editor = view! {
            <SiteInput label=Signal::derive(move || format!("{named} · {}", at.get() + 1)) value=Signal::stored(text)
                placeholder multiline=true class=format!("{SITE_FIELD} min-h-[52px] resize-y {}", look.text) on_save=save />
        };
        let head = (look.head)(at.into());
        if look.row {
            view! {
                <div class="flex min-w-0 items-start gap-3 rounded-[11px] border border-line bg-surface p-2.5">
                    {head}
                    <span class="min-w-0 flex-1">{editor}</span>
                    {look.plus.then(|| view! { <span aria-hidden="true" class="pt-2 text-lg leading-none text-ink-muted">"+"</span> })}
                    {remove}
                </div>
            }
            .into_any()
        } else {
            let mark = move || {
                let first = look.first && at.get() == 0;
                let mark = if first { "border-2 border-brand!" } else { "" };
                format!(
                    "flex min-w-0 flex-col gap-2.5 rounded-[14px] border border-line bg-surface p-5 max-[760px]:p-3.5 relative {mark}"
                )
            };
            view! { <article class=mark>{head}{remove}{editor}</article> }.into_any()
        }
    };
    let list = if look.row {
        "flex min-w-0 flex-col gap-2.5".to_owned()
    } else {
        format!("grid min-w-0 items-start gap-5 {}", look.grid)
    };
    view! {
        <div class="flex min-w-0 flex-col gap-3">
            <div class=list>
                <For each=move || shown.get() key=Clone::clone children=card />
            </div>
            <button type="button" class=SMALL_BUTTON on:click=move |_| extra.update(|extra| *extra += 1)>
                {tp(look.add)}
            </button>
        </div>
    }
}
