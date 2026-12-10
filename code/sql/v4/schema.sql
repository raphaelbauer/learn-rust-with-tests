-- The tables of our little library. Safe to run more than once.

CREATE TABLE IF NOT EXISTS books (
    id               BIGSERIAL PRIMARY KEY,
    title            TEXT      NOT NULL UNIQUE,
    author           TEXT      NOT NULL,
    copies_available INTEGER   NOT NULL
);
