use super::{DONE, STATE, read_kind, read_state};
use crate::sqlite::{SqliteLedger, broken, storage};
use domain::{Amount, Error, Result, Source, SourceItem, SourceKind, SourceRepository, SourceState};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

fn read(db: &Connection, column: &str, key: impl rusqlite::ToSql) -> Result<Option<Source>> {
    let sql = format!(
        "SELECT s.id, s.file_name, s.sha256, ifnull(s.account_id, 0), s.unread, s.kind, ifnull(s.path, ''), {STATE}, s.bill, s.old, s.doubt, s.year FROM sources s WHERE {column}=?"
    );
    let read = || {
        let source = db
            .query_row(&sql, [key], |r| {
                Ok(Source {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    digest: r.get(2)?,
                    account_id: r.get(3)?,
                    items: vec![],
                    unread: r.get::<_, i64>(4)? as usize,
                    kind: read_kind(r, 5, 9)?,
                    path: r.get(6)?,
                    state: read_state(r, 7, 8)?,
                    old: r.get::<_, i64>(10)? as usize,
                    doubt: r.get(11)?,
                    year: r.get(12)?,
                })
            })
            .optional()?;
        let Some(source) = source else { return Ok(None) };
        let items = db
            .prepare_cached(&format!(
                "SELECT id, row_no, date, amount, description, {DONE} FROM source_items i WHERE source_id=? ORDER BY row_no"
            ))?
            .query_map([source.id], |r| {
                let amount: Option<i64> = r.get(3)?;
                Ok(SourceItem {
                    id: r.get(0)?,
                    row: r.get(1)?,
                    date: r.get::<_, Option<String>>(2)?.map(|d| d.parse().map_err(broken)).transpose()?,
                    amount: amount.map(|n| Amount::new(n.abs()).map_err(broken)).transpose()?,
                    out: amount.is_none_or(|n| n < 0),
                    text: r.get(4)?,
                    done: r.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some(Source { items, ..source }))
    };
    read().map_err(storage)
}

impl SourceRepository for SqliteLedger {
    fn find_source(&self, id: i64) -> Result<Source> {
        read(&self.db, "s.id", id)?.ok_or(Error::Conflict)
    }

    fn same_source(&self, digest: &str) -> Result<Option<Source>> {
        read(&self.db, "s.sha256", digest)
    }

    /// 明細の行は、最初に保存したあとは変わらない
    fn save_source(&mut self, s: &Source) -> Result<i64> {
        let account = Some(s.account_id).filter(|id| *id != 0);
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        if s.id != 0 {
            let waiting = s.state == SourceState::Waiting;
            let sql = "UPDATE sources SET account_id=?, year=?, sorted_at=CASE WHEN ? THEN NULL ELSE sorted_at END WHERE id=?";
            tx.execute(sql, params![account, s.year, waiting, s.id]).map_err(storage)?;
            tx.commit().map_err(storage)?;
            return Ok(s.id);
        }
        let kind = if s.kind == SourceKind::Receipt { "receipt" } else { "csv" };
        let path = Some(&s.path).filter(|p| !p.is_empty());
        tx.execute(
            "INSERT INTO sources (kind, file_name, sha256, account_id, unread, path, bill, old, doubt, year) VALUES (?,?,?,?,?,?,?,?,?,?)",
            params![kind, s.name, s.digest, account, s.unread as i64, path, s.kind == SourceKind::Bill, s.old as i64, s.doubt, s.year],
        )
        .map_err(storage)?;
        let id = tx.last_insert_rowid();
        for i in &s.items {
            let amount = i.amount.map(|a| if i.out { -a.yen() } else { a.yen() });
            tx.execute(
                "INSERT INTO source_items (source_id, row_no, date, amount, description) VALUES (?,?,?,?,?)",
                params![id, i.row, i.date.map(|d| d.to_string()), amount, i.text],
            )
            .map_err(storage)?;
        }
        tx.commit().map_err(storage)?;
        Ok(id)
    }

    fn delete_source(&mut self, id: i64) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let source = read(&tx, "s.id", id)?.ok_or(Error::Conflict)?;
        if source.state != SourceState::Waiting {
            return Err(Error::Conflict);
        }
        // 前に却下した下書きが行を指していれば消せないので、却下したあとの状態に戻す
        let used = "SELECT 1 FROM drafts d JOIN source_items i ON i.id = d.source_item_id WHERE i.source_id=?";
        if tx.prepare(used).and_then(|mut st| st.exists([id])).map_err(storage)? {
            tx.execute("UPDATE sources SET sorted_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id=?", [id])
                .map_err(storage)?;
        } else {
            tx.execute("DELETE FROM source_items WHERE source_id=?", [id]).map_err(storage)?;
            tx.execute("DELETE FROM sources WHERE id=?", [id]).map_err(storage)?;
        }
        tx.commit().map_err(storage)
    }
}
