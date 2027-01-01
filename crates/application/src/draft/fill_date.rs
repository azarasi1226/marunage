use super::check_date;
use crate::{ClosingRepository, Draft, DraftRepository, Result};
use domain::{Date, DraftBody};
use std::ops::RangeInclusive;

/// 決まっていない日付を入れる。入れられる年は、内容を直すときと同じ
pub fn fill_date(
    store: &mut (impl DraftRepository + ClosingRepository + ?Sized),
    seen: &Draft,
    year: u16,
    date: &str,
    years: RangeInclusive<u16>,
) -> Result<()> {
    let date = Date::read(date, year)?;
    check_date(store, date, Some(years))?;
    let body = DraftBody { date: Some(date), ..seen.editable()?.clone() };
    store.edit_drafts(&[(seen, body)])
}
