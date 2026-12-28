use super::read_kind;
use crate::sqlite::{SqliteLedger, storage};
use application::{SourceView, SourcesQueryService};
use domain::Result;

impl SourcesQueryService for SqliteLedger {
    fn sources(&self) -> Result<Vec<SourceView>> {
        let sql = "SELECT s.id, s.file_name, ifnull(s.account_id, 0), s.unread, count(*), ifnull(min(i.date), ''), ifnull(max(i.date), ''),
                    ifnull(sum(abs(i.amount)), 0), s.kind,
                    (SELECT description FROM source_items f WHERE f.source_id = s.id ORDER BY row_no LIMIT 1), s.bill, s.old, s.doubt
               FROM sources s JOIN source_items i ON i.source_id = s.id
              WHERE s.sorted_at IS NULL GROUP BY s.id ORDER BY s.id DESC";
        let read = || -> rusqlite::Result<Vec<_>> {
            self.db
                .prepare_cached(sql)?
                .query_map([], |r| {
                    Ok(SourceView {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        account_id: r.get(2)?,
                        unread: r.get::<_, i64>(3)? as usize,
                        count: r.get::<_, i64>(4)? as usize,
                        from: r.get(5)?,
                        to: r.get(6)?,
                        total: r.get(7)?,
                        kind: read_kind(r, 8, 10)?,
                        text: r.get(9)?,
                        old: r.get::<_, i64>(11)? as usize,
                        doubt: r.get(12)?,
                    })
                })?
                .collect()
        };
        read().map_err(storage)
    }
}
