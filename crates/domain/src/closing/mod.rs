//! 年の締めと、翌年への繰り越し。
use crate::{AccountId, Balances, Error, Kind, Result, Role};

mod repository;
pub use repository::ClosingRepository;

/// どの年まで締めたか。古い年から順に締め、新しい年から順に外す
pub struct Closings {
    /// 使い始めの年。まだ何も入っていなければ `None`
    pub start: Option<u16>,
    /// 締めている一番新しい年
    pub through: Option<u16>,
}

/// `year` 年を締めているか。`through` は、締めている一番新しい年
pub fn is_closed(through: Option<u16>, year: u16) -> bool {
    through.is_some_and(|y| year <= y)
}

/// 締めた年は変えられない
pub fn check_open(through: Option<u16>, year: u16) -> Result<()> {
    if is_closed(through, year) { Err(Error::Closed(year)) } else { Ok(()) }
}

impl Closings {
    /// 次に締める年
    pub fn next(&self) -> Option<u16> {
        self.through.map(|y| y + 1).or(self.start)
    }

    /// `waiting` は、その年の承認待ちの数
    pub fn check_close(&self, year: u16, waiting: usize) -> Result<()> {
        if self.start.is_none_or(|s| s > year) {
            return Err(Error::NothingToClose(year));
        }
        match self.next() {
            Some(y) if y > year => Err(Error::Closed(year)),
            Some(y) if y < year => Err(Error::CloseFirst(y)),
            _ if waiting > 0 => Err(Error::DraftsLeft(year, waiting)),
            _ => Ok(()),
        }
    }

    pub fn check_reopen(&self, year: u16) -> Result<()> {
        if is_closed(self.through, year) { Ok(()) } else { Err(Error::NotClosed(year)) }
    }
}

/// 期末の残高から、翌年1月1日の残高を作る。
/// 資産と負債だけを移し、事業主貸・事業主借と利益は、差額の元入金にまとまる
pub fn carry_over(
    closing: &Balances,
    about: impl Fn(AccountId) -> Option<(Kind, Option<Role>)>,
    capital: AccountId,
) -> Balances {
    let moves = |id| {
        about(id).is_some_and(|(kind, role)| {
            matches!(kind, Kind::Asset | Kind::Liability) && !role.is_some_and(Role::is_owner)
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
    use crate::ids::sample::account;

    #[test]
    fn years_close_in_order() {
        let years = Closings { start: Some(2026), through: Some(2027) };
        assert_eq!(years.next(), Some(2028));
        assert_eq!(years.check_close(2025, 0), Err(Error::NothingToClose(2025)));
        assert_eq!(years.check_close(2027, 0), Err(Error::Closed(2027)));
        assert_eq!(years.check_close(2028, 0), Ok(()));
        assert_eq!(years.check_close(2028, 3), Err(Error::DraftsLeft(2028, 3)));
        assert_eq!(years.check_close(2029, 0), Err(Error::CloseFirst(2028)));
        assert_eq!(years.check_reopen(2026), Ok(()));
        assert_eq!(years.check_reopen(2028), Err(Error::NotClosed(2028)));
        let empty = Closings { start: None, through: None };
        assert_eq!(empty.check_close(2027, 0), Err(Error::NothingToClose(2027)));
    }

    #[test]
    fn owner_accounts_and_profit_become_capital() {
        use {Kind::*, Role::*};
        let about = |id: AccountId| {
            [
                (Asset, None),
                (Liability, None),
                (Asset, Some(OwnerDraw)),
                (Equity, Some(OwnerLoan)),
                (Equity, Some(Capital)),
                (Revenue, None),
                (Expense, None),
            ]
            .get(id.get() as usize - 1)
            .copied()
        };
        let balances = |all: &[(i64, i64)]| all.iter().map(|(id, n)| (account(*id), *n)).collect::<Balances>();
        let closing = balances(&[(1, 900), (2, -100), (3, 300), (4, -50), (5, -500), (6, -1000), (7, 450)]);
        assert_eq!(closing.values().sum::<i64>(), 0);
        // 元入金 500 + 事業主借 50 + 利益 550 − 事業主貸 300 = 800
        assert_eq!(carry_over(&closing, about, account(5)), balances(&[(1, 900), (2, -100), (5, -800)]));
    }
}
