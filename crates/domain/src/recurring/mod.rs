//! 決まって来るもの。毎月の家賃や、2か月ごとの水道代。
use crate::{Amount, Date, EntryBody, Error, Line, Month, Result, Side};
use std::collections::BTreeSet;

mod find;
use find::slot;
mod key;
mod repository;
mod watch;
pub use find::find_recurring;
pub use key::RecurringKey;
pub use repository::WatchRepository;
pub use watch::Watch;

/// 引き落としの日が、休みなどでずれてもよい日数
const SLACK: i64 = 7;

/// 帳簿にあった1件。決まって来るものを探す材料
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Happened {
    pub date: Date,
    pub summary: String,
    pub partner: String,
    pub debits: Vec<i64>,
    pub credits: Vec<i64>,
    pub amount: i64,
}

/// 帳簿から見つけた、決まって来るもの
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurring {
    pub key: RecurringKey,
    pub name: String,
    /// 最後の1件
    pub last: Happened,
    /// 金額がいつも同じか
    pub steady: bool,
    /// いつもの日にち
    pub day: u8,
    /// 何か月ごとに来るか
    pub every: i32,
    /// 最初に来た月
    start: Month,
    /// 来た月
    came: BTreeSet<Month>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthState {
    /// 来ない月か、まだ日が来ていない
    Blank,
    Came,
    /// 承認待ちの下書きがある
    Waiting,
    Missing,
    /// 来なくてよいと、人が決めた
    Excused,
}

impl Recurring {
    pub fn state(&self, month: Month, today: Date, watch: &Watch) -> Result<MonthState> {
        if self.came.contains(&month) {
            return Ok(MonthState::Came);
        }
        let expected = month > self.start && month.since(self.start) % self.every == 0;
        Ok(if !expected || self.date(month)?.number() + SLACK >= today.number() {
            MonthState::Blank
        } else if watch.expects(month) {
            MonthState::Missing
        } else {
            MonthState::Excused
        })
    }

    /// 同じものなら、何月の分か
    pub fn month_of(&self, happened: &Happened) -> Option<Month> {
        if RecurringKey::of(happened)? == self.key { slot(happened, self.day) } else { None }
    }

    /// その月の、いつもの日
    pub fn date(&self, month: Month) -> Result<Date> {
        month.day(self.day)
    }

    /// 日付と金額だけを変えた仕訳を作る
    pub fn entry(&self, date: Date, amount: Amount) -> Result<EntryBody> {
        let ([debit], [credit]) = (&self.key.debits[..], &self.key.credits[..]) else {
            return Err(Error::ManyAccounts);
        };
        let lines = vec![Line::new(Side::Debit, *debit, amount)?, Line::new(Side::Credit, *credit, amount)?];
        EntryBody::new(date, &self.name, &self.last.partner, lines)
    }
}
