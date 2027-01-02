-- 版26の帳簿を直す。締めた年と締めの記録を、データベースでも守る。使っていない origin を外し、下書きを明細の行から探す索引を足す。
-- 仕訳の版と締めの残高は、表の決まりが変わるので作り直す。中身は変えない
DROP VIEW current_lines;
DROP VIEW current_entries;
DROP TRIGGER lines_closed;
DROP TRIGGER drafts_approve;

CREATE TABLE new_entry_revisions (
  entry_no    INTEGER NOT NULL REFERENCES entries(no), -- 仕訳番号
  rev         INTEGER NOT NULL CHECK (rev >= 1), -- 何版目か
  action      TEXT NOT NULL CHECK (action IN ('create','update','delete','restore')), -- 作成・変更・削除・復元
  date        TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary     TEXT, -- 摘要
  partner     TEXT, -- 取引先
  origin      TEXT NOT NULL CHECK (origin IN ('human','ai')), -- 内容を作ったのは、ユーザーかAIか
  recorded_by TEXT NOT NULL, -- 登録・承認した人
  reason      TEXT, -- 変更の理由
  draft_id    INTEGER UNIQUE REFERENCES drafts(id), -- もとの下書き
  recorded_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')), -- この版の登録日時
  PRIMARY KEY (entry_no, rev),
  CHECK (action = 'delete' OR (date IS NOT NULL AND summary IS NOT NULL))
) STRICT;

INSERT INTO new_entry_revisions
SELECT entry_no, rev, action, date, summary, partner, origin, recorded_by, reason, draft_id, recorded_at FROM entry_revisions;
DROP TABLE entry_revisions;
ALTER TABLE new_entry_revisions RENAME TO entry_revisions;
CREATE INDEX idx_revisions_date ON entry_revisions(date);

CREATE TABLE new_closing_balances (
  closing_id INTEGER NOT NULL REFERENCES closings(id) DEFERRABLE INITIALLY DEFERRED, -- 年の締め
  account_id INTEGER NOT NULL REFERENCES accounts(id), -- 科目
  amount     INTEGER NOT NULL CHECK (amount <> 0), -- 借方の合計 − 貸方の合計
  PRIMARY KEY (closing_id, account_id)
) STRICT;

INSERT INTO new_closing_balances SELECT closing_id, account_id, amount FROM closing_balances;
DROP TABLE closing_balances;
ALTER TABLE new_closing_balances RENAME TO closing_balances;

CREATE TRIGGER revisions_check BEFORE INSERT ON entry_revisions BEGIN
  SELECT RAISE(ABORT, '版の番号が続いていません')
   WHERE NEW.rev <> (SELECT COALESCE(MAX(rev), 0) + 1 FROM entry_revisions WHERE entry_no = NEW.entry_no);
  SELECT RAISE(ABORT, 'この操作はできません')
   WHERE NOT CASE (SELECT action FROM entry_revisions WHERE entry_no = NEW.entry_no ORDER BY rev DESC LIMIT 1)
     WHEN 'delete' THEN NEW.action = 'restore'
     ELSE NEW.action = CASE WHEN NEW.rev = 1 THEN 'create' WHEN NEW.action = 'delete' THEN 'delete' ELSE 'update' END END;
  SELECT RAISE(ABORT, '貸借が合いません')
   WHERE NEW.action <> 'delete' AND (
     SELECT COUNT(*) < 2 OR SUM(CASE side WHEN 'debit' THEN amount ELSE -amount END) <> 0
       FROM entry_lines WHERE entry_no = NEW.entry_no AND rev = NEW.rev);
  SELECT RAISE(ABORT, '削除の版に行は付けられません')
   WHERE NEW.action = 'delete' AND EXISTS (SELECT 1 FROM entry_lines WHERE entry_no = NEW.entry_no AND rev = NEW.rev);
  SELECT RAISE(ABORT, '下書きと合いません')
   WHERE NEW.draft_id IS NOT NULL AND NOT EXISTS (
     SELECT 1 FROM drafts WHERE id = NEW.draft_id AND status = 'pending' AND action = NEW.action
       AND (action = 'create' OR (entry_no = NEW.entry_no AND base_rev = NEW.rev - 1)));
  SELECT RAISE(ABORT, '締めた年の仕訳は変えられません')
   WHERE EXISTS (SELECT 1 FROM closed_years WHERE year >= CAST(substr(NEW.date, 1, 4) AS INTEGER)
      OR year >= (SELECT CAST(substr(date, 1, 4) AS INTEGER) FROM entry_revisions
                   WHERE entry_no = NEW.entry_no AND date IS NOT NULL ORDER BY rev DESC LIMIT 1));
END;
CREATE TRIGGER revisions_no_update BEFORE UPDATE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は書き換えられません'); END;
CREATE TRIGGER revisions_no_delete BEFORE DELETE ON entry_revisions BEGIN SELECT RAISE(ABORT, '帳簿は消せません'); END;
CREATE TRIGGER lines_closed BEFORE INSERT ON entry_lines
WHEN EXISTS (SELECT 1 FROM entry_revisions WHERE entry_no = NEW.entry_no AND rev = NEW.rev)
BEGIN SELECT RAISE(ABORT, '登録済みの版には足せません'); END;
CREATE TRIGGER drafts_approve BEFORE UPDATE ON drafts
WHEN NEW.status = 'approved' AND NOT EXISTS (SELECT 1 FROM entry_revisions WHERE draft_id = NEW.id)
BEGIN SELECT RAISE(ABORT, '仕訳がないので承認にできません'); END;
CREATE VIEW current_entries AS
SELECT r.*, e.kind, e.created_at
  FROM entry_revisions r JOIN entries e ON e.no = r.entry_no
 WHERE r.rev = (SELECT MAX(rev) FROM entry_revisions WHERE entry_no = r.entry_no)
   AND r.action <> 'delete';
CREATE VIEW current_lines AS
SELECT c.date, c.summary, c.partner, c.kind, l.*
  FROM current_entries c JOIN entry_lines l ON l.entry_no = c.entry_no AND l.rev = c.rev;

CREATE TRIGGER closings_close BEFORE INSERT ON closings
WHEN NEW.action = 'close' AND EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, 'もう締めています'); END;
CREATE TRIGGER closings_reopen BEFORE INSERT ON closings
WHEN NEW.action = 'reopen' AND NOT EXISTS (SELECT 1 FROM closed_years WHERE year = NEW.year)
BEGIN SELECT RAISE(ABORT, '締めていません'); END;
CREATE TRIGGER closing_balances_closed BEFORE INSERT ON closing_balances
WHEN EXISTS (SELECT 1 FROM closings WHERE id = NEW.closing_id)
BEGIN SELECT RAISE(ABORT, '締めの記録には足せません'); END;
CREATE TRIGGER closing_balances_no_update BEFORE UPDATE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は書き換えられません'); END;
CREATE TRIGGER closing_balances_no_delete BEFORE DELETE ON closing_balances BEGIN SELECT RAISE(ABORT, '締めの記録は消せません'); END;

CREATE TRIGGER ratios_closed_insert BEFORE INSERT ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER ratios_closed_update BEFORE UPDATE ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= min(OLD.year, NEW.year))
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER ratios_closed_delete BEFORE DELETE ON business_ratios
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= OLD.year)
 AND EXISTS (SELECT 1 FROM entry_lines WHERE account_id = OLD.account_id)
BEGIN SELECT RAISE(ABORT, '締めた年の家事按分は変えられません'); END;
CREATE TRIGGER stocks_closed_insert BEFORE INSERT ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= NEW.year)
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;
CREATE TRIGGER stocks_closed_update BEFORE UPDATE ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= min(OLD.year, NEW.year))
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;
CREATE TRIGGER stocks_closed_delete BEFORE DELETE ON stocks
WHEN EXISTS (SELECT 1 FROM closed_years WHERE year >= OLD.year)
BEGIN SELECT RAISE(ABORT, '締めた年の在庫は変えられません'); END;

CREATE INDEX idx_drafts_item ON drafts(source_item_id);
