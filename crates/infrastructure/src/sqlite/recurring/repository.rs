use crate::sqlite::{SqliteLedger, broken, storage};
use domain::{Month, RecurringKey, Result, Watch, WatchRepository};
use rusqlite::{OptionalExtension, Row, TransactionBehavior, params};

/// `3/12,15` の形
fn accounts(key: &RecurringKey) -> String {
    let join = |ids: &[i64]| ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    format!("{}/{}", join(&key.debits), join(&key.credits))
}

fn month(r: &Row, i: usize) -> rusqlite::Result<Option<Month>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}

impl WatchRepository for SqliteLedger {
    fn watch(&self, key: &RecurringKey) -> Result<Watch> {
        let read = || {
            let found = self
                .db
                .prepare_cached("SELECT id, stopped FROM watches WHERE name=? AND accounts=?")?
                .query_row([&key.name, &accounts(key)], |r| Ok((r.get::<_, i64>(0)?, month(r, 1)?)))
                .optional()?;
            let Some((id, stopped)) = found else { return Ok(Watch::default()) };
            let skipped = self
                .db
                .prepare_cached("SELECT month FROM watch_skips WHERE watch_id=?")?
                .query_map([id], |r| month(r, 0))?
                .filter_map(rusqlite::Result::transpose)
                .collect::<rusqlite::Result<_>>()?;
            Ok(Watch { skipped, stopped })
        };
        read().map_err(storage)
    }

    fn set_watch(&mut self, key: &RecurringKey, watch: &Watch) -> Result<()> {
        let mut write = || {
            let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute("DELETE FROM watches WHERE name=? AND accounts=?", [&key.name, &accounts(key)])?;
            if *watch != Watch::default() {
                let stopped = watch.stopped.map(|m| m.to_string());
                tx.execute(
                    "INSERT INTO watches (name, accounts, stopped) VALUES (?,?,?)",
                    params![key.name, accounts(key), stopped],
                )?;
                let id = tx.last_insert_rowid();
                for month in &watch.skipped {
                    tx.execute("INSERT INTO watch_skips VALUES (?,?)", params![id, month.to_string()])?;
                }
            }
            tx.commit()
        };
        write().map_err(storage)
    }
}
