use crate::{EntryRepository, Recurring, Result};
use domain::{Amount, Date, Revision};

/// 抜けている月の仕訳を入れる。年のない日付には `year` を使う
pub fn fill_month(
    entries: &mut dyn EntryRepository,
    item: &Recurring,
    year: u16,
    date: &str,
    amount: &str,
) -> Result<i64> {
    let body = item.entry(Date::read(date, year)?, Amount::read(amount)?)?;
    entries.append(Revision::create(body))
}
