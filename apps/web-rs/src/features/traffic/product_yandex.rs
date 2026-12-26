//! «Яндекс · Продукт/Услуга»: Метрика, Вебмастер and Директ of the chosen product, each step
//! confirmed against its sources.

use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    GateSlug, ProductIndexed, ProductLink, ProductReviewResult, ProductTrafficReadiness,
    ProductWebmasterRecrawlAction, ProductWebmasterRecrawlInput, ProductYandexGroup,
    ProductYandexMissing, ProductYandexReviewInput, ProductYandexService, ProductYandexStatus,
    ProductYandexStep, ProductYandexValuesInput, ServiceStatus, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;
use leptos_router::components::A;

use super::guide::local_date;
use super::product_yandex_sources::{Sources, WebmasterDetails};
use super::save::Save;
use super::service::latest;
use super::ui::{Pill, ReadinessGroupSummary, gate_path};
use crate::features::starting_point::company::{error_message, ta};
use crate::i18n::t;
use crate::queries::ProductKey;

pub(super) const METRIKA: &str = "product-yandex-metrika";
pub(super) const WEBMASTER: &str = "product-yandex-webmaster";
pub(super) const DIRECT: &str = "product-yandex-direct";

pub(super) fn ty(key: &str) -> String {
    t(&format!("traffic.productYandex.{key}"))
}

pub(super) fn tya(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("traffic.productYandex.{key}"), args)
}

const fn service_status(status: ProductYandexStatus) -> ServiceStatus {
    match status {
        ProductYandexStatus::NotStarted => ServiceStatus::NotStarted,
        ProductYandexStatus::InProgress => ServiceStatus::InProgress,
        ProductYandexStatus::Ready => ServiceStatus::Ready,
        ProductYandexStatus::Problem => ServiceStatus::Problem,
        ProductYandexStatus::NotNeeded => ServiceStatus::NotNeeded,
        ProductYandexStatus::Recheck => ServiceStatus::Recheck,
    }
}

/// What the services share: each mutation keeps its own error, any of them
/// blocks the reviews.
#[derive(Clone, Copy)]
pub(super) struct Group {
    pub project: Uuid,
    pub product: Uuid,
    pub name: Signal<String>,
    pub data: Memo<ProductTrafficReadiness>,
    review: Save,
    values: Save,
    pub webmaster: Save,
    pub utm: Save,
    pub recrawl: Save,
    /// The URL of the last recrawl request.
    pub recrawl_url: RwSignal<Option<String>>,
}

impl Group {
    pub fn pick<T: Clone + PartialEq + Send + Sync + 'static>(
        self,
        get: impl Fn(&ProductYandexGroup) -> T + Send + Sync + 'static,
    ) -> Memo<T> {
        Memo::new(move |_| self.data.with(|data| get(&data.yandex)))
    }
    pub fn url(self) -> Memo<String> {
        Memo::new(move |_| self.data.with(|data| data.url.clone()))
    }
    pub fn busy(self) -> bool {
        let saves = [
            self.review,
            self.values,
            self.webmaster,
            self.utm,
            self.recrawl,
        ];
        saves.iter().any(|save| save.pending.get())
    }
    /// The fields wait only for what changes their own values.
    pub fn fields_busy(self) -> bool {
        let saves = [self.values, self.utm, self.recrawl];
        saves.iter().any(|save| save.pending.get())
    }
    /// The answer replaces the services of the product.
    pub fn send(
        self,
        save: Save,
        request: impl AsyncFnOnce(ApiClient) -> Result<ProductTrafficReadiness, ApiError> + 'static,
    ) {
        let product_id = self.product;
        save.send(
            request,
            move |queries, project, next| {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.product_traffic.set_saved(key, next);
            },
            || {},
        );
    }
    fn send_review(self, service: String, step: String, result: ProductReviewResult) {
        let (project, product) = (self.project, self.product);
        self.send(self.review, async move |api| {
            let body = ProductYandexReviewInput { result };
            api.set_product_yandex_review(project, product, &service, &step, &body)
                .await
        });
    }
    /// The other saved texts go along; the index only when it was changed.
    fn send_values(self, change: impl FnOnce(&mut ProductYandexValuesInput)) {
        let filled = |text: &String| (!text.is_empty()).then(|| text.clone());
        let mut body = self.data.with_untracked(|data| ProductYandexValuesInput {
            checked_note: filled(&data.yandex.checked_note),
            indexed: None,
            main_action: filled(&data.yandex.main_action),
        });
        change(&mut body);
        let (project, product) = (self.project, self.product);
        self.send(self.values, async move |api| {
            api.set_product_yandex_values(project, product, &body).await
        });
    }
    pub fn send_action(self, text: String) {
        self.send_values(|body| body.main_action = Some(text));
    }
    pub fn send_note(self, text: String) {
        self.send_values(|body| body.checked_note = Some(text));
    }
    pub fn send_indexed(self, indexed: Option<ProductIndexed>) {
        self.send_values(|body| body.indexed = Some(indexed));
    }
    pub fn check_webmaster(self) {
        let (project, product) = (self.project, self.product);
        self.send(self.webmaster, async move |api| {
            api.run_product_webmaster_check(project, product).await
        });
    }
    pub fn check_utm(self) {
        let (project, product) = (self.project, self.product);
        self.send(self.utm, async move |api| {
            api.run_product_direct_utm_check(project, product).await
        });
    }
    pub fn send_recrawl(self, action: ProductWebmasterRecrawlAction) {
        let (project, product) = (self.project, self.product);
        let url = self.data.with_untracked(|data| data.url.clone());
        self.recrawl_url.set(Some(url.clone()));
        self.send(self.recrawl, async move |api| {
            let body = ProductWebmasterRecrawlInput { action, url };
            api.act_on_product_webmaster_recrawl(project, product, &body)
                .await
        });
    }
}

#[component]
pub(super) fn ProductYandex(
    project: Uuid,
    product: Uuid,
    name: Signal<String>,
    data: Memo<ProductTrafficReadiness>,
) -> impl IntoView {
    let [review, values, webmaster, utm, recrawl] = [(); 5].map(|()| Save::new(project));
    let group = Group {
        project,
        product,
        name,
        data,
        review,
        values,
        webmaster,
        utm,
        recrawl,
        recrawl_url: RwSignal::new(None),
    };
    let shown = group.pick(|yandex| {
        let needed = yandex
            .services
            .iter()
            .filter(|s| s.status != ProductYandexStatus::NotNeeded);
        needed.map(|s| (s.id.clone(), s.status)).collect::<Vec<_>>()
    });
    let ids = Memo::new(move |_| {
        shown.with(|shown| shown.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>())
    });
    let services = Signal::derive(move || {
        shown.with(|shown| shown.iter().map(|(_, s)| service_status(*s)).collect())
    });
    let error = move || {
        [review, values, webmaster, utm]
            .iter()
            .find_map(|save| save.error.get())
    };
    view! {
        <Disclosure preference="product-yandex" open=true class_name="rounded-xl border border-line bg-surface">
            <ReadinessGroupSummary title=ty("title") description=ty("lead") services />
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                {move || error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <For each=move || ids.get() key=|id| id.clone() let:id><Service group id /></For>
            </div>
        </Disclosure>
    }
}

/// «Требует внимания» of a block, «Повторная сверка» of a step.
fn status_label(status: ProductYandexStatus, recheck: &str) -> Option<String> {
    (status == ProductYandexStatus::Recheck).then(|| ty(recheck))
}

#[component]
fn Service(group: Group, id: String) -> impl IntoView {
    let anchor = format!("g2-{id}");
    let id = StoredValue::new(id);
    let service = latest(move || {
        group.data.with(|data| {
            let mut services = data.yandex.services.iter();
            services.find(|s| id.with_value(|id| s.id == *id)).cloned()
        })
    });
    let steps = Memo::new(move |_| {
        service.with(|s| s.steps.iter().map(|s| s.id.clone()).collect::<Vec<_>>())
    });
    let counted = move || {
        service.with(|s| {
            let (done, total) = (s.done.to_string(), s.total.to_string());
            tya("steps", &[("done", &done), ("total", &total)])
        })
    };
    let status = Memo::new(move |_| service.with(|s| s.status));
    let label = Signal::derive(move || status_label(status.get(), "needsAttention"));
    view! {
        <Disclosure id=anchor open=true class_name="rounded-lg border border-line">
            <summary class="flex cursor-pointer flex-wrap items-center justify-between gap-3 px-4 py-3">
                <span class="flex min-w-0 flex-1 basis-40 flex-col gap-1">
                    <span class="text-sm font-medium">{move || service.with(|s| s.title.clone())}</span>
                    <small class="text-xs text-ink-muted">{move || service.with(|s| s.purpose.clone())}</small>
                    <small class="text-xs text-ink-muted">{counted}</small>
                    <progress
                        class="h-1 w-48 max-w-full overflow-hidden rounded [&::-webkit-progress-bar]:bg-line [&::-webkit-progress-value]:bg-ink"
                        value=move || service.with(|s| s.done.to_string())
                        max=move || service.with(|s| s.total.to_string())
                        aria-label=t("traffic.progress")></progress>
                </span>
                <span class="ml-auto">
                    <Pill status=Signal::derive(move || service_status(status.get())) label />
                </span>
            </summary>
            <ol class="flex flex-col gap-2 border-t border-line px-4 py-3">
                <For each=move || steps.get() key=|id| id.clone() let:step><Step group service id=step /></For>
            </ol>
        </Disclosure>
    }
}

#[component]
fn Step(group: Group, service: Memo<ProductYandexService>, id: String) -> impl IntoView {
    let service_id = service.with_untracked(|s| s.id.clone());
    let anchor = format!("g2-{service_id}-{id}");
    let guide = format!("instructions:{id}");
    let sources = view! { <Sources group service=service_id.clone() step=id.clone() /> };
    let webmaster = service_id == WEBMASTER;
    let ids = StoredValue::new((service_id, id));
    let position = move |s: &ProductYandexService| {
        ids.with_value(|(_, id)| s.steps.iter().position(|step| step.id == *id))
    };
    let step = latest(move || {
        service
            .with(|s| position(s).map(|i| s.steps.get(i).cloned()))
            .flatten()
    });
    let number = latest(move || service.with(|s| position(s).map(|i| i + 1)));
    let status = Memo::new(move |_| step.with(|s| s.status));
    let label = Signal::derive(move || status_label(status.get(), "recheck"));
    let needed = Memo::new(move |_| status.get() != ProductYandexStatus::NotNeeded);
    let stale =
        Memo::new(move |_| step.with(|s| s.review.as_ref().is_some_and(|review| !review.current)));
    view! {
        <li id=anchor class="flex flex-col gap-2 rounded-lg border border-line px-4 py-3">
            <div class="flex items-start gap-3">
                <span class="w-6 shrink-0 text-xs font-semibold text-ink-muted">{move || number.get()}</span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <span class="text-sm font-medium">{move || step.with(|s| s.title.clone())}</span>
                    <p class="text-sm text-ink-muted">{move || step.with(|s| s.what.clone())}</p>
                </div>
                <Pill status=Signal::derive(move || service_status(status.get())) label />
            </div>
            <Disclosure preference=guide class_name="text-sm">
                <summary class="cursor-pointer text-xs font-medium text-ink-muted">{t("traffic.how")}</summary>
                <Guide service step />
                {webmaster.then(|| view! { <WebmasterDetails group /> })}
            </Disclosure>
            {sources}
            {move || needed.get().then(|| view! { <Review group step ids /> })}
            {move || stale.get().then(|| view! { <p class="text-xs text-status-work">{ty("stale")}</p> })}
        </li>
    }
}

/// «Где нажать / Как проверить», «Сверка» and the official help.
#[component]
fn Guide(service: Memo<ProductYandexService>, step: Memo<ProductYandexStep>) -> impl IntoView {
    let list = move |label: &str, lines: fn(&ProductYandexStep) -> &Vec<String>| {
        view! {
            <p class="text-xs font-medium text-ink-muted">{ty(label)}</p>
            <ol class="list-decimal pl-5 text-sm">
                <For each=move || step.with(|s| lines(s).clone()) key=|line| line.clone() let:line>
                    <li>{line}</li>
                </For>
            </ol>
        }
    };
    let extra = Memo::new(move |_| service.with(|s| s.extra_doc.clone()));
    let extra = move || {
        extra.get().map(|ProductLink { href, label }| view! {
            " · "
            <a href=href target="_blank" rel="noopener noreferrer" class="underline underline-offset-2">
                {label}" ↗"
            </a>
        })
    };
    view! {
        <div class="mt-2 flex flex-col gap-2">
            {list("where", |s| &s.place)}
            {list("compare", |s| &s.compare)}
            <p class="text-xs">
                <a href=move || step.with(|s| s.doc.clone()) target="_blank" rel="noopener noreferrer"
                    class="underline underline-offset-2">{ty("doc")}</a>
                {extra}
            </p>
        </div>
    }
}

/// «Подтвердить сверку» / «Проблема», the date and what is missing for it.
#[component]
fn Review(
    group: Group,
    step: Memo<ProductYandexStep>,
    ids: StoredValue<(String, String)>,
) -> impl IntoView {
    use ProductReviewResult::{Failed, Passed};
    let from_lead = Memo::new(move |_| {
        step.with(|s| s.review.as_ref().and_then(|review| review.from_lead_test)) == Some(true)
    });
    // A step proved by the lead test can only be refuted here.
    let results = move || {
        if from_lead.get() {
            vec![Failed]
        } else {
            vec![Passed, Failed]
        }
    };
    let can_confirm = Memo::new(move |_| step.with(|s| s.can_confirm));
    let button = move |result: ProductReviewResult| {
        let pressed = Memo::new(move |_| {
            step.with(|s| {
                let review = s.review.as_ref();
                review.is_some_and(|review| review.result == result && review.current)
            })
        });
        let class = move || {
            let tone = match (pressed.get(), result) {
                (false, _) => "border-line",
                (true, Passed) => "border-status-ready/40 text-status-ready",
                (true, Failed) => "border-status-problem/40 text-status-problem",
            };
            format!("rounded-lg border px-3 py-1.5 text-xs disabled:opacity-50 {tone}")
        };
        view! {
            <button type="button" class=class aria-pressed=move || pressed.get().to_string()
                disabled=move || group.busy() || (result == Passed && !can_confirm.get())
                on:click=move |_| {
                    let (service, step) = ids.get_value();
                    group.send_review(service, step, result);
                }>{ty(result.as_str())}</button>
        }
    };
    let checked = move || {
        step.with(|s| {
            let review = s.review.as_ref().filter(|review| review.current)?;
            let key = if from_lead.get() {
                "checkedLeadTest"
            } else {
                "checked"
            };
            let text = tya(key, &[("date", &local_date(&review.checked_at))]);
            Some(view! { <span class="text-xs text-ink-muted">{text}</span> })
        })
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <For each=results key=|result| result.as_str() children=button />
            {checked}
        </div>
        {move || (!can_confirm.get() && ids.with_value(|(service, _)| service != WEBMASTER))
            .then(|| view! { <MissingHint project=group.project step /> })}
    }
}

/// Why the step can't be confirmed yet: each named reason with its place, else
/// the general text.
#[component]
fn MissingHint(project: Uuid, step: Memo<ProductYandexStep>) -> impl IntoView {
    const LINK: &str = "font-medium text-ink underline underline-offset-2";
    let missing = Memo::new(move |_| step.with(|s| s.missing.clone()));
    let row = move |reason: ProductYandexMissing| {
        let fix = ty(&format!("missingFix.{}", reason.as_str()));
        let target = match reason {
            ProductYandexMissing::Url => None,
            ProductYandexMissing::CounterId | ProductYandexMissing::CounterCheck => {
                Some("#g2-company-yandex-metrika")
            }
            ProductYandexMissing::MainAction => Some("#g2-product-yandex-main-action"),
            ProductYandexMissing::Goal | ProductYandexMissing::GoalCounter => {
                Some("#g2-product-yandex-goal")
            }
            ProductYandexMissing::LeadCheck => Some("#g2-product-lead"),
        };
        let link = match target {
            Some(target) => view! { <a href=target class=LINK>{fix}</a> }.into_any(),
            None => view! {
                <A href=gate_path(project, GateSlug::StartingPoint) attr:class=LINK>{fix}</A>
            }
            .into_any(),
        };
        view! {
            <li class="flex flex-wrap gap-x-2">{ty(&format!("missingReason.{}", reason.as_str()))}{link}</li>
        }
    };
    let empty = Memo::new(move |_| missing.with(Vec::is_empty));
    move || {
        if empty.get() {
            return view! { <p class="text-xs text-status-work">{ty("missing")}</p> }.into_any();
        }
        view! {
            <ul class="flex flex-col gap-0.5 text-xs text-status-work">
                <For each=move || missing.get() key=|reason| *reason children=row />
            </ul>
        }
        .into_any()
    }
}
