use super::{AccountId, AccountName, Kind, Place, Standard};
use crate::{Balances, Error, Result, Side};

/// 勘定科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: AccountId,
    pub name: AccountName,
    /// 読みがな。自分で足した科目では空のことがある
    pub reading: String,
    pub kind: Kind,
    /// 決算書のどこに載るか
    pub place: Place,
    /// はじめからある科目なら、そのどれか。自分で足した科目なら `None`
    pub standard: Option<Standard>,
    /// 選ぶときに出すか
    pub shown: bool,
}

/// これから足す科目
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAccount {
    pub name: AccountName,
    pub kind: Kind,
    pub place: Place,
    pub shown: bool,
}

impl Account {
    /// 自分で足した科目か
    pub fn is_own(&self) -> bool {
        self.standard.is_none()
    }

    pub fn is(&self, standard: Standard) -> bool {
        self.standard == Some(standard)
    }

    /// 残高を自動で計算する科目か。事業主貸、事業主借、元入金、期首と期末の商品棚卸高
    pub fn is_fixed(&self) -> bool {
        self.standard.is_some_and(|s| s.is_owner() || s.is_auto() || s == Standard::Capital)
    }

    /// 自動の仕訳だけが使う科目か。人やAIには選ばせない
    pub fn is_auto(&self) -> bool {
        self.standard.is_some_and(Standard::is_auto)
    }

    /// 支払いに使う科目か。現金、預金、未払金と、自分で足して用紙の行に入れていないもの(電子マネーなど)
    pub fn is_wallet(&self) -> bool {
        match self.place {
            Place::Cash | Place::CheckingDeposit | Place::OtherDeposit | Place::Payable => true,
            Place::OwnAsset | Place::OwnDebt => self.is_own(),
            _ => false,
        }
    }

    /// `side` にあるとき、何で払ったか(受け取ったか)を表す科目か。
    /// 現金や口座、事業主貸と事業主借と、あとで受け取る売上、あとで払う仕入れ
    pub fn moves_money(&self, side: Side) -> bool {
        let later = match side {
            Side::Debit => [Place::Receivables, Place::NotesReceivable],
            Side::Credit => [Place::TradePayable, Place::NotesPayable],
        };
        self.is_wallet() || self.standard.is_some_and(Standard::is_owner) || later.contains(&self.place)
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

/// はじめからある科目
pub fn find_standard(accounts: &[Account], standard: Standard) -> Result<&Account> {
    accounts.iter().find(|a| a.is(standard)).ok_or(Error::UnknownAccount)
}

/// はじめからある科目の番号
pub fn standard_id(accounts: &[Account], standard: Standard) -> Result<AccountId> {
    find_standard(accounts, standard).map(|a| a.id)
}

/// AIが答えた名前の科目。AIとは番号でなく名前でやり取りする。プログラムが科目を決めて使うときは [`find_standard`]
pub fn find_named<'a>(accounts: &'a [Account], name: &str) -> Option<&'a Account> {
    accounts.iter().find(|a| a.name == name.trim())
}
