-- Gate 2 result steps («Приём заявок · Подтвердите получение заявки»: «Заявка получена» / «Не получена»):
-- a saved step is either done or failed (`guru_domain::traffic_services::StepResult`).
alter table company_service_steps
    add column result text not null default 'done' check (result in ('done', 'failed'));
