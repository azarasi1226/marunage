use crate::{
    AccountRepository, ClosingRepository, Error, FirstYearQueryService, OpeningRepository, RatioRepository, Result,
    Side, StockRepository,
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
    let mut opening = Balances::new();
    let saved = store.opening()?.filter(|e| !e.deleted);
    for l in saved.iter().flat_map(|e| e.body.lines()) {
        let amount = l.amount().yen();
        *opening.entry(l.account_id()).or_default() += if l.side() == Side::Debit { amount } else { -amount };
    }
    let start = match &saved {
        Some(e) => Some(e.body.date().year()),
        None => store.first_year()?,
    };
    // 使い始めの年から1年ずつ繰り越して、その年の年初の残高を作る
    let start = start.unwrap_or(year);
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
        let past = Year::new(accounts.clone(), opening, false, store.totals(y)?, store.ratios(y)?, store.stock(y)?);
        opening = past.next()?;
    }
    Ok((
        Year::new(accounts, opening, year == start, store.totals(year)?, store.ratios(year)?, store.stock(year)?),
        provisional,
    ))
}
