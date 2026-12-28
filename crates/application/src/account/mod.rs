//! 勘定科目。
use crate::{Ledger, Result};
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

/// 画面で入れた科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInput {
    pub name: String,
    pub place: i64,
    pub shown: bool,
}
impl Ledger {
    fn chart(&self) -> Result<Chart> {
        Ok(Chart { accounts: self.store.accounts()?, places: self.store.places()? })
    }
}
