CREATE TABLE servers (
    id               BLOB PRIMARY KEY NOT NULL,
    name             TEXT NOT NULL,
    software         TEXT NOT NULL,
    software_version TEXT,
    game_version     TEXT NOT NULL,
    ports            TEXT NOT NULL,
    memory_max       INTEGER NOT NULL,
    jvm_args         TEXT NOT NULL,
    java             INTEGER,
    restart_on_crash INTEGER NOT NULL,
    icon             TEXT,
    icon_image       BLOB,
    should_run       INTEGER NOT NULL DEFAULT 0,
    pack             TEXT,
    created_at       TEXT NOT NULL
);

CREATE UNIQUE INDEX servers_name ON servers (name COLLATE NOCASE);

CREATE TABLE server_sources (
    owner_id BLOB NOT NULL REFERENCES servers (id) ON DELETE CASCADE,
    file_key TEXT NOT NULL,
    provider TEXT NOT NULL,
    PRIMARY KEY (owner_id, file_key)
);

CREATE TABLE tasks (
    id         BLOB PRIMARY KEY NOT NULL,
    server_id  BLOB NOT NULL REFERENCES servers (id) ON DELETE CASCADE,
    action     TEXT NOT NULL,
    schedule   TEXT NOT NULL,
    enabled    INTEGER NOT NULL,
    next_at    TEXT,
    last_at    TEXT,
    last_error TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX tasks_server ON tasks (server_id);

CREATE TABLE backups (
    id         BLOB PRIMARY KEY NOT NULL,
    server_id  BLOB NOT NULL,
    task_id    BLOB,
    kind       TEXT NOT NULL,
    server     TEXT NOT NULL,
    pack       TEXT,
    size       INTEGER,
    error      TEXT,
    contents   TEXT NOT NULL,
    skipped    TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX backups_server ON backups (server_id);
