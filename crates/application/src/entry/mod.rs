//! 仕訳。
use crate::{AccountId, Error, Result, Side};
use domain::{Amount, Date, EntryBody, Line, Partner, Summary};

mod entries;
mod find_entries;
mod history;
mod register;
mod remove;
mod restore;
mod revise;
mod view;
pub use entries::EntriesQueryService;
pub(crate) use entries::entries;
pub(crate) use find_entries::find_entries;
pub use find_entries::{Filter, Found, month_of};
pub use history::HistoryQueryService;
pub(crate) use history::history;
pub(crate) use register::register;
pub(crate) use remove::remove;
pub(crate) use restore::restore;
pub(crate) use revise::revise;
pub(crate) use view::debit_total;
pub use view::{EntryView, LineView};

/// 打ったままの1行
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineInput {
    pub side: Side,
    /// まだ選んでいなければ `None`
    pub account_id: Option<AccountId>,
    pub amount: String,
}

/// 打ったままの仕訳
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInput {
    pub date: String,
    pub summary: String,
    pub partner: String,
    pub lines: Vec<LineInput>,
}

impl EntryInput {
    fn read(&self, year: u16) -> Result<EntryBody> {
        // 金額より先に、科目を選んでいないことを知らせる
        let line = |l: &LineInput| {
            let account_id = l.account_id.ok_or(Error::NoAccount)?;
            Ok(Line::new(l.side, account_id, Amount::read(&l.amount)?))
        };
        let lines = self.lines.iter().map(line).collect::<Result<_>>()?;
        let date = Date::read(&self.date, year)?;
        date.check_year(year)?;
        EntryBody::new(date, Summary::new(&self.summary)?, Partner::read(&self.partner)?, lines)
    }
}
