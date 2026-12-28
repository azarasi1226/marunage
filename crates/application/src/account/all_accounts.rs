use crate::{Account, AccountRepository, Result};

/// 選ぶときに出さない科目も含めた全部
pub fn all_accounts(accounts: &dyn AccountRepository) -> Result<Vec<Account>> {
    accounts.accounts()
}
