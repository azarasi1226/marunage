use super::DraftBody;
use crate::{Account, Standard, find_account};

/// どこのお金が動いた下書きか。私用だったときに、どうするかが違う
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Purse {
    /// 事業のお金。私用なら、事業主貸か事業主借にする
    Business,
    /// 個人のお金。私用なら、帳簿に入れない
    Own,
}

impl Purse {
    /// 自分の財布や口座のお金なら [`Purse::Own`]、それ以外は全部 [`Purse::Business`]。
    /// 掛けの売上のように、まだお金が動いていないものも事業とする
    pub fn of(body: &DraftBody, accounts: &[Account]) -> Self {
        let known = || body.lines.iter().filter_map(|l| find_account(accounts, l.account_id?).ok());
        let own = known().any(|a| a.standard.is_some_and(Standard::is_owner));
        if own && !known().any(Account::is_wallet) { Self::Own } else { Self::Business }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccountName, DraftLine, Side, ids::sample};

    #[test]
    fn the_known_side_tells_whose_money_moved() {
        let used = [Standard::Payable, Standard::Savings, Standard::OwnerLoan, Standard::OwnerDraw, Standard::Rent];
        let id = |s| sample::account(used.iter().position(|u| *u == s).unwrap() as i64 + 1);
        let accounts = used.map(|s| Account {
            id: id(s),
            name: AccountName::new(s.name()).unwrap(),
            reading: String::new(),
            kind: s.kind(),
            place: s.place(),
            standard: Some(s),
            shown: true,
        });
        let purse = |debit: Option<Standard>, credit: Option<Standard>| {
            let line = |side, s: Option<Standard>| DraftLine { side, account_id: s.map(id), amount: None };
            let lines = vec![line(Side::Debit, debit), line(Side::Credit, credit)];
            Purse::of(&DraftBody { date: None, summary: None, partner: None, lines }, &accounts)
        };
        assert_eq!(purse(None, Some(Standard::Payable)), Purse::Business);
        assert_eq!(purse(Some(Standard::Savings), None), Purse::Business);
        assert_eq!(purse(None, Some(Standard::OwnerLoan)), Purse::Own);
        assert_eq!(purse(Some(Standard::OwnerDraw), None), Purse::Own);
        assert_eq!(purse(Some(Standard::Rent), Some(Standard::OwnerLoan)), Purse::Own);
        // 事業の口座から、私用のものを払った
        assert_eq!(purse(Some(Standard::OwnerDraw), Some(Standard::Savings)), Purse::Business);
        // 何で払ったかが決まっていない
        assert_eq!(purse(Some(Standard::Rent), None), Purse::Business);
        assert_eq!(purse(None, None), Purse::Business);
    }
}
