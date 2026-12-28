use super::{Balance, Books, auto_entries, load_year};
use crate::{
    Account, AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository, TotalsQueryService,
};
use domain::Balances;

pub fn books<S>(store: &S, year: u16) -> Result<Books>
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
    let (y, provisional) = load_year(store, year)?;
    let closing = y.closing()?;
    let get = |from: &Balances, a: &Account| a.kind.sign() * from.get(&a.id).copied().unwrap_or(0);
    let balances: Vec<_> = y
        .accounts
        .iter()
        .map(|a| Balance { opening: get(&y.opening, a), amount: get(&closing, a), account: a.clone() })
        .filter(|b| b.opening != 0 || b.amount != 0)
        .collect();
    let profit = closing
        .iter()
        .filter(|(id, _)| y.accounts.iter().any(|a| a.id == **id && a.kind.in_profit()))
        .map(|(_, n)| -n)
        .sum();
    let stock = store.stock(year)?;
    Ok(Books { balances, profit, provisional, stock, auto: auto_entries(&y, year)? })
}
