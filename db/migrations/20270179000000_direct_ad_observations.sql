set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table direct_ad_links
    add column observed_at timestamptz,
    add column observed_issue text,
    add column observed_title text,
    add column observed_text text,
    add column observed_href text;
