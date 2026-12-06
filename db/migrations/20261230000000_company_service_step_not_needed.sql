-- Gate 2 «Яндекс Метрика · Компания»: an optional step may be marked «Не требуется»
-- (`guru_domain::traffic_services::StepResult::NotNeeded`).
alter table company_service_steps drop constraint company_service_steps_result_check;
alter table company_service_steps add constraint company_service_steps_result_check
    check (result in ('done', 'failed', 'review', 'not_needed'));
