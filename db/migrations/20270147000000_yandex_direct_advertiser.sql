-- Direct advertiser of the project (docs/integrations/yandex.md «Direct advertiser»; legacy `directDiscover`):
-- the advertiser login the user named (a managed advertiser or an agency sub-client), the `Client-Login` the API
-- calls send for the bound advertiser (null = the token's own account) and the project campaigns proven by the
-- ad URLs. Kept when the same project and source is authorized again.
alter table oauth_accounts
    add column direct_advertiser    text not null default '' check (char_length(direct_advertiser) <= 100),
    add column resource_client_login text check (char_length(resource_client_login) <= 100),
    add column resource_campaigns   text[] not null default '{}' check (cardinality(resource_campaigns) <= 50);
