use crate::{Account, AccountRepository, Result};

/// 選ぶときに出す科目
pub fn accounts(accounts: &dyn AccountRepository) -> Result<Vec<Account>> {
    Ok(accounts.accounts()?.into_iter().filter(|a| a.shown).collect())
}
