use crate::{
    AccountRepository, ClosingRepository, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository, TotalsQueryService, report::books,
};

/// 仕入れや年初の在庫があるのに、年末の在庫をまだ入れていないか
pub fn stock_missing<S>(store: &S, year: u16) -> Result<bool>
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
    let profit = books(store, year)?.profit_statement(&store.places()?);
    Ok(profit.uses_stock && store.stock(year)?.is_none())
}
