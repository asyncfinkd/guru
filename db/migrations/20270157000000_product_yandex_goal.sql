-- Gate 2 «Яндекс · Продукт/Услуга» step 2 (issue #4): the product's own Metrika goal, picked from the active goals of
-- the counter bound in the passport, independent of the company «Главная цель». The name is stored as Metrika returned
-- it; the counter tells which counter the goal belongs to.
alter table product_yandex
    add column goal_id      text check (goal_id ~ '^[0-9]{1,20}$'),
    add column goal_name    text check (char_length(goal_name) <= 240),
    add column goal_counter text check (goal_counter ~ '^[0-9]{1,20}$');
