-- Gate 2 «Яндекс Метрика · Компания»: the main conversion goal of the company, picked from the goals of the counter
-- bound in the passport, and whether it works («Работает» / «Не работает»). The passport goal rows (Целевые визиты,
-- Достижения, Конверсия) read it once it works for the bound counter (docs/domain/01-gates-0-2.md «Главная цель»).
alter table metrika_company
    add column primary_goal_id      text check (primary_goal_id ~ '^[0-9]{1,20}$'),
    add column primary_goal_name    text check (char_length(primary_goal_name) <= 240),
    add column primary_goal_counter text check (primary_goal_counter ~ '^[0-9]{1,20}$'),
    add column primary_goal_state   text check (primary_goal_state in ('works', 'not_works'));

-- The Metrika goal a slice was read with ('' = none): goal metrics count only for the current goal.
alter table passport_metric_facts
    add column goal_id text not null default '' check (goal_id = '' or goal_id ~ '^[0-9]{1,20}$');
