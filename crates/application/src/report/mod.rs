//! 帳簿と決算書。金額は保存せず、毎回仕訳から計算する。
use crate::{Account, AutoEntry, Place, Result};
use domain::Balances;

mod balance_sheet;
mod books;
mod load_year;
mod postings;
mod profit_statement;
pub use balance_sheet::BalanceSheet;
pub(crate) use load_year::load_year;
pub use postings::Posting;
pub use profit_statement::Profit;

/// 集計して読むだけの約束
pub trait ReportRepository {
    /// その年の、科目ごとの「借方 − 貸方」。使い始めの残高は含めない
    fn totals(&self, year: u16) -> Result<Balances>;
    /// 一番古い仕訳の年。使い始めの残高は含めない
    fn first_year(&self) -> Result<Option<u16>>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Balance {
    pub account: Account,
    /// 年初の残高。収益と費用は0
    pub opening: i64,
    pub amount: i64,
}

/// 1年分の決算書のもと
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Books {
    /// 金額のある科目だけを、科目の並び順で返す
    pub balances: Vec<Balance>,
    /// 売上などの合計 − 費用の合計。青色申告特別控除を引く前
    pub profit: i64,
    /// 前の年を締めていないので、年初の残高がまだ変わるかもしれない
    pub provisional: bool,
    /// 日付の古い順
    pub auto: Vec<AutoEntry>,
}

/// まとめの1行。1つの科目に当たる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub account_id: i64,
    pub name: String,
    /// 用紙での行の名前。科目の名前のまま載せるなら `None`
    pub line: Option<String>,
    pub opening: i64,
    pub amount: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub items: Vec<Item>,
    pub opening: i64,
    pub amount: i64,
}

fn section<'a>(places: &[Place], rows: impl Iterator<Item = (&'a Balance, i64)>) -> Section {
    let mut s = Section::default();
    for (b, sign) in rows {
        let line = places.iter().find(|p| p.id == b.account.place).and_then(|p| p.name.clone());
        let (opening, amount) = (sign * b.opening, sign * b.amount);
        s.opening += opening;
        s.amount += amount;
        s.items.push(Item { account_id: b.account.id, name: b.account.name.to_string(), line, opening, amount });
    }
    s
}
