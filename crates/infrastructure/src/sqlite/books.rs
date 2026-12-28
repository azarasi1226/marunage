//! 集計と、家事按分の割合。
use super::{SqliteLedger, storage};
use application::{Balances, BooksRepository, Error, Ratio, Result};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

fn closed_through(db: &Connection) -> Result<Option<u16>> {
    db.query_row("SELECT MAX(year) FROM closed_years", [], |r| r.get(0)).map_err(storage)
}

/// 締めた年なら止める
pub(super) fn check_open(db: &Connection, year: u16) -> Result<()> {
    if closed_through(db)?.is_some_and(|y| year <= y) { Err(Error::Closed(year)) } else { Ok(()) }
}

impl BooksRepository for SqliteLedger {
    fn totals(&self, year: u16) -> Result<Balances> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT account_id, SUM(CASE side WHEN 'debit' THEN amount ELSE -amount END)
                       FROM current_lines WHERE kind='normal' AND date BETWEEN ? AND ? GROUP BY account_id",
                )?
                .query_map([format!("{year}-01-01"), format!("{year}-12-31")], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn first_year(&self) -> Result<Option<u16>> {
        let sql = "SELECT CAST(substr(MIN(date), 1, 4) AS INTEGER) FROM current_entries WHERE kind='normal'";
        self.db.query_row(sql, [], |r| r.get(0)).map_err(storage)
    }

    fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT account_id, ratio_bp FROM business_ratios r JOIN accounts a ON a.id = r.account_id
                      WHERE year = (SELECT MAX(year) FROM business_ratios WHERE account_id = r.account_id AND year <= ?)
                      ORDER BY a.sort_order, a.id",
                )?
                .query_map([year], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn set_ratio(&mut self, year: u16, (account, ratio): Ratio) -> Result<()> {
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
        check_open(&tx, year)?;
        let old: Option<u16> = tx
            .query_row(
                "SELECT ratio_bp FROM business_ratios WHERE year=? AND account_id=?",
                params![year, account],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage)?;
        if old == Some(ratio) {
            return Ok(());
        }
        tx.execute(
            "INSERT INTO business_ratios (year, account_id, ratio_bp) VALUES (?1,?2,?3)
             ON CONFLICT (year, account_id) DO UPDATE SET ratio_bp=?3",
            params![year, account, ratio],
        )
        .and_then(|_| {
            tx.execute(
                "INSERT INTO setting_log (target, target_key, before_json, after_json)
                 VALUES ('business_ratios', ?1 || '/' || ?2,
                         iif(?3 IS NULL, NULL, json_object('ratio_bp', ?3)), json_object('ratio_bp', ?4))",
                params![year, account, old, ratio],
            )
        })
        .map_err(storage)?;
        tx.commit().map_err(storage)
    }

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
