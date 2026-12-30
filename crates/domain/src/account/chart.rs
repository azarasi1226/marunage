use super::{Account, AccountName, Kind, NewAccount, Place, Standard, find_account};
use crate::{AccountId, Error, Result};

/// 科目の一覧。1つの科目だけでは決められない決まりを守る
pub struct Chart {
    pub accounts: Vec<Account>,
}

impl Chart {
    /// 足す科目を作る
    pub fn add(&self, kind: Kind, name: &str, place: Place, shown: bool) -> Result<NewAccount> {
        if kind == Kind::Equity {
            return Err(Error::FixedAccount);
        }
        let name = self.unused_name(None, name)?;
        check_place(kind, place)?;
        Ok(NewAccount { name, kind, place, shown })
    }

    /// 直した科目を作る。名前と載る場所を変えられるのは、自分で足した科目だけ
    pub fn change(&self, id: AccountId, name: &str, place: Place, shown: bool) -> Result<Account> {
        let old = self.changeable(id)?;
        let name = self.unused_name(Some(id), name)?;
        if !old.is_own() && name != old.name {
            return Err(Error::StandardName);
        }
        if place != old.place {
            if !old.is_own() {
                return Err(Error::BadPlace);
            }
            check_place(old.kind, place)?;
        }
        Ok(Account { name, place, shown, ..old.clone() })
    }

    /// 消せるのは、自分で足した科目だけ
    pub fn check_delete(&self, id: AccountId) -> Result<()> {
        if self.changeable(id)?.is_own() { Ok(()) } else { Err(Error::FixedAccount) }
    }

    fn changeable(&self, id: AccountId) -> Result<&Account> {
        let account = find_account(&self.accounts, id)?;
        if account.is_fixed() { Err(Error::FixedAccount) } else { Ok(account) }
    }

    fn unused_name(&self, id: Option<AccountId>, name: &str) -> Result<AccountName> {
        let name = AccountName::new(name)?;
        if self.accounts.iter().any(|a| Some(a.id) != id && a.name == name) { Err(Error::TakenName) } else { Ok(name) }
    }
}

fn check_place(kind: Kind, place: Place) -> Result<()> {
    if places_for(kind).contains(&place) { Ok(()) } else { Err(Error::BadPlace) }
}

/// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
pub fn places_for(kind: Kind) -> Vec<Place> {
    // 用紙に行がない科目を、自分の名前で載せるところ。収益に空欄はないので、売上に合計する
    let own = match kind {
        Kind::Expense => Place::OwnCost,
        Kind::Asset => Place::OwnAsset,
        Kind::Liability => Place::OwnDebt,
        Kind::Revenue => return vec![Place::Sales],
        Kind::Equity => return vec![],
    };
    // 用紙の行には、同じ分類のはじめからある科目が載る。自動で計算する行には載せない
    let at = |p: Place| Standard::ALL.iter().filter(move |s| s.place() == p);
    let open = |p: Place| at(p).any(|s| s.kind() == kind) && !at(p).any(|s| s.is_owner() || s.is_auto());
    let lines = Place::ALL.iter().copied().filter(|p| p.name().is_some() && open(*p));
    [own].into_iter().chain(lines).collect()
}

/// 名前から見当を付けた、決算書の場所
pub fn guess_place(kind: Kind, name: &str) -> Result<Place> {
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    match kind {
        Kind::Expense if has(&["仕入"]) => Ok(Place::Purchases),
        Kind::Asset if has(&["銀行", "預金", "信金", "口座"]) => Ok(Place::OtherDeposit),
        Kind::Liability if has(&["カード", "未払"]) => Ok(Place::Payable),
        Kind::Liability if has(&["ローン", "借入"]) => Ok(Place::Borrowings),
        _ => places_for(kind).first().copied().ok_or(Error::FixedAccount),
    }
}
