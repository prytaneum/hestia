CREATE TABLE servers (
    id           BLOB PRIMARY KEY NOT NULL,
    name         TEXT NOT NULL,
    software     TEXT NOT NULL,
    game_version TEXT NOT NULL,
    created_at   TEXT NOT NULL
);

CREATE UNIQUE INDEX servers_name ON servers (name COLLATE NOCASE);
