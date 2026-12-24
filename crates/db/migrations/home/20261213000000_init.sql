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

CREATE TABLE settings (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);

CREATE TABLE java_runtimes (
    id       BLOB PRIMARY KEY NOT NULL,
    path     TEXT NOT NULL UNIQUE,
    major    INTEGER NOT NULL,
    version  TEXT NOT NULL,
    vendor   TEXT NOT NULL,
    arch     TEXT NOT NULL,
    added_at TEXT NOT NULL
);

CREATE TABLE instances (
    id             BLOB PRIMARY KEY NOT NULL,
    name           TEXT NOT NULL,
    game_version   TEXT NOT NULL,
    loader         TEXT NOT NULL,
    loader_version TEXT,
    java_runtime   TEXT,
    memory_max     INTEGER,
    jvm_args       TEXT,
    width          INTEGER,
    height         INTEGER,
    created_at     TEXT NOT NULL,
    last_played_at TEXT,
    icon           TEXT
);

CREATE TABLE instance_packs (
    instance_id BLOB PRIMARY KEY NOT NULL REFERENCES instances (id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    version     TEXT NOT NULL,
    provider    TEXT,
    project_id  TEXT,
    version_id  TEXT,
    icon_url    TEXT,
    url         TEXT,
    files       TEXT NOT NULL,
    blocked     TEXT NOT NULL
);

CREATE TABLE instance_sources (
    owner_id BLOB NOT NULL REFERENCES instances (id) ON DELETE CASCADE,
    file_key TEXT NOT NULL,
    provider TEXT NOT NULL,
    PRIMARY KEY (owner_id, file_key)
);

CREATE TABLE synced_files (
    kind    TEXT PRIMARY KEY NOT NULL,
    entries TEXT NOT NULL
);

CREATE TABLE instance_sync (
    instance_id BLOB NOT NULL REFERENCES instances (id) ON DELETE CASCADE,
    kind        TEXT NOT NULL,
    excluded    INTEGER NOT NULL DEFAULT 0,
    agreed      TEXT,
    PRIMARY KEY (instance_id, kind)
);

CREATE TABLE minecraft_skins (
    key      TEXT PRIMARY KEY NOT NULL,
    name     TEXT NOT NULL,
    variant  TEXT NOT NULL,
    added_at TEXT NOT NULL
);

CREATE TABLE server_joins (
    instance_id BLOB NOT NULL REFERENCES instances (id) ON DELETE CASCADE,
    host        TEXT NOT NULL,
    port        INTEGER NOT NULL,
    joined_at   TEXT NOT NULL,
    PRIMARY KEY (instance_id, host, port)
);
