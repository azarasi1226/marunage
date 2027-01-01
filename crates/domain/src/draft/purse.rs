use super::DraftBody;
use crate::{Account, Side, Standard, find_account};

/// 科目が1つだけ決まっていない下書きで、どこのお金が動いたか。私用だったときに、どうするかが違う
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Purse {
    /// 事業の口座やカードから払った。私用なら、事業主貸にする
    BusinessOut,
    /// 事業の口座に入った。私用なら、事業主借にする
    BusinessIn,
    /// 個人の財布、口座、カードから払った。私用なら、帳簿に入れない
    OwnOut,
    /// 個人の口座に入った。私用なら、帳簿に入れない
    OwnIn,
}

impl Purse {
    /// 決まっている側の科目から見分ける。それがお金を払う科目でなければ `None`
    pub fn of(body: &DraftBody, accounts: &[Account]) -> Option<Self> {
        let [a, b] = &body.lines[..] else { return None };
        let (blank, known) = if a.account_id.is_none() { (a, b) } else { (b, a) };
        if blank.account_id.is_some() || blank.side == known.side {
            return None;
        }
        let account = find_account(accounts, known.account_id?).ok()?;
        let own = account.standard.is_some_and(Standard::is_owner);
        if !own && !account.is_wallet() {
            return None;
        }
        Some(match (own, blank.side) {
            (false, Side::Debit) => Self::BusinessOut,
            (false, Side::Credit) => Self::BusinessIn,
            (true, Side::Debit) => Self::OwnOut,
            (true, Side::Credit) => Self::OwnIn,
        })
    }

    /// 個人のお金か
    pub fn is_own(self) -> bool {
        matches!(self, Self::OwnOut | Self::OwnIn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccountName, DraftLine, ids::sample};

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
        assert_eq!(purse(None, Some(Standard::Payable)), Some(Purse::BusinessOut));
        assert_eq!(purse(Some(Standard::Savings), None), Some(Purse::BusinessIn));
        assert_eq!(purse(None, Some(Standard::OwnerLoan)), Some(Purse::OwnOut));
        assert_eq!(purse(Some(Standard::OwnerDraw), None), Some(Purse::OwnIn));
        // 何で払ったかが決まっていない
        assert_eq!(purse(Some(Standard::Rent), None), None);
        assert_eq!(purse(None, None), None);
        assert_eq!(purse(Some(Standard::Rent), Some(Standard::Payable)), None);
    }
}
