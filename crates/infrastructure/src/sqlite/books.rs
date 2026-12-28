//! 集計と、家事按分の割合。
use super::{SqliteLedger, storage};
use application::{Balances, BooksRepository, Ratio, Result};
use rusqlite::{OptionalExtension, TransactionBehavior, params};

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
}
