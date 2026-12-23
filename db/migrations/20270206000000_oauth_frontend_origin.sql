set local lock_timeout = '1s';
set local statement_timeout = '5s';

alter table oauth_states add column frontend_origin text;
