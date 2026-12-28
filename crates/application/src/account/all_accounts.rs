use crate::{Account, Ledger, Result};

impl Ledger {
    /// 選ぶときに出さない科目も含めた全部
    pub fn all_accounts(&self) -> Result<Vec<Account>> {
        self.store.accounts()
    }
}
