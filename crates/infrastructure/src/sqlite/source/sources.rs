use super::{DONE, read_kind};
use crate::sqlite::{SqliteLedger, closing::closed_through, storage};
use application::{SourceView, SourcesQueryService};
use domain::{Result, check_open};

impl SourcesQueryService for SqliteLedger {
    fn sources(&self) -> Result<Vec<SourceView>> {
        let sql = format!(
            "SELECT s.id, s.file_name, ifnull(s.account_id, 0), s.unread, count(*), ifnull(min(i.date), ''), ifnull(max(i.date), ''),
                    ifnull(sum(abs(i.amount)), 0), s.kind,
                    (SELECT i.description FROM source_items i WHERE i.source_id = s.id AND NOT {DONE} ORDER BY i.row_no LIMIT 1), s.bill, s.old, s.doubt
               FROM sources s JOIN source_items i ON i.source_id = s.id
              WHERE s.sorted_at IS NULL AND NOT {DONE} GROUP BY s.id ORDER BY s.id DESC"
        );
        let years = format!(
            "SELECT CAST(strftime('%Y', i.date) AS INTEGER) y, count(*) FROM source_items i
              WHERE i.source_id = ? AND i.date IS NOT NULL AND NOT {DONE} GROUP BY y ORDER BY y"
        );
        let through = closed_through(&self.db)?;
        let read = || -> rusqlite::Result<Vec<_>> {
            let mut years = self.db.prepare_cached(&years)?;
            let mut closed = |id: i64| -> rusqlite::Result<Vec<(u16, usize)>> {
                let all = years.query_map([id], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as usize)))?;
                all.filter(|r| r.as_ref().map_or(true, |(y, _)| check_open(through, *y).is_err())).collect()
            };
            self.db
                .prepare_cached(&sql)?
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
                        closed: closed(r.get(0)?)?,
                    })
                })?
                .collect()
        };
        read().map_err(storage)
    }
}
