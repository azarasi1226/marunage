use crate::{AccountRepository, Result, SourceRepository};
use domain::find_account;

/// 何で払ったかを決める
pub fn choose_wallet(
    store: &mut (impl SourceRepository + AccountRepository + ?Sized),
    id: i64,
    account_id: i64,
) -> Result<()> {
    let mut source = store.find_source(id)?;
    let accounts = store.accounts()?;
    source.choose_account(find_account(&accounts, account_id)?)?;
    store.save_source(&source).map(|_| ())
}
