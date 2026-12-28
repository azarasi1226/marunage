use super::closings;
use crate::{ClosingRepository, FirstYearQueryService, OpeningRepository, Result};

/// 締めを外す。残高は後の年に続くので、それより後の年の締めも外し、外した年を返す
pub fn reopen(
    store: &mut (impl OpeningRepository + FirstYearQueryService + ClosingRepository + ?Sized),
    year: u16,
) -> Result<Vec<u16>> {
    closings(store)?.check_reopen(year)?;
    store.reopen(year)
}
