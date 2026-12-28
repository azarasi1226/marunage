-- 使わなくなった、毎月の仕訳と、よく使う検索語をなくす。
-- drafts の欄は検査に使われていて外せないので、表を作り直す
DROP TRIGGER revisions_check;
DROP TRIGGER draft_lines_insert;
DROP TRIGGER draft_lines_update;
DROP TRIGGER draft_lines_delete;
CREATE TABLE drafts_new (
  id             INTEGER PRIMARY KEY, -- 番号
  change_set_id  INTEGER NOT NULL REFERENCES change_sets(id), -- 変更案
  action         TEXT NOT NULL CHECK (action IN ('create','update','delete')), -- 追加・変更・削除
  entry_no       INTEGER, -- 直す仕訳(追加なら空)
  base_rev       INTEGER, -- 案を作ったときの版
  date           TEXT CHECK (date IS NULL OR date(date) IS date), -- 取引日
  summary        TEXT, -- 摘要
  partner        TEXT, -- 取引先
  reason         TEXT NOT NULL, -- 提案の理由
  source_item_id INTEGER REFERENCES source_items(id), -- もとの明細
  status         TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')), -- 承認待ち・承認・却下
  decided_at     TEXT, -- 承認か却下をした日時
  settled        INTEGER NOT NULL DEFAULT 0 CHECK (settled IN (0,1)), -- 二重ではないと、本人が決めたか
  FOREIGN KEY (entry_no, base_rev) REFERENCES entry_revisions(entry_no, rev),
  CHECK ((action = 'create') = (entry_no IS NULL)),
  CHECK ((entry_no IS NULL) = (base_rev IS NULL)),
  CHECK ((status = 'pending') = (decided_at IS NULL))
) STRICT;
INSERT INTO drafts_new
SELECT id, change_set_id, action, entry_no, base_rev, date, summary, partner, reason, source_item_id, status, decided_at, settled FROM drafts;
DROP TABLE drafts;
ALTER TABLE drafts_new RENAME TO drafts;
DROP TABLE recurring_rule_lines;
DROP TABLE recurring_rules;
DROP TABLE saved_searches;

CREATE INDEX idx_drafts_set ON drafts(change_set_id);
CREATE UNIQUE INDEX uq_drafts_item ON drafts(source_item_id) WHERE action = 'create' AND status <> 'rejected';

-- ここから下は、前と同じ決まり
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
END;
CREATE TRIGGER draft_lines_insert BEFORE INSERT ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_update BEFORE UPDATE ON draft_lines
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER draft_lines_delete BEFORE DELETE ON draft_lines
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER drafts_approve BEFORE UPDATE ON drafts
WHEN NEW.status = 'approved' AND NOT EXISTS (SELECT 1 FROM entry_revisions WHERE draft_id = NEW.id)
BEGIN SELECT RAISE(ABORT, '仕訳がないので承認にできません'); END;
CREATE TRIGGER drafts_no_replace BEFORE INSERT ON drafts WHEN EXISTS (SELECT 1 FROM drafts WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, '下書きは上書きできません'); END;
CREATE TRIGGER drafts_start BEFORE INSERT ON drafts WHEN NEW.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '下書きは承認待ちから始めます'); END;
CREATE TRIGGER drafts_no_delete BEFORE DELETE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは消せません'); END;
