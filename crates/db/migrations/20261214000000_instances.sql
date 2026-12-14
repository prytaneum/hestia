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
    last_played_at TEXT
);
