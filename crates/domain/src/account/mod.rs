//! 勘定科目。
use crate::{Error, Result};

mod chart;
mod kind;
mod name;
mod place;
pub use chart::Chart;
pub use kind::{Kind, Role};
pub use name::AccountName;
pub use place::{Place, Statement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// まだ保存していなければ0
    pub id: i64,
    pub name: AccountName,
    /// 読みがな。自分で足した科目では空のことがある
    pub reading: String,
    pub kind: Kind,
    /// 決算書のどこに載るか。[`Place`] の番号
    pub place: i64,
    /// 自分で足した科目か
    pub own: bool,
    /// 計算で使う特別な科目の印
    pub role: Option<Role>,
    /// 選ぶときに出すか
    pub shown: bool,
}

impl Account {
    /// 家事按分を決められるのは、費用の科目だけ
    pub fn check_ratio(&self) -> Result<()> {
        if self.kind == Kind::Expense { Ok(()) } else { Err(Error::NotExpense) }
    }
}

pub fn find_account(accounts: &[Account], id: i64) -> Result<&Account> {
    accounts.iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)
}

/// 計算で使う特別な科目の番号
pub fn role_id(accounts: &[Account], role: Role) -> Result<i64> {
    accounts.iter().find(|a| a.role == Some(role)).map(|a| a.id).ok_or(Error::UnknownAccount)
}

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
