//! 年の締めと、翌年への繰り越し。
use crate::{Balances, Error, Kind, Result, Role};

pub trait ClosingRepository {
    /// 締めている一番新しい年。それより前の年も、すべて締めた扱いになる
    fn closed_through(&self) -> Result<Option<u16>>;
    /// その年を最後に締めたときの、翌年に移す残高。締めを外したあとも残る
    fn last_closing(&self, year: u16) -> Result<Option<Balances>>;
    fn close(&mut self, year: u16, next: &Balances) -> Result<()>;
    /// その年から後の締めを全部外し、外した年を返す
    fn reopen(&mut self, from: u16) -> Result<Vec<u16>>;
}

/// どの年まで締めたか。古い年から順に締め、新しい年から順に外す
pub struct Closings {
    /// 使い始めの年。まだ何も入っていなければ `None`
    pub start: Option<u16>,
    /// 締めている一番新しい年
    pub through: Option<u16>,
}

impl Closings {
    /// 次に締める年
    pub fn next(&self) -> Option<u16> {
        self.through.map(|y| y + 1).or(self.start)
    }

    pub fn check_close(&self, year: u16) -> Result<()> {
        if self.start.is_none_or(|s| s > year) {
            return Err(Error::NothingToClose(year));
        }
        match self.next() {
            Some(y) if y > year => Err(Error::Closed(year)),
            Some(y) if y < year => Err(Error::CloseFirst(y)),
            _ => Ok(()),
        }
    }

    pub fn check_reopen(&self, year: u16) -> Result<()> {
        if self.through.is_some_and(|y| year <= y) { Ok(()) } else { Err(Error::NotClosed(year)) }
    }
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
    fn years_close_in_order() {
        let years = Closings { start: Some(2026), through: Some(2027) };
        assert_eq!(years.next(), Some(2028));
        assert_eq!(years.check_close(2025), Err(Error::NothingToClose(2025)));
        assert_eq!(years.check_close(2027), Err(Error::Closed(2027)));
        assert_eq!(years.check_close(2028), Ok(()));
        assert_eq!(years.check_close(2029), Err(Error::CloseFirst(2028)));
        assert_eq!(years.check_reopen(2026), Ok(()));
        assert_eq!(years.check_reopen(2028), Err(Error::NotClosed(2028)));
        let empty = Closings { start: None, through: None };
        assert_eq!(empty.check_close(2027), Err(Error::NothingToClose(2027)));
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
