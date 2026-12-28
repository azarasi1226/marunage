use crate::{Action, Error, Repository, Result, Side};
use domain::{Balances, Year};

/// 使い始めの年から順に繰り越して、1年分を計算する。
/// 年初の残高が、締めていない年から計算したものなら `true` も返す
pub(crate) fn load_year(repo: &dyn Repository, year: u16) -> Result<(Year, bool)> {
    let accounts = repo.accounts()?;
    let mut opening = Balances::new();
    let saved = repo.opening()?.filter(|e| e.action != Action::Delete);
    for l in saved.iter().flat_map(|e| &e.lines) {
        *opening.entry(l.account_id).or_default() += if l.side == Side::Debit { l.amount } else { -l.amount };
    }
    let start = match &saved {
        Some(e) => Some(e.year()?),
        None => repo.first_year()?,
    };
    // 使い始めの年から1年ずつ繰り越して、その年の年初の残高を作る
    let start = start.unwrap_or(year);
    if year < start {
        opening.clear();
    }
    let mut from = start;
    // 締めた年があれば、そのとき保存した残高から始める
    if let Some(closed) = repo.closed_through()?.map(|y| y.min(year.saturating_sub(1))).filter(|y| *y >= start) {
        opening = repo.last_closing(closed)?.ok_or_else(|| Error::Storage("締めた残高がありません".into()))?;
        from = closed + 1;
    }
    let provisional = from < year;
    for y in from..year {
        let past = Year::new(accounts.clone(), opening, false, repo.totals(y)?, repo.ratios(y)?);
        opening = past.next()?;
    }
    Ok((Year::new(accounts, opening, year == start, repo.totals(year)?, repo.ratios(year)?), provisional))
}
