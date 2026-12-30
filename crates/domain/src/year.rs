//! 1年分の計算。年初の残高と、その年の仕訳の合計から、年末の残高と自動の仕訳を作る。
//!
//! 残高は「借方の合計 − 貸方の合計」で持つ。資産と費用はプラス、負債・資本・収益はマイナスになる。
use crate::{Account, AccountId, BusinessRatio, Ratio, Result, Side, Standard, Stock, carry_over, standard_id};
use std::collections::{BTreeMap, BTreeSet};

/// 科目の番号ごとの残高
pub type Balances = BTreeMap<AccountId, i64>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoKind {
    /// 年初の在庫を、今年の費用に入れる
    OpeningStock,
    /// 年末の在庫を、今年の費用から外す
    ClosingStock,
    /// 家事按分
    Share,
    /// 使い始めの残高
    Opening,
    /// 前の年からの繰り越し
    CarryOver,
}

impl AutoKind {
    /// 1年分の仕訳のあとに入る、12月31日の仕訳か
    pub fn at_year_end(self) -> bool {
        matches!(self, Self::OpeningStock | Self::ClosingStock | Self::Share)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoLine {
    pub side: Side,
    pub account_id: AccountId,
    pub amount: i64,
}

/// 自動で計算した仕訳。保存しない
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoEntry {
    pub kind: AutoKind,
    pub date: String,
    pub lines: Vec<AutoLine>,
    /// 家事按分のもとにした、1年の合計と、仕事で使う割合
    pub share: Option<(i64, BusinessRatio)>,
}

struct Share {
    account_id: AccountId,
    total: i64,
    ratio: BusinessRatio,
    private: i64,
}

pub struct Year {
    year: u16,
    pub accounts: Vec<Account>,
    pub opening: Balances,
    /// 使い始めの年か
    first: bool,
    totals: Balances,
    shares: Vec<Share>,
    /// 年末の在庫。まだ数えていなければ `None`
    pub stock: Option<Stock>,
}

fn line(account_id: AccountId, net: i64) -> AutoLine {
    AutoLine { side: if net > 0 { Side::Debit } else { Side::Credit }, account_id, amount: net.abs() }
}

impl Year {
    pub fn new(
        year: u16,
        accounts: Vec<Account>,
        opening: Balances,
        first: bool,
        totals: Balances,
        ratios: Vec<Ratio>,
        stock: Option<Stock>,
    ) -> Self {
        let share = |(account_id, ratio): Ratio| {
            let total = totals.get(&account_id).copied().unwrap_or(0);
            Share { account_id, total, ratio, private: ratio.private_part(total) }
        };
        let shares = ratios.into_iter().map(share).filter(|s| s.private != 0).collect();
        Self { year, accounts, opening, first, totals, shares, stock }
    }

    fn id(&self, standard: Standard) -> Result<AccountId> {
        standard_id(&self.accounts, standard)
    }

    /// 売上原価の計算。商品の残高を費用に移してから、数えた在庫を商品に戻す。
    /// 数えるまでは何もしないので、年初の在庫はそのまま残る
    fn stock_entries(&self) -> Result<Vec<(AutoKind, Vec<AutoLine>)>> {
        let Some(stock) = self.stock else { return Ok(vec![]) };
        let goods = self.id(Standard::Stock)?;
        let held: i64 = [&self.opening, &self.totals].iter().filter_map(|b| b.get(&goods)).sum();
        let (start, end) = (self.id(Standard::OpeningStock)?, self.id(Standard::ClosingStock)?);
        let list = [
            (AutoKind::OpeningStock, vec![line(start, held), line(goods, -held)]),
            (AutoKind::ClosingStock, vec![line(goods, stock.yen()), line(end, -stock.yen())]),
        ];
        Ok(list.into_iter().filter(|(_, lines)| lines[0].amount != 0).collect())
    }

    /// 翌年に移す残高
    pub fn next(&self) -> Result<Balances> {
        let about = |id| self.accounts.iter().find(|a| a.id == id).map(|a| (a.kind, a.standard));
        Ok(carry_over(&self.closing()?, about, self.id(Standard::Capital)?))
    }

    /// 自動の仕訳も入れた、年末の残高
    pub fn closing(&self) -> Result<Balances> {
        let mut closing = self.opening.clone();
        for (id, n) in &self.totals {
            *closing.entry(*id).or_default() += n;
        }
        for l in self.stock_entries()?.into_iter().flat_map(|(_, lines)| lines) {
            *closing.entry(l.account_id).or_default() += l.side.sign() * l.amount;
        }
        let draw = self.id(Standard::OwnerDraw)?;
        for Share { account_id, private, .. } in &self.shares {
            *closing.entry(*account_id).or_default() -= private;
            *closing.entry(draw).or_default() += private;
        }
        Ok(closing)
    }

    /// 収益 − 費用。青色申告特別控除を引く前
    pub fn profit(&self) -> Result<i64> {
        let closing = self.closing()?;
        Ok(self.accounts.iter().filter(|a| a.kind.in_profit()).filter_map(|a| closing.get(&a.id)).map(|n| -n).sum())
    }

    /// 自動の分も含めて、この年の仕訳に出てくる科目。差し引き0円でも含める
    pub fn used(&self) -> Result<BTreeSet<AccountId>> {
        let auto = self.auto()?.into_iter().flat_map(|e| e.lines).map(|l| l.account_id);
        Ok(self.totals.keys().copied().chain(auto).collect())
    }

    pub fn auto(&self) -> Result<Vec<AutoEntry>> {
        let year = self.year;
        let mut list = vec![];
        if !self.opening.is_empty() {
            let mut lines = vec![];
            for a in &self.accounts {
                if let Some(net) = self.opening.get(&a.id).filter(|n| **n != 0) {
                    lines.push(line(a.id, *net));
                }
            }
            lines.sort_by_key(|l| l.side == Side::Credit);
            let kind = if self.first { AutoKind::Opening } else { AutoKind::CarryOver };
            list.push(AutoEntry { kind, date: format!("{year}-01-01"), lines, share: None });
        }
        for (kind, mut lines) in self.stock_entries()? {
            lines.sort_by_key(|l| l.side == Side::Credit);
            list.push(AutoEntry { kind, date: format!("{year}-12-31"), lines, share: None });
        }
        let draw = self.id(Standard::OwnerDraw)?;
        for s in &self.shares {
            let mut lines = vec![line(draw, s.private), line(s.account_id, -s.private)];
            lines.sort_by_key(|l| l.side == Side::Credit);
            let share = Some((s.total, s.ratio));
            list.push(AutoEntry { kind: AutoKind::Share, date: format!("{year}-12-31"), lines, share });
        }
        Ok(list)
    }
}
