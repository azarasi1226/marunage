use crate::sqlite::{SqliteLedger, storage};
use application::{Result, TotalsQueryService};
use domain::Balances;

impl TotalsQueryService for SqliteLedger {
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
}
