//! 帳簿と決算書。金額は保存せず、毎回仕訳から計算する。
use crate::{Account, AccountId, AutoKind, LineView, Place, Side};
use domain::{BusinessRatio, Stock};
use std::collections::BTreeSet;

mod auto_entries;
mod balance_form;
mod balance_sheet;
mod books;
mod form;
mod load_year;
mod postings;
mod printout;
mod profit_form;
mod profit_statement;
pub(crate) use auto_entries::auto_entries;
pub use balance_form::BalanceForm;
pub use balance_sheet::BalanceSheet;
pub(crate) use books::books;
pub use form::{FormPart, FormRow};
pub use load_year::TotalsQueryService;
pub(crate) use load_year::load_year;
pub(crate) use postings::postings;
pub use postings::{JournalRow, Posting};
pub(crate) use printout::printout;
pub use printout::{LedgerAccount, Pages, Picture, Printer, Printout, Sheet};
pub use profit_form::ProfitForm;
pub use profit_statement::Profit;

/// 画面に出す、自動で計算した仕訳
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoEntryView {
    pub kind: AutoKind,
    pub date: String,
    pub lines: Vec<LineView>,
    /// 家事按分のもとにした、1年の合計と、仕事で使う割合
    pub share: Option<(i64, BusinessRatio)>,
}

impl AutoEntryView {
    /// 摘要の代わりに出す名前
    pub fn name(&self) -> String {
        match self.kind {
            AutoKind::Share => {
                // 借方は事業主貸、貸方は費用の科目
                let cost = self.lines.iter().find(|l| l.side == Side::Credit).map_or("", |l| &l.account_name);
                format!("{cost}の私用分")
            }
            AutoKind::OpeningStock => "年初の在庫を費用へ".into(),
            AutoKind::ClosingStock => "年末の在庫を費用から外す".into(),
            AutoKind::CarryOver => "前の年からの繰り越し".into(),
            AutoKind::Opening => "開始残高".into(),
        }
    }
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
    /// 年末の在庫。まだ入れていなければ `None`
    pub stock: Option<Stock>,
    /// 日付の古い順
    pub auto: Vec<AutoEntryView>,
    /// この年の仕訳に出てくる科目。見る科目を選ぶ欄に並べるのに使う
    pub used: BTreeSet<AccountId>,
}

/// まとめの1行。1つの科目に当たる
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub account_id: AccountId,
    pub name: String,
    /// 決算書での場所
    pub place: Place,
    pub opening: i64,
    pub amount: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    pub items: Vec<Item>,
    pub opening: i64,
    pub amount: i64,
}

fn section<'a>(rows: impl Iterator<Item = (&'a Balance, i64)>) -> Section {
    let mut s = Section::default();
    for (b, sign) in rows {
        let (opening, amount) = (sign * b.opening, sign * b.amount);
        s.opening += opening;
        s.amount += amount;
        let Account { id, name, place, .. } = &b.account;
        s.items.push(Item { account_id: *id, name: name.to_string(), place: *place, opening, amount });
    }
    s
}
