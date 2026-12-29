use super::{DONE, read_kind};
use crate::sqlite::{SqliteLedger, closing::closed_through, storage};
use application::{OtherRows, SourceView, SourcesQueryService};
use domain::{Result, check_open};

impl SourcesQueryService for SqliteLedger {
    fn sources(&self, year: u16) -> Result<Vec<SourceView>> {
        let sql = format!(
            "SELECT s.id, s.file_name, ifnull(s.account_id, 0), s.unread, count(*), ifnull(min(i.date), ''), ifnull(max(i.date), ''),
                    ifnull(sum(abs(i.amount)), 0), s.kind,
                    (SELECT i.description FROM source_items i WHERE i.source_id = s.id AND NOT {DONE} AND (i.date IS NULL OR substr(i.date, 1, 4) = ?1 || '') ORDER BY i.row_no LIMIT 1), s.bill, s.old, s.doubt
               FROM sources s JOIN source_items i ON i.source_id = s.id
              WHERE s.sorted_at IS NULL AND s.year = ?1 AND NOT {DONE} AND (i.date IS NULL OR substr(i.date, 1, 4) = ?1 || '') GROUP BY s.id ORDER BY s.id DESC"
        );
        let years = format!(
            "SELECT CAST(strftime('%Y', i.date) AS INTEGER) y, count(*) FROM source_items i
              WHERE i.source_id = ?1 AND i.date IS NOT NULL AND NOT {DONE} GROUP BY y HAVING y <> ?2 ORDER BY y"
        );
        let through = closed_through(&self.db)?;
        let read = || -> rusqlite::Result<Vec<_>> {
            let mut years = self.db.prepare_cached(&years)?;
            let mut others = |id: i64| -> rusqlite::Result<Vec<OtherRows>> {
                let row = |r: &rusqlite::Row| {
                    let year = r.get(0)?;
                    let closed = check_open(through, year).is_err();
                    Ok(OtherRows { year, count: r.get::<_, i64>(1)? as usize, closed })
                };
                years.query_map((id, year), row)?.collect()
            };
            self.db
                .prepare_cached(&sql)?
                .query_map([year], |r| {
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
                        others: others(r.get(0)?)?,
                    })
                })?
                .collect()
        };
        read().map_err(storage)
    }
}
