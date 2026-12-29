use super::closings;
use crate::{
    AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, PendingQueryService,
    RatioRepository, Result, StockRepository, TotalsQueryService, draft::pending_in, report::load_year,
};

/// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締め、承認待ちが残っていれば締められない
pub fn close<S>(store: &mut S, year: u16) -> Result<()>
where
    S: AccountRepository
        + OpeningRepository
        + RatioRepository
        + StockRepository
        + ClosingRepository
        + TotalsQueryService
        + FirstYearQueryService
        + PendingQueryService
        + ?Sized,
{
    let waiting = pending_in(store, year)?.iter().map(|s| s.drafts.len()).sum();
    closings(store)?.check_close(year, waiting)?;
    let next = load_year(store, year)?.0.next()?;
    store.close(year, &next)
}
