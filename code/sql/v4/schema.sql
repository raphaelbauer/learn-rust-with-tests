-- The table of our poker league. Safe to run more than once.

CREATE TABLE IF NOT EXISTS players (
    name TEXT    PRIMARY KEY,
    wins INTEGER NOT NULL CHECK (wins >= 0)
);
