//! «Яндекс Директ / РСЯ · Продукт/Услуга»: the card with its steps.

use futures::channel::oneshot;
use guru_api_client::{ApiClient, ApiError};
use guru_contracts::{
    CompanyLaunchPlacement, ProductPaidTools, RsyaBuild, RsyaCheckInput, RsyaField, RsyaFieldInput,
    RsyaGroupAddInput, RsyaGroupEdit, RsyaGroupFixedInput, RsyaPlacementField, RsyaPlacementInput,
    RsyaPlanApprovalInput, Uuid,
};
use guru_ui::{Alert, Disclosure};
use leptos::prelude::*;

use super::direct_status::{DirectScope, LaunchStatus};
use super::paid_launch_target::RSYA_LAUNCH;
use super::paid_step::Step;
use super::rsya_groups::RsyaGroups;
use super::rsya_launch::RsyaLaunchStep;
use super::tool_fields::{MUTED, ToolPill};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::forms::serial_save::Serial;
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, DirectStatusOwner, ProductKey, ProjectKey, use_api_queries};

const K: &str = "implementation.paidTools.rsya";

pub fn tr(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tra(key: &str, args: &[(&str, String)]) -> String {
    let args: Vec<_> = args
        .iter()
        .map(|(key, value)| (*key, value.as_str()))
        .collect();
    ta(&format!("{K}.{key}"), &args)
}

/// «3 группы», «1 объявление».
pub fn counted(key: &str, count: u32) -> String {
    let options = Options {
        count: Some(f64::from(count)),
        ..Default::default()
    };
    translate(&format!("{K}.{key}"), options)
}

/// A group's edit that can start after its field has gone. The receiver gets a
/// value once the edit is saved and is cancelled when it is refused.
pub type ReadyEdit = Box<dyn FnOnce(RsyaGroupEdit) -> oneshot::Receiver<()>>;

/// Every write returns the whole block; the shared query takes it as it is.
#[derive(Clone, Copy)]
pub struct Rsya {
    pub project: Uuid,
    pub product: Uuid,
    field: Save,
    check: Save,
    add_placement: Save,
    edit_placement: Save,
    remove_placement: Save,
    pub add_group: Save,
    pub edit: Save,
    /// The group of the latest edit, and whether that edit set its audience.
    pub edited: RwSignal<Option<(Uuid, bool)>>,
    fixed: Save,
    duplicate: Save,
    remove: Save,
    approval: Save,
}

impl Rsya {
    fn new(project: Uuid, product: Uuid, queue: Serial) -> Self {
        let save = || Save::queued(project, queue);
        Self {
            project,
            product,
            field: save(),
            check: save(),
            add_placement: save(),
            edit_placement: save(),
            remove_placement: save(),
            add_group: save(),
            edit: save(),
            edited: RwSignal::new(None),
            fixed: save(),
            duplicate: save(),
            remove: save(),
            approval: save(),
        }
    }

    fn saves(self) -> [Save; 11] {
        [
            self.field,
            self.check,
            self.add_placement,
            self.edit_placement,
            self.remove_placement,
            self.add_group,
            self.edit,
            self.fixed,
            self.duplicate,
            self.remove,
            self.approval,
        ]
    }

    /// The first error of the card's writes.
    fn error(self) -> Option<ApiError> {
        self.saves().into_iter().find_map(|save| save.error.get())
    }

    /// Any write of the card holds the plan.
    pub fn pending(self) -> bool {
        self.saves().into_iter().any(|save| save.pending.get())
    }

    fn apply(self) -> impl FnOnce(&ApiQueries, ProjectKey, ProductPaidTools) + 'static {
        let product_id = self.product;
        move |queries, project, next| {
            let key = ProductKey {
                project,
                product_id,
            };
            queries.paid_tools_saved(key, next);
        }
    }

    pub fn field(self, field: RsyaField, value: String) {
        let (id, product) = (self.project, self.product);
        let body = RsyaFieldInput { field, value };
        let request = async move |api: ApiClient| api.set_rsya_field(id, product, &body).await;
        self.field.send(request, self.apply(), || {});
    }

    pub fn check(self, key: &str, checked: bool) {
        let (id, product) = (self.project, self.product);
        let key = key.to_owned();
        let body = RsyaCheckInput { checked, key };
        let request = async move |api: ApiClient| api.set_rsya_check(id, product, &body).await;
        self.check.send(request, self.apply(), || {});
    }

    pub fn add_placement(self) {
        let (id, product) = (self.project, self.product);
        let request = async move |api: ApiClient| api.add_rsya_placement(id, product).await;
        self.add_placement.send(request, self.apply(), || {});
    }

    pub fn edit_placement(self, placement: String, field: RsyaPlacementField, value: String) {
        let (id, product) = (self.project, self.product);
        let body = RsyaPlacementInput { field, value };
        let request = async move |api: ApiClient| {
            api.edit_rsya_placement(id, product, &placement, &body)
                .await
        };
        self.edit_placement.send(request, self.apply(), || {});
    }

    pub fn remove_placement(self, placement: String) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.delete_rsya_placement(id, product, &placement).await;
        self.remove_placement.send(request, self.apply(), || {});
    }

    /// A refused approval reads the block again: its sources may have changed.
    pub fn approve(self, body: RsyaPlanApprovalInput) {
        let (id, product_id) = (self.project, self.product);
        let Ok(queries) = use_api_queries() else {
            return;
        };
        let request = async move |api: ApiClient| {
            let answer = api.approve_rsya_plan(id, product_id, &body).await;
            if answer.is_err()
                && let Some(project) = queries.cache.project_key(Some(id))
            {
                let key = ProductKey {
                    project,
                    product_id,
                };
                queries.paid_tools.refetch(key).await;
            }
            answer
        };
        self.approval.send(request, self.apply(), || {});
    }

    pub fn add_group(self, jtbd: String, saved: impl FnOnce() + 'static) {
        let (id, product) = (self.project, self.product);
        let body = RsyaGroupAddInput { jtbd };
        let request = async move |api: ApiClient| api.add_rsya_group(id, product, &body).await;
        self.add_group.send(request, self.apply(), saved);
    }

    pub fn ready_edit(self, group: Uuid) -> Option<ReadyEdit> {
        let (id, product) = (self.project, self.product);
        let ready = self.edit.prepare()?;
        Some(Box::new(move |edit| {
            let audience = matches!(edit, RsyaGroupEdit::Audience { .. });
            self.edited.try_set(Some((group, audience)));
            let (done, answer) = oneshot::channel();
            let apply = self.apply();
            ready.send(
                async move |api: ApiClient| api.edit_rsya_group(id, product, group, &edit).await,
                move |queries, project, next| {
                    apply(queries, project, next);
                    // Nobody waits for most edits.
                    let _ = done.send(());
                },
                || {},
            );
            answer
        }))
    }

    pub fn edit(self, group: Uuid, edit: RsyaGroupEdit) {
        if let Some(ready) = self.ready_edit(group) {
            drop(ready(edit));
        }
    }

    pub fn fix(self, group: Uuid, fixed: bool) {
        let (id, product) = (self.project, self.product);
        let body = RsyaGroupFixedInput { fixed };
        let request =
            async move |api: ApiClient| api.set_rsya_group_fixed(id, product, group, &body).await;
        self.fixed.send(request, self.apply(), || {});
    }

    pub fn duplicate(self, group: Uuid) {
        let (id, product) = (self.project, self.product);
        let request =
            async move |api: ApiClient| api.duplicate_rsya_group(id, product, group).await;
        self.duplicate.send(request, self.apply(), || {});
    }

    pub fn remove(self, group: Uuid) {
        let (id, product) = (self.project, self.product);
        let request = async move |api: ApiClient| api.delete_rsya_group(id, product, group).await;
        self.remove.send(request, self.apply(), || {});
    }
}

/// The campaigns in Direct of this product's page.
pub fn launch_scope(rsya: Rsya, data: Memo<RsyaBuild>) -> DirectScope {
    let page = Memo::new(move |_| data.with(|data| data.launch.landing_url.clone()));
    DirectScope {
        project: rsya.project,
        placement: CompanyLaunchPlacement::Rsya,
        owner: DirectStatusOwner::Product(rsya.product),
        page: Signal::derive(move || (None, Some(page.get()))),
    }
}

#[component]
pub fn RsyaCard(
    project: Uuid,
    product: Uuid,
    data: Memo<ProductPaidTools>,
    queue: Serial,
    #[prop(into)] subtitle: Signal<String>,
) -> impl IntoView {
    let rsya = Rsya::new(project, product, queue);
    let tool = Memo::new(move |_| data.with(|data| data.rsya.clone()));
    let status = Memo::new(move |_| tool.with(|tool| tool.status));
    let label = move || tr(&format!("status.{}", status.get().as_str()));
    // Opening the card by hand starts its first group; restoring or revealing it
    // changes nothing.
    let seed = Callback::new(move |open: bool| {
        let first = tool.with_untracked(|tool| {
            let first = tool.available_jtbd.first().map(|of| of.key.clone());
            tool.groups.is_empty().then(|| first.unwrap_or_default())
        });
        if let Some(jtbd) = first
            && open
            && !rsya.add_group.pending.get_untracked()
        {
            rsya.add_group(jtbd, || {});
        }
    });
    let groups = move || {
        let (groups, ads) = tool.with(|tool| (tool.groups.len() as u32, tool.ad_count));
        let args = [
            ("groups", counted("groupCount", groups)),
            ("ads", counted("adCount", ads)),
        ];
        tra("groupsMeta", &args)
    };
    let launch = move || {
        let (ready, total) = tool.with(|tool| (tool.launch.count.ready, tool.launch.count.total));
        let args = [("ready", ready.to_string()), ("total", total.to_string())];
        tra("launchMeta", &args)
    };
    view! {
        <Disclosure id="g4-product-direct-rsya" attr:data-paid-product=product.to_string() class_name="rounded-lg border border-line" on_manual_toggle=seed>
            <summary class="flex cursor-pointer items-center justify-between gap-3 px-3 py-2">
                <span class="flex flex-col">
                    <span class="font-medium">{t("implementation.paidTools.cards.rsya.title")}</span>
                    <span class=MUTED>{move || subtitle.get()}</span>
                </span>
                <ToolPill status label=Signal::derive(label) />
            </summary>
            <div class="flex flex-col gap-4 border-t border-line px-3 py-3">
                {move || rsya.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                <Step number=1 title=tr("steps.groups") meta=Signal::derive(groups) default_open=true>
                    <RsyaGroups rsya data />
                </Step>
                <Step id=RSYA_LAUNCH number=2 title=tr("steps.launch") meta=Signal::derive(launch)>
                    <LaunchStatus scope=launch_scope(rsya, tool) />
                    <RsyaLaunchStep rsya data />
                </Step>
            </div>
        </Disclosure>
    }
}
