-- «×» in «Спрос, ценность, позиционирование · Продукт/Услуга» moves a phrase to «Кандидаты из карточки» with its
-- data (docs/domain/01-gates-0-2.md): the analysis row stays, parked. A parked row does not put the phrase into the
-- list by itself; it comes back with its metrics, JTBD and rating once a source has the phrase again («Подтвердить»
-- in «Кандидаты из карточки»).
alter table product_demand_rows add column parked boolean not null default false;
