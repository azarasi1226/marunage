-- 科目が決まっていない下書きも残せるようにする。NOT NULL は外せないので、表を作り直す
CREATE TABLE draft_lines_new (
  draft_id   INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE, -- 下書き
  line_no    INTEGER NOT NULL, -- 行番号
  side       TEXT NOT NULL CHECK (side IN ('debit','credit')), -- 借方か貸方か
  account_id INTEGER REFERENCES accounts(id), -- 科目(未定なら空)
  amount     INTEGER CHECK (amount > 0), -- 金額(未定なら空)
  PRIMARY KEY (draft_id, line_no)
) STRICT;
INSERT INTO draft_lines_new SELECT draft_id, line_no, side, account_id, amount FROM draft_lines;
DROP TABLE draft_lines;
ALTER TABLE draft_lines_new RENAME TO draft_lines;

CREATE TRIGGER draft_lines_insert BEFORE INSERT ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_update BEFORE UPDATE ON draft_lines
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_delete BEFORE DELETE ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
