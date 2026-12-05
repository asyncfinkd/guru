-- Gate 0 product block → «Описание продукта/услуги» (docs/domain/01-gates-0-2.md).
-- No row = nothing saved: the editor shows the synthesis from the product analysis.
create table product_description (
    product_id         uuid primary key references products (id) on delete cascade,
    project_id         uuid not null references projects (id) on delete cascade,
    -- The product's own draft; null = none (shows the approved text, else the synthesis). '' = cleared.
    draft              text check (char_length(draft) <= 2000),
    approved           text check (char_length(approved) <= 2000),
    -- Signature of the sources at approval («Источники обновились»).
    approved_signature text check (char_length(approved_signature) <= 64),
    version            bigint not null default 1,
    updated_at         timestamptz not null default now()
);
create index product_description_project_idx on product_description (project_id);
