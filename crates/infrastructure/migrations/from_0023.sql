-- 版23の帳簿を、0024_init.sql と同じ形にする
ALTER TABLE statement_lines DROP COLUMN visibility;
ALTER TABLE statement_lines DROP COLUMN invert_sign;
DROP INDEX idx_lines_account; -- idx_lines_match で足りる
DROP INDEX idx_items_match;

CREATE TABLE sources_new (
  id          INTEGER PRIMARY KEY,
  kind        TEXT NOT NULL CHECK (kind IN ('statement','bill','receipt')),
  file_name   TEXT NOT NULL,
  path        TEXT,
  sha256      TEXT NOT NULL UNIQUE,
  year        INTEGER NOT NULL,
  account_id  INTEGER REFERENCES accounts(id),
  unread      INTEGER NOT NULL,
  old         INTEGER NOT NULL,
  doubt       INTEGER NOT NULL CHECK (doubt IN (0,1)),
  imported_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
  sorted_at   TEXT
) STRICT;
INSERT INTO sources_new
  SELECT id, CASE WHEN kind = 'receipt' THEN 'receipt' WHEN bill THEN 'bill' ELSE 'statement' END,
         file_name, path, sha256, year, account_id, unread, old, doubt, imported_at, sorted_at
    FROM sources;
DROP TABLE sources;
ALTER TABLE sources_new RENAME TO sources;

CREATE TABLE change_sets_new (
  id         INTEGER PRIMARY KEY,
  title      TEXT NOT NULL,
  year       INTEGER NOT NULL,
  created_by TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
) STRICT;
INSERT INTO change_sets_new SELECT id, title, year, created_by, created_at FROM change_sets;
DROP TABLE change_sets;
ALTER TABLE change_sets_new RENAME TO change_sets;

CREATE TABLE chats_new (
  id         INTEGER PRIMARY KEY,
  year       INTEGER NOT NULL,
  title      TEXT NOT NULL CHECK (title <> ''),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
) STRICT;
INSERT INTO chats_new SELECT id, year, title, created_at FROM chats;
DROP TABLE chats;
ALTER TABLE chats_new RENAME TO chats;
