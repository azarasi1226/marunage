//! 勘定科目。
use crate::{AccountRepository, Result};
use domain::Chart;

mod accounts;
mod add_account;
mod all_accounts;
mod change_account;
mod delete_account;
mod find_accounts;
mod guess_place;
mod places;
mod places_for;
mod show_account;
pub(crate) use accounts::accounts;
pub(crate) use add_account::add_account;
pub(crate) use all_accounts::all_accounts;
pub(crate) use change_account::change_account;
pub(crate) use delete_account::delete_account;
pub(crate) use find_accounts::find_accounts;
pub(crate) use guess_place::guess_place;
pub(crate) use places::places;
pub(crate) use places_for::places_for;
pub(crate) use show_account::show_account;

/// 画面で入れた科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInput {
    pub name: String,
    pub place: i64,
    pub shown: bool,
}

fn chart(accounts: &dyn AccountRepository) -> Result<Chart> {
    Ok(Chart { accounts: accounts.accounts()?, places: accounts.places()? })
}
