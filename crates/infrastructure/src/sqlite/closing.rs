//! 年の締め。
use super::{SqliteLedger, read_id, storage};
use domain::{AccountId, Balances, ClosingRepository, Result};
use rusqlite::{Connection, OptionalExtension, params};

pub(super) fn closed_through(db: &Connection) -> Result<Option<u16>> {
    db.query_row("SELECT MAX(year) FROM closed_years", [], |r| r.get(0)).map_err(storage)
}

/// 保存の直前に、締めた年でないか確かめる
pub(super) fn check_open(db: &Connection, year: u16) -> Result<()> {
    domain::check_open(closed_through(db)?, year)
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
                .query_map([id], |r| Ok((read_id(r, 0, AccountId::new)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()
                .map(Some)
        };
        read().map_err(storage)
    }

    fn close(&mut self, year: u16, next: &Balances) -> Result<()> {
        let tx = self.begin()?;
        check_open(&tx, year)?;
        // 締めの記録があると残高を足せないので、残高を先に入れる
        let id: i64 = tx.query_row("SELECT ifnull(MAX(id), 0) + 1 FROM closings", [], |r| r.get(0)).map_err(storage)?;
        for (account, amount) in next {
            tx.execute("INSERT INTO closing_balances VALUES (?,?,?)", params![id, account.get(), amount])
                .map_err(storage)?;
        }
        tx.execute("INSERT INTO closings (id, year, action) VALUES (?,?,'close')", params![id, year])
            .map_err(storage)?;
        tx.commit().map_err(storage)
    }

    fn reopen(&mut self, from: u16) -> Result<Vec<u16>> {
        let tx = self.begin()?;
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
