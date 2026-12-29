use super::{DONE, read_kind};
use crate::sqlite::{SqliteLedger, read_id_or_none, storage};
use application::{OtherRows, SourceView, SourcesQueryService};
use domain::{AccountId, Result};

impl SourcesQueryService for SqliteLedger {
    fn sources(&self, year: u16) -> Result<Vec<SourceView>> {
        // その年に取り込む行。[`domain::Source::take_year`] と同じ決まり
        let taken = format!("NOT {DONE} AND (i.date IS NULL OR CAST(substr(i.date, 1, 4) AS INTEGER) = s.year)");
        let sql = format!(
            "SELECT s.id, s.kind, s.file_name, s.account_id, count(*), ifnull(sum(abs(i.amount)), 0),
                    (SELECT i.description FROM source_items i WHERE i.source_id = s.id AND {taken} ORDER BY i.row_no LIMIT 1),
                    ifnull(min(i.date), ''), ifnull(max(i.date), ''), s.unread, s.old, s.doubt
               FROM sources s JOIN source_items i ON i.source_id = s.id
              WHERE s.sorted_at IS NULL AND s.year = ? AND {taken} GROUP BY s.id ORDER BY s.id DESC"
        );
        let years = format!(
            "SELECT CAST(substr(i.date, 1, 4) AS INTEGER) y, count(*) FROM source_items i
              WHERE i.source_id = ? AND i.date IS NOT NULL AND NOT {DONE} GROUP BY y HAVING y <> ? ORDER BY y"
        );
        let read = || -> rusqlite::Result<Vec<_>> {
            let mut years = self.db.prepare_cached(&years)?;
            let mut others = |id: i64| -> rusqlite::Result<Vec<OtherRows>> {
                let row = |r: &rusqlite::Row| Ok(OtherRows { year: r.get(0)?, count: r.get::<_, i64>(1)? as usize });
                years.query_map((id, year), row)?.collect()
            };
            self.db
                .prepare_cached(&sql)?
                .query_map([year], |r| {
                    Ok(SourceView {
                        id: r.get(0)?,
                        kind: read_kind(r, 1)?,
                        name: r.get(2)?,
                        account_id: read_id_or_none(r, 3, AccountId::new)?,
                        count: r.get::<_, i64>(4)? as usize,
                        total: r.get(5)?,
                        text: r.get(6)?,
                        from: r.get(7)?,
                        to: r.get(8)?,
                        unread: r.get::<_, i64>(9)? as usize,
                        old: r.get::<_, i64>(10)? as usize,
                        doubt: r.get(11)?,
                        others: others(r.get(0)?)?,
                    })
                })?
                .collect()
        };
        read().map_err(storage)
    }
}
