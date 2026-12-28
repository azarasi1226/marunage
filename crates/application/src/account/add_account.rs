use super::{AccountInput, chart};
use crate::{AccountRepository, Kind, Result};

pub fn add_account(accounts: &mut dyn AccountRepository, kind: Kind, input: &AccountInput) -> Result<i64> {
    let account = chart(accounts)?.add(kind, &input.name, input.place, input.shown)?;
    accounts.save_account(&account)
}
