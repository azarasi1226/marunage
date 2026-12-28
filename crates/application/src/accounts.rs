//! 勘定科目。探す、足す、直す、消す。
use crate::{Account, Error, Ledger, Result, half_width};
use domain::Kind;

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
    /// 用紙の順に返す
    fn places(&self) -> Result<Vec<Place>>;
    fn save_account(&mut self, account: &NewAccount) -> Result<i64>;
    /// 使っていれば [`Error::AccountInUse`]
    fn delete_account(&mut self, id: i64) -> Result<()>;
}

impl Ledger {
    /// 選ぶときに出さない科目も含めた全部
    pub fn all_accounts(&self) -> Result<Vec<Account>> {
        self.repo.accounts()
    }

    /// 名前か読みに `text` を含む科目。ふだん選ぶ科目を先に返す。
    /// 空なら、選ぶときに出す科目だけを返す
    pub fn find_accounts(&self, text: &str) -> Result<Vec<Account>> {
        let text = hiragana(&half_width(text));
        let mut hits = self.repo.accounts()?;
        hits.retain(|a| {
            if text.is_empty() { a.shown } else { hiragana(&a.name).contains(&text) || a.reading.contains(&text) }
        });
        hits.sort_by_key(|a| !a.shown);
        Ok(hits)
    }

    pub fn places(&self) -> Result<Vec<Place>> {
        self.repo.places()
    }

    /// 自分で足した科目を載せられる場所。最初の1つが、ほかに当てはまらないときの場所
    pub fn places_for(&self, kind: Kind) -> Result<Vec<Place>> {
        let accounts = self.repo.accounts()?;
        let mut places = self.repo.places()?;
        let fixed = |p: &Place| accounts.iter().any(|a| a.role.is_some() && a.place == p.id);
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
        Ok(places)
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
        let mut places = self.places_for(kind)?;
        let at = places.iter().position(|p| line.is_some() && p.name.as_deref() == line).unwrap_or(0);
        if places.is_empty() { Err(Error::FixedAccount) } else { Ok(places.swap_remove(at)) }
    }

    pub fn add_account(&mut self, kind: Kind, input: &AccountInput) -> Result<i64> {
        if kind == Kind::Equity {
            return Err(Error::FixedAccount);
        }
        let name = self.check_name(None, &input.name)?;
        self.check_place(kind, input.place)?;
        self.repo.save_account(&NewAccount {
            id: None,
            kind,
            name,
            reading: String::new(),
            place: input.place,
            shown: input.shown,
        })
    }

    /// 載る場所を変えられるのは、自分で足した科目だけ
    pub fn change_account(&mut self, id: i64, input: &AccountInput) -> Result<()> {
        let old = self.changeable(id)?;
        let name = self.check_name(Some(id), &input.name)?;
        if input.place != old.place {
            if !old.own {
                return Err(Error::BadPlace);
            }
            self.check_place(old.kind, input.place)?;
        }
        // 名前を変えたら、前の読みでは探せないようにする
        let reading = if name == old.name { old.reading } else { String::new() };
        let (kind, place, shown) = (old.kind, input.place, input.shown);
        self.repo.save_account(&NewAccount { id: Some(id), kind, name, reading, place, shown }).map(|_| ())
    }

    /// 次から選ぶときに出す。検索で見つけた科目を使ったときに呼ぶ
    pub fn show_account(&mut self, id: i64) -> Result<()> {
        let a = self.repo.accounts()?.into_iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)?;
        if a.shown {
            return Ok(());
        }
        self.change_account(id, &AccountInput { name: a.name, place: a.place, shown: true })
    }

    /// 自分で足して、まだ使っていない科目だけを消せる
    pub fn delete_account(&mut self, id: i64) -> Result<()> {
        if !self.changeable(id)?.own {
            return Err(Error::FixedAccount);
        }
        self.repo.delete_account(id)
    }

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

/// カタカナで打っても読みで探せるようにする
fn hiragana(s: &str) -> String {
    let shift = |c| match c {
        'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    };
    s.chars().map(shift).collect()
}
