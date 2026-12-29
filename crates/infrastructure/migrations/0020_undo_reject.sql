-- 却下した下書きは、中身を変えずに承認待ちへ戻すことだけできる
DROP TRIGGER drafts_frozen;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts
WHEN OLD.status = 'approved' OR (OLD.status = 'rejected' AND NOT (
  NEW.status = 'pending' AND NEW.id = OLD.id AND NEW.change_set_id = OLD.change_set_id AND NEW.action = OLD.action
  AND NEW.entry_no IS OLD.entry_no AND NEW.base_rev IS OLD.base_rev AND NEW.date IS OLD.date
  AND NEW.summary IS OLD.summary AND NEW.partner IS OLD.partner AND NEW.reason = OLD.reason
  AND NEW.source_item_id IS OLD.source_item_id AND NEW.settled = OLD.settled))
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
