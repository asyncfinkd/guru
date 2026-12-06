-- Passport «Подключение источников данных» (docs/integrations/yandex.md): one Yandex OAuth grant per project and
-- source, tokens sealed with AES-256-GCM (TECH.md «Secrets at rest», AAD = account id + field), and the project
-- resource bound to it (Webmaster host, Metrika counter, Direct advertiser).
create table oauth_accounts (
    id                uuid primary key,
    project_id        uuid not null references projects (id) on delete cascade,
    source            text not null check (source in ('webmaster', 'metrika', 'direct')),
    connected_by      uuid references users (id) on delete set null,
    -- The OAuth application that issued the grant (refresh and revoke use it).
    client_id         text not null check (char_length(client_id) <= 64),
    -- The Yandex identity: the Webmaster user id, the Yandex ID uid, or the Direct ClientId.
    account_id        text not null check (char_length(account_id) <= 64),
    login             text not null default '' check (char_length(login) <= 100),
    -- Direct: CLIENT / AGENCY / SUBCLIENT and the representative role.
    role              text not null default '' check (char_length(role) <= 32),
    representative    text not null default '' check (char_length(representative) <= 32),
    scopes            text not null check (char_length(scopes) <= 1000),
    access_token      bytea not null,
    refresh_token     bytea not null,
    expires_at        timestamptz not null,
    -- `reauthorize`: Yandex refused the grant; the tokens are kept sealed but unusable.
    status            text not null default 'authorized' check (status in ('authorized', 'reauthorize')),
    resource_id       text check (char_length(resource_id) <= 512),
    resource_name     text check (char_length(resource_name) <= 240),
    resource_owner    text check (char_length(resource_owner) <= 100),
    -- The project target (https://host/) the resource was confirmed for.
    resource_target   text check (char_length(resource_target) <= 300),
    access            text check (access in ('available', 'forbidden')),
    checked_at        timestamptz,
    last_error        text check (char_length(last_error) <= 64),
    created_at        timestamptz not null default now(),
    updated_at        timestamptz not null default now(),
    unique (project_id, source)
);

-- A started authorization: the state and the browser cookie are stored as SHA-256 only; valid 10 minutes, used
-- once. The PKCE verifier is useless without the one-time code Yandex sends to the registered redirect URI.
create table oauth_states (
    state_hash    bytea primary key,
    binding_hash  bytea not null,
    project_id    uuid not null references projects (id) on delete cascade,
    user_id       uuid not null references users (id) on delete cascade,
    source        text not null check (source in ('webmaster', 'metrika', 'direct')),
    code_verifier text not null check (char_length(code_verifier) between 43 and 128),
    expires_at    timestamptz not null,
    created_at    timestamptz not null default now()
);
create index oauth_states_expires_at on oauth_states (expires_at);
