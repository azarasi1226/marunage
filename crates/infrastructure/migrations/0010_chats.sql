-- @ chats チャット
CREATE TABLE chats (
  id         INTEGER PRIMARY KEY, -- 番号
  title      TEXT NOT NULL CHECK (title <> ''), -- 題名
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 始めた日時
) STRICT;

-- @ chat_messages チャットの言葉
CREATE TABLE chat_messages (
  chat_id       INTEGER NOT NULL REFERENCES chats(id), -- チャット
  no            INTEGER NOT NULL, -- 何番目か
  kind          TEXT NOT NULL CHECK (kind IN ('asked','answered','did','drafted')), -- 頼んだこと・返事・作業・下書き
  text          TEXT NOT NULL DEFAULT '', -- 文章か、作業の名前
  detail        TEXT NOT NULL DEFAULT '', -- 作業の内容
  change_set_id INTEGER REFERENCES change_sets(id), -- 出した変更案
  created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')), -- 日時
  PRIMARY KEY (chat_id, no),
  CHECK ((kind = 'drafted') = (change_set_id IS NOT NULL))
) STRICT;
