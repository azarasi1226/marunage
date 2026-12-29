//! 年末の在庫。
use super::{SqliteLedger, broken, closing::check_open, setting_log::log, storage};
use domain::{Result, Stock, StockRepository};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::json;

fn find(db: &Connection, year: u16) -> Result<Option<Stock>> {
    db.query_row("SELECT amount FROM stocks WHERE year=?", [year], |r| Stock::new(r.get(0)?).map_err(broken))
        .optional()
        .map_err(storage)
}

impl StockRepository for SqliteLedger {
    fn stock(&self, year: u16) -> Result<Option<Stock>> {
        find(&self.db, year)
    }

    fn set_stock(&mut self, year: u16, stock: Option<Stock>) -> Result<()> {
        let tx = self.begin()?;
        check_open(&tx, year)?;
        let old = find(&tx, year)?;
        if old == stock {
            return Ok(());
        }
        let (old, new) = (old.map(Stock::yen), stock.map(Stock::yen));
        match new {
            Some(n) => tx.execute(
                "INSERT INTO stocks (year, amount) VALUES (?1,?2) ON CONFLICT (year) DO UPDATE SET amount=?2",
                params![year, n],
            ),
            None => tx.execute("DELETE FROM stocks WHERE year=?", [year]),
        }
        .map_err(storage)?;
        let json = |yen| json!({"amount": yen}).to_string();
        log(&tx, "stocks", &year.to_string(), old.map(json), new.map(json))?;
        tx.commit().map_err(storage)
    }
}
