use super::postings::{journal, post};
use super::{BalanceSheet, JournalRow, Posting, Profit, books, load_year};
use crate::{
    AccountRepository, ClosingRepository, Date, EntriesQueryService, FirstYearQueryService, OpeningRepository, Place,
    RatioRepository, Result, StockRepository, TotalsQueryService,
};
use std::path::{Path, PathBuf};

/// 紙に出す、1年分の帳簿と決算書
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printout {
    pub year: u16,
    pub made: Date,
    /// 締めていない年は、あとで数字が変わるかもしれない
    pub closed: bool,
    pub profit: Profit,
    /// 青色申告特別控除を引く前の利益
    pub gain: i64,
    pub balance_sheet: BalanceSheet,
    pub journal: Vec<JournalRow>,
    /// 総勘定元帳。動きのあった科目の名前と、その中身
    pub ledger: Vec<(String, Vec<Posting>)>,
}

/// 帳簿と決算書を、ファイルにする
pub trait Printer: Send + Sync {
    /// 作ったファイルの場所を、決算書、帳簿の順に返す。同じ名前のファイルがあれば、上書きせずに別の名前を付ける
    fn print(&self, printout: &Printout, folder: &Path) -> Result<Vec<PathBuf>>;
}

pub fn printout<S>(store: &S, year: u16, made: Date) -> Result<Printout>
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
    let books = books(store, year)?;
    let places = store.places()?;
    let mut profit = books.profit_statement(&places);
    // e-Taxに写しやすいように、経費を用紙の順にする
    let place = |id| books.balances.iter().find(|b| b.account.id == id).map(|b| b.account.place);
    profit.costs.items.sort_by_key(|i| places.iter().position(|p: &Place| Some(p.id) == place(i.account_id)));
    let (y, _) = load_year(store, year)?;
    let journal = journal(&y, year, store.entries(year)?)?;
    let ledger = y.accounts.iter().map(|a| (a.name.to_string(), post(&journal, a))).filter(|(_, p)| !p.is_empty());
    Ok(Printout {
        year,
        made,
        closed: store.closed_through()?.is_some_and(|y| year <= y),
        profit,
        gain: books.profit,
        balance_sheet: books.balance_sheet(&places),
        ledger: ledger.collect(),
        journal,
    })
}
