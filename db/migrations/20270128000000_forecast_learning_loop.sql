-- Gate 5 «Стратегия и прогнозирование» · Продукт/Услуга «Цикл обучения» (docs/domain/02-gates-3-5.md «Цикл обучения ·
-- Продукт/Услуга (live 2.3.526)»; legacy `gate8Forecast.learningLoop`). A lock is the forecast fixed before launch:
-- it is never updated (the db module has no update), `content_hash` is the domain's hash of what it promises, and
-- the same promise is refused twice. The journal and the closed cycles only grow; a lock has at most one review.
create table forecast_learning_locks (
    id           uuid primary key,
    project_id   uuid not null references projects (id) on delete cascade,
    product_id   uuid not null references products (id) on delete cascade,
    content_hash text not null check (content_hash ~ '^[0-9a-f]{8}$'),
    period_start date not null,
    period_end   date not null,
    lock         jsonb not null,
    locked_at    timestamptz not null default now(),
    unique (product_id, content_hash)
);
create index forecast_learning_locks_project on forecast_learning_locks (project_id, product_id, locked_at);

create table forecast_learning_journal (
    id         uuid primary key,
    lock_id    uuid not null references forecast_learning_locks (id) on delete cascade,
    entry      jsonb not null,
    created_at timestamptz not null default now()
);
create index forecast_learning_journal_lock on forecast_learning_journal (lock_id, created_at, id);

create table forecast_learning_reviews (
    lock_id   uuid primary key references forecast_learning_locks (id) on delete cascade,
    changed   text not null default '' check (char_length(changed) <= 2000),
    review    jsonb not null,
    closed_at timestamptz not null default now()
);
