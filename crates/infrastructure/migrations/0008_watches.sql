-- @ watches 抜けチェックで人が決めたこと
CREATE TABLE watches (
  id       INTEGER PRIMARY KEY, -- 番号
  name     TEXT NOT NULL, -- 数字や記号を除いた名前
  accounts TEXT NOT NULL, -- 科目の番号(借方/貸方)
  stopped  TEXT CHECK (stopped GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]'), -- この月から見張らない
  UNIQUE (name, accounts)
) STRICT;

-- @ watch_skips 来なかった月
CREATE TABLE watch_skips (
  watch_id INTEGER NOT NULL REFERENCES watches(id) ON DELETE CASCADE, -- 決めた相手
  month    TEXT NOT NULL CHECK (month GLOB '[0-9][0-9][0-9][0-9]-[01][0-9]'), -- 月
  PRIMARY KEY (watch_id, month)
) STRICT;
