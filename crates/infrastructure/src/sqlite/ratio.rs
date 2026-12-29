//! 家事按分の割合。
use super::{SqliteLedger, broken, closing::check_open, read_id, setting_log::log, storage};
use domain::{AccountId, BusinessRatio, Ratio, RatioRepository, Result};
use rusqlite::{OptionalExtension, params};
use serde_json::json;

impl RatioRepository for SqliteLedger {
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT account_id, ratio_bp FROM business_ratios r JOIN accounts a ON a.id = r.account_id
                      WHERE year = (SELECT MAX(year) FROM business_ratios WHERE account_id = r.account_id AND year <= ?)
                      ORDER BY a.sort_order, a.id",
                )?
                .query_map([year], |r| {
                    Ok((read_id(r, 0, AccountId::new)?, BusinessRatio::from_bp(r.get(1)?).map_err(broken)?))
                })?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn set_ratio(&mut self, year: u16, (account, ratio): Ratio) -> Result<()> {
        let ratio = ratio.bp();
        let tx = self.begin()?;
        check_open(&tx, year)?;
        let old: Option<u16> = tx
            .query_row(
                "SELECT ratio_bp FROM business_ratios WHERE year=? AND account_id=?",
                params![year, account.get()],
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
            params![year, account.get(), ratio],
        )
        .map_err(storage)?;
        let json = |bp| json!({"ratio_bp": bp}).to_string();
        log(&tx, "business_ratios", &format!("{year}/{account}"), old.map(json), Some(json(ratio)))?;
        tx.commit().map_err(storage)
    }
}
