//! «Блог · Компания»: the articles of the content plan. Port of
//! `company-blog.tsx`.

use guru_api_client::ApiError;
use guru_contracts::{BlogEdit, CompanyBlog, Uuid};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::prelude::*;

use super::blog_article::ArticleEditor;
use super::message::kept;
use super::plan::SMALL;
use crate::features::starting_point::company::{StatusPill, error_message, ta};
use crate::features::traffic::save::{Prepared, Save};
use crate::i18n::t;
use crate::queries::use_api_queries;

pub(super) fn tb(key: &str) -> String {
    t(&format!("implementation.blog.{key}"))
}

/// «+ Добавить статью» and the edits of all articles. Every answer replaces the
/// whole block.
#[derive(Clone, Copy)]
pub(super) struct Blog {
    pub project: Uuid,
    add: Save,
    edit: Save,
}

impl Blog {
    fn new(project: Uuid) -> Self {
        Self {
            project,
            add: Save::new(project),
            edit: Save::new(project),
        }
    }

    fn error(self) -> Option<ApiError> {
        self.add.error.get().or_else(|| self.edit.error.get())
    }

    fn add(self) {
        let project = self.project;
        self.add.send(
            async move |api| api.add_blog_article(project).await,
            |queries, key, saved| queries.blog_saved(key, saved),
            || {},
        );
    }

    pub fn edit(self, article: Uuid, edit: BlogEdit) {
        if let Some(ready) = self.prepare() {
            self.edit_later(ready, article, edit);
        }
    }

    /// An upload can end after the page has gone; its edit is prepared before.
    pub fn prepare(self) -> Option<Prepared> {
        self.edit.prepare()
    }

    pub fn edit_later(self, ready: Prepared, article: Uuid, edit: BlogEdit) {
        let project = self.project;
        ready.send(
            async move |api| api.edit_blog_article(project, article, &edit).await,
            |queries, key, saved| queries.blog_saved(key, saved),
            || {},
        );
    }
}

#[component]
pub fn CompanyBlogBlock(project: Uuid) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let query = queries
        .company_blog
        .observe(move || cache.project_key(Some(project)));
    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.error());
    let loaded = Memo::new(move |_| data.with(Option::is_some));
    let blog = Blog::new(project);
    let shown = move |render: fn(Blog, Memo<CompanyBlog>) -> AnyView| {
        move || loaded.get().then(|| render(blog, kept(move || data.get())))
    };
    view! {
        <Disclosure id="g4-company-blog" open=true class_name="rounded-xl border border-line bg-surface">
            <summary class="flex cursor-pointer flex-wrap items-center gap-2 px-5 py-4">
                <span class="flex flex-col">
                    <span class="text-sm font-medium">{tb("title")}</span>
                    {shown(|_, data| view! {
                        <span class="text-xs text-ink-muted">{move || progress(data.with(|data| data.count))}</span>
                    }.into_any())}
                </span>
                {shown(|_, data| view! {
                    <span class="ml-auto">
                        <StatusPill status=Signal::derive(move || data.with(|data| data.status)) />
                    </span>
                }.into_any())}
            </summary>
            <div class="flex flex-col gap-4 border-t border-line px-5 py-4 text-sm">
                {move || (!loaded.get() && failure.with(Option::is_none)).then(|| view! { <Skeleton class_name="h-24" /> })}
                {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
                {shown(|blog, data| view! { <Articles blog data /> }.into_any())}
            </div>
        </Disclosure>
    }
    .into_any()
}

fn progress(count: u32) -> String {
    ta("implementation.blog.progress", &[("n", &count.to_string())])
}

#[component]
fn Articles(blog: Blog, data: Memo<CompanyBlog>) -> impl IntoView {
    let articles = Memo::new(move |_| {
        data.with(|data| {
            data.articles
                .iter()
                .map(|article| article.id)
                .collect::<Vec<_>>()
        })
    });
    let products = Memo::new(move |_| data.with(|data| data.products.clone()));
    let empty = Memo::new(move |_| articles.with(Vec::is_empty));
    view! {
        <section class="flex flex-col gap-4">
            <div class="flex flex-wrap items-start justify-between gap-3">
                <div class="flex flex-col">
                    <strong>{tb("panelTitle")}</strong>
                    <span class="text-xs text-ink-muted">{tb("panelHint")}</span>
                </div>
                <button type="button" class=SMALL disabled=move || blog.add.pending.get()
                    on:click=move |_| blog.add()>{tb("add")}</button>
            </div>
            {move || blog.error().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <div class="flex flex-col gap-6">
                <For each=move || articles.get() key=|id| *id let:id>
                    <ArticleEditor blog products article=kept(move || {
                        data.with(|data| data.articles.iter().find(|article| article.id == id).cloned())
                    }) />
                </For>
                {move || empty.get().then(|| view! { <p class="text-ink-muted">{tb("empty")}</p> })}
            </div>
        </section>
    }
}
