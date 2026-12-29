//! 勘定科目。
use crate::{AccountId, Balances, Error, Result};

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
    pub id: AccountId,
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

/// これから足す科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub name: AccountName,
    pub kind: Kind,
    pub place: i64,
    pub shown: bool,
}

impl Account {
    /// 計算だけで使い、人が変えられない科目か。商品は、開始残高や仕訳でも使う
    pub fn is_fixed(&self) -> bool {
        self.role.is_some_and(|r| r != Role::Stock)
    }

    /// 自動の仕訳だけが使う科目か。人やAIには選ばせない
    pub fn is_auto(&self) -> bool {
        matches!(self.role, Some(Role::OpeningStock | Role::ClosingStock))
    }

    /// 支払いに使う科目か。現金、預金、未払金と、自分で足して用紙の行に入れていないもの(電子マネーなど)
    pub fn is_wallet(&self, places: &[Place]) -> bool {
        let line = places.iter().find(|p| p.id == self.place).map(|p| p.name.as_deref());
        matches!(self.kind, Kind::Asset | Kind::Liability)
            && match line {
                Some(Some(name)) => ["現金", "当座預金", "その他の預金", "未払金"].contains(&name),
                Some(None) => self.own,
                None => false,
            }
    }

    /// 銀行やカードなどの明細がありそうな科目か。AIに、どの口座の明細かを選ばせるときに使う
    pub fn has_statement(&self) -> bool {
        self.shown && self.role.is_none() && matches!(self.kind, Kind::Asset | Kind::Liability)
    }

    /// 帳票に出す残高。ふつうに増えたときにプラスになる
    pub fn balance_in(&self, balances: &Balances) -> i64 {
        self.kind.sign() * balances.get(&self.id).copied().unwrap_or(0)
    }

    /// 家事按分を決められるのは、費用の科目だけ
    pub fn check_ratio(&self) -> Result<()> {
        if self.kind == Kind::Expense { Ok(()) } else { Err(Error::NotExpense) }
    }
}

pub fn find_account(accounts: &[Account], id: AccountId) -> Result<&Account> {
    accounts.iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)
}

/// 計算で使う特別な科目の番号
pub fn role_id(accounts: &[Account], role: Role) -> Result<AccountId> {
    accounts.iter().find(|a| a.role == Some(role)).map(|a| a.id).ok_or(Error::UnknownAccount)
}
