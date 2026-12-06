-- Gate 2 «Юридическая защита»: a saved step may carry what it was confirmed for — the chosen jurisdictions
-- («ru,eu») of `legal_scope`, or the document URL / contract a manual confirmation applies to.
alter table company_service_steps add column value text not null default '';
