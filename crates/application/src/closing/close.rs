use super::closings;
use crate::{
    AccountRepository, ClosingRepository, Date, FirstYearQueryService, OpeningRepository, PendingQueryService,
    RatioRepository, Result, StockRepository, TotalsQueryService, draft::pending_in, report::load_year,
};

/// 年を締める。残高を保存し、その年を直せなくする。古い年から順に締め、終わっていない年と、承認待ちが残っている年は締められない
pub fn close<S>(store: &mut S, year: u16, today: Date) -> Result<()>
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
    closings(store)?.check_close(year, today.year(), waiting)?;
    let next = load_year(store, year)?.0.next()?;
    store.close(year, &next)
}
