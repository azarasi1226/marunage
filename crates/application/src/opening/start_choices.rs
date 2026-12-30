use super::start;
use crate::{ClosingRepository, FirstYearQueryService, OpeningRepository, Result};

/// 使い始める年として選べる年。新しい順
pub fn start_choices(
    store: &(impl OpeningRepository + FirstYearQueryService + ClosingRepository + ?Sized),
    this_year: u16,
) -> Result<Vec<u16>> {
    Ok(start(store)?.choices(this_year))
}
