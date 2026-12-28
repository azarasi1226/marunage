use crate::{Account, Ledger, Result, report::load_year};
use domain::Balances;

/// 前に締めたときから変わった、翌年に移す残高。符号は [`crate::Balance`] と同じ
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub account: Account,
    pub before: i64,
    pub after: i64,
}

impl Ledger {
    /// 前に締めたときから、翌年に移す残高がどう変わったか。一度も締めていなければ空
    pub fn closing_changes(&self, year: u16) -> Result<Vec<Change>> {
        let Some(old) = self.store.last_closing(year)? else { return Ok(vec![]) };
        let y = load_year(&*self.store, year)?.0;
        let new = y.next()?;
        let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
        let change = |a: &Account| Change { before: get(&old, a), after: get(&new, a), account: a.clone() };
        Ok(y.accounts.iter().map(change).filter(|c| c.before != c.after).collect())
    }
}
