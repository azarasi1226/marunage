-- 版27の帳簿を直す。却下した下書きを、中身をそのままにして、承認待ちに戻せるようにする
DROP TRIGGER drafts_frozen;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts
WHEN OLD.status <> 'pending' AND NOT (OLD.status = 'rejected' AND NEW.status = 'pending'
  AND (NEW.id, NEW.change_set_id, NEW.action, NEW.entry_no, NEW.base_rev, NEW.date, NEW.summary, NEW.partner, NEW.reason, NEW.source_item_id, NEW.settled, NEW.apart)
   IS (OLD.id, OLD.change_set_id, OLD.action, OLD.entry_no, OLD.base_rev, OLD.date, OLD.summary, OLD.partner, OLD.reason, OLD.source_item_id, OLD.settled, OLD.apart))
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
