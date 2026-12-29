use crate::sqlite::{SqliteLedger, days, read_id, storage};
use application::{Result, TotalsQueryService};
use domain::{AccountId, Balances};

impl TotalsQueryService for SqliteLedger {
    fn totals(&self, year: u16) -> Result<Balances> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT account_id, SUM(CASE side WHEN 'debit' THEN amount ELSE -amount END)
                       FROM current_lines WHERE kind='normal' AND date BETWEEN ? AND ? GROUP BY account_id",
                )?
                .query_map(days(year, year), |r| Ok((read_id(r, 0, AccountId::new)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }
}
