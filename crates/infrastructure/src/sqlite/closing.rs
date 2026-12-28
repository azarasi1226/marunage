//! 年の締め。
use super::{SqliteLedger, storage};
use application::{Balances, ClosingRepository, Error, Result};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

fn closed_through(db: &Connection) -> Result<Option<u16>> {
    db.query_row("SELECT MAX(year) FROM closed_years", [], |r| r.get(0)).map_err(storage)
}

/// 締めた年なら止める
pub(super) fn check_open(db: &Connection, year: u16) -> Result<()> {
    if closed_through(db)?.is_some_and(|y| year <= y) { Err(Error::Closed(year)) } else { Ok(()) }
}

impl ClosingRepository for SqliteLedger {
    fn closed_through(&self) -> Result<Option<u16>> {
        closed_through(&self.db)
    }

    fn last_closing(&self, year: u16) -> Result<Option<Balances>> {
        let read = || {
            let sql = "SELECT id FROM closings WHERE year=? AND action='close' ORDER BY id DESC LIMIT 1";
            let Some(id) = self.db.query_row(sql, [year], |r| r.get::<_, i64>(0)).optional()? else { return Ok(None) };
            self.db
                .prepare_cached("SELECT account_id, amount FROM closing_balances WHERE closing_id=?")?
                .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()
                .map(Some)
        };
        read().map_err(storage)
    }

    fn close(&mut self, year: u16, next: &Balances) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        check_open(&tx, year)?;
        tx.execute("INSERT INTO closings (year, action) VALUES (?,'close')", [year]).map_err(storage)?;
        let id = tx.last_insert_rowid();
        for (account, amount) in next {
            tx.execute("INSERT INTO closing_balances VALUES (?,?,?)", params![id, account, amount]).map_err(storage)?;
        }
        tx.commit().map_err(storage)
    }

    fn reopen(&mut self, from: u16) -> Result<Vec<u16>> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        let years: Vec<u16> = tx
            .prepare_cached("SELECT year FROM closed_years WHERE year >= ? ORDER BY year")
            .and_then(|mut st| st.query_map([from], |r| r.get(0))?.collect())
            .map_err(storage)?;
        for year in &years {
            tx.execute("INSERT INTO closings (year, action) VALUES (?,'reopen')", [year]).map_err(storage)?;
        }
        tx.commit().map_err(storage)?;
        Ok(years)
    }
}
