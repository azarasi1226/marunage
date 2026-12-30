//! 勘定科目。
use crate::{Account, AccountId, AccountRepository, Place, Result};
use domain::Chart;

mod accounts;
mod add_account;
mod all_accounts;
mod change_account;
mod delete_account;
mod find_accounts;
mod show_account;
mod usable_accounts;
pub(crate) use accounts::accounts;
pub(crate) use add_account::add_account;
pub(crate) use all_accounts::all_accounts;
pub(crate) use change_account::change_account;
pub(crate) use delete_account::delete_account;
pub(crate) use find_accounts::find_accounts;
pub(crate) use show_account::show_account;
pub(crate) use usable_accounts::usable_accounts;

/// 画面で入れた科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInput {
    pub name: String,
    pub place: Place,
    pub shown: bool,
}

fn chart(accounts: &dyn AccountRepository) -> Result<Chart> {
    Ok(Chart { accounts: accounts.accounts()? })
}

/// 「水道光熱費 / 普通預金」の形
pub(crate) fn accounts_label(accounts: &[Account], debits: &[AccountId], credits: &[AccountId]) -> String {
    let names = |ids: &[AccountId]| {
        let name = |id: &AccountId| accounts.iter().find(|a| a.id == *id).map_or("", |a| a.name.as_str());
        ids.iter().map(name).collect::<Vec<_>>().join("、")
    };
    format!("{} / {}", names(debits), names(credits))
}
