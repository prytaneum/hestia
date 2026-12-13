CREATE TABLE minecraft_accounts (
    id            BLOB PRIMARY KEY NOT NULL,
    name          TEXT NOT NULL,
    access_token  TEXT NOT NULL,
    refresh_token TEXT NOT NULL,
    expires_at    TEXT NOT NULL,
    active        INTEGER NOT NULL DEFAULT 0
);

CREATE UNIQUE INDEX minecraft_accounts_one_active
    ON minecraft_accounts (active) WHERE active = 1;

CREATE TABLE xbox_devices (
    key_id      BLOB PRIMARY KEY NOT NULL,
    private_key TEXT NOT NULL,
    token       TEXT NOT NULL,
    not_after   TEXT NOT NULL
);
