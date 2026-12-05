-- Gate 1 «Структура сайта — аудит»: uploaded images (docs/domain/01-gates-0-2.md «Image upload»).
-- The image field keeps `/api/projects/<project>/site-images/<id>#<file name>`.
create table site_images (
    id         uuid primary key,
    project_id uuid not null references projects (id) on delete cascade,
    name       text not null default '' check (char_length(name) <= 200),
    mime       text not null check (mime in ('image/png', 'image/jpeg', 'image/webp', 'image/gif')),
    bytes      bytea not null check (octet_length(bytes) <= 921600),
    created_at timestamptz not null default now()
);
create index site_images_project_idx on site_images (project_id);
