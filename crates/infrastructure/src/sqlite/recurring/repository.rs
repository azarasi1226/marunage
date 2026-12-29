use crate::sqlite::{SqliteLedger, broken, storage};
use domain::{Error, Month, RecurringKey, Result, Watch, WatchRepository};
use rusqlite::{OptionalExtension, Row, TransactionBehavior, params};

/// `3/12,15` の形
fn accounts(key: &RecurringKey) -> String {
    let join = |ids: &[i64]| ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    format!("{}/{}", join(&key.debits), join(&key.credits))
}

fn key(name: String, accounts: &str) -> rusqlite::Result<RecurringKey> {
    let ids = |s: &str| {
        s.split(',')
            .map(|id| id.parse::<i64>().map_err(|_| broken(Error::NotFound)))
            .collect::<rusqlite::Result<Vec<_>>>()
    };
    let (debits, credits) = accounts.split_once('/').ok_or_else(|| broken(Error::NotFound))?;
    Ok(RecurringKey { name, debits: ids(debits)?, credits: ids(credits)? })
}

fn month(r: &Row, i: usize) -> rusqlite::Result<Option<Month>> {
    r.get::<_, Option<String>>(i)?.map(|s| s.parse().map_err(broken)).transpose()
}

impl WatchRepository for SqliteLedger {
    fn watch(&self, key: &RecurringKey) -> Result<Watch> {
        let read = || {
            let found = self
                .db
                .prepare_cached("SELECT id, hidden FROM watches WHERE name=? AND accounts=?")?
                .query_row([&key.name, &accounts(key)], |r| Ok((r.get::<_, i64>(0)?, r.get(1)?)))
                .optional()?;
            let Some((id, hidden)) = found else { return Ok(Watch::default()) };
            let skipped = self
                .db
                .prepare_cached("SELECT month FROM watch_skips WHERE watch_id=?")?
                .query_map([id], |r| month(r, 0))?
                .filter_map(rusqlite::Result::transpose)
                .collect::<rusqlite::Result<_>>()?;
            Ok(Watch { skipped, hidden })
        };
        read().map_err(storage)
    }

    fn hidden(&self) -> Result<Vec<RecurringKey>> {
        let read = || {
            let mut st = self.db.prepare_cached("SELECT name, accounts FROM watches WHERE hidden = 1 ORDER BY name")?;
            st.query_map([], |r| key(r.get(0)?, &r.get::<_, String>(1)?))?.collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn set_watch(&mut self, key: &RecurringKey, watch: &Watch) -> Result<()> {
        let mut write = || {
            let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute("DELETE FROM watches WHERE name=? AND accounts=?", [&key.name, &accounts(key)])?;
            if *watch != Watch::default() {
                tx.execute(
                    "INSERT INTO watches (name, accounts, hidden) VALUES (?,?,?)",
                    params![key.name, accounts(key), watch.hidden],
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
