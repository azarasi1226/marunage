-- 明細のファイルに、口座と、仕分けたかを持たせる
ALTER TABLE sources ADD COLUMN account_id INTEGER REFERENCES accounts(id); -- どの口座の明細か(未定なら空)
ALTER TABLE sources ADD COLUMN unread INTEGER NOT NULL DEFAULT 0; -- 日付か金額の片方しか読めなかった行の数
ALTER TABLE sources ADD COLUMN sorted_at TEXT; -- 仕分けて下書きにした日時(まだなら空)
