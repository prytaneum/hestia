CREATE TABLE servers (
    id               BLOB PRIMARY KEY NOT NULL,
    name             TEXT NOT NULL,
    software         TEXT NOT NULL,
    software_version TEXT,
    game_version     TEXT NOT NULL,
    ports            TEXT NOT NULL,
    memory_max       INTEGER NOT NULL,
    jvm_args         TEXT NOT NULL,
    should_run       INTEGER NOT NULL DEFAULT 0,
    pack             TEXT,
    created_at       TEXT NOT NULL
);

CREATE UNIQUE INDEX servers_name ON servers (name COLLATE NOCASE);
