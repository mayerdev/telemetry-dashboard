create table public.users (
    id         UUID primary key      default gen_random_uuid(),
    username   VARCHAR(255) not null unique,
    password   VARCHAR(255) not null,
    active     BOOLEAN      not null default true,
    created_at TIMESTAMP    not null default now(),
    updated_at TIMESTAMP    not null default now()
);

SELECT diesel_manage_updated_at('users');