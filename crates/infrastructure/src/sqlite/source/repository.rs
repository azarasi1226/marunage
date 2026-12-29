use super::{DONE, kind_text, read_kind};
use crate::sqlite::{NOW, SqliteLedger, broken, read_date, read_id_or_none, read_text, storage};
use domain::{AccountId, Amount, Error, Result, Source, SourceItem, SourceRepository};
use rusqlite::{Connection, OptionalExtension, params};

fn read(db: &Connection, column: &str, key: impl rusqlite::ToSql) -> Result<Option<Source>> {
    let sql = format!(
        "SELECT id, kind, file_name, path, sha256, year, account_id, unread, old, doubt, sorted_at IS NULL
           FROM sources WHERE {column}=?"
    );
    let read = || {
        let source = db
            .query_row(&sql, [key], |r| {
                Ok(Source {
                    id: r.get(0)?,
                    kind: read_kind(r, 1)?,
                    name: r.get(2)?,
                    path: read_text(r, 3)?,
                    digest: r.get(4)?,
                    year: r.get(5)?,
                    account_id: read_id_or_none(r, 6, AccountId::new)?,
                    items: vec![],
                    unread: r.get::<_, i64>(7)? as usize,
                    old: r.get::<_, i64>(8)? as usize,
                    doubt: r.get(9)?,
                    waiting: r.get(10)?,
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
                    date: read_date(r, 2)?,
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
        read(&self.db, "id", id)?.ok_or(Error::Conflict)
    }

    fn same_source(&self, digest: &str) -> Result<Option<Source>> {
        read(&self.db, "sha256", digest)
    }

    /// 明細の行は、最初に保存したあとは変わらない
    fn save_source(&mut self, s: &Source) -> Result<i64> {
        let account = s.account_id.map(AccountId::get);
        let tx = self.begin()?;
        if s.id != 0 {
            let sql = "UPDATE sources SET account_id=?, year=?, sorted_at=CASE WHEN ? THEN NULL ELSE sorted_at END WHERE id=?";
            tx.execute(sql, params![account, s.year, s.waiting, s.id]).map_err(storage)?;
            tx.commit().map_err(storage)?;
            return Ok(s.id);
        }
        let path = Some(&s.path).filter(|p| !p.is_empty());
        tx.execute(
            "INSERT INTO sources (kind, file_name, path, sha256, year, account_id, unread, old, doubt) VALUES (?,?,?,?,?,?,?,?,?)",
            params![kind_text(s.kind), s.name, path, s.digest, s.year, account, s.unread as i64, s.old as i64, s.doubt],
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
        let tx = self.begin()?;
        let source = read(&tx, "id", id)?.ok_or(Error::Conflict)?;
        if !source.waiting {
            return Err(Error::Conflict);
        }
        // 前に却下した下書きが行を指していれば消せないので、却下したあとの状態に戻す
        let used = "SELECT 1 FROM drafts d JOIN source_items i ON i.id = d.source_item_id WHERE i.source_id=?";
        if tx.prepare(used).and_then(|mut st| st.exists([id])).map_err(storage)? {
            tx.execute(&format!("UPDATE sources SET sorted_at={NOW} WHERE id=?"), [id]).map_err(storage)?;
        } else {
            tx.execute("DELETE FROM source_items WHERE source_id=?", [id]).map_err(storage)?;
            tx.execute("DELETE FROM sources WHERE id=?", [id]).map_err(storage)?;
        }
        tx.commit().map_err(storage)
    }
}
