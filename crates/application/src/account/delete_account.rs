use super::chart;
use crate::{AccountRepository, Result};

/// 自分で足して、まだ使っていない科目だけを消せる
pub fn delete_account(accounts: &mut dyn AccountRepository, id: i64) -> Result<()> {
    chart(accounts)?.check_delete(id)?;
    accounts.delete_account(id)
}
