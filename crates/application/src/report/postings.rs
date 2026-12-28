use super::{AutoEntryView, auto_entries, load_year};
use crate::{
    AccountRepository, ClosingRepository, EntriesQueryService, Error, FirstYearQueryService, OpeningRepository,
    RatioRepository, Result, Side, StockRepository, TotalsQueryService,
};

/// 総勘定元帳の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    /// 仕訳の番号。自動の仕訳なら `None`
    pub no: Option<i64>,
    /// 自動の仕訳なら、[`crate::Books::auto`] の中の番号
    pub auto: Option<usize>,
    pub date: String,
    pub summary: String,
    /// 反対側の科目
    pub others: Vec<String>,
    pub debit: i64,
    pub credit: i64,
    pub balance: i64,
}

/// 総勘定元帳。自動の仕訳も含めて、日付の古い順に返す
pub fn postings<S>(store: &S, year: u16, account_id: i64) -> Result<Vec<Posting>>
where
    S: AccountRepository
        + OpeningRepository
        + RatioRepository
        + StockRepository
        + ClosingRepository
        + TotalsQueryService
        + FirstYearQueryService
        + EntriesQueryService
        + ?Sized,
{
    let (y, _) = load_year(store, year)?;
    let sign = y.accounts.iter().find(|a| a.id == account_id).ok_or(Error::UnknownAccount)?.kind.sign();
    // 年初の残高、人が入れた仕訳、年末の自動の仕訳の順
    let (first, last): (Vec<_>, Vec<_>) =
        auto_entries(&y, year)?.into_iter().enumerate().partition(|(_, a)| !a.kind.at_year_end());
    let auto = |(i, a): (usize, AutoEntryView)| (None, Some(i), a.date, String::new(), a.lines);
    let entries = store.entries(year)?.into_iter().map(|e| (Some(e.no), None, e.date, e.summary, e.lines));
    let mut balance = 0;
    let mut rows = vec![];
    for (no, kind, date, summary, lines) in first.into_iter().map(auto).chain(entries).chain(last.into_iter().map(auto))
    {
        let sum = |side| -> i64 {
            lines.iter().filter(|l| l.account_id == account_id && l.side == side).map(|l| l.amount).sum()
        };
        let (debit, credit) = (sum(Side::Debit), sum(Side::Credit));
        if debit == 0 && credit == 0 {
            continue;
        }
        balance += sign * (debit - credit);
        let own = if debit > 0 { Side::Debit } else { Side::Credit };
        let others = lines.iter().filter(|l| l.side != own).map(|l| l.account_name.clone()).collect();
        rows.push(Posting { no, auto: kind, date, summary, others, debit, credit, balance });
    }
    Ok(rows)
}
