-- 版25の帳簿を直す。同じ領収書に見えても全部入れる、という答えを残せるようにする
ALTER TABLE drafts ADD COLUMN apart INTEGER NOT NULL DEFAULT 0 CHECK (apart IN (0,1));

-- 仕訳が先に変わった下書きは、これからは自動で却下する。前から残っているものも却下する
UPDATE drafts SET status = 'rejected', decided_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
 WHERE status = 'pending' AND entry_no IS NOT NULL
   AND base_rev IS NOT (SELECT c.rev FROM current_entries c WHERE c.entry_no = drafts.entry_no);
