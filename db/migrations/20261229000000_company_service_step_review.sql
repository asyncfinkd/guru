-- Gate 2 review steps («Яндекс Директ · кабинет»: «Готово» / «Требует проверки» / «Проблема»): a saved step may also
-- be `review` (`guru_domain::traffic_services::StepResult::Review`).
alter table company_service_steps drop constraint company_service_steps_result_check;
alter table company_service_steps add constraint company_service_steps_result_check
    check (result in ('done', 'failed', 'review'));
