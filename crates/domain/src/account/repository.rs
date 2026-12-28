use super::{Account, Place};
use crate::Result;

pub trait AccountRepository {
    /// 選ぶときに出さない科目も含めて、並び順に返す
    fn accounts(&self) -> Result<Vec<Account>>;
    /// 用紙の順に返す
    fn places(&self) -> Result<Vec<Place>>;
    /// 番号が0なら足し、あれば直す。科目の番号を返す
    fn save_account(&mut self, account: &Account) -> Result<i64>;
    /// 使っていれば [`crate::Error::AccountInUse`]
    fn delete_account(&mut self, id: i64) -> Result<()>;
}
