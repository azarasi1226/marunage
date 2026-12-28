//! 勘定科目。
use crate::{Error, Kind, Ledger, Result, Role};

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: i64,
    pub name: String,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statement {
    /// 損益計算書
    Profit,
    /// 貸借対照表
    Balance,
}

/// 決算書の行。科目は必ずどれか1つに載る
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub id: i64,
    pub statement: Statement,
    /// 用紙の部分。経費、資産の部など。どの部分にも入らない行なら `None`
    pub section: Option<String>,
    /// 用紙の行の名前。`None` なら、科目の名前のまま載せる
    pub name: Option<String>,
}

/// 画面で入れた科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInput {
    pub name: String,
    pub place: i64,
    pub shown: bool,
}

/// 保存する科目
pub struct NewAccount {
    /// 直す科目。足すなら `None`
    pub id: Option<i64>,
    pub kind: Kind,
    pub name: String,
    pub reading: String,
    pub place: i64,
    pub shown: bool,
}

pub trait AccountRepository {
    /// 選ぶときに出さない科目も含めて、並び順に返す
    fn accounts(&self) -> Result<Vec<Account>>;
    /// 用紙の順に返す
    fn places(&self) -> Result<Vec<Place>>;
    fn save_account(&mut self, account: &NewAccount) -> Result<i64>;
    /// 使っていれば [`Error::AccountInUse`]
    fn delete_account(&mut self, id: i64) -> Result<()>;
}

impl Ledger {
    fn changeable(&self, id: i64) -> Result<Account> {
        let account = self.repo.accounts()?.into_iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)?;
        if account.role.is_some() { Err(Error::FixedAccount) } else { Ok(account) }
    }

    fn check_name(&self, id: Option<i64>, name: &str) -> Result<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::EmptyName);
        }
        if name.contains(|c: char| c.is_whitespace() || c.is_control() || "/+／＋".contains(c)) {
            return Err(Error::BadName);
        }
        if self.repo.accounts()?.iter().any(|a| Some(a.id) != id && a.name == name) {
            return Err(Error::TakenName);
        }
        Ok(name.to_owned())
    }

    fn check_place(&self, kind: Kind, place: i64) -> Result<()> {
        if self.places_for(kind)?.iter().any(|p| p.id == place) { Ok(()) } else { Err(Error::BadPlace) }
    }
}

pub(crate) fn role_id(accounts: &[Account], role: Role) -> Result<i64> {
    accounts.iter().find(|a| a.role == Some(role)).map(|a| a.id).ok_or(Error::UnknownAccount)
}
