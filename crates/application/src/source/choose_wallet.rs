use crate::{AccountRepository, Result, SourceRepository};
use domain::{Role, find_account, role_id};

/// どの口座やカードかを決める。`None` なら、個人のお金
pub fn choose_wallet(
    store: &mut (impl SourceRepository + AccountRepository + ?Sized),
    id: i64,
    account_id: Option<i64>,
) -> Result<()> {
    let mut source = store.find_source(id)?;
    let accounts = store.accounts()?;
    let id = account_id.map_or_else(|| role_id(&accounts, Role::OwnerLoan), Ok)?;
    source.choose_account(find_account(&accounts, id)?)?;
    store.save_source(&source).map(|_| ())
}
