-- Gate 2 «Яндекс Метрика · Компания»: «Результат проверки счётчика», set by step 1.4 and cleared with a new counter
-- ID (docs/domain/01-gates-0-2.md «Яндекс Метрика · Компания»).
alter table metrika_company
    add column counter_check text check (counter_check in ('found', 'not_found'));
