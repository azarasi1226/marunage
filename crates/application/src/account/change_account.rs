use super::{AccountInput, chart};
use crate::{AccountRepository, Result};

pub fn change_account(accounts: &mut dyn AccountRepository, id: i64, input: &AccountInput) -> Result<()> {
    let account = chart(accounts)?.change(id, &input.name, input.place, input.shown)?;
    accounts.save_account(&account).map(|_| ())
}
