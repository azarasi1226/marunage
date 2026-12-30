use crate::{AccountId, Balances, Kind, Standard};

/// 期末の残高から、翌年1月1日の残高を作る。
/// 資産と負債だけを移し、事業主貸・事業主借と利益は、差額の元入金にまとまる
pub fn carry_over(
    closing: &Balances,
    about: impl Fn(AccountId) -> Option<(Kind, Option<Standard>)>,
    capital: AccountId,
) -> Balances {
    let moves = |id| {
        about(id).is_some_and(|(kind, standard)| {
            matches!(kind, Kind::Asset | Kind::Liability) && !standard.is_some_and(Standard::is_owner)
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
    fn owner_accounts_and_profit_become_capital() {
        use {Kind::*, Standard::*};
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
