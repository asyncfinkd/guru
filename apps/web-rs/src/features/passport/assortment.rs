//! Passport «Ассортимент».

use std::{collections::HashSet, future::Future};

use guru_api_client::ApiError;
use guru_contracts::{Category, CategoryRequest, Continuum, Product, ProductRequest, Uuid};
use guru_ui::{
    Alert, Button, ButtonVariant, Card, Disclosure, SelectField, TextAreaField, TextField, confirm,
};
use leptos::{ev::SubmitEvent, html, prelude::*, task::spawn_local};
use wasm_bindgen::JsCast;

use super::catalog_groups::{
    CatalogGroup, GroupRow, catalog_groups, memberships, toggle_membership,
};
use super::page::{open_details, refresh_project};
use crate::features::starting_point::company::{error_message, ta};
use crate::forms::serial_save::{
    SaveProgress, SaveState, Serial, field_error, is_conflict, is_field_error, or_null,
};
use crate::i18n::{Options, t, translate};
use crate::queries::{ApiQueries, ProjectKey, use_api_queries};

const CONTINUUMS: [Continuum; 5] = [
    Continuum::PureProduct,
    Continuum::ProductWithService,
    Continuum::Hybrid,
    Continuum::ServiceWithProduct,
    Continuum::PureService,
];

fn tc(key: &str) -> String {
    t(&format!("startingPoint.catalog.{key}"))
}

pub(super) fn positions(count: usize) -> String {
    translate(
        "startingPoint.catalog.positions",
        Options {
            count: Some(count as f64),
            ..Default::default()
        },
    )
}

/// What the entries need to write: the client and the project of the page.
#[derive(Clone, Copy)]
struct Scope {
    queries: StoredValue<ApiQueries, LocalStorage>,
    key: ProjectKey,
}

/// One row's data. A row that has just left the list keeps its last data until
/// the keyed list removes it.
pub(super) fn row_memo<T: Clone + PartialEq + Send + Sync + 'static>(
    initial: T,
    find: impl Fn() -> Option<T> + Send + Sync + 'static,
) -> Memo<T> {
    Memo::new(move |previous: Option<&T>| {
        find()
            .or_else(|| previous.cloned())
            .unwrap_or_else(|| initial.clone())
    })
}

#[component]
pub(super) fn AssortmentSection(project: Uuid) -> impl IntoView {
    let Ok(queries) = use_api_queries() else {
        return ().into_any();
    };
    let Some(key) = queries.cache.project_key(Some(project)) else {
        return ().into_any();
    };
    let catalog = queries.catalog.observe(move || Some(key));
    let scope = Scope {
        queries: StoredValue::new_local(queries),
        key,
    };
    let failure = Memo::new(move |_| catalog.error().map(|error| error_message(&error)));
    let ready = Memo::new(move |_| catalog.data().is_some());
    let categories = Memo::new(move |_| {
        catalog
            .data()
            .map(|catalog| catalog.categories)
            .unwrap_or_default()
    });
    let groups = Memo::new(move |_| {
        catalog
            .data()
            .map(|catalog| catalog_groups(&catalog.categories, &catalog.products))
            .unwrap_or_default()
    });
    let creating = RwSignal::new(None::<Creating>);
    (move || {
        if let Some(message) = failure.get() {
            return Some(view! { <Alert>{message}</Alert> }.into_any());
        }
        ready
            .get()
            .then(|| view! { <Assortment scope categories groups creating /> }.into_any())
    })
    .into_any()
}

#[derive(Clone, Copy, PartialEq)]
enum Creating {
    Category,
    Product,
}

#[component]
fn Assortment(
    scope: Scope,
    categories: Memo<Vec<Category>>,
    groups: Memo<Vec<CatalogGroup>>,
    creating: RwSignal<Option<Creating>>,
) -> impl IntoView {
    let done = Callback::new(move |()| {
        creating.try_set(None);
    });
    let button = move |kind: Creating, label: &str| {
        let label = tc(label);
        let open = Memo::new(move |_| creating.get() == Some(kind));
        view! {
            <Button variant=ButtonVariant::Secondary attr:aria-expanded=move || open.get().to_string()
                on:click=move |_| creating.set((!open.get_untracked()).then_some(kind))>
                {label}
            </Button>
        }
    };
    let empty = Memo::new(move |_| groups.with(Vec::is_empty));
    view! {
        <Card class_name="p-6">
            <h2 class="mb-4 text-lg font-semibold">{tc("title")}</h2>
            <div class="flex flex-wrap gap-2">
                {button(Creating::Category, "addCategory")}
                {button(Creating::Product, "addProduct")}
            </div>
            {move || (creating.get() == Some(Creating::Category)).then(|| view! { <CreateCategoryForm scope done /> })}
            {move || (creating.get() == Some(Creating::Product)).then(|| view! { <CreateProductForm scope categories done /> })}
            {move || if empty.get() {
                view! { <p class="mt-4 text-sm text-ink-muted">{tc("empty")}</p> }.into_any()
            } else {
                view! {
                    <div class="mt-4 flex flex-col gap-2">
                        <For each=move || groups.get() key=CatalogGroup::id let:group>
                            {
                                let id = group.id();
                                let group = row_memo(group, move || {
                                    groups.with(|groups| groups.iter().find(|group| group.id() == id).cloned())
                                });
                                view! { <CategoryGroup scope id group categories /> }
                            }
                        </For>
                    </div>
                }.into_any()
            }}
        </Card>
    }
}

/// The create forms focus the name input when mounted.
#[component]
fn FormShell(on_submit: Callback<()>, children: Children) -> impl IntoView {
    let form = NodeRef::<html::Form>::new();
    Effect::new(move |_| {
        if let Some(field) = form
            .get()
            .and_then(|form| form.query_selector("textarea").ok().flatten())
            .and_then(|field| field.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = field.focus();
        }
    });
    view! {
        <form node_ref=form novalidate class="mt-4 flex flex-col gap-3 rounded-lg border border-line p-4"
            on:submit=move |event: SubmitEvent| { event.prevent_default(); on_submit.run(()) }>
            {children()}
        </form>
    }
}

/// State of a create form: the last refusal stays until the next answer.
#[derive(Clone, Copy)]
struct Create {
    scope: Scope,
    error: RwSignal<Option<ApiError>>,
    pending: RwSignal<bool>,
    done: Callback<()>,
}

impl Create {
    fn new(scope: Scope, done: Callback<()>) -> Self {
        Self {
            scope,
            error: RwSignal::new(None),
            pending: RwSignal::new(false),
            done,
        }
    }

    fn submit<F: Future<Output = Result<(), ApiError>> + 'static>(
        self,
        request: impl FnOnce(ApiQueries, Uuid) -> F,
    ) {
        self.pending.set(true);
        let queries = self.scope.queries.get_value();
        let key = self.scope.key;
        let request = request(queries.clone(), key.project_id);
        spawn_local(async move {
            match request.await {
                Ok(()) => {
                    refresh_project(&queries, key).await;
                    self.done.try_run(());
                }
                Err(error) => {
                    self.error.try_set(Some(error));
                }
            }
            self.pending.try_set(false);
        });
    }

    fn name_error(self) -> Signal<String> {
        Signal::derive(move || {
            self.error
                .with(|error| field_error(error.as_ref(), "name"))
                .unwrap_or_default()
        })
    }

    fn footer(self, submit: &str) -> impl IntoView + use<> {
        let submit = tc(submit);
        let Self {
            error,
            pending,
            done,
            ..
        } = self;
        view! {
            {move || error.with(|error| error.as_ref().filter(|error| !is_field_error(error)).map(error_message))
                .map(|message| view! { <Alert>{message}</Alert> })}
            <div class="flex gap-2">
                <Button button_type="submit" attr:disabled=move || pending.get()>{submit}</Button>
                <Button variant=ButtonVariant::Ghost on:click=move |_| done.run(())>{tc("cancel")}</Button>
            </div>
        }
    }
}

#[component]
fn CreateCategoryForm(scope: Scope, done: Callback<()>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let form = Create::new(scope, done);
    let submit = Callback::new(move |()| {
        let body = CategoryRequest {
            name: name.get_untracked(),
        };
        form.submit(|queries, project| async move {
            let api = queries.api();
            api.create_category(project, &body).await.map(|_| ())
        });
    });
    view! {
        <FormShell on_submit=submit>
            <TextField label=tc("categoryName") value=name attr:required=true error=form.name_error()
                on_change=Callback::new(move |text| name.set(text)) />
            {form.footer("createCategory")}
        </FormShell>
    }
}

#[component]
fn ContinuumSelect(
    #[prop(into)] value: Signal<Option<Continuum>>,
    on_change: Callback<Option<Continuum>>,
) -> impl IntoView {
    view! {
        <SelectField label=tc("continuum")
            value=Signal::derive(move || value.get().map(|value| value.as_str().to_owned()).unwrap_or_default())
            on_change=Callback::new(move |text: String| {
                on_change.run(CONTINUUMS.into_iter().find(|continuum| continuum.as_str() == text))
            })>
            <option value="">{t("startingPoint.continuum.none")}</option>
            {CONTINUUMS.map(|continuum| view! {
                <option value=continuum.as_str()>{t(&format!("startingPoint.continuum.{}", continuum.as_str()))}</option>
            }).collect_view()}
        </SelectField>
    }
}

#[component]
fn CreateProductForm(
    scope: Scope,
    categories: Memo<Vec<Category>>,
    done: Callback<()>,
) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let continuum = RwSignal::new(None::<Continuum>);
    let category = RwSignal::new(String::new());
    let form = Create::new(scope, done);
    let submit = Callback::new(move |()| {
        let body = ProductRequest {
            name: name.get_untracked(),
            continuum: continuum.get_untracked(),
            description: None,
            primary_category_id: category.with_untracked(|id| id.parse().ok()),
            additional_category_ids: Vec::new(),
        };
        form.submit(|queries, project| async move {
            let api = queries.api();
            api.create_product(project, &body).await.map(|_| ())
        });
    });
    view! {
        <FormShell on_submit=submit>
            <TextField label=tc("productName") value=name attr:required=true error=form.name_error()
                on_change=Callback::new(move |text| name.set(text)) />
            <ContinuumSelect value=continuum on_change=Callback::new(move |value| continuum.set(value)) />
            <SelectField label=tc("category") value=category on_change=Callback::new(move |text| category.set(text))>
                <option value="">{tc("noCategory")}</option>
                <For each=move || categories.get() key=|category| (category.id, category.name.clone()) let:category>
                    <option value=category.id.to_string()>{category.name}</option>
                </For>
            </SelectField>
            {form.footer("createProduct")}
        </FormShell>
    }
}

pub(crate) fn product_anchor(id: Uuid) -> String {
    format!("passport-product-{id}")
}

#[component]
fn CategoryGroup(
    scope: Scope,
    id: Option<Uuid>,
    group: Memo<CatalogGroup>,
    categories: Memo<Vec<Category>>,
) -> impl IntoView {
    let name = Memo::new(move |_| {
        group
            .with(|group| {
                group
                    .category
                    .as_ref()
                    .map(|category| category.name.clone())
            })
            .unwrap_or_else(|| tc("noCategory"))
    });
    let count = Memo::new(move |_| group.with(|group| group.rows.len()));
    let category = group
        .with_untracked(|group| group.category.clone())
        .map(|category| row_memo(category, move || group.with(|group| group.category.clone())));
    let preference = id.map_or_else(
        || "category:uncategorized".to_owned(),
        |id| format!("category:{id}"),
    );
    view! {
        <Disclosure preference class_name="group rounded-lg border border-line">
            <summary class="flex cursor-pointer items-baseline gap-3 px-4 py-3">
                <strong class="text-sm">{move || name.get()}</strong>
                <span class="text-xs text-ink-muted">{move || positions(count.get())}</span>
            </summary>
            <div class="flex flex-col gap-2 border-t border-line px-4 py-3">
                {category.map(|category| view! { <CategoryActions scope category /> })}
                <For each=move || group.with(|group| group.rows.clone())
                    key=|row| (row.product.id, row.primary) let:row>
                    {
                        let GroupRow { product, primary } = row;
                        let id = product.id;
                        let product = row_memo(product, move || group.with(|group| {
                            group.rows.iter().find(|row| row.product.id == id).map(|row| row.product.clone())
                        }));
                        if primary {
                            let listed = Signal::derive(move || group.try_with(|group| {
                                group.rows.iter().any(|row| row.primary && row.product.id == id)
                            }).unwrap_or(false));
                            view! { <ProductEntry scope id product listed categories /> }.into_any()
                        } else {
                            view! {
                                <div>
                                    <Button variant=ButtonVariant::Ghost class_name="!h-8 !px-2"
                                        on:click=move |_| open_details(&product_anchor(id))>
                                        {move || product.with(|product| product.name.clone())}" ↗"
                                    </Button>
                                </div>
                            }.into_any()
                        }
                    }
                </For>
            </div>
        </Disclosure>
    }
}

#[component]
fn EntryActions(editing: RwSignal<bool>, on_delete: Callback<()>) -> impl IntoView {
    view! {
        <div class="flex gap-2">
            <Button variant=ButtonVariant::Secondary class_name="!h-8"
                attr:aria-expanded=move || editing.get().to_string()
                on:click=move |_| editing.update(|editing| *editing = !*editing)>
                {tc("edit")}
            </Button>
            <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=move |_| on_delete.run(())>{tc("delete")}</Button>
        </div>
    }
}

/// Edit forms save each field when it loses focus (or on change for selects and
/// checkboxes), one request after another.
#[derive(Clone, Copy)]
struct EntrySave {
    scope: Scope,
    serial: Serial,
    progress: StoredValue<ArcRwSignal<SaveProgress<&'static str>>>,
    state: RwSignal<SaveState>,
}

impl EntrySave {
    fn new(scope: Scope) -> Self {
        Self {
            scope,
            serial: Serial::new(),
            progress: StoredValue::new(ArcRwSignal::new(SaveProgress::default())),
            state: RwSignal::new(SaveState::Idle),
        }
    }

    fn run<F: Future<Output = Result<(), ApiError>> + 'static>(
        self,
        field: &'static str,
        request: impl FnOnce(ApiQueries, Uuid) -> F + 'static,
    ) {
        let progress = self.progress.get_value();
        progress.update_untracked(|progress| progress.begin(field));
        self.state.set(SaveState::Saving);
        let queries = self.scope.queries.get_value();
        let key = self.scope.key;
        self.serial.run(async move {
            let result = request(queries.clone(), key.project_id).await;
            refresh_project(&queries, key).await;
            let state = progress.try_update(|progress| progress.finish(field, result));
            if let Some(state) = state {
                self.state.try_set(state);
            }
        });
    }

    fn edited(self, field: &'static str) {
        if let Some(next) = self
            .progress
            .with_value(|progress| progress.try_update(|progress| progress.edit(field)))
        {
            self.state.set(next);
        }
    }

    fn confirm_current(self, field: &'static str) {
        if let Some(Some(next)) = self
            .progress
            .with_value(|progress| progress.try_update(|progress| progress.confirm_current(field)))
        {
            self.state.set(next);
        }
    }

    fn unconfirmed(self, field: &'static str) -> bool {
        self.progress
            .get_value()
            .with_untracked(|progress| progress.unconfirmed(field))
    }

    fn field_error(self, field: &'static str) -> Signal<String> {
        Signal::derive(move || {
            self.state
                .with(|state| field_error(state.error(), field))
                .unwrap_or_default()
        })
    }
}

#[component]
fn SaveStatus(state: RwSignal<SaveState>, editing: RwSignal<bool>) -> impl IntoView {
    let failure = Memo::new(move |_| {
        state.with(|state| {
            let error = state.error().filter(|error| !is_field_error(error))?;
            Some(if is_conflict(error) {
                tc("conflict")
            } else {
                error_message(error)
            })
        })
    });
    let status = Memo::new(move |_| state.with(SaveState::status_key));
    view! {
        {move || failure.get().map(|message| view! { <Alert>{message}</Alert> })}
        <div class="flex items-center gap-3">
            <small role="status" class="text-ink-muted">{move || t(status.get())}</small>
            <Button variant=ButtonVariant::Ghost class_name="!h-8" on:click=move |_| editing.set(false)>{tc("close")}</Button>
        </div>
    }
}

/// Deletes an entry. A refused request only refreshes the page.
fn delete_entry<F: Future<Output = Result<(), ApiError>> + 'static>(
    scope: Scope,
    question: &str,
    name: &str,
    request: impl FnOnce(ApiQueries, Uuid) -> F,
) {
    if !confirm(&ta(
        &format!("startingPoint.catalog.{question}"),
        &[("name", name)],
    )) {
        return;
    }
    let queries = scope.queries.get_value();
    let request = request(queries.clone(), scope.key.project_id);
    spawn_local(async move {
        let _ = request.await;
        queries.invalidate_project(scope.key);
    });
}

#[component]
fn CategoryActions(scope: Scope, category: Memo<Category>) -> impl IntoView {
    let id = category.with_untracked(|category| category.id);
    let editing = RwSignal::new(false);
    let draft = RwSignal::new(None::<String>);
    let name = Memo::new(move |_| {
        draft
            .get()
            .unwrap_or_else(|| category.with(|category| category.name.clone()))
    });
    let entry = EntrySave::new(scope);
    let version = ArcRwSignal::new(category.with_untracked(|category| category.version));
    Effect::new({
        let version = version.clone();
        move |_| {
            let next = category.with(|category| category.version);
            version.update_untracked(|version| *version = next.max(*version));
        }
    });
    let version = StoredValue::new(version);
    let rename = move |_| {
        let Some(name) = name.try_get_untracked() else {
            return; // blurred by its own removal
        };
        if !entry.unconfirmed("name") && category.with_untracked(|category| category.name == name) {
            entry.confirm_current("name");
            return;
        }
        let version = version.get_value();
        entry.run("name", move |queries, project| async move {
            let body = CategoryRequest { name };
            let current = version.get_untracked();
            let next = queries
                .api()
                .rename_category(project, id, current, &body)
                .await?;
            version.set(next.version);
            draft.try_update(|draft| {
                if draft.as_ref() == Some(&body.name) {
                    *draft = None;
                }
            });
            Ok(())
        });
    };
    let remove = Callback::new(move |()| {
        let name = category.with_untracked(|category| category.name.clone());
        delete_entry(
            scope,
            "deleteCategoryConfirm",
            &name,
            move |queries, project| async move { queries.api().delete_category(project, id).await },
        );
    });
    view! {
        <EntryActions editing on_delete=remove />
        {move || editing.get().then(|| view! {
            <div class="flex flex-col gap-3 rounded-lg border border-line p-3">
                <TextField label=tc("name") value=name error=entry.field_error("name")
                    on_change=Callback::new(move |text| {
                        draft.set(Some(text));
                        entry.edited("name");
                    }) on:blur=rename />
                <SaveStatus state=entry.state editing />
            </div>
        })}
    }
}

#[component]
fn ProductEntry(
    scope: Scope,
    id: Uuid,
    product: Memo<Product>,
    /// Whether the product still has its full entry here.
    listed: Signal<bool>,
    categories: Memo<Vec<Category>>,
) -> impl IntoView {
    let editing = RwSignal::new(false);
    let remove = Callback::new(move |()| {
        let name = product.with_untracked(|product| product.name.clone());
        delete_entry(
            scope,
            "deleteProductConfirm",
            &name,
            move |queries, project| async move { queries.api().delete_product(project, id).await },
        );
    });
    view! {
        <Disclosure id=product_anchor(id) class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 text-sm font-medium">{move || product.with(|product| product.name.clone())}</summary>
            <div class="flex flex-col gap-3 border-t border-line px-3 py-3">
                <EntryActions editing on_delete=remove />
                {move || editing.get().then(|| view! { <ProductEditor scope id product listed categories editing /> })}
            </div>
        </Disclosure>
    }
}

#[component]
fn ProductEditor(
    scope: Scope,
    id: Uuid,
    product: Memo<Product>,
    /// Whether the product still has its full entry here.
    listed: Signal<bool>,
    categories: Memo<Vec<Category>>,
    editing: RwSignal<bool>,
) -> impl IntoView {
    let initial = product.get_untracked();
    let name = RwSignal::new(initial.name.clone());
    let description = RwSignal::new(initial.description.clone().unwrap_or_default());
    let entry = EntrySave::new(scope);
    // The latest saved product; each save starts from it so fields saved one
    // after another don't undo each other.
    let latest = ArcRwSignal::new(initial.clone());
    Effect::new({
        let latest = latest.clone();
        move |_| {
            let next = product.get();
            latest.update_untracked(|latest| {
                if next.version > latest.version {
                    *latest = next;
                }
            });
        }
    });
    let latest = StoredValue::new(latest);
    // What the form shows: the latest product with not-yet-saved changes applied.
    let shown = RwSignal::new(initial);
    let current = Memo::new(move |_| {
        let product = product.get();
        shown.with(|shown| {
            if product.version > shown.version {
                product
            } else {
                shown.clone()
            }
        })
    });
    let save = move |patch: Patch| {
        let mut next = current.get_untracked();
        patch.apply(&mut next);
        shown.set(next);
        let latest = latest.get_value();
        entry.run(patch.field(), move |queries, project| async move {
            let mut base = latest.get_untracked();
            patch.apply(&mut base);
            let version = base.version;
            let body = ProductRequest {
                name: base.name,
                continuum: base.continuum,
                description: base.description,
                primary_category_id: base.primary_category_id,
                additional_category_ids: base.additional_category_ids,
            };
            let saved = queries
                .api()
                .update_product(project, id, version, &body)
                .await?;
            latest.set(saved);
            Ok(())
        });
    };
    // Removing the focused field also blurs it: when the product moves to another
    // category, what was being typed is dropped, not saved.
    let removed = move || !listed.try_get_untracked().unwrap_or(false);
    let save_name = move |_| {
        if removed() {
            return;
        }
        let Some(name) = name.try_get_untracked() else {
            return;
        };
        if entry.unconfirmed("name")
            || latest
                .get_value()
                .with_untracked(|latest| latest.name != name)
        {
            save(Patch::Name(name));
        } else {
            entry.confirm_current("name");
        }
    };
    let save_description = move |_| {
        if removed() {
            return;
        }
        let Some(description) = description.try_get_untracked() else {
            return;
        };
        let description = or_null(&description);
        if entry.unconfirmed("description")
            || latest
                .get_value()
                .with_untracked(|latest| latest.description != description)
        {
            save(Patch::Description(description));
        } else {
            entry.confirm_current("description");
        }
    };
    let checked = Memo::new(move |_| {
        current.with(|product| memberships(product).into_iter().collect::<HashSet<Uuid>>())
    });
    let categorised = Memo::new(move |_| categories.with(|categories| !categories.is_empty()));
    view! {
        <div class="flex flex-col gap-3 rounded-lg border border-line p-3">
            <TextField label=tc("name") value=name error=entry.field_error("name")
                on_change=Callback::new(move |text| {
                    name.set(text);
                    entry.edited("name");
                }) on:blur=save_name />
            <ContinuumSelect value=Signal::derive(move || current.with(|product| product.continuum))
                on_change=Callback::new(move |continuum| save(Patch::Continuum(continuum))) />
            <TextAreaField label=tc("description") value=description error=entry.field_error("description")
                on_change=Callback::new(move |text| {
                    description.set(text);
                    entry.edited("description");
                }) on:blur=save_description />
            {move || categorised.get().then(|| view! {
                <Disclosure preference="passport-page:ProductEditor">
                    <summary class="cursor-pointer text-sm font-medium">
                        {tc("categories")}
                        {move || match checked.with(HashSet::len) {
                            0 => String::new(),
                            count => format!(" · {count}"),
                        }}
                    </summary>
                    <div class="mt-2 flex flex-col gap-1.5">
                        <For each=move || categories.get() key=|category| (category.id, category.name.clone()) let:category>
                            {
                                let id = category.id;
                                view! {
                                    <label class="flex items-center gap-2 text-sm">
                                        <input type="checkbox" prop:checked=move || checked.with(|checked| checked.contains(&id))
                                            on:change=move |event| {
                                                let mut next = current.get_untracked();
                                                toggle_membership(&mut next, id, event_target_checked(&event));
                                                save(Patch::Categories(next.primary_category_id, next.additional_category_ids));
                                            } />
                                        <span>{category.name}</span>
                                    </label>
                                }
                            }
                        </For>
                    </div>
                </Disclosure>
            })}
            <SaveStatus state=entry.state editing />
        </div>
    }
}

/// One changed field of a product.
#[derive(Clone)]
enum Patch {
    Name(String),
    Continuum(Option<Continuum>),
    Description(Option<String>),
    Categories(Option<Uuid>, Vec<Uuid>),
}

impl Patch {
    fn field(&self) -> &'static str {
        match self {
            Self::Name(_) => "name",
            Self::Continuum(_) => "continuum",
            Self::Description(_) => "description",
            Self::Categories(_, _) => "categories",
        }
    }

    fn apply(&self, product: &mut Product) {
        match self.clone() {
            Self::Name(name) => product.name = name,
            Self::Continuum(continuum) => product.continuum = continuum,
            Self::Description(description) => product.description = description,
            Self::Categories(primary, additional) => {
                product.primary_category_id = primary;
                product.additional_category_ids = additional;
            }
        }
    }
}
