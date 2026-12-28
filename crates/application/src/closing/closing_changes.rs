use crate::{
    Account, AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository, TotalsQueryService, report::load_year,
};
use domain::Balances;

/// 前に締めたときから変わった、翌年に移す残高。符号は [`crate::Balance`] と同じ
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub account: Account,
    pub before: i64,
    pub after: i64,
}

/// 前に締めたときから、翌年に移す残高がどう変わったか。一度も締めていなければ空
pub fn closing_changes<S>(store: &S, year: u16) -> Result<Vec<Change>>
where
    S: AccountRepository
        + OpeningRepository
        + RatioRepository
        + StockRepository
        + ClosingRepository
        + TotalsQueryService
        + FirstYearQueryService
        + ?Sized,
{
    let Some(old) = store.last_closing(year)? else { return Ok(vec![]) };
    let y = load_year(store, year)?.0;
    let new = y.next()?;
    let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
    let change = |a: &Account| Change { before: get(&old, a), after: get(&new, a), account: a.clone() };
    Ok(y.accounts.iter().map(change).filter(|c| c.before != c.after).collect())
}
