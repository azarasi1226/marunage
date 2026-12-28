-- @ closings 年の締め
CREATE TABLE closings (
  id          INTEGER PRIMARY KEY, -- 番号
  year        INTEGER NOT NULL, -- 会計年度
  action      TEXT NOT NULL CHECK (action IN ('close','reopen')), -- 締めたか、外したか
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')) -- 締めた日時、外した日時
) STRICT;

-- @ closing_balances 締めたときの、翌年に移す残高
CREATE TABLE closing_balances (
  closing_id INTEGER NOT NULL REFERENCES closings(id), -- 年の締め
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER NOT NULL CHECK (amount <> 0), -- 借方の合計 − 貸方の合計
  PRIMARY KEY (closing_id, account_id)
) STRICT;

CREATE INDEX idx_closings_year ON closings(year, id);

-- 締めた記録は足すだけ
CREATE TRIGGER closings_no_replace BEFORE INSERT ON closings WHEN EXISTS (SELECT 1 FROM closings WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_no_update BEFORE UPDATE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closings_no_delete BEFORE DELETE ON closings BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;
CREATE TRIGGER closing_balances_no_replace BEFORE INSERT ON closing_balances
WHEN EXISTS (SELECT 1 FROM closing_balances WHERE closing_id = NEW.closing_id AND account_id = NEW.account_id)
BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_update BEFORE UPDATE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_delete BEFORE DELETE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;

-- 今締めている年と、その締めの番号
CREATE VIEW closed_years AS
SELECT year, id FROM closings c
 WHERE action = 'close' AND id = (SELECT MAX(id) FROM closings WHERE year = c.year);
