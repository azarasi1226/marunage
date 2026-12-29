use super::{auto_entries, load_year};
use crate::{
    Account, AccountId, AccountRepository, ClosingRepository, EntriesQueryService, EntryNo, EntryView,
    FirstYearQueryService, LineView, OpeningRepository, RatioRepository, Result, Side, StockRepository,
    TotalsQueryService,
};
use domain::{Year, find_account};

/// 総勘定元帳の1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Posting {
    /// 仕訳の番号。自動の仕訳なら `None`
    pub no: Option<EntryNo>,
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

/// 仕訳帳の1件。人が入れた仕訳か、自動の仕訳
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalRow {
    /// 自動の仕訳なら `None`
    pub no: Option<EntryNo>,
    /// 自動の仕訳なら、[`crate::Books::auto`] の中の番号
    pub auto: Option<usize>,
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub lines: Vec<LineView>,
}

/// 総勘定元帳。自動の仕訳も含めて、日付の古い順に返す
pub fn postings<S>(store: &S, year: u16, account_id: AccountId) -> Result<Vec<Posting>>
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
    let rows = journal(&y, store.entries(year)?)?;
    Ok(post(&rows, find_account(&y.accounts, account_id)?))
}

/// 年初の残高、人が入れた仕訳、年末の自動の仕訳の順に並べる
pub(super) fn journal(y: &Year, entries: Vec<EntryView>) -> Result<Vec<JournalRow>> {
    let autos = auto_entries(y)?.into_iter().enumerate();
    let (first, last): (Vec<_>, Vec<_>) = autos
        .map(|(i, a)| {
            let summary = a.name();
            let row =
                JournalRow { no: None, auto: Some(i), date: a.date, summary, partner: String::new(), lines: a.lines };
            (a.kind.at_year_end(), row)
        })
        .partition(|(end, _)| !end);
    let entries = entries.into_iter().map(|e| JournalRow {
        no: Some(e.no),
        auto: None,
        date: e.date,
        summary: e.summary,
        partner: e.partner,
        lines: e.lines,
    });
    let row = |(_, row)| row;
    Ok(first.into_iter().map(row).chain(entries).chain(last.into_iter().map(row)).collect())
}

/// 1つの科目の動きだけを抜き出し、残高を付ける
pub(super) fn post(rows: &[JournalRow], account: &Account) -> Vec<Posting> {
    let mut balance = 0;
    let mut postings = vec![];
    for r in rows {
        let sum = |side| -> i64 {
            r.lines.iter().filter(|l| l.account_id == Some(account.id) && l.side == side).map(|l| l.amount).sum()
        };
        let (debit, credit) = (sum(Side::Debit), sum(Side::Credit));
        if debit == 0 && credit == 0 {
            continue;
        }
        balance += account.kind.sign() * (debit - credit);
        let own = if debit > 0 { Side::Debit } else { Side::Credit };
        let others = r.lines.iter().filter(|l| l.side != own).map(|l| l.account_name.clone()).collect();
        let (date, summary) = (r.date.clone(), r.summary.clone());
        postings.push(Posting { no: r.no, auto: r.auto, date, summary, others, debit, credit, balance });
    }
    postings
}
