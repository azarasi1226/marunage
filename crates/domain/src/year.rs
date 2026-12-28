//! 1年分の計算。年初の残高と、その年の仕訳の合計から、年末の残高と自動の仕訳を作る。
//!
//! 残高は「借方の合計 − 貸方の合計」で持つ。資産と費用はプラス、負債・資本・収益はマイナスになる。
use crate::{Account, BusinessRatio, EntryLine, Ratio, Result, Role, Side, carry_over, find_account, role_id};
use std::collections::BTreeMap;

/// 科目の番号ごとの残高
pub type Balances = BTreeMap<i64, i64>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoKind {
    /// 家事按分
    Share,
    /// 使い始めの残高
    Opening,
    /// 前の年からの繰り越し
    CarryOver,
}

/// 自動で計算した仕訳。保存しない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoEntry {
    pub kind: AutoKind,
    pub date: String,
    pub lines: Vec<EntryLine>,
    /// 家事按分のもとにした、1年の合計と、仕事で使う割合
    pub share: Option<(i64, BusinessRatio)>,
}

struct Share {
    account_id: i64,
    total: i64,
    ratio: BusinessRatio,
    private: i64,
}

pub struct Year {
    pub accounts: Vec<Account>,
    pub opening: Balances,
    /// 使い始めの年か
    first: bool,
    totals: Balances,
    shares: Vec<Share>,
}

impl Year {
    pub fn new(accounts: Vec<Account>, opening: Balances, first: bool, totals: Balances, ratios: Vec<Ratio>) -> Self {
        let share = |(account_id, ratio): Ratio| {
            let total = totals.get(&account_id).copied().unwrap_or(0);
            Share { account_id, total, ratio, private: ratio.private_part(total) }
        };
        let shares = ratios.into_iter().map(share).filter(|s| s.private != 0).collect();
        Self { accounts, opening, first, totals, shares }
    }

    fn role(&self, role: Role) -> Result<i64> {
        role_id(&self.accounts, role)
    }

    /// 翌年に移す残高
    pub fn next(&self) -> Result<Balances> {
        let about = |id| self.accounts.iter().find(|a| a.id == id).map(|a| (a.kind, a.role));
        Ok(carry_over(&self.closing()?, about, self.role(Role::Capital)?))
    }

    /// 家事按分のあとの、年末の残高
    pub fn closing(&self) -> Result<Balances> {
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

    fn line(&self, id: i64, net: i64) -> Result<EntryLine> {
        let account = find_account(&self.accounts, id)?;
        Ok(EntryLine {
            side: if net > 0 { Side::Debit } else { Side::Credit },
            account_id: id,
            account_name: account.name.to_string(),
            amount: net.abs(),
        })
    }

    pub fn auto(&self, year: u16) -> Result<Vec<AutoEntry>> {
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
            let share = Some((s.total, s.ratio));
            list.push(AutoEntry { kind: AutoKind::Share, date: format!("{year}-12-31"), lines, share });
        }
        Ok(list)
    }
}
