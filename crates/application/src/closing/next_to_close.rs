use super::closings;
use crate::{ClosingRepository, FirstYearQueryService, OpeningRepository, Result};

/// 次に締める年。何も入っていなければ `None`
pub fn next_to_close(
    store: &(impl OpeningRepository + FirstYearQueryService + ClosingRepository + ?Sized),
) -> Result<Option<u16>> {
    Ok(closings(store)?.next())
}
