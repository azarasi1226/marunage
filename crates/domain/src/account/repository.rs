use super::{Account, NewAccount, Place};
use crate::{AccountId, Result};

pub trait AccountRepository {
    /// 選ぶときに出さない科目も含めて、並び順に返す
    fn accounts(&self) -> Result<Vec<Account>>;
    /// 用紙の順に返す
    fn places(&self) -> Result<Vec<Place>>;
    fn add_account(&mut self, account: &NewAccount) -> Result<AccountId>;
    fn save_account(&mut self, account: &Account) -> Result<()>;
    /// 使っていれば [`crate::Error::AccountInUse`]
    fn delete_account(&mut self, id: AccountId) -> Result<()>;
}
