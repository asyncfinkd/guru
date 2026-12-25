//! One article as a page with inline fields, its settings and its products.
//! Port of `blog-article.tsx`.

use guru_contracts::{
    BlogArticle, BlogArticleField, BlogBlock, BlogBlockField, BlogBlockKind, BlogEdit, BlogFaqPart,
    BlogMoveDirection, BlogProduct, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::blog::{Blog, tb};
use super::blog_model::{Rows, publication_day};
use super::blog_parts::{BlogImage, BodyView, Editor, InlineField, SettingInput};
use super::message::kept;
use super::plan::SMALL;
use crate::features::starting_point::company::ta;
use crate::forms::blur::on_leave;

const ADD: [BlogBlockKind; 4] = [
    BlogBlockKind::Paragraph,
    BlogBlockKind::H2,
    BlogBlockKind::H3,
    BlogBlockKind::Image,
];
const SETTINGS: [BlogArticleField; 9] = [
    BlogArticleField::SeoTitle,
    BlogArticleField::SeoDescription,
    BlogArticleField::PublicUrl,
    BlogArticleField::CoverUrl,
    BlogArticleField::CoverAlt,
    BlogArticleField::CoverRatio,
    BlogArticleField::CtaUrl,
    BlogArticleField::UpdatedDate,
    BlogArticleField::AuthorSocialUrl,
];

/// «Удалить раздел» and the other buttons below or above a row.
fn small(class: &str) -> String {
    format!("{SMALL} {class}")
}

/// A text field of the article; an empty one is absent.
fn text(article: Memo<BlogArticle>, field: BlogArticleField) -> Signal<String> {
    Signal::derive(move || {
        article.with(|article| {
            article
                .fields
                .get(field.as_str())
                .cloned()
                .unwrap_or_default()
        })
    })
}

fn save(editor: Editor, field: BlogArticleField) -> impl Fn(String) + Copy + Send + Sync + 'static {
    move |value| editor.edit(BlogEdit::Field { field, value })
}

#[component]
fn Field(
    editor: Editor,
    article: Memo<BlogArticle>,
    of: BlogArticleField,
    #[prop(default = 1)] rows: u32,
    #[prop(optional, into)] display: Option<Signal<String>>,
) -> impl IntoView {
    let value = text(article, of);
    let display = display.unwrap_or(value);
    view! {
        <InlineField editor label=tb(&format!("field.{}", of.as_str())) value display rows
            on_save=save(editor, of) />
    }
}

#[component]
pub(super) fn ArticleEditor(
    blog: Blog,
    article: Memo<BlogArticle>,
    products: Memo<Vec<BlogProduct>>,
) -> impl IntoView {
    let id = article.with_untracked(|article| article.id);
    let preview = RwSignal::new(false);
    let mobile = RwSignal::new(false);
    let editor = Editor {
        blog,
        article: id,
        preview,
    };
    let toggle = |of: RwSignal<bool>, on: bool, key: &str| {
        view! {
            <button type="button" class=SMALL aria-pressed=move || (of.get() == on).to_string()
                on:click=move |_| of.set(on)>{tb(key)}</button>
        }
    };
    let title = text(article, BlogArticleField::Title);
    let heading = move || match title.get() {
        title if title.is_empty() => tb("newArticle"),
        title => title,
    };
    let link = |read: fn(&BlogArticle) -> &Option<String>, key: &'static str| {
        let href = Memo::new(move |_| {
            article.with(|article| read(article).clone().filter(|href| !href.is_empty()))
        });
        move || {
            href.get().map(|href| view! {
                <a href=href target="_blank" rel="noopener noreferrer" class="text-xs underline">{tb(key)}</a>
            })
        }
    };
    let has_products = Memo::new(move |_| products.with(|products| !products.is_empty()));
    let linked = move || {
        if !has_products.get() {
            return view! { <p class="text-ink-muted">{tb("noProducts")}</p> }.into_any();
        }
        view! {
            <div class="flex flex-wrap gap-3">
                <For each=move || products.get() key=|product| (product.id, product.name.clone()) let:product>
                    <Linked editor article product />
                </For>
            </div>
        }
        .into_any()
    };
    let page_width = move || {
        format!(
            "mx-auto w-full {}",
            if mobile.get() { "max-w-[390px]" } else { "" }
        )
    };
    view! {
        <article class="flex flex-col gap-3 rounded-lg border border-line p-4"
            data-blog-article=id.to_string() id=format!("blog-article-{id}")>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <strong>{heading}</strong>
                <div class="flex flex-wrap gap-1">
                    {toggle(preview, false, "mode.edit")}
                    {toggle(preview, true, "mode.preview")}
                    {toggle(mobile, false, "device.desktop")}
                    {toggle(mobile, true, "device.mobile")}
                </div>
            </div>
            <p class="text-xs text-ink-muted">{tb("note")}</p>
            <div class=page_width>
                <div class="flex flex-col gap-5 rounded-lg border border-line bg-surface p-5">
                    <Head editor article />
                    <div><Field editor article of=BlogArticleField::Introduction rows=3 /></div>
                    <Toc editor article />
                    <Body editor article />
                    <Faq editor article />
                    <aside class="flex flex-col gap-1 rounded-lg bg-canvas p-3">
                        <Field editor article of=BlogArticleField::AuthorName />
                        <Field editor article of=BlogArticleField::AuthorRole />
                        <Field editor article of=BlogArticleField::AuthorCredentials />
                        {link(|article| &article.social_href, "social")}
                    </aside>
                    <section class="flex flex-col gap-2 rounded-lg border border-line p-3">
                        <Field editor article of=BlogArticleField::CtaText />
                        {link(|article| &article.cta_href, "ctaGo")}
                    </section>
                </div>
            </div>
            <Settings editor article />
            <div class="flex flex-wrap gap-1">
                <button type="button" class=SMALL on:click=move |_| editor.edit(BlogEdit::AddToc)>{tb("addToc")}</button>
                <button type="button" class=SMALL on:click=move |_| editor.edit(BlogEdit::AddFaq)>{tb("addFaq")}</button>
            </div>
            <section class="flex flex-col gap-2">
                <strong>{tb("links")}</strong>
                {linked}
            </section>
        </article>
    }
}

/// The path, the title with its data and the cover.
#[component]
fn Head(editor: Editor, article: Memo<BlogArticle>) -> impl IntoView {
    use BlogArticleField as F;
    let date = text(article, F::PublicationDate);
    // A text that names no real day is shown as it is.
    let day = Signal::derive(move || {
        let day = article.with(|article| article.publication_day);
        day.map_or_else(|| date.get(), publication_day)
    });
    let minutes = text(article, F::ReadingMinutes);
    let minutes =
        Signal::derive(move || ta("implementation.blog.minutes", &[("n", &minutes.get())]));
    let ratio = Signal::derive(move || article.with(|article| article.ratio.clone()));
    view! {
        <nav aria-label=tb("crumbs") class="text-xs text-ink-muted">
            <Field editor article of=F::Breadcrumbs />
        </nav>
        <header class="flex flex-col gap-2">
            <h1 class="text-2xl font-semibold"><Field editor article of=F::Title rows=2 /></h1>
            <p class="text-ink-muted"><Field editor article of=F::Summary rows=2 /></p>
            <div class="flex flex-wrap gap-3 text-xs text-ink-muted">
                <span><Field editor article of=F::AuthorName /></span>
                <time><Field editor article of=F::PublicationDate display=day /></time>
                <span><Field editor article of=F::ReadingMinutes display=minutes /></span>
            </div>
        </header>
        <BlogImage editor ratio src=text(article, F::CoverUrl) alt=text(article, F::CoverAlt)
            caption=text(article, F::CoverCaption)
            picked=|value| BlogEdit::Field { field: F::CoverUrl, value }
            on_caption=save(editor, F::CoverCaption) />
    }
}

/// The rows of a list with their lasting numbers.
fn rows(texts: impl Fn() -> Vec<String> + Send + Sync + 'static) -> Memo<Rows> {
    Memo::new(move |previous: Option<&Rows>| match previous {
        Some(rows) => rows.next(&texts()),
        None => Rows::default().next(&texts()),
    })
}

/// The place and the value of row `id`, kept while the row is being removed.
fn row<T: Clone + PartialEq + Send + Sync + 'static>(
    rows: Memo<Rows>,
    id: u32,
    read: impl Fn(usize) -> Option<T> + Send + Sync + 'static,
) -> Memo<(usize, T)> {
    kept(move || {
        let at = rows.with(|rows| rows.position(id))?;
        read(at).map(|value| (at, value))
    })
}

#[component]
fn Toc(editor: Editor, article: Memo<BlogArticle>) -> impl IntoView {
    let toc = rows(move || article.with(|article| article.toc.clone()));
    let only = Memo::new(move |_| article.with(|article| article.toc.len() <= 1));
    let entry = move |id: u32| {
        let entry = row(toc, id, move |at| {
            article.with(|article| article.toc.get(at).cloned())
        });
        let index = move || entry.with_untracked(|(at, _)| *at as u64);
        let on_save = move |value| {
            editor.edit(BlogEdit::Toc {
                index: index(),
                value,
            });
        };
        let remove = move |_| editor.edit(BlogEdit::RemoveToc { index: index() });
        view! {
            <li>
                <InlineField editor label=tb("toc") on_save
                    value=Signal::derive(move || entry.with(|(_, value)| value.clone())) />
                {move || (!editor.preview.get()).then(|| view! {
                    <button type="button" class=small("mt-1") disabled=move || only.get()
                        on:click=remove>{tb("removeToc")}</button>
                })}
            </li>
        }
    };
    view! {
        <nav aria-label=tb("tocNav")>
            <ol class="flex list-decimal flex-col gap-1 pl-5">
                <For each=move || toc.with(Rows::ids) key=|id| *id children=entry />
            </ol>
        </nav>
    }
}

#[component]
fn Faq(editor: Editor, article: Memo<BlogArticle>) -> impl IntoView {
    let faq = rows(move || {
        article.with(|article| {
            let items = article.faq.iter();
            items
                .map(|item| format!("{:?}", (&item.question, &item.answer)))
                .collect()
        })
    });
    let only = Memo::new(move |_| article.with(|article| article.faq.len() <= 1));
    let entry = move |id: u32| {
        let entry = row(faq, id, move |at| {
            article.with(|article| article.faq.get(at).cloned())
        });
        let index = move || entry.with_untracked(|(at, _)| *at as u64);
        let on_save = move |part: BlogFaqPart| {
            move |value: String| {
                editor.edit(BlogEdit::Faq {
                    index: index(),
                    part,
                    value,
                });
            }
        };
        let remove = move |_| editor.edit(BlogEdit::RemoveFaq { index: index() });
        view! {
            <Disclosure preference=format!("blog-check:{id}") class_name="rounded-lg border border-line px-3 py-2">
                <summary class="cursor-pointer font-medium">
                    <InlineField editor label=tb("faq.question") on_save=on_save(BlogFaqPart::Question)
                        value=Signal::derive(move || entry.with(|(_, item)| item.question.clone())) />
                </summary>
                <div class="pt-2">
                    <InlineField editor label=tb("faq.answer") rows=2 on_save=on_save(BlogFaqPart::Answer)
                        value=Signal::derive(move || entry.with(|(_, item)| item.answer.clone())) />
                </div>
                {move || (!editor.preview.get()).then(|| view! {
                    <button type="button" class=small("mt-2") disabled=move || only.get()
                        on:click=remove>{tb("faq.remove")}</button>
                })}
            </Disclosure>
        }
    };
    view! {
        <section class="flex flex-col gap-2">
            <For each=move || faq.with(Rows::ids) key=|id| *id children=entry />
        </section>
    }
}

/// The saved text and the visual blocks below it.
#[component]
fn Body(editor: Editor, article: Memo<BlogArticle>) -> impl IntoView {
    let nodes = Memo::new(move |_| article.with(|article| article.body.clone()));
    let blocks = Memo::new(move |_| {
        article.with(|article| {
            article
                .blocks
                .iter()
                .map(|block| block.id)
                .collect::<Vec<_>>()
        })
    });
    let add = move || {
        let buttons = ADD.map(|kind| {
            view! {
                <button type="button" class=SMALL on:click=move |_| editor.edit(BlogEdit::AddBlock { kind })>
                    {tb(&format!("addBlock.{}", kind.as_str()))}
                </button>
            }
        });
        let buttons = buttons.into_iter().collect_view();
        (!editor.preview.get()).then(|| view! { <div class="flex flex-wrap gap-1">{buttons}</div> })
    };
    view! {
        <div class="flex flex-col gap-3">
            <BodyView nodes />
            <For each=move || blocks.get() key=|id| *id let:id>
                <Block editor blocks block=kept(move || {
                    article.with(|article| article.blocks.iter().find(|block| block.id == id).cloned())
                }) />
            </For>
            {add}
        </div>
    }
}

#[component]
fn Block(editor: Editor, blocks: Memo<Vec<Uuid>>, block: Memo<BlogBlock>) -> impl IntoView {
    let (id, kind) = block.with_untracked(|block| (block.id, block.kind));
    let first = Memo::new(move |_| blocks.with(|blocks| blocks.first() == Some(&id)));
    let last = Memo::new(move |_| blocks.with(|blocks| blocks.last() == Some(&id)));
    let shift = move |direction: BlogMoveDirection| {
        editor.edit(BlogEdit::MoveBlock {
            block: id,
            direction,
        });
    };
    let part = move |read: fn(&BlogBlock) -> &String| {
        Signal::derive(move || block.with(|block| read(block).clone()))
    };
    let actions = move || {
        (!editor.preview.get()).then(|| view! {
            <div class="flex gap-1">
                <button type="button" class=SMALL disabled=move || first.get() aria-label=tb("block.up")
                    on:click=move |_| shift(BlogMoveDirection::Up)>"↑"</button>
                <button type="button" class=SMALL disabled=move || last.get() aria-label=tb("block.down")
                    on:click=move |_| shift(BlogMoveDirection::Down)>"↓"</button>
                <button type="button" class=SMALL
                    on:click=move |_| editor.edit(BlogEdit::RemoveBlock { block: id })>{tb("block.remove")}</button>
            </div>
        })
    };
    let content = if kind == BlogBlockKind::Image {
        view! {
            <BlogImage editor src=part(|block| &block.src) alt=part(|block| &block.alt)
                caption=part(|block| &block.caption)
                picked=move |value| BlogEdit::Block { block: id, field: BlogBlockField::Src, value }
                on_caption=move |value| editor.block(id, BlogBlockField::Caption, value) />
        }
        .into_any()
    } else {
        let (class, label) = match kind {
            BlogBlockKind::H2 => ("text-xl font-semibold", "block.heading"),
            BlogBlockKind::H3 => ("text-lg font-semibold", "block.heading"),
            _ => ("", "block.paragraph"),
        };
        view! {
            <div class=class>
                <InlineField editor label=tb(label) value=part(|block| &block.text)
                    on_save=move |value| editor.block(id, BlogBlockField::Text, value) />
            </div>
        }
        .into_any()
    };
    view! { <section class="flex flex-col gap-2">{actions}{content}</section> }
}

/// A product of the catalog. Its tick changes with the saved article.
#[component]
fn Linked(editor: Editor, article: Memo<BlogArticle>, product: BlogProduct) -> impl IntoView {
    let id = product.id;
    let linked = Memo::new(move |_| article.with(|article| article.products.contains(&id)));
    let change = move |event: web_sys::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let next = input.checked();
        input.set_checked(linked.get_untracked());
        editor.edit(BlogEdit::Product {
            product: id,
            linked: next,
        });
    };
    view! {
        <label class="flex items-center gap-1.5">
            <input type="checkbox" prop:checked=move || linked.get() on:change=change />
            <span>{product.name}</span>
        </label>
    }
}

/// «SEO, изображения и настройки».
#[component]
fn Settings(editor: Editor, article: Memo<BlogArticle>) -> impl IntoView {
    let settings = SETTINGS.map(|field| {
        view! {
            <SettingInput label=tb(&format!("meta.{}", field.as_str())) value=text(article, field)
                on_save=save(editor, field) />
        }
    });
    let photos = Memo::new(move |_| {
        article.with(|article| {
            let blocks = article.blocks.iter().enumerate();
            blocks
                .filter(|(_, block)| block.kind == BlogBlockKind::Image)
                .map(|(at, block)| (block.id, at + 1))
                .collect::<Vec<_>>()
        })
    });
    let photo = move |id: Uuid| {
        let block = kept(move || {
            article.with(|article| article.blocks.iter().find(|block| block.id == id).cloned())
        });
        let number = kept(move || {
            photos.with(|photos| photos.iter().find(|(of, _)| *of == id).map(|(_, n)| *n))
        });
        let legend = move || {
            ta(
                "implementation.blog.meta.photo",
                &[("n", &number.get().to_string())],
            )
        };
        view! {
            <fieldset class="flex flex-col gap-2 rounded-lg border border-line p-2">
                <legend class="px-1 text-xs">{legend}</legend>
                <SettingInput label=tb("meta.url") value=Signal::derive(move || block.with(|block| block.src.clone()))
                    on_save=move |value| editor.block(id, BlogBlockField::Src, value) />
                <SettingInput label=tb("meta.alt") value=Signal::derive(move || block.with(|block| block.alt.clone()))
                    on_save=move |value| editor.block(id, BlogBlockField::Alt, value) />
            </fieldset>
        }
    };
    let photo_ids = Memo::new(move |_| {
        photos.with(|photos| photos.iter().map(|(id, _)| *id).collect::<Vec<_>>())
    });
    let body = text(article, BlogArticleField::Body);
    let body = Memo::new(move |_| body.get());
    let main = move || {
        let saved = body.get();
        let default = saved.clone();
        let leave = move |event| {
            let saved = saved.clone();
            on_leave(&event, move |typed| {
                if typed != saved {
                    save(editor, BlogArticleField::Body)(typed);
                }
            });
        };
        view! {
            <textarea rows="6" prop:defaultValue=default on:blur=leave
                class="rounded-lg border border-line bg-surface px-2 py-1.5 text-sm text-ink"></textarea>
        }
    };
    view! {
        <Disclosure preference="blog-article:Settings" class_name="rounded-lg border border-line">
            <summary class="cursor-pointer px-3 py-2 font-medium">{tb("meta.summary")}</summary>
            <div class="grid gap-3 border-t border-line p-3 sm:grid-cols-2">
                {settings.into_iter().collect_view()}
                <For each=move || photo_ids.get() key=|id| *id children=photo />
                <label class="flex flex-col gap-1 text-xs text-ink-muted sm:col-span-2">
                    <span>{tb("meta.body")}</span>
                    {main}
                </label>
            </div>
        </Disclosure>
    }
}
