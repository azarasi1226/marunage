//! 自動で計算するもの。家事按分と、翌年への繰り越し。
//!
//! 残高は「借方の合計 − 貸方の合計」で持つ。資産と費用はプラス、負債・資本・収益はマイナスになる。
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Asset,
    Liability,
    Equity,
    Revenue,
    Expense,
}

impl Kind {
    /// 損益計算書に載るか
    pub fn in_profit(self) -> bool {
        matches!(self, Self::Revenue | Self::Expense)
    }
    /// 帳票に出すときの符号。どの分類も、ふつうに増えたときにプラスになる
    pub fn sign(self) -> i64 {
        if matches!(self, Self::Asset | Self::Expense) { 1 } else { -1 }
    }
}

/// 計算で使う特別な科目
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 事業主貸
    OwnerDraw,
    /// 事業主借
    OwnerLoan,
    /// 元入金
    Capital,
}

/// 科目の番号ごとの残高
pub type Balances = BTreeMap<i64, i64>;

/// 費用のうち、経費にならない私用分。`business_bp` は仕事で使う割合(35%なら3500)。
/// 割り切れないときは、経費にする側の1円未満を切り捨てる
pub fn private_share(total: i64, business_bp: u16) -> i64 {
    let business = i128::from(total.abs()) * i128::from(business_bp.min(10_000)) / 10_000;
    let private = total.abs() - business as i64;
    if total < 0 { -private } else { private }
}

/// 期末の残高から、翌年1月1日の残高を作る。
/// 資産と負債だけを移し、事業主貸・事業主借と利益は、差額の元入金にまとまる
pub fn carry_over(closing: &Balances, about: impl Fn(i64) -> Option<(Kind, Option<Role>)>, capital: i64) -> Balances {
    let moves = |id| {
        about(id).is_some_and(|(kind, role)| {
            matches!(kind, Kind::Asset | Kind::Liability) && !matches!(role, Some(Role::OwnerDraw | Role::OwnerLoan))
        })
    };
    let mut next: Balances = closing.iter().filter(|(id, n)| **n != 0 && moves(**id)).map(|(i, n)| (*i, *n)).collect();
    let rest: i64 = next.values().sum();
    if rest != 0 {
        next.insert(capital, -rest);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_rounds_against_the_expense() {
        assert_eq!(private_share(480_000, 3500), 312_000);
        assert_eq!(private_share(101, 3500), 66); // 経費は35.35円ではなく35円
        assert_eq!(private_share(-101, 3500), -66); // 返金のほうが多い年
        assert_eq!(private_share(100, 10_000), 0);
        assert_eq!(private_share(100, 0), 100);
    }

    #[test]
    fn owner_accounts_and_profit_become_capital() {
        use {Kind::*, Role::*};
        let about = |id| {
            [
                (Asset, None),
                (Liability, None),
                (Asset, Some(OwnerDraw)),
                (Equity, Some(OwnerLoan)),
                (Equity, Some(Capital)),
                (Revenue, None),
                (Expense, None),
            ]
            .get(id as usize)
            .copied()
        };
        let closing = Balances::from([(0, 900), (1, -100), (2, 300), (3, -50), (4, -500), (5, -1000), (6, 450)]);
        assert_eq!(closing.values().sum::<i64>(), 0);
        // 元入金 500 + 事業主借 50 + 利益 550 − 事業主貸 300 = 800
        assert_eq!(carry_over(&closing, about, 4), Balances::from([(0, 900), (1, -100), (4, -800)]));
    }
}
