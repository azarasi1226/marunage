use super::{Happened, RecurringKey, Watch, find::slot};
use crate::{Date, Month, Result, text};
use std::collections::BTreeSet;

/// 引き落としの日が、休みなどでずれてもよい日数
pub(super) const SLACK: i64 = 7;

/// 年1回の間隔
pub(super) const YEARLY: i32 = 12;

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
    pub(super) start: Month,
    /// 来た月
    pub(super) came: BTreeSet<Month>,
}

/// ある月の様子
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonthState {
    /// 来ない月か、まだ日が来ていない
    Blank,
    /// 仕訳がある
    Came,
    /// 承認待ちの下書きがある
    Waiting,
    /// 来るはずなのに、仕訳がない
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
        Ok(if !expected || !self.is_over(month, today)? {
            MonthState::Blank
        } else if watch.skipped.contains(&month) {
            MonthState::Excused
        } else {
            MonthState::Missing
        })
    }

    /// 来るのを待つのをやめる日を過ぎたか。年1回のものは、その月が終わるまで待つ
    fn is_over(&self, month: Month, today: Date) -> Result<bool> {
        let late = self.date(month)?.number() + SLACK < today.number();
        Ok(late && (self.every != YEARLY || month < Month::of(today)))
    }

    /// 同じものなら、何月の分か
    pub fn month_of(&self, happened: &Happened) -> Option<Month> {
        if RecurringKey::of(happened)? == self.key { self.slot(happened) } else { None }
    }

    fn slot(&self, happened: &Happened) -> Option<Month> {
        slot(happened, self.day, (self.every == YEARLY).then_some(self.start))
    }

    /// その月の、いつもの日
    pub fn date(&self, month: Month) -> Result<Date> {
        month.day(self.day)
    }

    /// その月の摘要。前の摘要に「6月分」のような月があれば、同じだけずらす
    pub fn summary(&self, month: Month) -> String {
        let moved = || {
            let before = self.slot(&self.last)?;
            text::move_month(&self.last.summary, self.last.date, month.since(before))
        };
        moved().unwrap_or_else(|| self.name.clone())
    }
}
