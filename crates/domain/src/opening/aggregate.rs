use crate::{
    Account, AccountId, Action, Amount, Date, Entry, EntryBody, Error, Kind, Line, Result, Revision, Side, Standard,
    Summary, find_account, standard_id,
};

/// 使い始めの日に持っていた資産と負債。元入金は差額から計算する
pub struct OpeningBalance {
    year: u16,
    lines: Vec<Line>,
    capital: i64,
    capital_id: AccountId,
}

impl OpeningBalance {
    /// 初めて入れるときに並べておく科目
    pub const USUAL: [Standard; 4] = [Standard::Cash, Standard::Savings, Standard::Receivables, Standard::Payable];

    pub fn new(year: u16, items: &[(AccountId, Amount)], accounts: &[Account]) -> Result<Self> {
        let mut lines: Vec<Line> = vec![];
        let mut capital = 0;
        for (id, amount) in items {
            let account = find_account(accounts, *id)?;
            let side = match account.kind {
                _ if account.is_fixed() => return Err(Error::NotOpening),
                Kind::Asset => Side::Debit,
                Kind::Liability => Side::Credit,
                _ => return Err(Error::NotOpening),
            };
            if lines.iter().any(|l| l.account_id() == *id) {
                return Err(Error::SameAccount(account.name.to_string()));
            }
            lines.push(Line::new(side, *id, *amount));
            capital += account.kind.sign() * amount.yen();
        }
        Ok(Self { year, lines, capital, capital_id: standard_id(accounts, Standard::Capital)? })
    }

    /// 元入金。負債のほうが多ければマイナス
    pub fn capital(&self) -> i64 {
        self.capital
    }

    /// 保存する版。`old` は今ある版。変えるものがなければ `None`
    pub fn revision(self, old: Option<&Entry>) -> Result<Option<Revision>> {
        let deleted = old.is_some_and(|e| e.deleted);
        let body = self.body()?;
        let action = match (old, &body) {
            (None, None) => return Ok(None),
            (Some(_), None) if deleted => return Ok(None),
            (_, None) => Action::Delete,
            (None, _) => Action::Create,
            _ if deleted => Action::Restore,
            _ => Action::Update,
        };
        Ok(Some(Revision { opening: true, target: old.map(|e| (e.no, e.rev)), action, body, reason: None }))
    }

    fn body(self) -> Result<Option<EntryBody>> {
        let mut lines = self.lines;
        if lines.is_empty() {
            return Ok(None);
        }
        if self.capital != 0 {
            let side = if self.capital > 0 { Side::Credit } else { Side::Debit };
            lines.push(Line::new(side, self.capital_id, Amount::new(self.capital.abs())?));
        }
        EntryBody::new(Date::new(self.year, 1, 1)?, Summary::new("開始残高")?, None, lines).map(Some)
    }
}
