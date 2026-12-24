//! «Что мы доносим до клиента» of the company or a product. Port of
//! `message-block.tsx`.

use guru_api_client::ApiClient;
use guru_contracts::{
    CreativeView, GateSlug, ImplementationMessage, MessageChoiceInput, MessageStage,
    MessageStageView, MessageVariantInput, Uuid,
};
use guru_ui::{Alert, Button, ButtonVariant, Disclosure, Skeleton, StatusKind, StatusPill};
use leptos::html;
use leptos::prelude::*;
use leptos_router::components::A;

use super::creative::CreativeEditor;
use super::message_logic::MessageLogicPanel;
use super::model::length;
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::{LINK, gate_path};
use crate::i18n::t;
use crate::queries::{CompanyProductKey, ProjectKey, use_api_queries};

pub(super) const K: &str = "implementation.message";

pub(super) fn tm(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub(super) fn tma(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

/// Whose message: the company's or one catalog product's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Scope {
    pub project: Uuid,
    pub product: Option<Uuid>,
}

impl Scope {
    pub fn of(self, project: ProjectKey) -> CompanyProductKey {
        CompanyProductKey {
            project,
            product_id: self.product,
        }
    }

    const fn anchor(self) -> &'static str {
        match self.product {
            Some(_) => "g4-product-message",
            None => "g4-company-message",
        }
    }
}

/// The last value of a query, kept while its reader is being removed.
pub(super) fn kept<T: Clone + PartialEq + Send + Sync + 'static>(
    read: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<T> {
    Memo::new(move |previous: Option<&T>| {
        read()
            .or_else(|| previous.cloned())
            .expect("mounted with its data")
    })
}

#[component]
pub fn MessageBlock(scope: Scope) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || {
        cache
            .project_key(Some(scope.project))
            .map(|key| scope.of(key))
    };
    let message = queries.message.observe(key);
    let creative = queries.creative.observe(key);
    let loaded = Memo::new(move |_| message.data().is_some());
    let failure = Memo::new(move |_| message.error());
    let creative_failure = Memo::new(move |_| creative.error());
    let version = Memo::new(move |_| creative.data());
    let title = tm(if scope.product.is_some() {
        "productTitle"
    } else {
        "title"
    });
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || message.data());
            view! {
                <MessageLogicPanel scope />
                <FinalCreative scope data creative=version failure=creative_failure />
            }
        })
    };
    view! {
        <Disclosure id=scope.anchor() open=true class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4">
                <span class="text-sm font-medium">{title}</span>
                <CreativeStatus creative=version />
            </summary>
            <div class="flex flex-col gap-5 border-t border-line px-5 py-4 text-sm">
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-40" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {body}
            </div>
        </Disclosure>
    }
    .into_any()
}

#[component]
fn CreativeStatus(creative: Memo<Option<CreativeView>>) -> impl IntoView {
    let state = Memo::new(move |_| {
        creative.with(|view| {
            view.as_ref().map(|view| match &view.approved {
                None => (StatusKind::NotStarted, "draft"),
                Some(version) if version.stale => (StatusKind::InProgress, "stale"),
                Some(_) => (StatusKind::Ready, "approved"),
            })
        })
    });
    move || {
        state.get().map(|(status, label)| {
            view! { <StatusPill status label=tm(&format!("creative.{label}")) /> }
        })
    }
}

/// «Итоговое сообщение».
#[component]
fn FinalCreative(
    scope: Scope,
    data: Memo<ImplementationMessage>,
    creative: Memo<Option<CreativeView>>,
    failure: Memo<Option<guru_api_client::ApiError>>,
) -> impl IntoView {
    let product = scope.product.is_some();
    let offer = format!(
        "{}#{}",
        gate_path(scope.project, GateSlug::StartingPoint),
        if product {
            "gate0-block-product"
        } else {
            "gate0-block-offer"
        }
    );
    let offer_ready = Memo::new(move |_| data.with(|data| data.offer_ready));
    let sources = move || {
        (!offer_ready.get()).then(|| {
            view! {
                <section aria-label=tm("sources")>
                    <strong>{tm("sources")}</strong>
                    <p class="mt-1 text-ink-muted">
                        {tm("needOffer")}" "
                        <A href=offer.clone() attr:class=LINK>
                            {tm(if product { "productOfferLink" } else { "offerLink" })}
                        </A>
                    </p>
                </section>
            }
        })
    };
    // Another approved version starts a new editor, as React's `key`.
    let version = Memo::new(move |_| {
        creative.with(|view| {
            view.as_ref()
                .map(|view| view.approved.as_ref().map(|version| version.id))
        })
    });
    let stages = Signal::derive(move || data.with(|data| data.stages.clone()));
    view! {
        <section aria-label=tm("final") class="flex flex-col gap-4">
            <h3 class="text-base font-semibold">{tm("final")}</h3>
            {sources}
            <For each=move || version.get() key=|version| *version let:_version>
                <CreativeEditor scope data=kept(move || creative.get()) stages />
            </For>
            {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <SavedStages scope data />
        </section>
    }
}

/// «Сохранённые варианты по этапам». One variant is edited at a time.
#[component]
fn SavedStages(scope: Scope, data: Memo<ImplementationMessage>) -> impl IntoView {
    let editing = RwSignal::new(None::<(MessageStage, u32)>);
    let stages = Memo::new(move |_| {
        data.with(|data| {
            let stages = data.stages.iter().map(|view| view.stage);
            stages.zip(1..).collect::<Vec<(_, u32)>>()
        })
    });
    view! {
        <details>
            <summary class="cursor-pointer text-sm">{tm("creative.alternatives")}</summary>
            <For each=move || stages.get() key=|(stage, _)| *stage let:item>
                {
                    let (stage, number) = item;
                    let view = kept(move || {
                        data.with(|data| data.stages.iter().find(|view| view.stage == stage).cloned())
                    });
                    view! { <Stage scope stage number view editing /> }
                }
            </For>
        </details>
    }
}

async fn choose(
    api: ApiClient,
    scope: Scope,
    body: MessageChoiceInput,
) -> Result<ImplementationMessage, guru_api_client::ApiError> {
    match scope.product {
        Some(product) => {
            api.set_product_message_choice(scope.project, product, &body)
                .await
        }
        None => api.set_company_message_choice(scope.project, &body).await,
    }
}

#[component]
fn Stage(
    scope: Scope,
    stage: MessageStage,
    number: u32,
    view: Memo<MessageStageView>,
    editing: RwSignal<Option<(MessageStage, u32)>>,
) -> impl IntoView {
    let title = tm(&format!("stages.{}.title", stage.as_str()));
    let selected = Memo::new(move |_| view.with(|view| view.selected));
    let active = RwSignal::new(selected.get_untracked().unwrap_or(1));
    let save = Save::new(scope.project);
    let pick = move |variant: Option<u32>| {
        let body = MessageChoiceInput { stage, variant };
        save.send(
            async move |api| choose(api, scope, body).await,
            move |queries, key, saved| queries.message_saved(scope.of(key), saved),
            || {},
        );
    };
    let on_key = move |event: leptos::ev::KeyboardEvent| {
        if event.target() != event.current_target() {
            return;
        }
        let at = active.get_untracked();
        let next = match event.key().as_str() {
            "ArrowLeft" => at.saturating_sub(1),
            "ArrowRight" => (at + 1).min(2),
            "Home" => 0,
            "End" => 2,
            _ => return,
        };
        event.prevent_default();
        active.set(next);
    };
    let published = Memo::new(move |_| {
        view.with(|view| {
            let variant = view.variants.get(view.selected? as usize)?;
            (!variant.text.is_empty()).then(|| variant.text.clone())
        })
    });
    let review =
        Memo::new(move |_| view.with(|view| view.selected.filter(|_| view.price_review_required)));
    let picked = move || match selected.get() {
        Some(at) => tma("choice.picked", &[("n", &(at + 1).to_string())]),
        None => tm("choice.none"),
    };
    let dots = (0..3u32)
        .map(|i| {
            let label = tma("dot", &[("n", &(i + 1).to_string()), ("stage", &title)]);
            view! {
                <button type="button" aria-pressed=move || (active.get() == i).to_string() aria-label=label
                    on:click=move |_| active.set(i)
                    class=move || format!("h-2.5 w-2.5 rounded-full {}", if active.get() == i { "bg-ink" } else { "bg-line" })>
                </button>
            }
        })
        .collect_view();
    let count = Memo::new(move |_| view.with(|view| view.variants.len() as u32));
    let edited = move || {
        editing
            .get()
            .filter(|(of, _)| *of == stage)
            .map(|(_, at)| at)
    };
    view! {
        <section id=format!("{}-{}", scope.anchor(), stage.as_str())
            class="flex flex-col gap-3 rounded-lg border border-line p-4">
            <header class="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <small class="text-xs text-ink-muted">{tma("stageNumber", &[("n", &number.to_string())])}</small>
                    <h4 class="font-semibold">{title.clone()}</h4>
                    <p class="text-ink-muted">{tm(&format!("stages.{}.purpose", stage.as_str()))}</p>
                </div>
                <div class="flex items-center gap-2">
                    <span role="status" class="text-xs text-ink-muted">{picked}</span>
                    <Button variant=ButtonVariant::Secondary class_name="h-8 px-3"
                        attr:aria-label=tma("prev", &[("stage", &title)])
                        attr:disabled=move || active.get() == 0
                        on:click=move |_| active.update(|at| *at = at.saturating_sub(1))>"‹"</Button>
                    <Button variant=ButtonVariant::Secondary class_name="h-8 px-3"
                        attr:aria-label=tma("next", &[("stage", &title)])
                        attr:disabled=move || active.get() == 2
                        on:click=move |_| active.update(|at| *at = (*at + 1).min(2))>"›"</Button>
                </div>
            </header>
            <div>
                {move || match published.get() {
                    Some(text) => view! {
                        <strong>{tm("published")}</strong>
                        <p class="mt-1 whitespace-pre-wrap">{text}</p>
                    }.into_any(),
                    None => view! { <strong>{tm("notPublished")}</strong> }.into_any(),
                }}
            </div>
            {move || review.get().map(|at| view! {
                <div class="flex flex-wrap items-center gap-2">
                    <p role="status" class="text-status-work">{tm("priceReview")}</p>
                    <Button variant=ButtonVariant::Secondary attr:disabled=move || save.pending.get()
                        on:click=move |_| pick(Some(at))>{tm("confirmPriceReview")}</Button>
                </div>
            })}
            <div tabindex="0" role="region" aria-roledescription=tm("carouselRole")
                aria-label=tma("carousel", &[("stage", &title)]) on:keydown=on_key
                class="grid grid-cols-1 gap-3 rounded-lg md:grid-cols-3">
                <For each=move || 0..count.get() key=|i| *i let:index>
                    <Variant stage index view active pending=save.pending
                        pick=Callback::new(pick) edit=Callback::new(move |at| editing.set(Some((stage, at)))) />
                </For>
            </div>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div class="flex flex-wrap items-center gap-3 text-xs text-ink-muted">
                <strong aria-live="polite">
                    {move || tma("count", &[("n", &(active.get() + 1).to_string())])}
                </strong>
                <div class="flex gap-1">{dots}</div>
                <span>{tm("swipe")}</span>
            </div>
            <For each=edited key=|at| *at let:variant>
                <VariantEditor scope stage variant editing
                    initial=view.with_untracked(|view| {
                        view.variants.get(variant as usize).map(|line| line.text.clone()).unwrap_or_default()
                    }) />
            </For>
        </section>
    }
}

/// A card of the carousel; beside the shown one, wide screens show the others.
#[component]
fn Variant(
    stage: MessageStage,
    index: u32,
    view: Memo<MessageStageView>,
    active: RwSignal<u32>,
    pending: RwSignal<bool>,
    pick: Callback<Option<u32>>,
    edit: Callback<u32>,
) -> impl IntoView {
    let hidden = move || active.get() != index;
    let picked = Memo::new(move |_| view.with(|view| view.selected == Some(index)));
    let line = Memo::new(move |_| {
        view.with(|view| view.variants.get(index as usize).cloned())
            .map(|line| (line.text, line.excerpt))
            .unwrap_or_default()
    });
    let label = tm(&format!("stages.{}.variants.{index}", stage.as_str()));
    let class = move || {
        format!(
            "flex flex-col gap-2 rounded-lg border p-3 {} {}",
            if picked.get() {
                "border-status-ready/60"
            } else {
                "border-line"
            },
            if hidden() {
                "hidden opacity-50 md:flex"
            } else {
                ""
            },
        )
    };
    let excerpt = move || {
        let (_, excerpt) = line.get();
        if excerpt.is_empty() {
            tm("empty")
        } else {
            excerpt
        }
    };
    view! {
        <article aria-hidden=move || hidden().to_string() inert=hidden class=class>
            <div class="flex items-center justify-between gap-2">
                <span class="text-xs font-medium">
                    {tma("card", &[("n", &(index + 1).to_string()), ("label", &label)])}
                </span>
                <small class="text-xs text-ink-muted">
                    {move || tm(if picked.get() { "cardStatus.picked" } else { "cardStatus.variant" })}
                </small>
            </div>
            <p class=move || line.with(|(text, _)| if text.is_empty() { "text-ink-muted" } else { "" })>{excerpt}</p>
            <footer class="mt-auto flex flex-wrap gap-2">
                <Button attr:aria-pressed=move || picked.get().to_string()
                    attr:disabled=move || pending.get() || line.with(|(text, _)| text.is_empty())
                    on:click=move |_| pick.run((!picked.get_untracked()).then_some(index))>
                    {move || tm(if picked.get() { "unselect" } else { "select" })}
                </Button>
                <Button variant=ButtonVariant::Secondary on:click=move |_| edit.run(index)>{tm("edit")}</Button>
            </footer>
        </article>
    }
}

#[component]
fn VariantEditor(
    scope: Scope,
    stage: MessageStage,
    variant: u32,
    editing: RwSignal<Option<(MessageStage, u32)>>,
    initial: String,
) -> impl IntoView {
    let text = RwSignal::new(initial);
    let save = Save::new(scope.project);
    let close = move || editing.set(None);
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let text = text.get_untracked();
        if text.trim().is_empty() {
            return;
        }
        let body = MessageVariantInput {
            stage,
            variant,
            text,
        };
        save.send(
            async move |api| match scope.product {
                Some(product) => {
                    api.set_product_message_variant(scope.project, product, &body)
                        .await
                }
                None => api.set_company_message_variant(scope.project, &body).await,
            },
            move |queries, key, saved| queries.message_saved(scope.of(key), saved),
            close,
        );
    };
    // React's `autoFocus`: the editor opens for the variant to edit.
    let field = NodeRef::<html::Textarea>::new();
    field.on_load(|field| {
        let _ = field.focus();
    });
    view! {
        <form class="flex flex-col gap-2 rounded-lg border border-line p-3" on:submit=submit>
            <label class="flex flex-col gap-1">
                <span class="text-xs font-medium">{tm("editor.text")}</span>
                <textarea node_ref=field name="message" required=true maxlength="240" rows="3"
                    prop:value=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                    class="rounded-lg border border-line bg-surface px-3 py-2 text-sm" />
            </label>
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div class="flex flex-wrap items-center gap-2">
                <Button button_type="submit" attr:disabled=move || save.pending.get()>{tm("editor.apply")}</Button>
                <Button variant=ButtonVariant::Secondary on:click=move |_| close()>{tm("editor.close")}</Button>
                <small class="text-xs text-ink-muted">
                    {move || tma("editor.length", &[("n", &text.with(|text| length(text)).to_string())])}
                </small>
            </div>
        </form>
    }
}
