use crate::{DraftSet, PendingQueryService, Result};

/// その年の承認待ち。年をまたぐ依頼は、年ごとに分かれて出る
pub fn pending_in(query: &(impl PendingQueryService + ?Sized), year: u16) -> Result<Vec<DraftSet>> {
    Ok(query.pending()?.into_iter().filter_map(|s| s.of_year(year)).collect())
}
