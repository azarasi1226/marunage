//! 家事按分の割合。
use super::{SqliteLedger, broken, closing::check_open, storage};
use domain::{BusinessRatio, Ratio, RatioRepository, Result};
use rusqlite::{OptionalExtension, TransactionBehavior, params};

impl RatioRepository for SqliteLedger {
    fn ratios(&self, year: u16) -> Result<Vec<Ratio>> {
        let read = || {
            self.db
                .prepare_cached(
                    "SELECT account_id, ratio_bp FROM business_ratios r JOIN accounts a ON a.id = r.account_id
                      WHERE year = (SELECT MAX(year) FROM business_ratios WHERE account_id = r.account_id AND year <= ?)
                      ORDER BY a.sort_order, a.id",
                )?
                .query_map([year], |r| Ok((r.get(0)?, BusinessRatio::from_bp(r.get(1)?).map_err(broken)?)))?
                .collect::<rusqlite::Result<_>>()
        };
        read().map_err(storage)
    }

    fn set_ratio(&mut self, year: u16, (account, ratio): Ratio) -> Result<()> {
        let ratio = ratio.bp();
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
}
