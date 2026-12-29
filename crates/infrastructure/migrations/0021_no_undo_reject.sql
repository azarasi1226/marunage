-- 却下は元に戻せないことにしたので、0020 の前の決まりに戻す
DROP TRIGGER drafts_frozen;
CREATE TRIGGER drafts_frozen BEFORE UPDATE ON drafts WHEN OLD.status <> 'pending'
BEGIN SELECT RAISE(ABORT, '決着した下書きは変えられません'); END;
