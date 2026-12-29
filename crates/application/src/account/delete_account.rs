use super::chart;
use crate::{AccountId, AccountRepository, Result};

/// 自分で足して、まだ使っていない科目だけを消せる
pub fn delete_account(accounts: &mut dyn AccountRepository, id: AccountId) -> Result<()> {
    chart(accounts)?.check_delete(id)?;
    accounts.delete_account(id)
}
