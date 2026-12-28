//! 年末の在庫。
use super::{SqliteLedger, broken, closing::check_open, storage};
use domain::{Result, Stock, StockRepository};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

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
        let tx = self.db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(storage)?;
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
        .and_then(|_| {
            tx.execute(
                "INSERT INTO setting_log (target, target_key, before_json, after_json)
                 VALUES ('stocks', ?1, iif(?2 IS NULL, NULL, json_object('amount', ?2)),
                                       iif(?3 IS NULL, NULL, json_object('amount', ?3)))",
                params![year.to_string(), old, new],
            )
        })
        .map_err(storage)?;
        tx.commit().map_err(storage)
    }
}
