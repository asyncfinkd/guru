-- Gate 3 «Реализация» · «Визуализация идей контент-плана · Компания» (docs/domain/02-gates-3-5.md «Визуализация идей
-- контент-плана · Компания»).

-- The calendar day of a «Блог · Компания» article chosen in «Недельный календарь идей» (legacy
-- `promotionScheduledDate`). No row = the article follows its «Дата публикации»; a row with a null day = moved to the
-- idea bank.
create table content_plan_article_dates (
    article_id     uuid primary key references blog_articles (id) on delete cascade,
    project_id     uuid not null references projects (id) on delete cascade,
    scheduled_date date
);
create index content_plan_article_dates_project on content_plan_article_dates (project_id);
