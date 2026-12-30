use crate::{Account, AccountRepository, Result};

/// 仕訳に使える科目。候補に出さない科目も含む。自動の仕訳だけが使う科目は含まない
pub fn usable_accounts(accounts: &dyn AccountRepository) -> Result<Vec<Account>> {
    Ok(accounts.accounts()?.into_iter().filter(|a| !a.is_auto()).collect())
}
