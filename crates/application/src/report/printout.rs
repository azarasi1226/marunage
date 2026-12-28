use super::postings::{journal, post};
use super::{BalanceForm, JournalRow, Posting, ProfitForm, books, load_year};
use crate::{
    AccountRepository, ClosingRepository, Date, EntriesQueryService, FirstYearQueryService, OpeningRepository,
    RatioRepository, Result, Side, StockRepository, TotalsQueryService,
};
use std::path::Path;

/// 紙に出す、1年分の帳簿と決算書
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Printout {
    pub year: u16,
    pub made: Date,
    /// 締めていない年は、あとで数字が変わるかもしれない
    pub closed: bool,
    pub profit: ProfitForm,
    pub balance: BalanceForm,
    pub journal: Vec<JournalRow>,
    /// 総勘定元帳。動きのあった科目だけ
    pub ledger: Vec<LedgerAccount>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LedgerAccount {
    pub name: String,
    /// 残高がふつうにある側。`rows` の残高がマイナスなら、その反対側にある
    pub side: Side,
    pub rows: Vec<Posting>,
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

/// 元号と、始まった年。年の途中で始まるので、1月1日はまだ前の元号になる。新しい元号は先頭に足す
const ERAS: [(&str, u16); 2] = [("令和", 2019), ("平成", 1989)];

/// 西暦に元号を添える: 2027年(令和9年)
fn with_era(year: u16, first_day: bool) -> String {
    match ERAS.iter().find(|(_, start)| if first_day { year > *start } else { year >= *start }) {
        Some((era, start)) if year == *start => format!("{year}年({era}元年)"),
        Some((era, start)) => format!("{year}年({era}{}年)", year - start + 1),
        None => format!("{year}年"),
    }
}

impl Printout {
    /// 帳簿の始まりの日
    pub fn from(&self) -> String {
        with_era(self.year, true) + "1月1日"
    }

    /// 帳簿の終わりの日
    pub fn until(&self) -> String {
        with_era(self.year, false) + "12月31日"
    }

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
    let (y, _) = load_year(store, year)?;
    let journal = journal(&y, year, store.entries(year)?)?;
    let ledger = y.accounts.iter().map(|a| LedgerAccount {
        name: a.name.to_string(),
        side: if a.kind.sign() > 0 { Side::Debit } else { Side::Credit },
        rows: post(&journal, a),
    });
    Ok(Printout {
        year,
        made,
        closed: store.closed_through()?.is_some_and(|y| year <= y),
        profit: ProfitForm::new(&books.profit_statement(&places), books.profit, &places, &y.accounts, &journal),
        balance: BalanceForm::new(&books.balance_sheet(&places), books.profit, &places),
        ledger: ledger.filter(|a| !a.rows.is_empty()).collect(),
        journal,
    })
}

#[cfg(test)]
mod tests {
    use super::with_era;

    #[test]
    fn years_come_with_an_era() {
        for (year, first, last) in [
            (1988, "1988年", "1988年"),
            (2018, "2018年(平成30年)", "2018年(平成30年)"),
            (2019, "2019年(平成31年)", "2019年(令和元年)"),
            (2027, "2027年(令和9年)", "2027年(令和9年)"),
        ] {
            assert_eq!((with_era(year, true), with_era(year, false)), (first.into(), last.into()));
        }
    }
}
