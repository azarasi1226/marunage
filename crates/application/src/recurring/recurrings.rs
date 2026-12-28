use crate::{AccountRepository, MonthState, Recurring, Result, WatchRepository};
use domain::{Date, Happened, Month, find_recurring};

pub trait HappenedQueryService {
    /// `from` 年から `to` 年までの、今ある仕訳。使い始めの残高は含めない
    fn happened(&self, from: u16, to: u16) -> Result<Vec<Happened>>;
}

/// 1つの月。`date` はいつもの日
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthView {
    pub month: Month,
    pub state: MonthState,
    pub date: Date,
}

/// 決まって来るものと、その年の1月から12月
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurringView {
    pub item: Recurring,
    /// 「水道光熱費 / 普通預金」の形
    pub accounts: String,
    pub months: Vec<MonthView>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recurrings {
    pub items: Vec<RecurringView>,
    /// 抜けている月の数
    pub missing: usize,
}

/// その年に決まって来るものと、抜けている月を、帳簿から見つける
pub fn recurrings(
    store: &(impl HappenedQueryService + AccountRepository + WatchRepository + ?Sized),
    year: u16,
    today: Date,
) -> Result<Recurrings> {
    let accounts = store.accounts()?;
    let names = |ids: &[i64]| {
        let name = |id: &i64| accounts.iter().find(|a| a.id == *id).map_or("", |a| a.name.as_str());
        ids.iter().map(name).collect::<Vec<_>>().join("、")
    };
    // 年1回のものは前の2年から見つける。12月の分が翌年にずれることもある
    let mut found = find_recurring(store.happened(year - 2, year + 1)?);
    found.sort_by_key(|r| (r.every, r.day));
    let mut all = Recurrings::default();
    for item in found {
        let watch = store.watch(&item.key)?;
        let view = |n| {
            let month = Month::new(year, n)?;
            Ok(MonthView { month, state: item.state(month, today, &watch)?, date: item.date(month)? })
        };
        let months = (1..=12).map(view).collect::<Result<Vec<_>>>()?;
        if months.iter().any(|m| m.state != MonthState::Blank) {
            all.missing += months.iter().filter(|m| m.state == MonthState::Missing).count();
            let accounts = format!("{} / {}", names(&item.key.debits), names(&item.key.credits));
            all.items.push(RecurringView { item, accounts, months });
        }
    }
    Ok(all)
}
