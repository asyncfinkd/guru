-- Gate 5 «Стратегия и прогнозирование» «Рекомендации Aladdin»: «Подтвердить» / «Сброс подтверждений»
-- (docs/domain/02-gates-3-5.md «Прогноз и рекомендации Aladdin · Компания»; legacy
-- `gate8Forecast.companyForecast.recommendationConfirmationsV14`). A confirmation records that the user accepted a
-- recommendation as shown (not that it was carried out); `signature` binds it to the goal, the forecast period and
-- the recommendation, so any change shows the item unconfirmed again. «Сброс подтверждений» withdraws, never deletes.
create table forecast_recommendation_confirmations (
    id                uuid primary key,
    project_id        uuid not null references projects (id) on delete cascade,
    scope             text not null check (scope = 'company' or scope ~ '^product:[0-9a-f-]{36}$'),
    signature         text not null check (char_length(signature) <= 20000),
    recommendation_id text not null check (char_length(recommendation_id) between 1 and 200),
    decision          text not null check (decision in ('check', 'change')),
    period_start      date not null,
    period_end        date not null,
    confirmed_at      timestamptz not null default now(),
    withdrawn_at      timestamptz
);
create unique index forecast_recommendation_confirmations_active
    on forecast_recommendation_confirmations (project_id, scope, md5(signature)) where withdrawn_at is null;
create index forecast_recommendation_confirmations_project
    on forecast_recommendation_confirmations (project_id, scope);
