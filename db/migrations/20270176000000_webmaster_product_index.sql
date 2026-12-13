set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table webmaster_checks add constraint webmaster_check_kind
    check (kind in ('api', 'pages', 'product_index')) not valid;

-- The replacement retains both existing check kinds.
-- squawk-ignore ban-drop-constraint
alter table webmaster_checks drop constraint webmaster_checks_kind_check;
