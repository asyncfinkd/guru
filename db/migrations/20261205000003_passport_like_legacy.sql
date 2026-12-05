-- Passport and catalog follow the legacy «Паспорт проекта» (docs/domain/01-gates-0-2.md «Project passport»).
-- Facts not in the legacy passport move to later blocks (average check → «Цель проекта и ограничения»).
alter table project_profiles
    drop column what_we_sell,
    drop column owner,
    drop column average_check,
    drop column start_date;

-- Product type («Тип продукта или услуги») and factual description; the page URL comes with the platform tree.
alter table products
    drop column url,
    add column continuum text check (continuum in
        ('pure_product', 'product_with_service', 'hybrid', 'service_with_product', 'pure_service')),
    add column description text check (char_length(description) <= 2000);
