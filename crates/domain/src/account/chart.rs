use super::{Account, AccountName, Kind, NewAccount, Place, find_account};
use crate::{AccountId, Error, Result};

/// 科目の一覧と、決算書の行。1つの科目だけでは決められない決まりを守る
pub struct Chart {
    pub accounts: Vec<Account>,
    pub places: Vec<Place>,
}

impl Chart {
    /// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
    pub fn places_for(&self, kind: Kind) -> Vec<Place> {
        let accounts = &self.accounts;
        let mut places = self.places.clone();
        let fixed = |p: &Place| accounts.iter().any(|a| a.is_fixed() && a.place == p.id);
        let part = own_part(kind);
        // 用紙の行には、同じ分類の標準の科目が載る。収益に空欄はないので、売上に合計する
        let used = |p: &Place| accounts.iter().any(|a| !a.own && a.kind == kind && a.place == p.id);
        places.retain(|p| match kind {
            Kind::Equity => false,
            Kind::Revenue => p.name.as_deref() == Some(SALES),
            _ if p.name.is_none() => p.section.as_deref() == part,
            _ => used(p) && !fixed(p),
        });
        places.sort_by_key(|p| p.name.is_some());
        places
    }

    /// 名前から見当を付けた、決算書の場所
    pub fn guess_place(&self, kind: Kind, name: &str) -> Result<Place> {
        let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
        let line = match kind {
            Kind::Expense if has(&["仕入"]) => Some("仕入金額"),
            Kind::Asset if has(&["銀行", "預金", "信金", "口座"]) => Some("その他の預金"),
            Kind::Liability if has(&["カード", "未払"]) => Some("未払金"),
            Kind::Liability if has(&["ローン", "借入"]) => Some("借入金"),
            _ => None,
        };
        let mut places = self.places_for(kind);
        let at = places.iter().position(|p| line.is_some() && p.name.as_deref() == line).unwrap_or(0);
        if places.is_empty() { Err(Error::FixedAccount) } else { Ok(places.swap_remove(at)) }
    }

    /// 足す科目を作る
    pub fn add(&self, kind: Kind, name: &str, place: i64, shown: bool) -> Result<NewAccount> {
        if kind == Kind::Equity {
            return Err(Error::FixedAccount);
        }
        let name = self.unused_name(None, name)?;
        self.check_place(kind, place)?;
        Ok(NewAccount { name, kind, place, shown })
    }

    /// 直した科目を作る。載る場所を変えられるのは、自分で足した科目だけ
    pub fn change(&self, id: AccountId, name: &str, place: i64, shown: bool) -> Result<Account> {
        let old = self.changeable(id)?;
        let name = self.unused_name(Some(id), name)?;
        if place != old.place {
            if !old.own {
                return Err(Error::BadPlace);
            }
            self.check_place(old.kind, place)?;
        }
        // 名前を変えたら、前の読みでは探せないようにする
        let reading = if name == old.name { old.reading.clone() } else { String::new() };
        Ok(Account { name, reading, place, shown, ..old.clone() })
    }

    /// 消せるのは、自分で足した科目だけ
    pub fn check_delete(&self, id: AccountId) -> Result<()> {
        if self.changeable(id)?.own { Ok(()) } else { Err(Error::FixedAccount) }
    }

    fn changeable(&self, id: AccountId) -> Result<&Account> {
        let account = find_account(&self.accounts, id)?;
        if account.is_fixed() { Err(Error::FixedAccount) } else { Ok(account) }
    }

    fn unused_name(&self, id: Option<AccountId>, name: &str) -> Result<AccountName> {
        let name = AccountName::new(name)?;
        if self.accounts.iter().any(|a| Some(a.id) != id && a.name == name) { Err(Error::TakenName) } else { Ok(name) }
    }

    fn check_place(&self, kind: Kind, place: i64) -> Result<()> {
        if self.places_for(kind).iter().any(|p| p.id == place) { Ok(()) } else { Err(Error::BadPlace) }
    }
}

const SALES: &str = "売上(収入)金額";

/// 用紙に行がない科目を、自分の名前で載せる部分
fn own_part(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Expense => Some("経費"),
        Kind::Asset => Some("資産の部"),
        Kind::Liability => Some("負債の部"),
        Kind::Revenue | Kind::Equity => None,
    }
}
