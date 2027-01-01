use super::start_year;
use crate::{FirstYearQueryService, OpeningRepository, Result};
use std::ops::RangeInclusive;

/// 画面で切り替えられる年。使い始めの年から今年まで。今年から使い始めても、前の年は開ける
pub fn open_years(
    store: &(impl OpeningRepository + FirstYearQueryService + ?Sized),
    this_year: u16,
) -> Result<RangeInclusive<u16>> {
    Ok(start_year(store)?.unwrap_or(this_year).min(this_year - 1)..=this_year)
}
