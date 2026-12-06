-- Gate 2 «VK»: the values saved with the steps (docs/domain/01-gates-0-2.md «VK»). A step's confirmation keeps
-- what it was made for in company_service_steps.value.
create table vk_company (
    project_id       uuid primary key references projects (id) on delete cascade,
    vk_account       text check (char_length(vk_account) <= 100),
    pixel_id         text check (char_length(pixel_id) <= 40),
    catalog_use      text check (catalog_use in ('yes', 'no')),
    catalog_reason   text check (char_length(catalog_reason) <= 500),
    catalog_evidence text check (char_length(catalog_evidence) <= 4000),
    updated_at       timestamptz not null default now()
);
