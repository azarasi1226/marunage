use super::postings::{journal, post};
use super::{BalanceSheet, JournalRow, Posting, Profit, books, load_year};
use crate::{
    AccountRepository, ClosingRepository, Date, EntriesQueryService, FirstYearQueryService, OpeningRepository, Place,
    RatioRepository, Result, StockRepository, TotalsQueryService,
};
use std::path::Path;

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

/// 紙に出す表。並びは紙面の順
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sheet {
    ProfitStatement,
    BalanceSheet,
    Journal,
    Ledger,
}

impl Sheet {
    pub const ALL: [Self; 4] = [Self::ProfitStatement, Self::BalanceSheet, Self::Journal, Self::Ledger];

    pub fn name(self) -> &'static str {
        match self {
            Self::ProfitStatement => "損益計算書",
            Self::BalanceSheet => "貸借対照表",
            Self::Journal => "仕訳帳",
            Self::Ledger => "総勘定元帳",
        }
    }
}

impl Printout {
    /// 保存するときの、はじめの名前
    pub fn file_name(&self, sheets: &[Sheet]) -> String {
        let names: Vec<_> = sheets.iter().map(|s| s.name()).collect();
        let name = if sheets.len() == Sheet::ALL.len() { "帳簿と決算書".into() } else { names.join("と") };
        format!("{}年 {name}.pdf", self.year)
    }
}

/// 帳簿と決算書を、紙面に並べる
pub trait Printer: Send + Sync {
    fn print(&self, printout: &Printout, sheets: &[Sheet]) -> Result<Box<dyn Pages>>;
}

/// できあがった紙面
pub trait Pages: Send + Sync {
    fn count(&self) -> usize;
    /// 表ごとの、最初のページ。0から数える
    fn starts(&self) -> &[usize];
    /// 画面で見せる絵。`height` は縦の点の数
    fn picture(&self, page: usize, height: u32) -> Option<Picture>;
    /// PDFにして保存する。同じ名前のファイルは置き換える
    fn save(&self, path: &Path) -> Result<()>;
}

pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// 赤、緑、青、不透明度の順
    pub pixels: Vec<u8>,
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
