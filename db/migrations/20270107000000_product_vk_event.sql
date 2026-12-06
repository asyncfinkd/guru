-- Gate 2 · Продукт/Услуга «События VK Рекламы»: the saved «Событие VK» (docs/domain/01-gates-0-2.md
-- «Gate 2 · Product services»).
alter table product_services add column event text check (char_length(event) <= 200);

-- «События VK Рекламы» keeps its marks and result like the other product services.
alter table product_service_steps drop constraint product_service_steps_service_id_check;
alter table product_service_steps add constraint product_service_steps_service_id_check
    check (service_id in ('product-landing', 'product-vk', 'product-lead'));
alter table product_services drop constraint product_services_service_id_check;
alter table product_services add constraint product_services_service_id_check
    check (service_id in ('product-landing', 'product-vk', 'product-lead'));
