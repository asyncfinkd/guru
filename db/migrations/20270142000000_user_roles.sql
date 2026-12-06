-- Account roles: an `admin` sees and edits every project; a `user` only the projects of their own organizations.
alter table users
    add column role text not null default 'user' check (role in ('admin', 'user'));
