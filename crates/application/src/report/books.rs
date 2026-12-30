use super::{Balance, Books, auto_entries, load_year};
use crate::{
    AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository, TotalsQueryService,
};
use domain::Year;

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
    Books::of(&y, provisional)
}

impl Books {
    pub(super) fn of(y: &Year, provisional: bool) -> Result<Self> {
        let closing = y.closing()?;
        let balances = y
            .accounts
            .iter()
            .map(|a| Balance { opening: a.balance_in(&y.opening), amount: a.balance_in(&closing), account: a.clone() })
            .filter(|b| b.opening != 0 || b.amount != 0)
            .collect();
        let (profit, auto, used) = (y.profit()?, auto_entries(y)?, y.used()?);
        Ok(Self { balances, profit, provisional, stock: y.stock, auto, used })
    }
}
