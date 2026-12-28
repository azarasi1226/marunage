use crate::{Account, Ledger, Result};

impl Ledger {
    /// 選ぶときに出す科目
    pub fn accounts(&self) -> Result<Vec<Account>> {
        Ok(self.repo.accounts()?.into_iter().filter(|a| a.shown).collect())
    }
}
