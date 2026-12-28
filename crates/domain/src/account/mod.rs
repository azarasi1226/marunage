//! 勘定科目。
use crate::{Error, Result};

mod chart;
mod kind;
mod name;
mod place;
mod repository;
pub use chart::Chart;
pub use kind::{Kind, Role};
pub use name::AccountName;
pub use place::{Place, Statement};
pub use repository::AccountRepository;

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
