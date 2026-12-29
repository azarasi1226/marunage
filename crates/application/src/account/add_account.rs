use super::{AccountInput, chart};
use crate::{AccountId, AccountRepository, Kind, Result};

pub fn add_account(accounts: &mut dyn AccountRepository, kind: Kind, input: &AccountInput) -> Result<AccountId> {
    let account = chart(accounts)?.add(kind, &input.name, input.place, input.shown)?;
    accounts.add_account(&account)
}
