-- Gate 3 «Реализация» · «Блог · Компания» (docs/domain/02-gates-3-5.md «Блог · Компания»): the blog articles of a
-- project (legacy `gate1BlogV304.articles`). Text fields live in blog_article_fields (key/value, absent = empty);
-- the table of contents and the FAQ are ordered lists that always keep one entry; visual blocks are rows in order;
-- product links tie an article to catalog products (their status is edited in the product scope, not ported yet).
create table blog_articles (
    id            uuid primary key,
    project_id    uuid not null references projects (id) on delete cascade,
    toc           text[] not null default array['']
                  check (cardinality(toc) >= 1 and array_position(toc, null) is null),
    faq_questions text[] not null default array['']
                  check (cardinality(faq_questions) >= 1 and array_position(faq_questions, null) is null),
    faq_answers   text[] not null default array['']
                  check (array_position(faq_answers, null) is null),
    created_at    timestamptz not null default now(),
    updated_at    timestamptz not null default now(),
    check (cardinality(faq_questions) = cardinality(faq_answers))
);
create index blog_articles_project_idx on blog_articles (project_id, created_at, id);

create table blog_article_fields (
    article_id uuid not null references blog_articles (id) on delete cascade,
    key        text not null check (key in (
                   'title', 'summary', 'introduction', 'body', 'cover_url', 'cover_alt', 'cover_caption',
                   'cover_ratio', 'author_name', 'author_role', 'author_credentials', 'author_social_url',
                   'publication_date', 'updated_date', 'reading_minutes', 'breadcrumbs', 'cta_text', 'cta_url',
                   'seo_title', 'seo_description', 'public_url')),
    value      text not null check (value <> '' and char_length(value) <= 200000),
    primary key (article_id, key)
);

create table blog_article_blocks (
    id         uuid primary key,
    article_id uuid not null references blog_articles (id) on delete cascade,
    position   integer not null,
    kind       text not null check (kind in ('paragraph', 'h2', 'h3', 'image')),
    text       text not null default '',
    src        text not null default '',
    alt        text not null default '',
    caption    text not null default '',
    unique (article_id, position)
);

create table blog_article_products (
    article_id uuid not null references blog_articles (id) on delete cascade,
    product_id uuid not null references products (id) on delete cascade,
    position   integer not null,
    status     text not null default 'not_started'
               check (status in ('not_started', 'in_progress', 'ready', 'published')),
    primary key (article_id, product_id)
);
