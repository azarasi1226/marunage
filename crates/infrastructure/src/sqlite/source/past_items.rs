use crate::sqlite::{SqliteLedger, read_id, storage};
use application::{PastItem, PastItemsQueryService};
use domain::{AccountId, Result};

impl PastItemsQueryService for SqliteLedger {
    fn past_items(&self) -> Result<Vec<PastItem>> {
        // 承認したあとに直していれば、直した科目を手本にする
        let sql = "
            SELECT i.description, i.amount < 0, c.summary, ifnull(c.partner, ''), l.account_id
              FROM source_items i
              JOIN sources s ON s.id = i.source_id AND s.kind <> 'receipt'
              JOIN drafts d ON d.source_item_id = i.id AND d.action='create' AND d.status='approved'
              JOIN entry_revisions r ON r.draft_id = d.id
              JOIN current_entries c ON c.entry_no = r.entry_no
              JOIN entry_lines l ON l.entry_no = c.entry_no AND l.rev = c.rev
               AND l.side = CASE WHEN i.amount < 0 THEN 'debit' ELSE 'credit' END
             WHERE (SELECT count(*) FROM entry_lines n WHERE n.entry_no = c.entry_no AND n.rev = c.rev) = 2
             ORDER BY i.date DESC, i.id DESC";
        let read = || -> rusqlite::Result<Vec<_>> {
            self.db
                .prepare_cached(sql)?
                .query_map([], |r| {
                    Ok(PastItem {
                        text: r.get(0)?,
                        out: r.get(1)?,
                        summary: r.get(2)?,
                        partner: r.get(3)?,
                        account_id: read_id(r, 4, AccountId::new)?,
                    })
                })?
                .collect()
        };
        read().map_err(storage)
    }
}
