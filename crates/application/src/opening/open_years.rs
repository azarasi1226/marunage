use super::{opening_entry, start_year};
use crate::{FirstYearQueryService, OpeningRepository, Result};
use std::ops::RangeInclusive;

/// 画面で切り替えられる年。使い始めの年から今年まで。
/// 開始残高の画面で使い始めの年を決めるまでは、前の年からも始められるように、前の年も開ける
pub fn open_years(
    store: &(impl OpeningRepository + FirstYearQueryService + ?Sized),
    this_year: u16,
) -> Result<RangeInclusive<u16>> {
    let decided = opening_entry(store)?.is_some() || store.chosen_start()?.is_some();
    let latest = if decided { this_year } else { this_year - 1 };
    Ok(start_year(store)?.unwrap_or(this_year).min(latest)..=this_year)
}
