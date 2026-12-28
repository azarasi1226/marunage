//! 帳簿と決算書のもとになる集計。
use super::{SqliteLedger, storage};
use application::{ReportRepository, Result};
use domain::Balances;

impl ReportRepository for SqliteLedger {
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
}
