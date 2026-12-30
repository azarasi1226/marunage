use super::postings::{journal, post};
use super::{BalanceForm, Books, JournalRow, Posting, ProfitForm, load_year};
use crate::{
    AccountRepository, ClosingRepository, Date, EntriesQueryService, FirstYearQueryService, OpeningRepository,
    RatioRepository, Result, Side, StockRepository, TotalsQueryService,
};
use domain::is_closed;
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
    /// 損益計算書
    ProfitStatement,
    /// 貸借対照表
    BalanceSheet,
    /// 仕訳帳
    Journal,
    /// 総勘定元帳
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

/// 元号と、始まった日。新しい元号は先頭に足す
const ERAS: [(&str, (u16, u8, u8)); 2] = [("令和", (2019, 5, 1)), ("平成", (1989, 1, 8))];

/// 和暦の日付: 令和9年1月1日。平成より前は西暦のまま
fn in_era(year: u16, month: u8, day: u8) -> String {
    let year = match ERAS.iter().find(|(_, start)| (year, month, day) >= *start) {
        Some((era, start)) if year == start.0 => format!("{era}元年"),
        Some((era, start)) => format!("{era}{}年", year - start.0 + 1),
        None => format!("{year}年"),
    };
    format!("{year}{month}月{day}日")
}

impl Printout {
    /// 帳簿の始まりの日
    pub fn from(&self) -> String {
        in_era(self.year, 1, 1)
    }

    /// 帳簿の終わりの日
    pub fn until(&self) -> String {
        in_era(self.year, 12, 31)
    }

    /// 作った日
    pub fn made_on(&self) -> String {
        in_era(self.made.year(), self.made.month(), self.made.day())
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
    let (y, provisional) = load_year(store, year)?;
    let books = Books::of(&y, provisional)?;
    let places = store.places()?;
    let journal = journal(&y, store.entries(year)?)?;
    let ledger = y.accounts.iter().map(|a| LedgerAccount {
        name: a.name.to_string(),
        side: if a.kind.sign() > 0 { Side::Debit } else { Side::Credit },
        rows: post(&journal, a),
    });
    Ok(Printout {
        year,
        made,
        closed: is_closed(store.closed_through()?, year),
        profit: ProfitForm::new(&books.profit_statement(&places), books.profit, &places, &y.accounts, &journal),
        balance: BalanceForm::new(&books.balance_sheet(&places), books.profit, &places),
        ledger: ledger.filter(|a| !a.rows.is_empty()).collect(),
        journal,
    })
}

#[cfg(test)]
mod tests {
    use super::in_era;

    #[test]
    fn dates_are_in_the_era_of_the_day() {
        for ((year, month, day), text) in [
            ((1989, 1, 7), "1989年1月7日"),
            ((1989, 1, 8), "平成元年1月8日"),
            ((2019, 4, 30), "平成31年4月30日"),
            ((2019, 5, 1), "令和元年5月1日"),
            ((2027, 1, 1), "令和9年1月1日"),
        ] {
            assert_eq!(in_era(year, month, day), text);
        }
    }
}
