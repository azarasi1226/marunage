-- @ preferences 画面の設定
CREATE TABLE preferences (
  name  TEXT PRIMARY KEY NOT NULL, -- 設定の名前
  value TEXT NOT NULL -- 選んだもの
) STRICT;
