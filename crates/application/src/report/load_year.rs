use crate::{
    AccountRepository, ClosingRepository, Error, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    StockRepository,
    opening::{opening_entry, start_year},
};
use domain::{Balances, Year};

pub trait TotalsQueryService {
    /// その年の、科目ごとの「借方 − 貸方」。使い始めの残高は含めない
    fn totals(&self, year: u16) -> Result<Balances>;
}

/// 使い始めの年から順に繰り越して、1年分を計算する。
/// 年初の残高が、締めていない年から計算したものなら `true` も返す
pub(crate) fn load_year<S>(store: &S, year: u16) -> Result<(Year, bool)>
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
    let accounts = store.accounts()?;
    // 使い始めの年から1年ずつ繰り越して、その年の年初の残高を作る
    let start = start_year(store)?.unwrap_or(year);
    let mut opening = opening_entry(store)?.map(|e| e.body.balances()).unwrap_or_default();
    if year < start {
        opening.clear();
    }
    let mut from = start;
    // 締めた年があれば、そのとき保存した残高から始める
    if let Some(closed) = store.closed_through()?.map(|y| y.min(year.saturating_sub(1))).filter(|y| *y >= start) {
        opening = store.last_closing(closed)?.ok_or_else(|| Error::Storage("締めた残高がありません".into()))?;
        from = closed + 1;
    }
    let provisional = from < year;
    for y in from..year {
        let past = Year::new(y, accounts.clone(), opening, false, store.totals(y)?, store.ratios(y)?, store.stock(y)?);
        opening = past.next()?;
    }
    Ok((
        Year::new(year, accounts, opening, year == start, store.totals(year)?, store.ratios(year)?, store.stock(year)?),
        provisional,
    ))
}
