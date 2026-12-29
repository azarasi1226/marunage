use super::{AccountInput, chart};
use crate::{AccountId, AccountRepository, Result};

pub fn change_account(accounts: &mut dyn AccountRepository, id: AccountId, input: &AccountInput) -> Result<()> {
    let account = chart(accounts)?.change(id, &input.name, input.place, input.shown)?;
    accounts.save_account(&account)
}
