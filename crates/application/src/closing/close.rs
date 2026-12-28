use super::closings;
use crate::{
    AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository, TotalsQueryService, report::load_year,
};

/// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締める
pub fn close<S>(store: &mut S, year: u16) -> Result<()>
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
    closings(store)?.check_close(year)?;
    let next = load_year(store, year)?.0.next()?;
    store.close(year, &next)
}
