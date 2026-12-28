//! 1年分の計算。使い始めの年から、順に繰り越す。
use super::{AutoEntry, AutoKind};
use crate::{Account, Action, Error, LineView, Ratio, Repository, Result, Side, account::role_id, text::year_of};
use domain::{Balances, Role, carry_over, private_share};

pub(crate) struct Share {
    account_id: i64,
    total: i64,
    business_bp: u16,
    private: i64,
}

pub(crate) struct Year {
    pub(crate) accounts: Vec<Account>,
    pub(crate) opening: Balances,
    pub(crate) first: bool,
    /// 年初の残高が、締めていない年から計算したものか
    pub(crate) provisional: bool,
    pub(crate) totals: Balances,
    pub(crate) shares: Vec<Share>,
}

impl Year {
    fn role(&self, role: Role) -> Result<i64> {
        role_id(&self.accounts, role)
    }

    /// 翌年に移す残高
    pub(crate) fn next(&self) -> Result<Balances> {
        let about = |id| self.accounts.iter().find(|a| a.id == id).map(|a| (a.kind, a.role));
        Ok(carry_over(&self.closing()?, about, self.role(Role::Capital)?))
    }

    /// 家事按分のあとの、年末の残高
    pub(crate) fn closing(&self) -> Result<Balances> {
        let mut closing = self.opening.clone();
        for (id, n) in &self.totals {
            *closing.entry(*id).or_default() += n;
        }
        let draw = self.role(Role::OwnerDraw)?;
        for Share { account_id, private, .. } in &self.shares {
            *closing.entry(*account_id).or_default() -= private;
            *closing.entry(draw).or_default() += private;
        }
        Ok(closing)
    }

    fn line(&self, id: i64, net: i64) -> Result<LineView> {
        let account = self.accounts.iter().find(|a| a.id == id).ok_or(Error::UnknownAccount)?;
        Ok(LineView {
            side: if net > 0 { Side::Debit } else { Side::Credit },
            account_id: id,
            account_name: account.name.clone(),
            amount: net.abs(),
        })
    }

    pub(crate) fn auto(&self, year: u16) -> Result<Vec<AutoEntry>> {
        let mut list = vec![];
        if !self.opening.is_empty() {
            let mut lines = vec![];
            for a in &self.accounts {
                if let Some(net) = self.opening.get(&a.id).filter(|n| **n != 0) {
                    lines.push(self.line(a.id, *net)?);
                }
            }
            lines.sort_by_key(|l| l.side == Side::Credit);
            let kind = if self.first { AutoKind::Opening } else { AutoKind::CarryOver };
            list.push(AutoEntry { kind, date: format!("{year}-01-01"), lines, share: None });
        }
        let draw = self.role(Role::OwnerDraw)?;
        for s in &self.shares {
            let mut lines = vec![self.line(draw, s.private)?, self.line(s.account_id, -s.private)?];
            lines.sort_by_key(|l| l.side == Side::Credit);
            let share = Some((s.total, s.business_bp));
            list.push(AutoEntry { kind: AutoKind::Share, date: format!("{year}-12-31"), lines, share });
        }
        Ok(list)
    }
}

pub(crate) fn load(repo: &dyn Repository, year: u16) -> Result<Year> {
    let accounts = repo.accounts()?;
    let shares = |year, totals: &Balances| -> Result<Vec<Share>> {
        let ratios = repo.ratios(year)?;
        let share = |(account_id, business_bp): Ratio| {
            let total = totals.get(&account_id).copied().unwrap_or(0);
            Share { account_id, total, business_bp, private: private_share(total, business_bp) }
        };
        Ok(ratios.into_iter().map(share).filter(|s| s.private != 0).collect())
    };
    let mut opening = Balances::new();
    let saved = repo.opening()?.filter(|e| e.action != Action::Delete);
    for l in saved.iter().flat_map(|e| &e.lines) {
        *opening.entry(l.account_id).or_default() += if l.side == Side::Debit { l.amount } else { -l.amount };
    }
    let start = match &saved {
        Some(e) => Some(year_of(&e.date)?),
        None => repo.first_year()?,
    };
    // 使い始めの年から1年ずつ繰り越して、その年の年初の残高を作る
    let start = start.unwrap_or(year);
    if year < start {
        opening.clear();
    }
    let mut from = start;
    // 締めた年があれば、そのとき保存した残高から始める
    if let Some(closed) = repo.closed_through()?.map(|y| y.min(year.saturating_sub(1))).filter(|y| *y >= start) {
        opening = repo.last_closing(closed)?.ok_or_else(|| Error::Storage("締めた残高がありません".into()))?;
        from = closed + 1;
    }
    let provisional = from < year;
    for y in from..year {
        let totals = repo.totals(y)?;
        let shares = shares(y, &totals)?;
        let past = Year { accounts: accounts.clone(), opening, first: false, provisional, totals, shares };
        opening = past.next()?;
    }
    let totals = repo.totals(year)?;
    let shares = shares(year, &totals)?;
    Ok(Year { opening, first: year == start, provisional, totals, shares, accounts })
}
