-- 版28の帳簿を直す。「別の支払い」と答えたことを、下書きごとの印ではなく、どの仕訳とは別かで覚える
CREATE TABLE distinct_drafts (
  draft_id INTEGER NOT NULL REFERENCES drafts(id) ON DELETE CASCADE,
  entry_no INTEGER NOT NULL REFERENCES entries(no),
  PRIMARY KEY (draft_id, entry_no)
) STRICT;

-- 前に答えたものは、そのとき比べていた、日付が近くて同じ金額の仕訳とは別だとする
INSERT INTO distinct_drafts
  SELECT DISTINCT d.id, c.entry_no FROM drafts d
    JOIN draft_lines l ON l.draft_id = d.id
    JOIN current_entries c ON c.kind = 'normal' AND abs(julianday(c.date) - julianday(d.date)) <= 3
    JOIN entry_lines e ON e.entry_no = c.entry_no AND e.rev = c.rev AND e.side = l.side AND e.amount = l.amount
   WHERE d.settled = 1
     AND NOT EXISTS (SELECT 1 FROM entry_revisions r WHERE r.entry_no = c.entry_no AND r.draft_id = d.id);

DROP TRIGGER drafts_frozen;
ALTER TABLE drafts DROP COLUMN settled;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts
WHEN OLD.status <> 'pending' AND NOT (OLD.status = 'rejected' AND NEW.status = 'pending'
  AND (NEW.id, NEW.change_set_id, NEW.action, NEW.entry_no, NEW.base_rev, NEW.date, NEW.summary, NEW.partner, NEW.reason, NEW.source_item_id, NEW.apart)
   IS (OLD.id, OLD.change_set_id, OLD.action, OLD.entry_no, OLD.base_rev, OLD.date, OLD.summary, OLD.partner, OLD.reason, OLD.source_item_id, OLD.apart))
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER distinct_drafts_insert BEFORE INSERT ON distinct_drafts
WHEN (SELECT status FROM drafts WHERE id = NEW.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER distinct_drafts_update BEFORE UPDATE ON distinct_drafts
WHEN EXISTS (SELECT 1 FROM drafts WHERE id IN (OLD.draft_id, NEW.draft_id) AND status <> 'pending')
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
CREATE TRIGGER distinct_drafts_delete BEFORE DELETE ON distinct_drafts
WHEN (SELECT status FROM drafts WHERE id = OLD.draft_id) <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
