use crate::{Ledger, Result};
use domain::{BusinessRatio, find_account};

impl Ledger {
    /// `percent` は仕事で使う割合。`35`、`33.3%` を読む。100なら按分しない
    pub fn set_ratio(&mut self, year: u16, account_id: i64, percent: &str) -> Result<()> {
        find_account(&self.store.accounts()?, account_id)?.check_ratio()?;
        self.store.set_ratio(year, (account_id, BusinessRatio::read(percent)?))
    }
}
